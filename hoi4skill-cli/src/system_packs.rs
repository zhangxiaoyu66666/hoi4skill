use crate::*;

pub(crate) fn cmd_system_pack_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let pack = require_pack_spec(value(&map, "pack"))?;
    system_pack_plan(args, pack)
}

pub(crate) fn cmd_intelligence_system_pack_plan(args: &[String]) -> EngineResult<()> {
    system_pack_plan(args, system_pack_spec("intelligence_operations")?)
}

pub(crate) fn cmd_ai_behavior_system_pack_plan(args: &[String]) -> EngineResult<()> {
    system_pack_plan(args, system_pack_spec("ai_behavior")?)
}

pub(crate) fn cmd_technology_depth_system_pack_plan(args: &[String]) -> EngineResult<()> {
    system_pack_plan(args, system_pack_spec("technology_depth")?)
}

pub(crate) fn cmd_occupation_resistance_system_pack_plan(args: &[String]) -> EngineResult<()> {
    system_pack_plan(args, system_pack_spec("occupation_resistance")?)
}

pub(crate) fn cmd_system_pack_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("system-pack-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("system-pack-apply requires --final-check".to_string());
    }
    let evidence = report_status(&plan);
    if evidence.schema.as_deref() != Some("hoi4skill.system_pack_plan.v1") {
        blockers.push("input is not a system-pack-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("input plan is not ok; fix blockers before apply".to_string());
    }
    let pack_id = json_string_field(&plan, "pack").unwrap_or_default();
    let pack = system_pack_spec(&pack_id).ok();
    if pack.is_none() {
        blockers.push(format!(
            "input plan pack `{pack_id}` is not a supported P18 system pack"
        ));
    }
    let prefix = json_string_field(&plan, "prefix").unwrap_or_else(|| "system_pack".to_string());
    let target_root = json_string_field(&plan, "target_root")
        .map(|path| normalize_path(&path))
        .transpose()?;
    if target_root.is_none() {
        blockers.push("input plan is missing target_root".to_string());
    }
    let target_files = json_string_array_field(&plan, "target_files");
    if target_files.is_empty() {
        blockers.push("input plan is missing target_files".to_string());
    }

    let mut write_plan = Vec::new();
    if let (Some(pack), Some(target_root)) = (pack, target_root.as_ref()) {
        for relative in &target_files {
            match system_pack_target_path(target_root, relative) {
                Ok(path) => {
                    if path.exists() {
                        blockers.push(format!(
                            "transaction target already exists and will not be overwritten: {}",
                            path.display()
                        ));
                    }
                    write_plan.push((
                        relative.clone(),
                        path,
                        system_pack_skeleton(pack, &prefix, relative),
                    ));
                }
                Err(err) => blockers.push(err.to_string()),
            }
        }
    }

    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        match write_system_pack_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_system_pack_files(&changed));
                blockers.push("transaction write failed and rollback was attempted".to_string());
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }

    let ok = blockers.is_empty();
    let report = system_pack_apply_json(&input, ok, &changed_files, &blockers, &rollback_blockers);
    write_or_print(&report, value(&map, "output"))?;
    if (map.flags.contains("require-passed") || !blockers.is_empty()) && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn system_pack_plan(args: &[String], pack: SystemPackSpec) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let prefix = value(&map, "prefix")
        .or_else(|| value(&map, "id"))
        .unwrap_or(pack.id);

    let mut blockers = Vec::new();
    let references = requested_references(&map);
    if !references.is_empty() && game_root.is_none() && parent_roots.is_empty() {
        blockers.push("reference validation needs --game-root or --mod-path evidence".to_string());
    }
    let source_roots = system_pack_source_roots(&target_root, &parent_roots, game_root.as_deref());
    let missing_refs = references
        .iter()
        .filter(|(_, id)| !symbol_text_exists(&source_roots, id).unwrap_or(false))
        .map(|(kind, id)| format!("{kind}:{id}"))
        .collect::<Vec<_>>();
    if !missing_refs.is_empty() {
        blockers.push(format!(
            "unindexed package references: {}",
            missing_refs.join(", ")
        ));
    }

    let template_evidence = pack
        .common_dirs
        .iter()
        .map(|dir| system_pack_template_evidence(dir, &source_roots))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;
    let has_parent_or_target_template = template_evidence.iter().any(|row| {
        json_string_values_for_field(row, "role")
            .iter()
            .any(|role| matches!(role.as_str(), "target" | "parent"))
    });
    let template_mode = if has_parent_or_target_template {
        "reuse_parent_or_target_template"
    } else {
        "conservative_skeleton_only"
    };
    let target_files = pack
        .common_dirs
        .iter()
        .map(|dir| {
            format!(
                "common/{dir}/{}_{}.txt",
                sanitize_pack_file_stem(prefix),
                dir.replace('/', "_")
            )
        })
        .collect::<Vec<_>>();
    let dependency_edges = system_pack_dependency_edges(pack);
    let ok = blockers.is_empty();
    let json = system_pack_plan_json(SystemPackReport {
        ok,
        pack,
        target_root: &target_root,
        prefix,
        template_mode,
        target_files: &target_files,
        template_evidence: &template_evidence,
        dependency_edges: &dependency_edges,
        references: &references,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn requested_references(map: &ArgMap) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for key in [
        "focus",
        "technology",
        "equipment",
        "building",
        "facility",
        "unit",
        "modifier",
        "sprite",
    ] {
        for value in repeated_values(map, key) {
            out.push((key.to_string(), value.to_string()));
        }
    }
    out
}
