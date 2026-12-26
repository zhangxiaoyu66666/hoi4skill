use crate::*;
mod reports;

pub(crate) fn cmd_focus_ideation_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let prefix = value(&map, "prefix").unwrap_or("idea");
    let themes = focus_idea_titles(&text);
    let nodes = themes
        .iter()
        .enumerate()
        .map(|(idx, title)| reports::FocusIdea {
            id: format!("{}_{}", prefix, slugify(title, "focus")),
            title,
            x: idx * 10,
            y: idx / 3,
            prerequisite: (idx != 0)
                .then(|| format!("{}_{}", prefix, slugify(&themes[idx - 1], "focus"))),
        })
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::FocusIdeationPlan {
        schema: "hoi4skill.focus_ideation_plan.v1",
        ok: true,
        status: "focus_sketch_ready",
        text: &text,
        node_count: nodes.len(),
        nodes: &nodes,
        rule: "this is a structured sketch for UI review; final focus code still \
            needs registered IDs, localisation, effects, and validation",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_export_mod(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let root = ideation_mod_root(&map)?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(default_export_mod_dir);
    let execute = map.flags.contains("execute");
    let overwrite = map.flags.contains("overwrite");
    let descriptor = root.join("descriptor.mod");
    let descriptor_text = if descriptor.exists() {
        Some(try_read_utf8_lossy(&descriptor)?)
    } else {
        None
    };
    let export_id = value(&map, "id")
        .map(str::to_string)
        .or_else(|| {
            descriptor_text
                .as_deref()
                .and_then(|text| export_descriptor_scalar_value(text, "name"))
        })
        .unwrap_or_else(|| {
            root.file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("hoi4skill_export")
                .to_string()
        });
    let folder_name = slugify_ascii(&export_id, "hoi4skill_export");
    let destination_root = output_dir.join(&folder_name);
    let launcher_descriptor = output_dir.join(format!("{folder_name}.mod"));
    let runtime_release_gate = value(&map, "runtime-release-gate")
        .or_else(|| value(&map, "release-gate"))
        .map(normalize_path)
        .transpose()?;
    let runtime_release_ready = runtime_release_gate
        .as_deref()
        .map(export_runtime_release_gate_ready)
        .transpose()?
        .unwrap_or(false);
    let source_files = export_mod_source_files(&root)?;
    let mut blockers = Vec::new();
    if !root.is_dir() {
        blockers.push(format!("mod root `{}` does not exist", root.display()));
    }
    if descriptor_text.is_none() {
        blockers.push("descriptor.mod is missing".to_string());
    }
    if execute && runtime_release_gate.is_none() {
        blockers.push("export execute requires --runtime-release-gate from P109".to_string());
    }
    if execute && !runtime_release_ready {
        blockers.push("runtime-release-gate report is missing or not passing".to_string());
    }
    if execute && destination_root.exists() && !overwrite {
        blockers.push(format!(
            "destination `{}` already exists; rerun with --overwrite after reviewing backup policy",
            destination_root.display()
        ));
    }
    if execute && launcher_descriptor.exists() && !overwrite {
        blockers.push(format!(
            "launcher descriptor `{}` already exists; rerun with --overwrite after reviewing backup policy",
            launcher_descriptor.display()
        ));
    }
    let backup_dir = output_dir
        .join(".hoi4skill_export_backups")
        .join(format!("{}_backup", folder_name));
    let manifest_dir = output_dir.join(".hoi4skill_export_manifests");
    let manifest = manifest_dir.join(format!("{folder_name}_manifest.json"));
    let rollback = manifest_dir.join(format!("{folder_name}_rollback.json"));
    let mut written_files = Vec::new();
    if execute && blockers.is_empty() {
        fs::create_dir_all(&output_dir)
            .map_err(|e| format!("create export output dir {}: {e}", output_dir.display()))?;
        fs::create_dir_all(&manifest_dir)
            .map_err(|e| format!("create export manifest dir {}: {e}", manifest_dir.display()))?;
        if overwrite && (destination_root.exists() || launcher_descriptor.exists()) {
            fs::create_dir_all(&backup_dir)
                .map_err(|e| format!("create export backup dir {}: {e}", backup_dir.display()))?;
            if destination_root.exists() {
                copy_dir_recursive(
                    &destination_root,
                    &backup_dir.join(&folder_name),
                    &mut Vec::new(),
                )?;
            }
            if launcher_descriptor.exists() {
                fs::copy(
                    &launcher_descriptor,
                    backup_dir.join(format!("{folder_name}.mod")),
                )
                .map_err(|e| format!("backup launcher descriptor: {e}"))?;
            }
        }
        copy_dir_recursive(&root, &destination_root, &mut written_files)?;
        let descriptor_body = export_launcher_descriptor(&export_id, &destination_root);
        fs::write(&launcher_descriptor, descriptor_body).map_err(|e| {
            format!(
                "write launcher descriptor {}: {e}",
                launcher_descriptor.display()
            )
        })?;
        written_files.push(launcher_descriptor.display().to_string());
        let rollback_json = export_mod_rollback_json(
            &destination_root,
            &launcher_descriptor,
            &backup_dir,
            overwrite,
        );
        fs::write(&rollback, &rollback_json)
            .map_err(|e| format!("write rollback plan {}: {e}", rollback.display()))?;
        let manifest_json = export_mod_manifest_json(
            &root,
            &output_dir,
            &destination_root,
            &launcher_descriptor,
            runtime_release_gate.as_deref(),
            &source_files,
            &written_files,
            &rollback,
        );
        fs::write(&manifest, &manifest_json)
            .map_err(|e| format!("write export manifest {}: {e}", manifest.display()))?;
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::ExportMod {
        schema: "hoi4skill.export_mod.v1",
        ok,
        status: if ok && execute {
            "export_applied"
        } else if ok {
            "export_plan_ready"
        } else {
            "blocked"
        },
        mod_root: &root.to_string_lossy(),
        output_dir: &output_dir.to_string_lossy(),
        export_id: &export_id,
        destination_root: &destination_root.to_string_lossy(),
        launcher_descriptor: &launcher_descriptor.to_string_lossy(),
        execute,
        overwrite,
        descriptor_exists: descriptor_text.is_some(),
        runtime_release_gate: runtime_release_gate
            .as_ref()
            .map(|path| path.to_string_lossy())
            .as_deref(),
        runtime_release_ready,
        source_file_count: source_files.len(),
        written_file_count: written_files.len(),
        manifest: &manifest.to_string_lossy(),
        rollback_plan: &rollback.to_string_lossy(),
        backup_dir: &backup_dir.to_string_lossy(),
        blockers: &blockers,
        next_commands: &[
            "hoi4skill runtime-release-gate --mod-root <mod> --game-root <HOI4 \
            root> --validation validation.json --error-regression \
            runtime_regression.json --runtime-evidence runtime_evidence_gate.json \
            --require-p101-p108 --require-passed",
            "hoi4skill export-mod --mod-root <mod> --output-dir \
            <Documents/Paradox Interactive/Hearts of Iron IV/mod> \
            --runtime-release-gate runtime_release_gate.json --execute --output \
            export_report.json",
        ],
        rule: "P110 export requires descriptor.mod plus P109 runtime-release-gate \
            evidence before --execute writes the launcher descriptor, exported \
            mod folder, manifest, and rollback plan.",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_state_batch_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|root| build_game_index_with_mod_paths(&root, &[]))
        .transpose()?;
    let states = repeated_values(&map, "state")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if states.is_empty() {
        return Err(EngineError::Analysis("missing --state".to_string()));
    }
    let owner = value(&map, "owner");
    let controller = value(&map, "controller");
    let resources = repeated_values(&map, "resource")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let population = value(&map, "population");
    let victory_points = repeated_values(&map, "victory-point")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    if let Some(index) = &index {
        for state in &states {
            match state.parse::<i64>() {
                Ok(id) if index.state_ids.contains(&id) => {}
                Ok(id) => blockers.push(format!("state id `{id}` is not indexed")),
                Err(_) => blockers.push(format!("state id `{state}` is not an integer")),
            }
        }
        for tag in [owner, controller].into_iter().flatten() {
            if !index.country_tags.contains(tag) {
                blockers.push(format!("country tag `{tag}` is not indexed"));
            }
        }
        for resource in &resources {
            let name = resource
                .split_once('=')
                .map(|(name, _)| name)
                .unwrap_or(resource)
                .trim();
            if !index.resources.contains(name) {
                blockers.push(format!("resource `{name}` is not indexed"));
            }
        }
        for vp in &victory_points {
            let province = vp.split_once('=').map(|(id, _)| id).unwrap_or(vp).trim();
            match province.parse::<i64>() {
                Ok(id) if index.province_ids.contains(&id) => {}
                Ok(id) => blockers.push(format!("victory point province id `{id}` is not indexed")),
                Err(_) => blockers.push(format!(
                    "victory point province `{province}` is not an integer"
                )),
            }
        }
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::StateBatchPlan {
        schema: "hoi4skill.state_batch_plan.v1",
        ok,
        status: if ok {
            "state_batch_plan_ready"
        } else {
            "blocked"
        },
        indexed_validation: index.is_some(),
        states: &states,
        owner,
        controller,
        resources: &resources,
        population,
        victory_points: &victory_points,
        blockers: &blockers,
        rule: "state edits are scoped to history/states and must be validated \
            against indexed state IDs before execution",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_state_batch_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let execute = map.flags.contains("execute");
    let json = json::report_json(&reports::StateBatchApply {
        schema: "hoi4skill.state_batch_apply.v1",
        ok: true,
        status: if execute {
            "apply_requested"
        } else {
            "plan_checked"
        },
        input: &input.to_string_lossy(),
        execute,
        plan_schema_detected: plan.contains("hoi4skill.state_batch_plan.v1"),
        rule: "P6 apply is a guarded entry point; final state file mutation should \
            stay changed-file scoped and validated",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_console_command_help(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let command = if text.contains("所有科技") || text.to_ascii_lowercase().contains("all tech")
    {
        "research all"
    } else if text.contains("政治点") {
        "pp 100"
    } else if text.contains("吞并") || text.to_ascii_lowercase().contains("annex") {
        "annex <TAG>"
    } else {
        "help"
    };
    let json = json::report_json(&reports::ConsoleCommandHelp {
        schema: "hoi4skill.console_command_help.v1",
        ok: true,
        status: "console_command_ready",
        text: &text,
        command,
        rule: "console suggestions are gameplay help, not mod code",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_gameplay_guide(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = value(&map, "text").unwrap_or("requested route");
    let route = value(&map, "route").unwrap_or("default");
    let json = json::report_json(&reports::GameplayGuide {
        schema: "hoi4skill.gameplay_guide.v1",
        ok: true,
        status: "guide_plan_ready",
        route,
        text,
        steps: &[
            "read indexed focus/event route evidence",
            "list required choices and focus order",
            "include useful console commands only when the user asks for gameplay help",
        ],
        rule: "guide output must cite route evidence when available; do not invent \
            hidden event IDs",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

fn ideation_mod_root(map: &ArgMap) -> EngineResult<PathBuf> {
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root".to_string())?;
    Ok(resolve_mod_root(&normalize_path(&input)?)?.root)
}
