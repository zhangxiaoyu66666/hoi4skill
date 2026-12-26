use super::*;
mod reports;

pub(crate) fn cmd_plan_large_mod(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let source = large_mod_source_text(&map)?;
    let name = value(&map, "name")
        .map(str::to_string)
        .unwrap_or_else(|| infer_mod_name(&source));
    let acronym = value(&map, "acronym")
        .map(str::to_string)
        .unwrap_or_else(|| infer_acronym(&name));
    let default_language = value(&map, "language").unwrap_or("simp_chinese");
    let blueprint = plan_large_mod_blueprint(&source, &name, &acronym, default_language);
    write_or_print(&blueprint.to_yaml(), value(&map, "output"))
}

pub(crate) fn cmd_adopt_large_mod(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let force = map.flags.contains("force");
    let max_countries = value(&map, "max-countries")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(120);
    let name = value(&map, "name")
        .map(str::to_string)
        .or_else(|| existing_mod_descriptor_name(&mod_root))
        .unwrap_or_else(|| {
            mod_root
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("Existing HOI4 Mod")
                .to_string()
        });
    let acronym = value(&map, "acronym")
        .map(str::to_string)
        .unwrap_or_else(|| infer_acronym(&name));
    let default_language = value(&map, "language")
        .map(str::to_string)
        .unwrap_or_else(|| existing_mod_default_language(&mod_root));
    let blueprint = adopt_existing_large_mod_blueprint(
        &mod_root,
        &name,
        &acronym,
        &default_language,
        max_countries,
    )?;
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;

    let blueprint_path = hoi4skill_dir.join("large_mod_blueprint.yml");
    write_adopted_file(&blueprint_path, &blueprint.to_yaml(), force)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let work_packages_dir = hoi4skill_dir.join("work_packages");
    fs::create_dir_all(&work_packages_dir)
        .map_err(|e| format!("create {}: {e}", work_packages_dir.display()))?;
    for package in &packages {
        write_adopted_file(
            &work_packages_dir.join(format!("{}.md", package.id)),
            &package.to_markdown(&blueprint),
            force,
        )?;
    }
    write_adopted_file(
        &work_packages_dir.join("manifest.json"),
        &work_package_manifest_json(&blueprint, &packages),
        force,
    )?;

    let request_template = hoi4skill_dir.join("package_requests.md");
    let run_summary = hoi4skill_dir.join("run_summary.json");
    let input_repair_queue = hoi4skill_dir.join("input_repair_queue.json");
    let authoring_gate = hoi4skill_dir.join("authoring_gate.json");
    write_adopted_file(
        &request_template,
        &large_mod_request_template_markdown(
            &blueprint,
            &packages,
            &packages,
            &blueprint_path,
            &mod_root,
        ),
        force,
    )?;
    write_adopted_file(
        &run_summary,
        &large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;
    write_adopted_file(
        &input_repair_queue,
        &large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;
    write_adopted_file(
        &authoring_gate,
        &large_mod_authoring_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;

    let report = adopt_existing_large_mod_report_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &work_packages_dir.join("manifest.json"),
        &request_template,
        &run_summary,
        &input_repair_queue,
        &authoring_gate,
        packages.len(),
        max_countries,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("adopt_existing_large_mod.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(crate) fn cmd_init_large_mod(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let blueprint_path = normalize_path(&require_value(&map, "blueprint")?)?;
    let output = normalize_path(&require_value(&map, "output")?)?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let version = value(&map, "version").unwrap_or("0.1.0");
    let supported_version = value(&map, "supported-version").unwrap_or("*");
    let tags = value(&map, "tags").unwrap_or("Alternative History");

    let mut created = scaffold_mod(
        &output,
        &blueprint.name,
        version,
        supported_version,
        tags,
        map.flags.contains("launcher-file"),
    )?;

    for dir in large_mod_project_dirs(&blueprint) {
        let path = output.join(dir);
        if !path.exists() {
            fs::create_dir_all(&path).map_err(|e| format!("create {}: {e}", path.display()))?;
            created.push(path);
        }
    }

    let hoi4skill_dir = output.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let blueprint_target = hoi4skill_dir.join("large_mod_blueprint.yml");
    if write_if_missing(&blueprint_target, blueprint.to_yaml().as_bytes())? {
        created.push(blueprint_target.clone());
    }

    let project_json = large_mod_project_json(&blueprint, value(&map, "game-root"));
    let project_path = hoi4skill_dir.join("project.json");
    if write_if_missing(&project_path, project_json.as_bytes())? {
        created.push(project_path);
    }

    let readme_path = output.join("README.large-mod.md");
    if write_if_missing(&readme_path, large_mod_readme(&blueprint).as_bytes())? {
        created.push(readme_path);
    }

    println!("Large mod root: {}", output.display());
    println!("Blueprint: {}", blueprint_target.display());
    if created.is_empty() {
        println!("No new files or directories were needed.");
    } else {
        println!("Created:");
        for path in created {
            println!("  {}", path.display());
        }
    }
    Ok(())
}

pub(crate) fn cmd_split_work_packages(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let blueprint_path = normalize_path(&require_value(&map, "blueprint")?)?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = value(&map, "mod-root") {
        normalize_path(root)?
            .join(".hoi4skill")
            .join("work_packages")
    } else {
        normalize_path("work_packages")?
    };
    let packages = split_large_mod_work_packages(&blueprint);
    fs::create_dir_all(&output).map_err(|e| format!("create {}: {e}", output.display()))?;

    let mut created = Vec::new();
    for package in &packages {
        let path = output.join(format!("{}.md", package.id));
        if write_if_missing(&path, package.to_markdown(&blueprint).as_bytes())? {
            created.push(path);
        }
    }
    let manifest = output.join("manifest.json");
    if write_if_missing(
        &manifest,
        work_package_manifest_json(&blueprint, &packages).as_bytes(),
    )? {
        created.push(manifest);
    }

    println!("Work package root: {}", output.display());
    println!("Packages: {}", packages.len());
    if created.is_empty() {
        println!("No new files were needed.");
    } else {
        println!("Created:");
        for path in created {
            println!("  {}", path.display());
        }
    }
    Ok(())
}

pub(crate) fn cmd_generate_work_package(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("dry-run") {
        return Err(EngineError::Analysis(
            "generate-work-package is dry-run only in this version; pass --dry-run".to_string(),
        ));
    }
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let json = work_package_plan_json(&blueprint, package, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_run_work_package(args: &[String]) -> EngineResult<()> {
    let mut map = parse_args(args);
    let require_game_root = map.flags.contains("execute") || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "run-work-package")?;
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let output_dir = if let Some(path) = value(&map, "output-dir") {
        normalize_path(path)?
    } else {
        mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id)
    };
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;

    let authoring_dir = output_dir.join("authoring");
    write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        Some(&mod_root),
        &authoring_dir,
    )?;
    let input_templates = write_work_package_run_input_templates(package, &blueprint, &output_dir)?;

    let run_json = work_package_run_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        &mod_root,
        &output_dir,
        &input_templates,
        &map,
    )?;
    let run_path = output_dir.join("run.json");
    fs::write(&run_path, &run_json).map_err(|e| format!("write {}: {e}", run_path.display()))?;
    if map.flags.contains("execute") {
        let execution = execute_work_package_run(
            &blueprint,
            package,
            &packages,
            &mod_root,
            &output_dir,
            &input_templates,
            &map,
        )?;
        let execution_path = output_dir.join("execution_report.json");
        fs::write(&execution_path, &execution.report)
            .map_err(|e| format!("write {}: {e}", execution_path.display()))?;
        if !execution.ok && !map.flags.contains("allow-failure") {
            return Err(EngineError::Analysis(format!(
                "work package run failed; repair bundle: {}",
                execution
                    .repair_bundle
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "not generated".to_string())
            )));
        }
    }

    if let Some(output) = value(&map, "output") {
        write_or_print(&run_json, Some(output))
    } else {
        println!("{}", run_path.display());
        Ok(())
    }
}

pub(crate) fn cmd_run_work_packages(args: &[String]) -> EngineResult<()> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "run-work-packages")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(package) = value(&map, "package") {
        packages.retain(|candidate| candidate.id == package);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown package `{package}`"
            )));
        }
    }
    packages.sort_by(|left, right| {
        work_package_layer(&left.kind)
            .cmp(&work_package_layer(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });
    let max_packages = parse_usize_option(&map, "max-packages", usize::MAX)?;
    let ready_only = map.flags.contains("ready-only") || execute;
    let mut entries = Vec::new();
    let mut selected_count = 0usize;
    let mut executed_count = 0usize;
    let mut blocked_count = 0usize;
    let mut failed_count = 0usize;
    let mut skipped_count = 0usize;
    for package in &packages {
        let state = work_package_start_state(package, &packages, Some(&mod_root));
        let ready = state.blocked_by.is_empty();
        if ready_only && !ready {
            skipped_count += 1;
            blocked_count += 1;
            entries.push(run_work_packages_entry_json(
                package,
                &state,
                "skipped_blocked",
                None,
                None,
                &mod_root,
            ));
            continue;
        }
        if selected_count >= max_packages {
            skipped_count += 1;
            entries.push(run_work_packages_entry_json(
                package,
                &state,
                "skipped_limit",
                None,
                None,
                &mod_root,
            ));
            continue;
        }
        selected_count += 1;
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let mut package_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
        ];
        if let Some(request) = value(&map, "request") {
            package_args.push("--request".to_string());
            package_args.push(request.to_string());
        }
        if let Some(game_root) = value(&map, "game-root") {
            package_args.push("--game-root".to_string());
            package_args.push(game_root.to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            package_args.push("--mod-path".to_string());
            package_args.push(mod_path.to_string());
        }
        if execute {
            package_args.push("--execute".to_string());
        }
        if map.flags.contains("allow-failure") {
            package_args.push("--allow-failure".to_string());
        }
        let command = format!("hoi4skill run-work-package {}", package_args.join(" "));
        let result = cmd_run_work_package(&package_args);
        match result {
            Ok(()) => {
                if execute {
                    executed_count += 1;
                }
                entries.push(run_work_packages_entry_json(
                    package,
                    &state,
                    if execute { "executed" } else { "planned" },
                    Some(&command),
                    None,
                    &mod_root,
                ));
            }
            Err(err) => {
                failed_count += 1;
                entries.push(run_work_packages_entry_json(
                    package,
                    &state,
                    "failed",
                    Some(&command),
                    Some(&report_message(&err)),
                    &mod_root,
                ));
                if !map.flags.contains("continue-on-error") && !map.flags.contains("allow-failure")
                {
                    let json = run_work_packages_manifest_json(
                        &blueprint,
                        &blueprint_path,
                        &mod_root,
                        execute,
                        selected_count,
                        executed_count,
                        blocked_count,
                        failed_count,
                        skipped_count,
                        &entries,
                    );
                    write_run_work_packages_manifest(&map, &mod_root, &json)?;
                    return Err(EngineError::Analysis(format!(
                        "run-work-packages stopped after package `{}` failed: {err}",
                        package.id
                    )));
                }
            }
        }
    }
    let json = run_work_packages_manifest_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        execute,
        selected_count,
        executed_count,
        blocked_count,
        failed_count,
        skipped_count,
        &entries,
    );
    write_run_work_packages_manifest(&map, &mod_root, &json)
}

pub(super) fn ensure_large_mod_game_root_value(
    map: &mut ArgMap,
    required: bool,
    command: &str,
) -> EngineResult<Option<PathBuf>> {
    if let Some(path) = value(map, "game-root") {
        return normalize_path(path).map(Some);
    }
    if let Some(path) = value(map, "hoi4-path") {
        let root = normalize_path(path)?;
        insert_argmap_value(map, "game-root", root.display().to_string());
        return Ok(Some(root));
    }
    if required {
        let root = detect_selected_hoi4_path(&[]).ok_or_else(|| {
            format!("{command} requires --game-root <Hearts of Iron IV>; detect-hoi4-path found no valid selected path")
        })?;
        insert_argmap_value(map, "game-root", root.display().to_string());
        return Ok(Some(root));
    }
    Ok(None)
}

pub(super) fn insert_argmap_value(map: &mut ArgMap, key: &str, value: String) {
    map.values.insert(key.to_string(), value.clone());
    map.value_lists
        .entry(key.to_string())
        .or_default()
        .push(value);
}

pub(crate) fn cmd_ingest_work_package_request(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let request = normalise_single_work_package_request_text(
        &large_mod_request_text_from_args(&map)?,
        Some(&package_id),
    );
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let authoring_dir = output_dir.join("authoring");
    write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        Some(&mod_root),
        &authoring_dir,
    )?;
    write_work_package_run_input_templates(package, &blueprint, &output_dir)?;
    let report = ingest_work_package_request(
        package,
        &blueprint,
        &request,
        &output_dir,
        map.flags.contains("replace"),
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ingest_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(crate) fn cmd_author_work_package(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let request = normalise_single_work_package_request_text(
        &large_mod_request_text_from_args(&map)?,
        Some(&package_id),
    );
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package_id)
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let ingest_report = output_dir.join("ingest_report.json");
    let execution_report = output_dir.join("execution_report.json");
    let run_manifest = output_dir.join("run.json");
    let execute = !map.flags.contains("plan-only")
        && (map.flags.contains("execute") || value(&map, "game-root").is_some());

    let mut ingest_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package_id.clone(),
        "--text".to_string(),
        request.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        ingest_report.display().to_string(),
    ];
    if !map.flags.contains("append") {
        ingest_args.push("--replace".to_string());
    }
    cmd_ingest_work_package_request(&ingest_args)?;

    let mut run_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package_id.clone(),
        "--request".to_string(),
        request.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
    ];
    if execute {
        run_args.push("--execute".to_string());
        run_args.push("--allow-failure".to_string());
    }
    if let Some(game_root) = value(&map, "game-root") {
        run_args.push("--game-root".to_string());
        run_args.push(game_root.to_string());
    }
    for mod_path in repeated_values(&map, "mod-path") {
        run_args.push("--mod-path".to_string());
        run_args.push(mod_path.to_string());
    }
    for flag in [
        "apply-localisation",
        "allow-blocked",
        "require-playtest-pass",
    ] {
        if map.flags.contains(flag) {
            run_args.push(format!("--{flag}"));
        }
    }
    cmd_run_work_package(&run_args)?;

    let execution_text = if execute && execution_report.is_file() {
        try_read_utf8_lossy(&execution_report).unwrap_or_default()
    } else {
        String::new()
    };
    let repair_bundle = json_string_field(&execution_text, "repair_bundle");
    let execution_ok = report_status(&execution_text).ok;
    let status = if !execute {
        "planned"
    } else if execution_ok == Some(true) {
        "ok"
    } else if execution_ok == Some(false) {
        "failed_repair_ready"
    } else {
        "unknown"
    };
    let manifest = author_work_package_manifest_json(
        &mod_root,
        &package_id,
        &request,
        &output_dir,
        &ingest_report,
        &run_manifest,
        execute,
        status,
        repair_bundle.as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("author_{}.json", package_id))
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))?;
    if status == "failed_repair_ready" && !map.flags.contains("allow-failure") {
        return Err(EngineError::Analysis(format!(
            "author-work-package failed; repair bundle: {}",
            repair_bundle.unwrap_or_else(|| "<missing>".to_string())
        )));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_request_template(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    let filters = repeated_values(&map, "package")
        .into_iter()
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    if !filters.is_empty() {
        packages.retain(|package| filters.contains(&package.id));
    }
    if map.flags.contains("ready-only") {
        let all_packages = split_large_mod_work_packages(&blueprint);
        packages.retain(|package| {
            work_package_start_state(package, &all_packages, Some(&mod_root))
                .blocked_by
                .is_empty()
        });
    }
    if packages.is_empty() {
        return Err(EngineError::Analysis(
            "large-mod-request-template selected no packages".to_string(),
        ));
    }
    let markdown = large_mod_request_template_markdown(
        &blueprint,
        &packages,
        &split_large_mod_work_packages(&blueprint),
        &blueprint_path,
        &mod_root,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("package_requests.md")
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&output))
}

pub(crate) fn cmd_large_mod_authoring_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_authoring_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("authoring_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_authoring_bootstrap(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let all_packages = split_large_mod_work_packages(&blueprint);
    let packages = if map.flags.contains("ready-only") {
        all_packages
            .iter()
            .filter(|package| {
                work_package_start_state(package, &all_packages, Some(&mod_root))
                    .blocked_by
                    .is_empty()
            })
            .cloned()
            .collect::<Vec<_>>()
    } else {
        all_packages.clone()
    };
    if packages.is_empty() {
        return Err(EngineError::Analysis(
            "large-mod-authoring-bootstrap selected no packages".to_string(),
        ));
    }
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let request_template = hoi4skill_dir.join("package_requests.md");
    let run_summary = hoi4skill_dir.join("run_summary.json");
    let input_repair_queue = hoi4skill_dir.join("input_repair_queue.json");
    let authoring_gate = hoi4skill_dir.join("authoring_gate.json");

    let template_text = large_mod_request_template_markdown(
        &blueprint,
        &packages,
        &all_packages,
        &blueprint_path,
        &mod_root,
    );
    fs::write(&request_template, template_text)
        .map_err(|e| format!("write {}: {e}", request_template.display()))?;
    let run_summary_json =
        large_mod_run_summary_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary, run_summary_json)
        .map_err(|e| format!("write {}: {e}", run_summary.display()))?;
    let repair_queue_json =
        large_mod_input_repair_queue_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&input_repair_queue, repair_queue_json)
        .map_err(|e| format!("write {}: {e}", input_repair_queue.display()))?;
    let gate_json =
        large_mod_authoring_gate_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&authoring_gate, gate_json)
        .map_err(|e| format!("write {}: {e}", authoring_gate.display()))?;

    let manifest = large_mod_authoring_bootstrap_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &request_template,
        &run_summary,
        &input_repair_queue,
        &authoring_gate,
        packages.len(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("authoring_bootstrap.json")
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))
}

pub(crate) fn cmd_large_mod_author_queue_refresh(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_author_queue_refresh_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("author_queue.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_author_work_packages(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = author_work_packages_game_root(&map)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let (request_path, request_source, generated_request_file, auto_dispatched) =
        author_work_packages_request_path_from_args(&map, &mod_root, &packages)?;
    let requests = parse_author_work_packages_requests(&try_read_utf8_lossy(&request_path)?)?;
    if requests.is_empty() {
        return Err(
            EngineError::Analysis("no filled package requests found; provide --text <request> or keep `## package_id` sections and replace TODO lines with user content"
                .to_string()),
        );
    }
    let valid_packages = packages
        .iter()
        .map(|package| package.id.clone())
        .collect::<BTreeSet<_>>();
    let author_dir = mod_root.join(".hoi4skill").join("author_queue");
    fs::create_dir_all(&author_dir).map_err(|e| format!("create {}: {e}", author_dir.display()))?;
    let mut entries = Vec::new();
    let mut ok_count = 0usize;
    let mut planned_count = 0usize;
    let mut failed_count = 0usize;
    let mut blocked_count = 0usize;
    let required_content_lanes = large_mod_content_family_ids();
    let dispatch_lane_matrix = dispatch_lanes(&requests, &valid_packages, &required_content_lanes);
    let six_lane_dispatch_ready = dispatch_ready(&dispatch_lane_matrix, &required_content_lanes);
    for request in requests {
        let output = author_dir.join(format!("{}.json", request.package));
        if !valid_packages.contains(&request.package) {
            blocked_count += 1;
            entries.push(AuthorPackageEntry::new(
                request.package,
                "unknown_package".into(),
                output,
                None,
                Some("package is not present in the large-mod blueprint".into()),
            ));
            if map.flags.contains("stop-on-failure") {
                break;
            }
            continue;
        }
        let mut author_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            request.package.clone(),
            "--text".to_string(),
            request.text,
            "--output".to_string(),
            output.display().to_string(),
            "--allow-failure".to_string(),
        ];
        if map.flags.contains("execute") {
            author_args.push("--execute".to_string());
        }
        if map.flags.contains("plan-only") {
            author_args.push("--plan-only".to_string());
        }
        if map.flags.contains("append") {
            author_args.push("--append".to_string());
        }
        if map.flags.contains("allow-blocked") {
            author_args.push("--allow-blocked".to_string());
        }
        if map.flags.contains("apply-localisation") {
            author_args.push("--apply-localisation".to_string());
        }
        if let Some(game_root) = game_root.as_ref() {
            author_args.push("--game-root".to_string());
            author_args.push(game_root.display().to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            author_args.push("--mod-path".to_string());
            author_args.push(mod_path.to_string());
        }
        let result = cmd_author_work_package(&author_args);
        let (status, repair_bundle) = match result {
            Ok(()) => {
                let text = try_read_utf8_lossy(&output).unwrap_or_default();
                let status =
                    json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string());
                let repair_bundle = json_string_field(&text, "repair_bundle");
                (status, repair_bundle)
            }
            Err(err) => {
                failed_count += 1;
                entries.push(AuthorPackageEntry::new(
                    request.package,
                    "command_failed".into(),
                    output,
                    None,
                    Some(err.into()),
                ));
                if map.flags.contains("stop-on-failure") {
                    break;
                }
                continue;
            }
        };
        match status.as_str() {
            "ok" => ok_count += 1,
            "planned" => planned_count += 1,
            "failed_repair_ready" => failed_count += 1,
            _ => blocked_count += 1,
        }
        let stop = status == "failed_repair_ready" && map.flags.contains("stop-on-failure");
        entries.push(AuthorPackageEntry::new(
            request.package,
            status,
            output,
            repair_bundle,
            None,
        ));
        if stop {
            break;
        }
    }
    let status = if failed_count > 0 {
        "needs_repair"
    } else if blocked_count > 0 {
        "needs_review"
    } else if planned_count > 0 {
        "planned"
    } else {
        "ok"
    };
    let refreshed_artifacts = large_mod_author_work_package_artifact_paths(&mod_root);
    let project_author_queue = refreshed_artifacts[0].clone();
    let refreshed_artifact_paths = refreshed_artifacts
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let request_sources_report = if request_source == "input_sources" {
        let path = if let Some(output) = value(&map, "request-sources-output") {
            Some(normalize_path(output)?)
        } else {
            Some(
                mod_root
                    .join(".hoi4skill")
                    .join("package_request_sources.json"),
            )
        };
        path.map(|path| path.display().to_string())
    } else {
        None
    };
    let next_commands = vec![
        format!(
            "inspect {}",
            mod_root
                .join(".hoi4skill")
                .join("authoring_gate.json")
                .display()
        ),
        format!(
            "inspect {}",
            mod_root
                .join(".hoi4skill")
                .join("input_repair_queue.json")
                .display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output .hoi4skill/repair_cycle.json",
            mod_root.display()
        ),
    ];
    let manifest = json::report_json(&reports::AuthorWorkPackages {
        schema: "hoi4skill.author_work_packages.v1",
        status,
        r#mod: &blueprint.name,
        acronym: &blueprint.acronym,
        mod_root: &mod_root.to_string_lossy(),
        blueprint: &blueprint_path.to_string_lossy(),
        request_source,
        auto_dispatched,
        request_file: &request_path.to_string_lossy(),
        generated_request_file: generated_request_file.as_deref(),
        request_sources_report: request_sources_report.as_deref(),
        request_count: entries.len(),
        required_content_lanes: &required_content_lanes,
        six_lane_dispatch_ready,
        dispatch_lane_matrix: &dispatch_lane_matrix,
        ok_count,
        planned_count,
        failed_repair_ready_count: failed_count,
        blocked_count,
        project_author_queue: &project_author_queue.to_string_lossy(),
        refreshed_artifacts: &refreshed_artifact_paths,
        entries: &entries,
        next_commands: &next_commands,
        stop_conditions: &author_work_packages_stop_conditions(),
    }) + "\n";
    refresh_large_mod_author_work_package_artifacts(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &manifest,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| project_author_queue.display().to_string());
    write_or_print(&manifest, Some(&output))?;
    if failed_count > 0 && !map.flags.contains("allow-failure") {
        return Err(EngineError::Analysis(format!(
            "author-work-packages finished with {failed_count} package(s) needing repair"
        )));
    }
    Ok(())
}

pub(super) fn author_work_packages_game_root(map: &ArgMap) -> EngineResult<Option<PathBuf>> {
    if let Some(path) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) {
        return normalize_path(path).map(Some);
    }
    if map.flags.contains("execute") || map.flags.contains("auto-game-root") {
        return detect_selected_hoi4_path(&[]).map(Some).ok_or_else(|| {
            EngineError::Analysis("author-work-packages execution requires --game-root <Hearts of Iron IV>; detect-hoi4-path found no valid selected path".to_string())
        });
    }
    Ok(None)
}

pub(super) fn author_work_packages_request_path_from_args(
    map: &ArgMap,
    mod_root: &Path,
    packages: &[WorkPackage],
) -> EngineResult<(PathBuf, &'static str, Option<String>, bool)> {
    if value(map, "input-dir").is_some()
        || repeated_values(map, "input").len() > 1
        || repeated_values(map, "request-file").len() > 1
    {
        let (sources, ignored_sources) = author_work_packages_collect_source_inputs(map)?;
        if sources.is_empty() {
            return Err(EngineError::Analysis(
                "author-work-packages found no supported files in --input-dir".to_string(),
            ));
        }
        if map.flags.contains("strict-input-sources") && !ignored_sources.is_empty() {
            return Err(EngineError::Analysis(format!(
                "author-work-packages --strict-input-sources found unsupported files: {}",
                ignored_sources
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        let package_override = value(map, "package");
        let mut source_entries = Vec::new();
        let mut merged = BTreeMap::<String, Vec<String>>::new();
        for source in &sources {
            let text = read_text_document(source)?;
            if text.trim().is_empty() {
                continue;
            }
            let source_markdown = author_work_packages_source_request_markdown(
                packages,
                source,
                &text,
                package_override,
            )?;
            let requests = parse_author_work_packages_requests(&source_markdown)?;
            let source_packages = requests
                .iter()
                .map(|request| request.package.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let source_lanes = requests
                .iter()
                .flat_map(|request| author_work_package_lanes_in_text(&request.text))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            for request in requests {
                merged.entry(request.package).or_default().push(format!(
                    "# source: {}\n{}",
                    source.display(),
                    request.text.trim()
                ));
            }
            source_entries.push(author_work_packages_source_entry_json(
                source,
                &text,
                author_work_packages_source_kind(source),
                &source_packages,
                &source_lanes,
            ));
        }
        if merged.is_empty() {
            return Err(EngineError::Analysis(
                "author-work-packages input sources contain no readable text".to_string(),
            ));
        }
        let markdown = author_work_packages_requests_markdown(
            merged
                .into_iter()
                .map(|(package, chunks)| (package, chunks.join("\n")))
                .collect(),
        );
        let request_path = if let Some(output) = value(map, "request-output") {
            normalize_path(output)?
        } else {
            mod_root
                .join(".hoi4skill")
                .join("package_requests_from_sources.md")
        };
        write_author_work_packages_request_file(&request_path, &markdown)?;
        let source_manifest = if let Some(output) = value(map, "request-sources-output") {
            normalize_path(output)?
        } else {
            mod_root
                .join(".hoi4skill")
                .join("package_request_sources.json")
        };
        let manifest = author_work_packages_sources_manifest_json(
            mod_root,
            &request_path,
            package_override,
            &source_entries,
            &ignored_sources,
        );
        write_author_work_packages_request_file(&source_manifest, &manifest)?;
        return Ok((
            request_path.clone(),
            "input_sources",
            Some(request_path.display().to_string()),
            true,
        ));
    }
    if let Some(input) = value(map, "input").or_else(|| value(map, "request-file")) {
        let input_path = normalize_path(input)?;
        let extension = input_path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if author_work_packages_text_input_extension(&extension) {
            let text = read_text_document(&input_path)?;
            if author_work_package_text_has_explicit_package_sections(&text)
                && value(map, "package").is_none()
            {
                return Ok((input_path, "input_file", None, false));
            }
            let package_override = value(map, "package");
            let markdown = author_work_packages_requests_markdown_from_text(
                packages,
                &text,
                package_override,
            )?;
            let request_path = if let Some(output) = value(map, "request-output") {
                normalize_path(output)?
            } else {
                mod_root
                    .join(".hoi4skill")
                    .join("package_requests_from_input.md")
            };
            write_author_work_packages_request_file(&request_path, &markdown)?;
            return Ok((
                request_path.clone(),
                "input_document",
                Some(request_path.display().to_string()),
                true,
            ));
        }
        if matches!(
            extension.as_str(),
            "docx" | "xlsx" | "xls" | "xlsm" | "xlsb" | "ods"
        ) {
            let text = read_text_document(&input_path)?;
            let package_override = value(map, "package");
            let markdown = author_work_packages_requests_markdown_from_text(
                packages,
                &text,
                package_override,
            )?;
            let request_path = if let Some(output) = value(map, "request-output") {
                normalize_path(output)?
            } else {
                mod_root
                    .join(".hoi4skill")
                    .join("package_requests_from_input.md")
            };
            write_author_work_packages_request_file(&request_path, &markdown)?;
            return Ok((
                request_path.clone(),
                "input_document",
                Some(request_path.display().to_string()),
                true,
            ));
        }
        return Ok((input_path, "input_file", None, false));
    }
    let Some(text) = value(map, "text").or_else(|| value(map, "request")) else {
        return Err(EngineError::Analysis(
            "author-work-packages requires --input <package_requests.md> or --text <user request>"
                .to_string(),
        ));
    };
    let package_override = value(map, "package");
    let markdown =
        author_work_packages_requests_markdown_from_text(packages, text, package_override)?;
    let request_path = if let Some(output) = value(map, "request-output") {
        normalize_path(output)?
    } else {
        mod_root
            .join(".hoi4skill")
            .join("package_requests_from_text.md")
    };
    write_author_work_packages_request_file(&request_path, &markdown)?;
    Ok((
        request_path.clone(),
        "text",
        Some(request_path.display().to_string()),
        true,
    ))
}

pub(super) fn author_work_packages_collect_source_inputs(
    map: &ArgMap,
) -> EngineResult<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut sources = BTreeSet::new();
    let mut ignored = BTreeSet::new();
    for input in repeated_values(map, "input")
        .into_iter()
        .chain(repeated_values(map, "request-file"))
    {
        let path = normalize_path(input)?;
        classify_work_package_source(path, &mut sources, &mut ignored);
    }
    for input_dir in repeated_values(map, "input-dir") {
        let dir = normalize_path(input_dir)?;
        author_work_packages_collect_source_dir(&dir, &mut sources, &mut ignored)?;
    }
    Ok((sources.into_iter().collect(), ignored.into_iter().collect()))
}

pub(crate) fn cmd_apply_work_package_repair(args: &[String]) -> EngineResult<()> {
    let mut map = parse_args(args);
    let repair_bundle_path = normalize_path(&require_value(&map, "repair-bundle")?)?;
    let repair_text_path = normalize_path(&require_value(&map, "input")?)?;
    let repair_bundle_text = try_read_utf8_lossy(&repair_bundle_path)?;
    if json_string_field(&repair_bundle_text, "schema").as_deref()
        != Some("hoi4skill.ai_repair_bundle.v1")
    {
        return Err(EngineError::Analysis(format!(
            "{} is not a hoi4skill.ai_repair_bundle.v1 file",
            repair_bundle_path.display()
        )));
    }
    let mod_root = value(&map, "mod-root")
        .map(normalize_path)
        .transpose()?
        .or_else(|| json_string_field(&repair_bundle_text, "mod_root").map(PathBuf::from))
        .ok_or_else(|| "repair bundle is missing mod_root; pass --mod-root".to_string())?;
    let package_id = value(&map, "package")
        .map(str::to_string)
        .or_else(|| json_string_field(&repair_bundle_text, "package"))
        .ok_or_else(|| "repair bundle is missing package; pass --package".to_string())?;
    let repair_dir = repair_bundle_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("repair_bundle_{package_id}"))
        });
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .or_else(|| parse_work_package_failed_output_dir(&repair_dir.join("failed_output.md")))
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package_id)
        });
    let repair_text = try_read_utf8_lossy(&repair_text_path)?;
    let patches = parse_work_package_repair_input_patches(&repair_text)?;
    if patches.is_empty() {
        return Err(EngineError::Analysis(
            "repair input contains no `hoi4skill-input:<kind>` fenced blocks to apply".to_string(),
        ));
    }
    let input_dir = output_dir.join("inputs");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let mut written = Vec::new();
    for patch in &patches {
        let path = input_dir.join(work_package_repair_input_filename(&patch.kind));
        fs::write(&path, &patch.text).map_err(|e| format!("write {}: {e}", path.display()))?;
        written.push(path);
    }

    let execute = map.flags.contains("execute");
    let mut execution_status = "not_run".to_string();
    let mut execution_repair_bundle = None;
    if execute {
        if value(&map, "game-root").is_none() && value(&map, "hoi4-path").is_none() {
            if let Some(bundle_game_root) = json_string_field(&repair_bundle_text, "game_root")
                .filter(|value| !value.trim().is_empty())
            {
                insert_argmap_value(&mut map, "game-root", bundle_game_root);
            }
        }
        let game_root =
            ensure_large_mod_game_root_value(&mut map, true, "apply-work-package-repair")?
                .ok_or_else(|| {
                    "apply-work-package-repair could not resolve a game root".to_string()
                })?;
        let mut run_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package_id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--execute".to_string(),
            "--allow-failure".to_string(),
        ];
        if let Some(request) = value(&map, "request") {
            run_args.push("--request".to_string());
            run_args.push(request.to_string());
        }
        if map.flags.contains("allow-blocked") {
            run_args.push("--allow-blocked".to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            run_args.push("--mod-path".to_string());
            run_args.push(mod_path.to_string());
        }
        cmd_run_work_package(&run_args)?;
        let execution_report_path = output_dir.join("execution_report.json");
        if execution_report_path.is_file() {
            let execution_text = try_read_utf8_lossy(&execution_report_path).unwrap_or_default();
            let execution_ok = report_status(&execution_text).ok;
            if execution_ok == Some(true) {
                execution_status = "ok".to_string();
            } else if execution_ok == Some(false) {
                execution_status = "failed_repair_ready".to_string();
                execution_repair_bundle = json_string_field(&execution_text, "repair_bundle");
            } else {
                execution_status = "unknown".to_string();
            }
        } else {
            execution_status = "missing_execution_report".to_string();
        }
    }

    let report = work_package_repair_apply_report_json(
        &mod_root,
        &package_id,
        &repair_bundle_path,
        &repair_text_path,
        &output_dir,
        &written,
        execute,
        &execution_status,
        execution_repair_bundle.as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("repair_apply_{}.json", package_id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if execution_status == "failed_repair_ready" && !map.flags.contains("allow-failure") {
        return Err(EngineError::Analysis(format!(
            "apply-work-package-repair rerun failed; repair bundle: {}",
            execution_repair_bundle.unwrap_or_else(|| "<missing>".to_string())
        )));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_apply_repair_queue(args: &[String]) -> EngineResult<()> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "large-mod-apply-repair-queue")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(package_id) = value(&map, "package") {
        packages.retain(|package| package.id == package_id);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown package `{package_id}`"
            )));
        }
    }
    let input_dir = value(&map, "input-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("ai_repair_inputs"));
    let allow_unverified_context = map.flags.contains("allow-unverified-context");
    let allow_failure = map.flags.contains("allow-failure");
    let mut entries = Vec::new();
    let mut selected_count = 0usize;
    let mut applied_count = 0usize;
    let mut executed_count = 0usize;
    let mut failed_rerun_count = 0usize;
    let mut missing_input_count = 0usize;
    let mut missing_bundle_count = 0usize;
    let mut context_blocked_count = 0usize;
    let mut error_count = 0usize;
    for package in &packages {
        selected_count += 1;
        let repair_dir = mod_root
            .join(".hoi4skill")
            .join(format!("repair_bundle_{}", package.id));
        let repair_bundle = repair_dir.join("repair_bundle.json");
        let repair_apply = mod_root
            .join(".hoi4skill")
            .join(format!("repair_apply_{}.json", package.id));
        let repair_input = large_mod_repair_queue_input_path(&input_dir, &package.id);
        if !repair_bundle.exists() {
            if repair_input.is_some() {
                missing_bundle_count += 1;
            }
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                if repair_input.is_some() {
                    "missing_repair_bundle"
                } else {
                    "skipped_no_repair_item"
                },
                &repair_bundle,
                repair_input.as_ref().map(|input| input.path.as_path()),
                repair_input.as_ref().map(|input| input.source.as_str()),
                &repair_apply,
                "missing",
                execute,
                None,
            ));
            continue;
        }
        let repair_bundle_text = try_read_utf8_lossy(&repair_bundle)?;
        let retrieval_status = status_json_string_field(&repair_bundle_text, "retrieval_status")
            .unwrap_or_else(|| "missing".to_string());
        if !allow_unverified_context && retrieval_status != "ok" {
            context_blocked_count += 1;
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                "blocked_unverified_context",
                &repair_bundle,
                repair_input.as_ref().map(|input| input.path.as_path()),
                repair_input.as_ref().map(|input| input.source.as_str()),
                &repair_apply,
                &retrieval_status,
                execute,
                Some("repair bundle retrieval_status is not ok; gather/verify context evidence first"),
            ));
            continue;
        }
        let Some(repair_input) = repair_input else {
            missing_input_count += 1;
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                "missing_ai_repair_input",
                &repair_bundle,
                None,
                None,
                &repair_apply,
                &retrieval_status,
                execute,
                None,
            ));
            continue;
        };
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let mut apply_args = vec![
            "--repair-bundle".to_string(),
            repair_bundle.display().to_string(),
            "--input".to_string(),
            repair_input.path.display().to_string(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--output".to_string(),
            repair_apply.display().to_string(),
        ];
        if execute {
            apply_args.push("--execute".to_string());
            apply_args.push("--allow-failure".to_string());
            apply_args.push("--game-root".to_string());
            apply_args.push(require_value(&map, "game-root")?.to_string());
            for mod_path in repeated_values(&map, "mod-path") {
                apply_args.push("--mod-path".to_string());
                apply_args.push(mod_path.to_string());
            }
            executed_count += 1;
        } else if allow_failure {
            apply_args.push("--allow-failure".to_string());
        }
        let result = cmd_apply_work_package_repair(&apply_args);
        let apply_status = if repair_apply.exists() {
            status_json_string_field(
                &try_read_utf8_lossy(&repair_apply).unwrap_or_default(),
                "status",
            )
            .unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        match result {
            Ok(()) => {
                if apply_status == "failed_repair_ready" {
                    failed_rerun_count += 1;
                    entries.push(large_mod_apply_repair_queue_entry_json(
                        package,
                        "failed_repair_ready",
                        &repair_bundle,
                        Some(&repair_input.path),
                        Some(repair_input.source.as_str()),
                        &repair_apply,
                        &retrieval_status,
                        execute,
                        None,
                    ));
                } else {
                    applied_count += 1;
                    entries.push(large_mod_apply_repair_queue_entry_json(
                        package,
                        "applied",
                        &repair_bundle,
                        Some(&repair_input.path),
                        Some(repair_input.source.as_str()),
                        &repair_apply,
                        &retrieval_status,
                        execute,
                        None,
                    ));
                }
            }
            Err(err) => {
                error_count += 1;
                entries.push(large_mod_apply_repair_queue_entry_json(
                    package,
                    "error",
                    &repair_bundle,
                    Some(&repair_input.path),
                    Some(repair_input.source.as_str()),
                    &repair_apply,
                    &retrieval_status,
                    execute,
                    Some(&report_message(&err)),
                ));
                if !map.flags.contains("continue-on-error") && !allow_failure {
                    break;
                }
            }
        }
    }
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let run_summary_path = hoi4skill_dir.join("run_summary.json");
    let repair_queue_path = hoi4skill_dir.join("input_repair_queue.json");
    let repair_cycle_path = hoi4skill_dir.join("repair_cycle.json");
    let run_summary =
        large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary_path, &run_summary)
        .map_err(|e| format!("write {}: {e}", run_summary_path.display()))?;
    let repair_queue =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&repair_queue_path, &repair_queue)
        .map_err(|e| format!("write {}: {e}", repair_queue_path.display()))?;
    let repair_cycle = large_mod_repair_cycle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &run_summary_path,
        &repair_queue_path,
        &run_summary,
        &repair_queue,
    )?;
    fs::write(&repair_cycle_path, &repair_cycle)
        .map_err(|e| format!("write {}: {e}", repair_cycle_path.display()))?;
    let status = large_mod_apply_repair_queue_status(
        applied_count,
        failed_rerun_count,
        missing_input_count,
        missing_bundle_count,
        context_blocked_count,
        error_count,
    );
    let report = large_mod_apply_repair_queue_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &input_dir,
        status,
        execute,
        selected_count,
        applied_count,
        executed_count,
        failed_rerun_count,
        missing_input_count,
        missing_bundle_count,
        context_blocked_count,
        error_count,
        &entries,
        &run_summary_path,
        &repair_queue_path,
        &repair_cycle_path,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("repair_queue_apply.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-all-applied") && status != "applied" {
        return Err(EngineError::Analysis(format!(
            "large-mod-apply-repair-queue status={status}"
        )));
    }
    if error_count > 0 && !allow_failure {
        return Err(EngineError::Analysis(format!(
            "large-mod-apply-repair-queue encountered {error_count} apply errors"
        )));
    }
    Ok(())
}

pub(crate) fn cmd_work_package_start_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown = work_package_start_brief_markdown(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
    );
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_start_briefs(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("start_briefs")
    } else {
        return Err(EngineError::Analysis(
            "missing --output-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let manifest = write_work_package_start_briefs(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
        map.flags.contains("ready-only"),
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_authoring_pack(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("authoring")
            .join(package_id.as_str())
    } else {
        return Err(EngineError::Analysis(
            "missing --output-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let manifest = write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_claim(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let assignee = require_value(&map, "assignee")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("claims")
            .join(format!("claim_{package_id}.json"))
    } else {
        return Err(EngineError::Analysis(
            "missing --output when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let claim = work_package_claim_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &assignee,
        &output,
    );
    let start_state = work_package_start_state(package, &packages, mod_root.as_deref());
    if start_state.state == "blocked_by_dependencies" && !map.flags.contains("allow-blocked") {
        return Err(EngineError::Analysis(format!(
            "package `{package_id}` is blocked by dependencies: {}; pass --allow-blocked to record a blocked claim",
            start_state.blocked_by.join(", ")
        )));
    }
    if output.exists() && !map.flags.contains("force") {
        return Err(EngineError::Analysis(format!(
            "claim already exists at {}; pass --force to replace it",
            output.display()
        )));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, claim).map_err(|e| format!("write {}: {e}", output.display()))?;
    println!("{}", output.display());
    Ok(())
}

pub(crate) fn cmd_work_package_release_claim(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let reason = require_value(&map, "reason")?;
    if reason.trim().is_empty() {
        return Err(EngineError::Analysis(
            "missing non-empty --reason".to_string(),
        ));
    }
    let released_by = value(&map, "released-by")
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string());
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err(EngineError::Analysis(
            "missing --claims-dir when --mod-root is not provided".to_string(),
        ));
    };
    let claim_path = if let Some(claim_path) = value(&map, "claim") {
        normalize_path(claim_path)?
    } else {
        claims_dir.join(format!("claim_{package_id}.json"))
    };
    if !claim_path.exists() {
        return Err(EngineError::Analysis(format!(
            "no active claim found at {}",
            claim_path.display()
        )));
    }

    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    let claim_text = try_read_utf8_lossy(&claim_path)?;
    let claim = serde_json::from_str::<reports::Claim>(&claim_text).ok();
    let Some(claim) = claim.filter(|claim| claim.schema == "hoi4skill.work_package_claim.v1")
    else {
        return Err(EngineError::Analysis(format!(
            "{} is not a hoi4skill work package claim",
            claim_path.display()
        )));
    };
    if claim.package.as_ref().map(|item| item.id.as_str()) != Some(package_id.as_str()) {
        return Err(EngineError::Analysis(format!(
            "{} does not belong to package `{package_id}`",
            claim_path.display()
        )));
    }
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("claim_releases")
            .join(format!("release_{package_id}.json"))
    } else {
        claims_dir.join(format!("release_{package_id}.json"))
    };
    if output == claim_path {
        return Err(EngineError::Analysis(
            "release output must not be the active claim path".to_string(),
        ));
    }
    let release = work_package_claim_release_json(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &claim_path,
        &output,
        &claim_text,
        &released_by,
        &reason,
    );
    if output.exists() && !map.flags.contains("force") {
        return Err(EngineError::Analysis(format!(
            "release record already exists at {}; pass --force to replace it",
            output.display()
        )));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, release).map_err(|e| format!("write {}: {e}", output.display()))?;
    fs::remove_file(&claim_path).map_err(|e| format!("remove {}: {e}", claim_path.display()))?;
    println!("{}", output.display());
    Ok(())
}

pub(crate) fn cmd_work_package_claims(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err(EngineError::Analysis(
            "missing --claims-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = work_package_claims_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_dispatch_board(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err(EngineError::Analysis(
            "missing --claims-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let markdown = work_package_dispatch_board_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_asset_pack_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown =
        asset_pack_plan_markdown(&blueprint, package, &blueprint_path, mod_root.as_deref());
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_status(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
    }
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Status)?;
    let json = work_package_status_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_check_work_package_boundary(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let report = work_package_boundary_report(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &changed,
        map.flags.contains("strict-names"),
    );
    write_or_print(&report.json, value(&map, "output"))?;
    if !report.ok
        && (map.flags.contains("fail-on-violation")
            || map.flags.contains("gate")
            || map.flags.contains("strict-gate"))
    {
        return Err(EngineError::Analysis(format!(
            "work-package boundary gate failed: {} changed file(s) outside package `{}`",
            report.violation_count, package.id
        )));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_ci_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
    }
    let json = large_mod_ci_plan_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        value(&map, "game-root"),
        map.flags.contains("strict-names"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let json = large_mod_release_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dispatch_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err(EngineError::Analysis(
            "missing --claims-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_dispatch_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        map.flags.contains("allow-unclaimed"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_identify_work_packages(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let json = identify_work_packages_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &changed,
        map.flags.contains("strict-names"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_split_changed_work_packages(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
    } else {
        return Err(EngineError::Analysis(
            "missing --output-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let json = split_changed_work_packages_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
        &changed,
        map.flags.contains("strict-names"),
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_readiness(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
    }
    let json =
        work_package_readiness_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref())?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_handoff(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown =
        work_package_handoff_markdown(&blueprint, package, &blueprint_path, mod_root.as_deref())?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_review_checklist(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown = work_package_review_checklist_markdown(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_merge_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let json = work_package_merge_gate_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_merge_gates(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("merge_gates")
    } else {
        return Err(EngineError::Analysis(
            "missing --output-dir when --mod-root is not provided".to_string(),
        ));
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let manifest = write_work_package_merge_gates(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &output_dir,
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_playtest_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let result = normalize_playtest_result(&require_value(&map, "result")?)?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let findings = repeated_values(&map, "finding")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if result == "passed" && !findings.is_empty() {
        return Err(EngineError::Analysis(
            "--finding requires --result needs_review".to_string(),
        ));
    }
    let json = work_package_playtest_report_json(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &map,
        &result,
        &findings,
    );
    let output = value(&map, "output").map(str::to_string).or_else(|| {
        mod_root.as_ref().map(|root| {
            root.join(".hoi4skill")
                .join(format!("playtest_{}.json", package.id))
                .display()
                .to_string()
        })
    });
    write_or_print(&json, output.as_deref())
}

pub(crate) fn cmd_large_mod_merge_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_merge_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_review_queue(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_review_queue_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dashboard(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let markdown = large_mod_dashboard_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_run_summary(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("run_summary.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_input_repair_queue(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("input_repair_queue.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_repair_cycle(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let run_summary_path = hoi4skill_dir.join("run_summary.json");
    let repair_queue_path = hoi4skill_dir.join("input_repair_queue.json");
    let run_summary =
        large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary_path, &run_summary)
        .map_err(|e| format!("write {}: {e}", run_summary_path.display()))?;
    let repair_queue =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&repair_queue_path, &repair_queue)
        .map_err(|e| format!("write {}: {e}", repair_queue_path.display()))?;
    let json = large_mod_repair_cycle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &run_summary_path,
        &repair_queue_path,
        &run_summary,
        &repair_queue,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("repair_cycle.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let markdown = large_mod_context_evidence_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_brief.md")
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_answers(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let answer_text = large_mod_request_text_from_args(&map)?;
    let manifest =
        large_mod_context_evidence_answers_json(&blueprint, &packages, &mod_root, &answer_text)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_answers.json")
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_verify(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_paths = dependency_mod_roots(&map)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let index = build_game_index_with_mod_paths(&game_root, &mod_paths)?;
    let json = large_mod_context_evidence_verification_json(
        &blueprint, &packages, &mod_root, &game_root, &mod_paths, &index,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_verification.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_next_actions(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let json = large_mod_next_actions_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_snapshot(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = &mod_root {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let snapshot = large_mod_production_snapshot_state(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &reports,
    )?;
    let json = large_mod_production_snapshot_json(&snapshot);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = &mod_root {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let snapshot = large_mod_production_snapshot_state(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &reports,
    )?;
    let markdown = large_mod_production_brief_markdown(&snapshot);
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_production_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("production_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))?;
    if map.flags.contains("require-semiauto-ready")
        && !status_json_bool_field_has_value(&json, "semiauto_ready", true)
    {
        return Err(EngineError::Analysis(
            "large-mod-production-gate blocked: semiauto_ready=false".to_string(),
        ));
    }
    if map.flags.contains("require-release-ready")
        && !status_json_bool_field_has_value(&json, "release_ready", true)
    {
        return Err(EngineError::Analysis(
            "large-mod-production-gate blocked: release_ready=false".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_semi_auto_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let report =
        large_mod_semi_auto_gate_report(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("semiauto_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&report.json, Some(&output))?;
    if let Some(markdown_output) = value(&map, "markdown-output") {
        write_or_print(&report.markdown, Some(markdown_output))?;
    }
    if map.flags.contains("require-ready") && !report.semiauto_ready {
        return Err(EngineError::Analysis(
            "large-mod-semi-auto-gate blocked: semiauto_ready=false".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_author_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("large_mod_author_workflow.json")
        });
    let author_output =
        workflow_output_path(&map, &mod_root, "author-output", "author_queue.json")?;
    let gate_output = workflow_output_path(&map, &mod_root, "gate-output", "semiauto_gate.json")?;
    let gate_markdown =
        workflow_output_path(&map, &mod_root, "gate-markdown-output", "semiauto_gate.md")?;

    let mut author_args = large_mod_author_workflow_forward_args(
        args,
        &[
            "output",
            "author-output",
            "gate-output",
            "gate-markdown-output",
        ],
        &["require-ready"],
    );
    author_args.push("--output".to_string());
    author_args.push(author_output.display().to_string());
    if !map.flags.contains("allow-failure") {
        author_args.push("--allow-failure".to_string());
    }
    if value(&map, "game-root").is_none()
        && value(&map, "hoi4-path").is_none()
        && (map.flags.contains("execute") || map.flags.contains("auto-game-root"))
    {
        author_args.push("--auto-game-root".to_string());
    }
    let author_result = cmd_author_work_packages(&author_args);

    let mut gate_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        gate_output.display().to_string(),
        "--markdown-output".to_string(),
        gate_markdown.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        gate_args.push("--blueprint".to_string());
        gate_args.push(blueprint.to_string());
    }
    let gate_result = cmd_large_mod_semi_auto_gate(&gate_args);
    let report = large_mod_author_workflow_report(
        &mod_root,
        &author_output,
        &gate_output,
        &gate_markdown,
        stage_error(&author_result).as_deref(),
        stage_error(&gate_result).as_deref(),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if author_result.is_err() && !map.flags.contains("allow-failure") {
        return Err(EngineError::Analysis(
            "large-mod-author-workflow finished with authoring failures".to_string(),
        ));
    }
    if gate_result.is_err() && map.flags.contains("require-ready") {
        return Err(EngineError::Analysis(
            "large-mod-author-workflow blocked: semi-auto gate is not ready".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_production_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = if value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .is_some()
        || map.flags.contains("execute")
        || map.flags.contains("auto-game-root")
    {
        let mut game_map = parse_args(args);
        ensure_large_mod_game_root_value(&mut game_map, true, "large-mod-production-workflow")?
    } else {
        detect_selected_hoi4_path(&[])
    };
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("large_mod_production_workflow.json")
        });
    let run_output =
        workflow_output_path(&map, &mod_root, "run-output", "production_run_queue.json")?;
    let changed_output =
        workflow_output_path(&map, &mod_root, "changed-output", "production_changed.txt")?;
    let evidence_output = workflow_output_path(
        &map,
        &mod_root,
        "evidence-output",
        "production_evidence_refresh.json",
    )?;
    let gate_output = workflow_output_path(&map, &mod_root, "gate-output", "production_gate.json")?;

    let mut run_args = large_mod_author_workflow_forward_args(
        args,
        &[
            "output",
            "run-output",
            "changed-output",
            "evidence-output",
            "gate-output",
        ],
        &["require-release-ready", "require-semiauto-ready"],
    );
    run_args.push("--output".to_string());
    run_args.push(run_output.display().to_string());
    if !map.flags.contains("all-packages") && !map.flags.contains("ready-only") {
        run_args.push("--ready-only".to_string());
    }
    if !map.flags.contains("allow-failure") {
        run_args.push("--allow-failure".to_string());
    }
    if value(&map, "game-root").is_none() && value(&map, "hoi4-path").is_none() {
        if let Some(root) = game_root.as_ref() {
            run_args.push("--game-root".to_string());
            run_args.push(root.display().to_string());
        }
    }
    let run_result = cmd_run_work_packages(&run_args);

    let changed_files =
        collect_large_mod_production_workflow_changed_files(&mod_root, value(&map, "package"))?;
    write_author_intent_workflow_changed_file(&changed_output, &changed_files)?;

    let evidence_result = if map.flags.contains("skip-evidence-refresh") {
        write_large_mod_production_workflow_skipped_evidence(
            &mod_root,
            &changed_output,
            &evidence_output,
            changed_files.len(),
        )
    } else if let Some(root) = game_root.as_ref() {
        let mut evidence_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--game-root".to_string(),
            root.display().to_string(),
            "--changed-list".to_string(),
            changed_output.display().to_string(),
            "--output".to_string(),
            evidence_output.display().to_string(),
        ];
        append_validation_dependency_args(&map, &mut evidence_args);
        if map.flags.contains("skip-audits") {
            evidence_args.push("--skip-audits".to_string());
        }
        cmd_large_mod_production_evidence_refresh(&evidence_args)
    } else {
        Err(EngineError::Analysis(
            "large-mod-production-workflow cannot run evidence refresh without game-root"
                .to_string(),
        ))
    };

    let mut gate_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        gate_output.display().to_string(),
    ];
    if map.flags.contains("require-semiauto-ready") {
        gate_args.push("--require-semiauto-ready".to_string());
    }
    if map.flags.contains("require-release-ready") {
        gate_args.push("--require-release-ready".to_string());
    }
    let gate_result = cmd_large_mod_production_gate(&gate_args);

    let report = large_mod_production_workflow_report(
        &mod_root,
        game_root.as_deref(),
        &run_output,
        &changed_output,
        &evidence_output,
        &gate_output,
        &changed_files,
        stage_error(&run_result).as_deref(),
        stage_error(&evidence_result).as_deref(),
        stage_error(&gate_result).as_deref(),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if run_result.is_err() && !map.flags.contains("allow-failure") {
        return Err(EngineError::Analysis(
            "large-mod-production-workflow finished with run failures".to_string(),
        ));
    }
    if evidence_result.is_err() && map.flags.contains("require-evidence-ready") {
        return Err(EngineError::Analysis(
            "large-mod-production-workflow blocked: evidence refresh failed".to_string(),
        ));
    }
    if gate_result.is_err()
        && (map.flags.contains("require-release-ready")
            || map.flags.contains("require-semiauto-ready"))
    {
        return Err(EngineError::Analysis(
            "large-mod-production-workflow blocked: production gate failed".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_repair_workflow(args: &[String]) -> EngineResult<()> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    let game_root =
        ensure_large_mod_game_root_value(&mut map, require_game_root, "large-mod-repair-workflow")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = workflow_output_path(&map, &mod_root, "output", "large_mod_repair_workflow.json")?;
    let repair_queue_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-queue-output",
        "input_repair_queue.json",
    )?;
    let apply_output =
        workflow_output_path(&map, &mod_root, "apply-output", "repair_queue_apply.json")?;
    let repair_cycle_output =
        workflow_output_path(&map, &mod_root, "repair-cycle-output", "repair_cycle.json")?;
    let production_output = workflow_output_path(
        &map,
        &mod_root,
        "production-output",
        "large_mod_production_workflow.json",
    )?;

    let mut repair_queue_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        repair_queue_output.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        repair_queue_args.push("--blueprint".to_string());
        repair_queue_args.push(blueprint.to_string());
    }
    let repair_queue_result = cmd_large_mod_input_repair_queue(&repair_queue_args);

    let mut apply_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        apply_output.display().to_string(),
        "--allow-failure".to_string(),
        "--continue-on-error".to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        apply_args.push("--blueprint".to_string());
        apply_args.push(blueprint.to_string());
    }
    if let Some(package) = value(&map, "package") {
        apply_args.push("--package".to_string());
        apply_args.push(package.to_string());
    }
    if let Some(input_dir) = value(&map, "input-dir") {
        apply_args.push("--input-dir".to_string());
        apply_args.push(input_dir.to_string());
    }
    if execute {
        apply_args.push("--execute".to_string());
    }
    if let Some(root) = game_root.as_ref() {
        apply_args.push("--game-root".to_string());
        apply_args.push(root.display().to_string());
    }
    if map.flags.contains("allow-unverified-context") {
        apply_args.push("--allow-unverified-context".to_string());
    }
    for mod_path in repeated_values(&map, "mod-path") {
        apply_args.push("--mod-path".to_string());
        apply_args.push(mod_path.to_string());
    }
    let apply_result = cmd_large_mod_apply_repair_queue(&apply_args);

    let mut repair_cycle_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        repair_cycle_output.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        repair_cycle_args.push("--blueprint".to_string());
        repair_cycle_args.push(blueprint.to_string());
    }
    let repair_cycle_result = cmd_large_mod_repair_cycle(&repair_cycle_args);

    let skip_production = map.flags.contains("skip-production-rerun")
        || map.flags.contains("no-production-rerun")
        || map.flags.contains("repair-only");
    let production_result = if skip_production {
        write_large_mod_build_workflow_skipped_stage(
            &mod_root,
            &production_output,
            "hoi4skill.large_mod_production_workflow.v1",
            "large-mod-repair-workflow --skip-production-rerun",
        )
    } else {
        let mut production_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            production_output.display().to_string(),
            "--allow-failure".to_string(),
        ];
        if let Some(blueprint) = value(&map, "blueprint") {
            production_args.push("--blueprint".to_string());
            production_args.push(blueprint.to_string());
        }
        if let Some(package) = value(&map, "package") {
            production_args.push("--package".to_string());
            production_args.push(package.to_string());
        }
        if execute {
            production_args.push("--execute".to_string());
        }
        if let Some(max_packages) = value(&map, "max-packages") {
            production_args.push("--max-packages".to_string());
            production_args.push(max_packages.to_string());
        }
        if map.flags.contains("all-packages") {
            production_args.push("--all-packages".to_string());
        }
        if map.flags.contains("skip-evidence-refresh") {
            production_args.push("--skip-evidence-refresh".to_string());
        }
        if map.flags.contains("skip-audits") {
            production_args.push("--skip-audits".to_string());
        }
        if let Some(root) = game_root.as_ref() {
            production_args.push("--game-root".to_string());
            production_args.push(root.display().to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            production_args.push("--mod-path".to_string());
            production_args.push(mod_path.to_string());
        }
        cmd_large_mod_production_workflow(&production_args)
    };

    let report = large_mod_repair_workflow_report(
        &mod_root,
        game_root.as_deref(),
        execute,
        &repair_queue_output,
        &apply_output,
        &repair_cycle_output,
        &production_output,
        stage_error(&repair_queue_result).as_deref(),
        stage_error(&apply_result).as_deref(),
        stage_error(&repair_cycle_result).as_deref(),
        stage_error(&production_result).as_deref(),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if map.flags.contains("require-repair-workflow-ok")
        && !status_json_bool_field_has_value(&report, "ok", true)
    {
        return Err(EngineError::Analysis(
            "large-mod-repair-workflow blocked: ok=false".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_build_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = workflow_output_path(&map, &mod_root, "output", "large_mod_build_workflow.json")?;
    let author_output = workflow_output_path(
        &map,
        &mod_root,
        "author-workflow-output",
        "large_mod_author_workflow.json",
    )?;
    let repair_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-workflow-output",
        "large_mod_repair_workflow.json",
    )?;
    let production_output = workflow_output_path(
        &map,
        &mod_root,
        "production-workflow-output",
        "large_mod_production_workflow.json",
    )?;
    let acceptance_output = workflow_output_path(
        &map,
        &mod_root,
        "acceptance-output",
        "large_mod_build_acceptance.json",
    )?;
    let validation_report =
        workflow_output_path(&map, &mod_root, "validation-report", "validation.json")?;
    let text_alignment_report = workflow_output_path(
        &map,
        &mod_root,
        "text-alignment-report",
        "text_alignment.json",
    )?;

    let author_result = if map.flags.contains("skip-author") {
        write_large_mod_build_workflow_skipped_stage(
            &mod_root,
            &author_output,
            "hoi4skill.large_mod_author_workflow.v1",
            "large-mod-build-workflow --skip-author",
        )
    } else {
        let mut author_args = large_mod_author_workflow_forward_args(
            args,
            &[
                "output",
                "author-workflow-output",
                "repair-workflow-output",
                "production-workflow-output",
                "repair-input-dir",
            ],
            &[
                "require-build-ready",
                "require-repair-workflow-ok",
                "skip-repair",
                "repair-only",
                "skip-author",
            ],
        );
        author_args.push("--output".to_string());
        author_args.push(author_output.display().to_string());
        if !map.flags.contains("allow-failure") {
            author_args.push("--allow-failure".to_string());
        }
        cmd_large_mod_author_workflow(&author_args)
    };

    let repair_result = if map.flags.contains("skip-repair") {
        cmd_large_mod_production_workflow(&large_mod_build_workflow_production_args(
            &map,
            &mod_root,
            &production_output,
        ))
    } else {
        let mut repair_args = large_mod_author_workflow_forward_args(
            args,
            &[
                "output",
                "author-workflow-output",
                "repair-workflow-output",
                "production-workflow-output",
                "input",
                "input-dir",
                "request-file",
                "request-output",
                "request-sources-output",
                "text",
                "request",
            ],
            &[
                "require-build-ready",
                "skip-author",
                "skip-repair",
                "strict-input-sources",
            ],
        );
        repair_args.push("--output".to_string());
        repair_args.push(repair_output.display().to_string());
        repair_args.push("--production-output".to_string());
        repair_args.push(production_output.display().to_string());
        if let Some(input_dir) = value(&map, "repair-input-dir") {
            repair_args.push("--input-dir".to_string());
            repair_args.push(input_dir.to_string());
        }
        if !map.flags.contains("allow-failure") {
            repair_args.push("--allow-failure".to_string());
        }
        cmd_large_mod_repair_workflow(&repair_args)
    };

    let mut acceptance_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--author-report".to_string(),
        author_output.display().to_string(),
        "--repair-report".to_string(),
        repair_output.display().to_string(),
        "--production-report".to_string(),
        production_output.display().to_string(),
        "--validation-report".to_string(),
        validation_report.display().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment_report.display().to_string(),
        "--output".to_string(),
        acceptance_output.display().to_string(),
    ];
    if map.flags.contains("require-six-lanes") {
        acceptance_args.push("--require-six-lanes".to_string());
    }
    if map.flags.contains("require-ready") {
        acceptance_args.push("--require-ready".to_string());
    }
    if map.flags.contains("require-final-validation") {
        acceptance_args.push("--require-final-validation".to_string());
        acceptance_args.push("--write-repair-context".to_string());
    }
    for flag in [
        "require-word-input",
        "require-excel-input",
        "require-plain-text-input",
        "require-table-text-input",
        "require-office-text-inputs",
        "require-large-mod-inputs",
        "require-kxc-scale-inputs",
    ] {
        if map.flags.contains(flag) {
            acceptance_args.push(format!("--{flag}"));
        }
    }
    for kind in repeated_values(&map, "require-input-kind") {
        acceptance_args.push("--require-input-kind".to_string());
        acceptance_args.push(kind.to_string());
    }
    if map.flags.contains("write-repair-context") {
        acceptance_args.push("--write-repair-context".to_string());
    }
    if let Some(repair_output_dir) = value(&map, "repair-output-dir") {
        acceptance_args.push("--repair-output-dir".to_string());
        acceptance_args.push(repair_output_dir.to_string());
    }
    if let Some(game_root) = value(&map, "game-root") {
        acceptance_args.push("--game-root".to_string());
        acceptance_args.push(game_root.to_string());
    }
    append_validation_dependency_args(&map, &mut acceptance_args);
    if let Some(source_report) = value(&map, "request-sources-output") {
        acceptance_args.push("--request-sources-report".to_string());
        acceptance_args.push(source_report.to_string());
    }
    let acceptance_result = cmd_large_mod_build_acceptance(&acceptance_args);

    let report = large_mod_build_workflow_report(
        &mod_root,
        &author_output,
        &repair_output,
        &production_output,
        &acceptance_output,
        stage_error(&author_result).as_deref(),
        stage_error(&repair_result).as_deref(),
        stage_error(&acceptance_result).as_deref(),
        map.flags.contains("skip-repair"),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if map.flags.contains("require-build-ready")
        && !status_json_bool_field_has_value(&report, "semiauto_ready", true)
        && !status_json_bool_field_has_value(&report, "release_ready", true)
    {
        return Err(EngineError::Analysis(
            "large-mod-build-workflow blocked: not semiauto/release ready".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_build_acceptance(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let build_report = workflow_output_path(
        &map,
        &mod_root,
        "build-report",
        "large_mod_build_workflow.json",
    )?;
    let author_report = workflow_output_path(
        &map,
        &mod_root,
        "author-report",
        "large_mod_author_workflow.json",
    )?;
    let repair_report = workflow_output_path(
        &map,
        &mod_root,
        "repair-report",
        "large_mod_repair_workflow.json",
    )?;
    let production_report = workflow_output_path(
        &map,
        &mod_root,
        "production-report",
        "large_mod_production_workflow.json",
    )?;
    let source_report = workflow_output_path(
        &map,
        &mod_root,
        "request-sources-report",
        "package_request_sources.json",
    )?;
    let validation_report =
        workflow_output_path(&map, &mod_root, "validation-report", "validation.json")?;
    let text_alignment_report = workflow_output_path(
        &map,
        &mod_root,
        "text-alignment-report",
        "text_alignment.json",
    )?;
    let output =
        workflow_output_path(&map, &mod_root, "output", "large_mod_build_acceptance.json")?;
    let required_input_kinds = large_mod_acceptance_required_input_kinds(&map);
    let json = large_mod_build_acceptance_json(
        &mod_root,
        &build_report,
        &author_report,
        &repair_report,
        &production_report,
        &source_report,
        &validation_report,
        &text_alignment_report,
        &required_input_kinds,
        map.flags.contains("require-six-lanes"),
        map.flags.contains("require-ready"),
        map.flags.contains("require-final-validation"),
    );
    write_or_print(&json, Some(&output.display().to_string()))?;
    let blockers = status_json_string_array_values(&json, "blockers");
    if !blockers.is_empty()
        && (map.flags.contains("write-repair-context")
            || value(&map, "repair-output-dir").is_some())
    {
        let repair_output_dir = workflow_output_path(
            &map,
            &mod_root,
            "repair-output-dir",
            "build_acceptance_repair",
        )?;
        write_large_mod_build_acceptance_repair_pack(
            &mod_root,
            &output,
            &repair_output_dir,
            &json,
            &map,
        )?;
    }
    if map.flags.contains("fail-on-blockers")
        && !status_json_bool_field_has_value(&json, "ok", true)
    {
        return Err(EngineError::Analysis(
            "large-mod-build-acceptance blocked: ok=false".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn large_mod_build_workflow_production_args(
    map: &ArgMap,
    mod_root: &Path,
    production_output: &Path,
) -> Vec<String> {
    let mut args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        production_output.display().to_string(),
        "--allow-failure".to_string(),
    ];
    for key in [
        "blueprint",
        "package",
        "game-root",
        "hoi4-path",
        "max-packages",
    ] {
        if let Some(value) = value(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for mod_path in repeated_values(map, "mod-path") {
        args.push("--mod-path".to_string());
        args.push(mod_path.to_string());
    }
    for flag in [
        "execute",
        "auto-game-root",
        "all-packages",
        "skip-evidence-refresh",
        "skip-audits",
        "require-semiauto-ready",
        "require-release-ready",
    ] {
        if map.flags.contains(flag) {
            args.push(format!("--{flag}"));
        }
    }
    args
}

pub(super) fn write_large_mod_build_workflow_skipped_stage(
    mod_root: &Path,
    output: &Path,
    schema: &str,
    reason: &str,
) -> EngineResult<()> {
    let json = json::report_json(&reports::SkippedStage {
        schema,
        status: "skipped",
        ok: false,
        mod_root: &mod_root.to_string_lossy(),
        reason,
    }) + "\n";
    write_or_print(&json, Some(&output.display().to_string()))
}

pub(super) fn write_large_mod_production_workflow_skipped_evidence(
    mod_root: &Path,
    changed_output: &Path,
    evidence_output: &Path,
    changed_count: usize,
) -> EngineResult<()> {
    let json = json::report_json(&reports::LargeModProductionEvidenceRefresh {
        schema: "hoi4skill.large_mod_production_evidence_refresh.v1",
        status: "skipped",
        semiauto_ready: false,
        release_ready: false,
        mod_root: &mod_root.to_string_lossy(),
        changed_file_count: changed_count,
        changed_file: &changed_output.to_string_lossy(),
        reason: "large-mod-production-workflow --skip-evidence-refresh",
    }) + "\n";
    write_or_print(&json, Some(&evidence_output.display().to_string()))
}

pub(super) fn large_mod_acceptance_required_input_kinds(map: &ArgMap) -> Vec<String> {
    let mut kinds = BTreeSet::new();
    let require_all = map.flags.contains("require-large-mod-inputs")
        || map.flags.contains("require-kxc-scale-inputs")
        || map.flags.contains("require-office-text-inputs");
    if require_all || map.flags.contains("require-word-input") {
        kinds.insert("docx_word".to_string());
    }
    if require_all || map.flags.contains("require-excel-input") {
        kinds.insert("xlsx_excel".to_string());
    }
    if require_all || map.flags.contains("require-plain-text-input") {
        kinds.insert("plain_text".to_string());
    }
    if map.flags.contains("require-table-text-input") {
        kinds.insert("table_text".to_string());
    }
    for value in repeated_values(map, "require-input-kind") {
        let value = value.trim();
        if !value.is_empty() {
            kinds.insert(value.to_string());
        }
    }
    kinds.into_iter().collect()
}

pub(super) fn write_large_mod_build_acceptance_repair_pack(
    mod_root: &Path,
    acceptance_report: &Path,
    output_dir: &Path,
    acceptance_json: &str,
    map: &ArgMap,
) -> EngineResult<()> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let blockers = status_json_string_array_values(acceptance_json, "blockers");
    let queries = large_mod_build_acceptance_repair_queries(acceptance_json);
    let package = WorkPackage {
        id: "large_mod_build_acceptance".to_string(),
        kind: "acceptance".to_string(),
        title: "Large Mod Build Acceptance Repair".to_string(),
        allowed_paths: vec![
            "common/national_focus".to_string(),
            "events".to_string(),
            "common/decisions".to_string(),
            "common/ideas".to_string(),
            "common/dynamic_modifiers".to_string(),
            "common/scripted_effects".to_string(),
            "localisation".to_string(),
            ".hoi4skill".to_string(),
        ],
        deliverables: vec![
            "repair structured package inputs".to_string(),
            "rerun strict validation and text alignment".to_string(),
        ],
        validation_steps: vec![
            "large-mod-build-acceptance --require-final-validation --fail-on-blockers".to_string(),
            "validate --strict-code-index".to_string(),
            "check-text-alignment".to_string(),
        ],
    };
    let retrieved = build_work_package_run_retrieved_repair_context(
        &package,
        mod_root,
        value(map, "game-root"),
        &queries,
        map,
    );
    let context_json = output_dir.join("acceptance_repair_context.json");
    let context_markdown = output_dir.join("acceptance_repair_context.md");
    let prompt_markdown = output_dir.join("acceptance_repair_prompt.md");
    let manifest_path = output_dir.join("manifest.json");
    fs::write(&context_json, &retrieved.json)
        .map_err(|e| format!("write {}: {e}", context_json.display()))?;
    fs::write(&context_markdown, &retrieved.markdown)
        .map_err(|e| format!("write {}: {e}", context_markdown.display()))?;
    let prompt = large_mod_build_acceptance_repair_prompt_markdown(
        mod_root,
        acceptance_report,
        &blockers,
        &queries,
        &context_markdown,
    );
    fs::write(&prompt_markdown, prompt)
        .map_err(|e| format!("write {}: {e}", prompt_markdown.display()))?;
    let manifest = large_mod_build_acceptance_repair_manifest_json(
        mod_root,
        acceptance_report,
        output_dir,
        &context_json,
        &context_markdown,
        &prompt_markdown,
        &blockers,
        &queries,
        &retrieved.status,
    );
    fs::write(&manifest_path, manifest)
        .map_err(|e| EngineError::Analysis(format!("write {}: {e}", manifest_path.display())))
}

pub(crate) fn cmd_large_mod_production_evidence_refresh(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_production_evidence_refresh_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("production_evidence_refresh.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_author_intent_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = author_intent_workflow_game_root(&map)?;
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;

    let output = workflow_output_path(&map, &mod_root, "output", "author_intent_workflow.json")?;
    let author_output = workflow_output_path(
        &map,
        &mod_root,
        "author-output",
        "author_intent_workflow_author.json",
    )?;
    let evidence_output = workflow_output_path(
        &map,
        &mod_root,
        "evidence-output",
        "author_intent_workflow_evidence.json",
    )?;
    let changed_output = workflow_output_path(
        &map,
        &mod_root,
        "changed-output",
        "author_intent_workflow_changed.txt",
    )?;
    let baseline_output = workflow_output_path(
        &map,
        &mod_root,
        "baseline-output",
        "validation_baseline.json",
    )?;
    let repair_context_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-context-output",
        "author_intent_workflow_repair_context.json",
    )?;
    let repair_context_markdown = workflow_output_path(
        &map,
        &mod_root,
        "repair-context-markdown-output",
        "author_intent_workflow_repair_context.md",
    )?;
    let repair_bundle_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-bundle-output",
        "author_intent_workflow_repair_bundle.json",
    )?;
    let repair_bundle_dir = workflow_output_path(
        &map,
        &mod_root,
        "repair-bundle-output-dir",
        "author_intent_workflow_repair_bundle",
    )?;
    let retrieved_context_output = workflow_output_path(
        &map,
        &mod_root,
        "retrieved-context-output",
        "author_intent_workflow_retrieved_code_context.json",
    )?;
    let retrieved_context_markdown = workflow_output_path(
        &map,
        &mod_root,
        "retrieved-context-markdown-output",
        "author_intent_workflow_retrieved_code_context.md",
    )?;
    let request_text_source = workflow_request_text_source(&map, &mod_root)?;

    let mut baseline_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        baseline_output.display().to_string(),
    ];
    append_validation_dependency_args(&map, &mut baseline_args);
    let baseline_result = cmd_validation_baseline(&baseline_args);

    let author_run = if baseline_result.is_ok() {
        run_author_intent_workflow_authoring(args, &map, &mod_root, &game_root, &author_output)
    } else {
        AuthorIntentWorkflowRun {
            changed_files: Vec::new(),
            result: Err(
                "author-intent workflow skipped write because validation baseline failed"
                    .to_string()
                    .into(),
            ),
        }
    };
    let author_result = author_run.result;

    let mut changed_files = author_run.changed_files;
    if author_result.is_ok() {
        changed_files.sort();
        changed_files.dedup();
        write_author_intent_workflow_changed_file(&changed_output, &changed_files)?;
    }

    let evidence_result = if author_result.is_ok() && !changed_files.is_empty() {
        let mut evidence_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--changed-file".to_string(),
            changed_output.display().to_string(),
            "--output".to_string(),
            evidence_output.display().to_string(),
        ];
        append_validation_dependency_args(&map, &mut evidence_args);
        append_author_intent_workflow_text_alignment_args(
            &map,
            request_text_source.as_deref(),
            &mut evidence_args,
        );
        if map.flags.contains("skip-audits") {
            evidence_args.push("--skip-audits".to_string());
        }
        cmd_large_mod_production_evidence_refresh(&evidence_args)
    } else if author_result.is_ok() {
        Err(EngineError::Analysis("author-intent workflow produced no changed files; evidence refresh cannot prove the write".to_string()))
    } else {
        Err(EngineError::Analysis(
            "author-intent workflow skipped evidence refresh because author-intent failed"
                .to_string(),
        ))
    };
    let repair = author_repair_decision(
        &map,
        &changed_files,
        &evidence_output,
        &evidence_result,
        &repair_context_output,
        &repair_context_markdown,
    );
    let repair_context_result = run_author_intent_workflow_repair_context_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline_output,
        &changed_files,
        request_text_source.as_deref(),
        &repair,
        &repair_context_output,
        &repair_context_markdown,
    );
    let repair_bundle_result = run_author_intent_workflow_repair_bundle_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline_output,
        &changed_output,
        request_text_source.as_deref(),
        &repair,
        &repair_context_markdown,
        &repair_bundle_output,
        &repair_bundle_dir,
    );
    let retrieved_context_result = run_author_intent_workflow_retrieved_context_if_needed(
        &map,
        &mod_root,
        &game_root,
        request_text_source.as_deref(),
        &author_output,
        stage_error(&author_result).as_deref(),
        &retrieved_context_output,
        &retrieved_context_markdown,
    );

    let report = author_intent_workflow_report(
        &mod_root,
        &game_root,
        &baseline_output,
        &author_output,
        &evidence_output,
        &changed_output,
        &repair_context_output,
        &repair_context_markdown,
        &repair_bundle_output,
        &repair_bundle_dir,
        &retrieved_context_output,
        &retrieved_context_markdown,
        &changed_files,
        stage_error(&baseline_result).as_deref(),
        stage_error(&author_result).as_deref(),
        stage_error(&evidence_result).as_deref(),
        stage_error(&repair_context_result).as_deref(),
        stage_error(&repair_bundle_result).as_deref(),
        stage_error(&retrieved_context_result).as_deref(),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;

    let status =
        status_json_string_field(&report, "status").unwrap_or_else(|| "failed".to_string());
    if matches!(
        status.as_str(),
        "release_ready" | "semiauto_ready" | "written_validated"
    ) {
        Ok(())
    } else {
        Err(EngineError::Analysis(format!(
            "author-intent workflow blocked: {status}"
        )))
    }
}

pub(super) fn author_intent_workflow_game_root(map: &ArgMap) -> EngineResult<PathBuf> {
    if let Some(path) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) {
        return normalize_path(path);
    }
    detect_selected_hoi4_path(&[]).ok_or_else(|| {
        EngineError::Analysis("author-intent-workflow requires --game-root <Hearts of Iron IV> because detect-hoi4-path found no valid selected path".to_string())
    })
}

pub(crate) fn cmd_large_mod_package_context_refresh(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_package_context_refresh_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("package_context_refresh.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_ai_context_contract(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_ai_context_contract_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("ai_context_contract.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_fix_queue(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::FixQueue)?;
    let json = large_mod_fix_queue_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::FixQueue)?;
    let json = large_mod_regression_plan_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::FixQueue)?;
    let plan_path = if let Some(plan) = value(&map, "plan") {
        normalize_path(plan)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("regression_plan.json")
    } else {
        PathBuf::from(".hoi4skill").join("regression_plan.json")
    };
    let json = large_mod_regression_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &plan_path,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::FixQueue)?;
    let plan_path = if let Some(plan) = value(&map, "plan") {
        normalize_path(plan)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("regression_plan.json")
    } else {
        PathBuf::from(".hoi4skill").join("regression_plan.json")
    };
    let markdown = large_mod_regression_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &plan_path,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_risk_register(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let json = large_mod_risk_register_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &claims_dir,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_ownership_map(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_ownership_map_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dependency_graph(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_dependency_graph_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_milestone_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_milestone_plan_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_execution_queue(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_execution_queue_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_evidence_pack(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let json = large_mod_evidence_pack_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_review_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let markdown = large_mod_review_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_bundle(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let json = large_mod_release_bundle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Release)?;
    let markdown = large_mod_release_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_notes(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Playtest)?;
    let markdown = large_mod_release_notes_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_playtest_plan_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Playtest)?;
    let json = large_mod_playtest_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_brief(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = command_reports(mod_root.as_deref(), &map, LargeModReportScope::Playtest)?;
    let markdown = large_mod_playtest_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_capability_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let selected_package = value(&map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(EngineError::Analysis(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        )));
    }
    let json = large_mod_capability_audit_json(
        &blueprint,
        &packages,
        &selected,
        &blueprint_path,
        &mod_root,
        map.flags.contains("require-style-context"),
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("capability_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_content_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let selected_package = value(&map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(EngineError::Analysis(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        )));
    }
    let json = large_mod_content_audit_json(&blueprint, &selected, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("content_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_ai_output_insurance(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let source = large_mod_source_text(&map)?;
    let Some(package_id) = value(&map, "package") else {
        return cmd_generic_ai_output_insurance(&map, &mod_root, &source);
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    let queries = ai_output_insurance_queries(package, &source, &map);
    let payload = build_work_package_run_retrieved_repair_context(
        package,
        &mod_root,
        value(&map, "game-root"),
        &queries,
        &map,
    );
    let markdown = large_mod_ai_output_insurance_markdown(
        &blueprint,
        package,
        &mod_root,
        value(&map, "game-root"),
        &source,
        &payload,
    );
    let markdown_output = value(&map, "markdown-output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ai_output_insurance_{}.md", package.id))
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&markdown_output))?;
    let json = large_mod_ai_output_insurance_json(
        &blueprint,
        package,
        &mod_root,
        value(&map, "game-root"),
        &source,
        &queries,
        &payload,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ai_output_insurance_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(super) fn cmd_generic_ai_output_insurance(
    map: &ArgMap,
    mod_root: &Path,
    source: &str,
) -> EngineResult<()> {
    let game_root = value(map, "game-root")
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "large-mod-ai-output-insurance without --package requires --game-root".to_string()
        })?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(map, Some(mod_root), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let findings = generic_ai_output_findings(source, &index);
    let ok = findings.is_empty();
    let json = generic_ai_output_insurance_json(
        mod_root,
        &game_root,
        &dependency_mods,
        source,
        &findings,
        ok,
    );
    if let Some(markdown_output) = value(map, "markdown-output") {
        let markdown = generic_ai_output_insurance_markdown(&findings, ok);
        write_or_print(&markdown, Some(markdown_output))?;
    }
    write_or_print(&json, value(map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "AI output insurance found unknown symbols or scope/container errors".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_country_dry_run(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let package_id = require_value(&map, "package")?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    if package.kind != "country" {
        return Err(EngineError::Analysis(format!(
            "large-mod-country-dry-run requires a country package, got `{}` ({})",
            package.id, package.kind
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    let request = value(&map, "request").unwrap_or(
        "生成一个完整国家包 dry-run：国策、事件链、决议、民族精神、动态修正、本地化全部具备，并保留严格校验保险。",
    );
    let mut run_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--request".to_string(),
        request.to_string(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        output_dir.join("run.json").display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        run_args.push("--game-root".to_string());
        run_args.push(game_root.to_string());
    }
    for style_mod in repeated_values(&map, "style-mod") {
        run_args.push("--style-mod".to_string());
        run_args.push(style_mod.to_string());
    }
    cmd_run_work_package(&run_args)?;
    let style_mods = repeated_values(&map, "style-mod")
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>();
    if !style_mods.is_empty() {
        let mut style_args = Vec::new();
        for style_mod in &style_mods {
            style_args.push("--style-mod".to_string());
            style_args.push(style_mod.clone());
        }
        style_args.extend([
            "--language".to_string(),
            "all".to_string(),
            "--template".to_string(),
            "auto".to_string(),
            "--output".to_string(),
            output_dir
                .join("inputs")
                .join("style_context.md")
                .display()
                .to_string(),
        ]);
        cmd_work_package_style_context(&style_args)?;
    }
    write_large_mod_country_dry_run_inputs(package, &blueprint, &output_dir)?;
    let capability_path = mod_root
        .join(".hoi4skill")
        .join(format!("capability_{}.json", package.id));
    let mut audit_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output".to_string(),
        capability_path.display().to_string(),
    ];
    if !repeated_values(&map, "style-mod").is_empty() {
        audit_args.push("--require-style-context".to_string());
    }
    cmd_large_mod_capability_audit(&audit_args)?;
    let report = large_mod_country_dry_run_json(
        &blueprint,
        package,
        &mod_root,
        &output_dir,
        &capability_path,
        value(&map, "game-root"),
        &style_mods,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("country_dry_run_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(crate) fn cmd_large_mod_sample_acceptance(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let package_id = require_value(&map, "package")?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    if package.kind != "country" {
        return Err(EngineError::Analysis(format!(
            "large-mod-sample-acceptance requires a country package, got `{}` ({})",
            package.id, package.kind
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    let dry_run_path = mod_root
        .join(".hoi4skill")
        .join(format!("country_dry_run_{}.json", package.id));
    let mut dry_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        dry_run_path.display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        dry_args.push("--game-root".to_string());
        dry_args.push(game_root.to_string());
    }
    for style_mod in repeated_values(&map, "style-mod") {
        dry_args.push("--style-mod".to_string());
        dry_args.push(style_mod.to_string());
    }
    cmd_large_mod_country_dry_run(&dry_args)?;
    let mut execution_error = None;
    if map.flags.contains("execute") {
        let Some(game_root) = value(&map, "game-root") else {
            return Err(EngineError::Analysis(
                "large-mod-sample-acceptance --execute requires --game-root".to_string(),
            ));
        };
        let mut run_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--execute".to_string(),
            "--allow-blocked".to_string(),
            "--allow-failure".to_string(),
        ];
        for mod_path in repeated_values(&map, "mod-path") {
            run_args.push("--mod-path".to_string());
            run_args.push(mod_path.to_string());
        }
        for style_mod in repeated_values(&map, "style-mod") {
            run_args.push("--style-mod".to_string());
            run_args.push(style_mod.to_string());
        }
        if let Err(err) = cmd_run_work_package(&run_args) {
            execution_error = Some(String::from(err));
        }
    }
    let content_audit_path = mod_root
        .join(".hoi4skill")
        .join(format!("content_{}.json", package.id));
    let content_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output".to_string(),
        content_audit_path.display().to_string(),
    ];
    cmd_large_mod_content_audit(&content_args)?;
    let execution_report = output_dir.join("execution_report.json");
    let check_written = map.flags.contains("check-written")
        || map.flags.contains("accept-written")
        || map.flags.contains("written-content");
    let execution_status = if check_written && !execution_report.exists() {
        "written_content_checked".to_string()
    } else {
        top_status_from_optional_report(&execution_report)?
    };
    let content_text = try_read_utf8_lossy(&content_audit_path)?;
    let content_ready = status_json_bool_field_has_value(&content_text, "content_ready", true);
    let content_family_matrix = large_mod_sample_content_family_matrix_json(&content_text);
    let six_content_families_ok = large_mod_sample_content_families_ok(&content_text);
    let report = large_mod_sample_acceptance_json(
        &blueprint,
        package,
        &mod_root,
        &output_dir,
        &dry_run_path,
        &execution_report,
        &content_audit_path,
        &execution_status,
        content_ready,
        six_content_families_ok,
        &content_family_matrix,
        map.flags.contains("execute"),
        check_written,
        execution_error.as_deref(),
        value(&map, "game-root"),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("sample_acceptance_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    let accepted_by_sample = ((map.flags.contains("execute") && execution_status == "ok")
        || check_written)
        && content_ready
        && six_content_families_ok
        && execution_error.is_none();
    if map.flags.contains("require-accepted") && !accepted_by_sample {
        return Err(EngineError::Analysis(
            "large-mod-sample-acceptance did not accept the selected package".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_batch_acceptance(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint)
        .into_iter()
        .filter(|package| package.kind == "country")
        .collect::<Vec<_>>();
    if let Some(package_id) = value(&map, "package") {
        packages.retain(|package| package.id == package_id);
        if packages.is_empty() {
            return Err(EngineError::Analysis(format!(
                "unknown country package `{package_id}`"
            )));
        }
    }
    packages.sort_by(|left, right| left.id.cmp(&right.id));
    let max_packages = parse_usize_option(&map, "max-packages", usize::MAX)?;
    if packages.len() > max_packages {
        packages.truncate(max_packages);
    }
    if packages.is_empty() {
        return Err(EngineError::Analysis(
            "large-mod-batch-acceptance found no country packages".to_string(),
        ));
    }
    let check_written = map.flags.contains("check-written")
        || map.flags.contains("accept-written")
        || map.flags.contains("written-content");
    if map.flags.contains("execute") && value(&map, "game-root").is_none() {
        return Err(EngineError::Analysis(
            "large-mod-batch-acceptance --execute requires --game-root".to_string(),
        ));
    }

    let report_dir = value(&map, "report-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("batch_acceptance_reports"));
    fs::create_dir_all(&report_dir).map_err(|e| format!("create {}: {e}", report_dir.display()))?;

    let mut items = Vec::new();
    let mut accepted_count = 0usize;
    let mut content_ready_count = 0usize;
    let mut six_content_families_ok_count = 0usize;
    let mut execution_ok_count = 0usize;
    let mut needs_repair_count = 0usize;
    let mut execution_error_count = 0usize;
    for package in &packages {
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let report_path = report_dir.join(format!("sample_acceptance_{}.json", package.id));
        let mut sample_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--output".to_string(),
            report_path.display().to_string(),
        ];
        if map.flags.contains("execute") {
            sample_args.push("--execute".to_string());
        }
        if check_written {
            sample_args.push("--check-written".to_string());
        }
        if let Some(game_root) = value(&map, "game-root") {
            sample_args.push("--game-root".to_string());
            sample_args.push(game_root.to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            sample_args.push("--mod-path".to_string());
            sample_args.push(mod_path.to_string());
        }
        for style_mod in repeated_values(&map, "style-mod") {
            sample_args.push("--style-mod".to_string());
            sample_args.push(style_mod.to_string());
        }

        let execution_error = cmd_large_mod_sample_acceptance(&sample_args)
            .err()
            .map(String::from);
        if execution_error.is_some() {
            execution_error_count += 1;
        }
        let report_text = if report_path.exists() {
            try_read_utf8_lossy(&report_path).unwrap_or_default()
        } else {
            String::new()
        };
        let accepted = status_json_bool_field_has_value(&report_text, "accepted", true);
        let content_ready = status_json_bool_field_has_value(&report_text, "content_ready", true);
        let six_content_families_ok =
            status_json_bool_field_has_value(&report_text, "six_content_families_ok", true);
        let execution_status = status_json_string_field(&report_text, "execution_status")
            .unwrap_or_else(|| {
                if execution_error.is_some() {
                    "failed".to_string()
                } else {
                    "missing".to_string()
                }
            });
        if accepted {
            accepted_count += 1;
        }
        if content_ready {
            content_ready_count += 1;
        }
        if six_content_families_ok {
            six_content_families_ok_count += 1;
        }
        if execution_status == "ok" {
            execution_ok_count += 1;
        } else if map.flags.contains("execute") {
            needs_repair_count += 1;
        }
        items.push(large_mod_batch_acceptance_item_json(
            package,
            &report_path,
            &output_dir,
            accepted,
            content_ready,
            six_content_families_ok,
            &execution_status,
            execution_error.as_deref(),
        ));
    }

    let selected_count = packages.len();
    let accepted = (map.flags.contains("execute") || check_written)
        && accepted_count == selected_count
        && execution_error_count == 0;
    let status = if accepted {
        "accepted"
    } else if check_written {
        "needs_content"
    } else if !map.flags.contains("execute") {
        "sample_inputs_ready"
    } else if needs_repair_count > 0 || execution_error_count > 0 {
        "needs_repair"
    } else {
        "needs_content"
    };
    let report = large_mod_batch_acceptance_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        value(&map, "game-root"),
        map.flags.contains("execute"),
        check_written,
        status,
        selected_count,
        accepted_count,
        content_ready_count,
        six_content_families_ok_count,
        execution_ok_count,
        needs_repair_count,
        execution_error_count,
        &items,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("batch_acceptance.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-accepted") && status != "accepted" {
        return Err(EngineError::Analysis(
            "large-mod-batch-acceptance did not accept every selected package".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_capability_smoke(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-capability-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let blueprint = output_dir.join("blueprint.yml");
    let mod_root = output_dir.join("mod");
    let input_dir = output_dir.join("requests");
    let author_report = output_dir.join("large_mod_author_workflow.json");
    let acceptance_report = output_dir.join("large_mod_build_acceptance.json");
    let sources_report = mod_root
        .join(".hoi4skill")
        .join("package_request_sources.json");
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "mod-root"))
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .map(normalize_path)
        .transpose()?;
    let target_mod_exists = target_mod_root.as_deref().is_some_and(Path::is_dir);
    let target_descriptor_exists = target_mod_root
        .as_deref()
        .is_some_and(|root| root.join("descriptor.mod").exists());
    let target_profile = large_mod_capability_smoke_target_profile(target_mod_root.as_deref());
    let target_profile_required = map.flags.contains("require-kxc-target-profile")
        || map.flags.contains("require-mdard-target-profile")
        || map.flags.contains("require-large-target-profile");
    let target_mod_required = map.flags.contains("require-target-mod") || target_profile_required;
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;

    let mut steps = Vec::new();
    steps.push(large_mod_capability_smoke_step_json(
        "plan_blueprint",
        &blueprint,
        cmd_plan_large_mod(&[
            "--text".to_string(),
            "name: Capability Smoke Mod\ncountries: CHI\nregions: east asia\nsystems: industrial recovery, political reform".to_string(),
            "--name".to_string(),
            "Capability Smoke Mod".to_string(),
            "--acronym".to_string(),
            "CSM".to_string(),
            "--output".to_string(),
            blueprint.display().to_string(),
        ]),
    ));
    steps.push(large_mod_capability_smoke_step_json(
        "init_large_mod",
        &mod_root,
        cmd_init_large_mod(&[
            "--blueprint".to_string(),
            blueprint.display().to_string(),
            "--output".to_string(),
            mod_root.display().to_string(),
        ]),
    ));

    let docx = input_dir.join("01_focus_spirits.docx");
    let xlsx = input_dir.join("02_events_decisions.xlsx");
    let text = input_dir.join("03_dynamic_localisation.txt");
    steps.push(large_mod_capability_smoke_step_json(
        "write_word_excel_text_inputs",
        &input_dir,
        write_large_mod_capability_smoke_inputs(&docx, &xlsx, &text),
    ));

    let mut author_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--input-dir".to_string(),
        input_dir.display().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--strict-input-sources".to_string(),
        "--request-sources-output".to_string(),
        sources_report.display().to_string(),
        "--output".to_string(),
        author_report.display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        author_args.push("--game-root".to_string());
        author_args.push(game_root.to_string());
    }
    steps.push(large_mod_capability_smoke_step_json(
        "author_workflow",
        &author_report,
        cmd_large_mod_author_workflow(&author_args),
    ));

    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let repair_report = hoi4skill_dir.join("large_mod_repair_workflow.json");
    let production_report = hoi4skill_dir.join("large_mod_production_workflow.json");
    let validation_report = hoi4skill_dir.join("validation.json");
    let text_alignment_report = hoi4skill_dir.join("text_alignment.json");
    steps.push(large_mod_capability_smoke_step_json(
        "write_clean_gate_reports",
        &hoi4skill_dir,
        write_large_mod_capability_smoke_gate_reports(
            &mod_root,
            &repair_report,
            &production_report,
            &validation_report,
            &text_alignment_report,
        ),
    ));

    let acceptance_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--author-report".to_string(),
        author_report.display().to_string(),
        "--repair-report".to_string(),
        repair_report.display().to_string(),
        "--production-report".to_string(),
        production_report.display().to_string(),
        "--request-sources-report".to_string(),
        sources_report.display().to_string(),
        "--validation-report".to_string(),
        validation_report.display().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment_report.display().to_string(),
        "--require-six-lanes".to_string(),
        "--require-large-mod-inputs".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        acceptance_report.display().to_string(),
    ];
    steps.push(large_mod_capability_smoke_step_json(
        "build_acceptance",
        &acceptance_report,
        cmd_large_mod_build_acceptance(&acceptance_args),
    ));

    let acceptance_text = try_read_utf8_lossy(&acceptance_report).ok();
    let sources_text = try_read_utf8_lossy(&sources_report).ok();
    let accepted = acceptance_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "ok", true));
    let has_word_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_word_input", true));
    let has_excel_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_excel_input", true));
    let has_plain_text_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_plain_text_input", true));
    let six_lane_source_coverage = sources_text.as_deref().is_some_and(|text| {
        status_json_bool_field_has_value(text, "six_lane_source_coverage", true)
    });
    let target_root_requirement_ok =
        !target_mod_required || (target_mod_exists && target_descriptor_exists);
    let target_requirement_ok =
        target_root_requirement_ok && (!target_profile_required || target_profile.ready());
    let smoke_passed = accepted
        && has_word_input
        && has_excel_input
        && has_plain_text_input
        && six_lane_source_coverage
        && target_requirement_ok
        && steps
            .iter()
            .all(|step| report_status(step).ok == Some(true));
    let report = large_mod_capability_smoke_report_json(
        target_mod_root.as_deref(),
        target_mod_exists,
        target_descriptor_exists,
        &target_profile,
        target_profile_required,
        &output_dir,
        &mod_root,
        &input_dir,
        &author_report,
        &sources_report,
        &acceptance_report,
        &steps,
        smoke_passed,
        accepted,
        has_word_input,
        has_excel_input,
        has_plain_text_input,
        six_lane_source_coverage,
        target_requirement_ok,
        target_root_requirement_ok,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("capability_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !smoke_passed {
        return Err(EngineError::Analysis(
            "large-mod-capability-smoke did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_real_readiness_smoke(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-real-readiness-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "mod-root"))
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| {
            EngineError::Analysis("missing --target-mod-root for real readiness smoke".to_string())
        })
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = if let Some(root) = explicit_game_root {
        root
    } else {
        detect_selected_hoi4_path(&[]).ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?
    };
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }

    let capability_dir = output_dir.join("capability");
    let capability_report = output_dir.join("capability_smoke.json");
    let validation_report = output_dir.join("validation_strict_code_index.json");
    let mut capability_args = vec![
        "--output-dir".to_string(),
        capability_dir.display().to_string(),
        "--target-mod-root".to_string(),
        target_mod_root.display().to_string(),
        "--require-target-mod".to_string(),
        "--require-kxc-target-profile".to_string(),
        "--require-passed".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--output".to_string(),
        capability_report.display().to_string(),
    ];
    if map.flags.contains("require-mdard-target-profile") {
        capability_args.push("--require-mdard-target-profile".to_string());
    }
    let capability_result = cmd_large_mod_capability_smoke(&capability_args);
    let capability_text = try_read_utf8_lossy(&capability_report).unwrap_or_default();
    let capability_smoke_passed =
        status_json_bool_field_has_value(&capability_text, "smoke_passed", true);
    let target_profile_ready =
        status_json_bool_field_has_value(&capability_text, "target_profile_ready", true);

    let generated_mod_root = capability_dir.join("mod");
    let validation_result = if capability_result.is_ok() {
        cmd_validate(&[
            generated_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_report.display().to_string(),
        ])
    } else {
        Err(EngineError::Analysis(
            "capability smoke failed before final validation".to_string(),
        ))
    };
    let validation_text = try_read_utf8_lossy(&validation_report).unwrap_or_default();
    let final_validation_ok = validation_result.is_ok()
        && status_json_bool_field_has_value(&validation_text, "ok", true)
        && status_json_bool_field_has_value(&validation_text, "strict_code_index", true);
    let ok = capability_result.is_ok()
        && capability_smoke_passed
        && target_profile_ready
        && final_validation_ok;
    let report = large_mod_real_readiness_smoke_report_json(
        &output_dir,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &capability_report,
        &validation_report,
        &generated_mod_root,
        capability_smoke_passed,
        target_profile_ready,
        final_validation_ok,
        stage_error(&capability_result).as_deref(),
        stage_error(&validation_result).as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("real_readiness_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if let Some(markdown_output) = value(&map, "markdown-output") {
        let markdown = large_mod_real_readiness_smoke_report_markdown(
            &target_mod_root,
            &game_root,
            &capability_report,
            &validation_report,
            capability_smoke_passed,
            target_profile_ready,
            final_validation_ok,
            stage_error(&capability_result).as_deref(),
            stage_error(&validation_result).as_deref(),
        );
        write_or_print(&markdown, Some(markdown_output))?;
    }
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "large-mod-real-readiness-smoke did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_user_request_smoke(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-user-request-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| {
            EngineError::Analysis("missing --target-mod-root for user request smoke".to_string())
        })
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = explicit_game_root
        .or_else(|| detect_selected_hoi4_path(&[]))
        .ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }

    let target_profile = large_mod_capability_smoke_target_profile(Some(&target_mod_root));
    let mod_root = output_dir.join("mod");
    let input_dir = output_dir.join("inputs");
    let reports_dir = output_dir.join("reports");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    fs::create_dir_all(&reports_dir)
        .map_err(|e| format!("create {}: {e}", reports_dir.display()))?;
    let request_text = require_value(&map, "text")?;
    let tag = require_value(&map, "tag")?;
    let generated_prefix = format!("{}_smoke", tag.to_ascii_lowercase());
    let prefix = value(&map, "prefix").unwrap_or(&generated_prefix);
    let request_input = input_dir.join("user_request.txt");
    let focus_input = input_dir.join("focus_layout.txt");
    let event_input = input_dir.join("event_cards.txt");
    let feature_input = input_dir.join("feature_cards.txt");
    let dynamic_input = input_dir.join("dynamic_modifier.txt");
    write_large_mod_user_request_smoke_inputs(
        &request_input,
        &focus_input,
        &event_input,
        &feature_input,
        &dynamic_input,
        &request_text,
        &tag,
        prefix,
    )?;

    let mut steps = Vec::new();
    steps.push(large_mod_capability_smoke_step_json(
        "init_temp_mod",
        &mod_root,
        init_large_mod_user_request_smoke_mod(&mod_root),
    ));
    let focus_report = reports_dir.join("apply_focus.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_focus_layout_final_check",
        &focus_report,
        cmd_apply_focus_layout(&[
            "--input".to_string(),
            focus_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            focus_report.display().to_string(),
        ]),
    ));
    let event_report = reports_dir.join("apply_events.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_event_cards_final_check",
        &event_report,
        cmd_apply_event_cards(&[
            "--input".to_string(),
            event_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            event_report.display().to_string(),
        ]),
    ));
    let feature_report = reports_dir.join("apply_features.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_feature_cards_final_check",
        &feature_report,
        cmd_apply_feature_cards(&[
            "--input".to_string(),
            feature_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            feature_report.display().to_string(),
        ]),
    ));
    let dynamic_report = reports_dir.join("dynamic_modifier_change.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_dynamic_modifier_final_check",
        &dynamic_report,
        cmd_plan_dynamic_modifier_change(&[
            "--input".to_string(),
            dynamic_input.display().to_string(),
            "--execute".to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            dynamic_report.display().to_string(),
        ]),
    ));
    let text_alignment_report = reports_dir.join("text_alignment.json");
    steps.push(large_mod_capability_smoke_step_json(
        "check_text_alignment",
        &text_alignment_report,
        cmd_check_text_alignment(&[
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--expect-title".to_string(),
            "没收资本家".to_string(),
            "--expect-title".to_string(),
            "建国宣言".to_string(),
            "--expect-title".to_string(),
            "镇压资本家".to_string(),
            "--expect-title".to_string(),
            "资本家的反抗".to_string(),
            "--expect-title".to_string(),
            "中国制造".to_string(),
            "--output".to_string(),
            text_alignment_report.display().to_string(),
        ]),
    ));
    let validation_report = reports_dir.join("validation_strict_code_index.json");
    steps.push(large_mod_capability_smoke_step_json(
        "validate_strict_code_index",
        &validation_report,
        cmd_validate(&[
            mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--strict-code-index".to_string(),
            "--request".to_string(),
            request_text.clone(),
            "--output".to_string(),
            validation_report.display().to_string(),
        ]),
    ));

    let generated_profile = large_mod_capability_smoke_target_profile(Some(&mod_root));
    let final_validation_ok = try_read_utf8_lossy(&validation_report)
        .ok()
        .is_some_and(|text| {
            status_json_bool_field_has_value(&text, "ok", true)
                && status_json_bool_field_has_value(&text, "strict_code_index", true)
        });
    let text_alignment_ok = try_read_utf8_lossy(&text_alignment_report)
        .ok()
        .is_some_and(|text| status_json_bool_field_has_value(&text, "ok", true));
    let ok = target_profile.ready()
        && generated_profile.ready()
        && final_validation_ok
        && text_alignment_ok
        && steps
            .iter()
            .all(|step| report_status(step).ok == Some(true));
    let report = large_mod_user_request_smoke_report_json(
        &output_dir,
        &mod_root,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &tag,
        prefix,
        &request_input,
        &focus_report,
        &event_report,
        &feature_report,
        &dynamic_report,
        &text_alignment_report,
        &validation_report,
        &target_profile,
        &generated_profile,
        text_alignment_ok,
        final_validation_ok,
        &steps,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("user_request_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "large-mod-user-request-smoke did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_completion_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-completion-audit-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| {
            EngineError::Analysis("missing --target-mod-root for completion audit".to_string())
        })
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = explicit_game_root
        .or_else(|| detect_selected_hoi4_path(&[]))
        .ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let request_text = require_value(&map, "text")?;
    let tag = require_value(&map, "tag")?;
    let generated_prefix = format!("{}_smoke", tag.to_ascii_lowercase());
    let prefix = value(&map, "prefix").unwrap_or(&generated_prefix);
    let reuse_existing = map.flags.contains("reuse-existing");

    let real_dir = output_dir.join("real_readiness");
    let real_report = output_dir.join("real_readiness_smoke.json");
    let real_result = if reuse_existing && real_report.is_file() {
        Ok(())
    } else {
        cmd_large_mod_real_readiness_smoke(&[
            "--output-dir".to_string(),
            real_dir.display().to_string(),
            "--target-mod-root".to_string(),
            target_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            real_report.display().to_string(),
        ])
    };

    let user_dir = output_dir.join("user_request");
    let user_report = output_dir.join("user_request_smoke.json");
    let user_result = if reuse_existing && user_report.is_file() {
        Ok(())
    } else {
        cmd_large_mod_user_request_smoke(&[
            "--output-dir".to_string(),
            user_dir.display().to_string(),
            "--target-mod-root".to_string(),
            target_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--text".to_string(),
            request_text,
            "--require-passed".to_string(),
            "--output".to_string(),
            user_report.display().to_string(),
        ])
    };

    let phase_report = output_dir.join("phase_report_all.json");
    let phase_markdown = output_dir.join("phase_report_all.md");
    let phase_result = if reuse_existing && phase_report.is_file() {
        Ok(())
    } else {
        cmd_core_capability_audit(&[
            "--phase".to_string(),
            "all".to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            phase_report.display().to_string(),
            "--markdown-output".to_string(),
            phase_markdown.display().to_string(),
        ])
    };

    let capability_report = real_dir.join("capability_smoke.json");
    let capability_text = try_read_utf8_lossy(&capability_report).unwrap_or_default();
    let real_text = try_read_utf8_lossy(&real_report).unwrap_or_default();
    let user_text = try_read_utf8_lossy(&user_report).unwrap_or_default();
    let phase_text = try_read_utf8_lossy(&phase_report).unwrap_or_default();
    let audit = LargeModCompletionAuditEvidence {
        word_input: status_json_bool_field_has_value(&capability_text, "has_word_input", true),
        excel_input: status_json_bool_field_has_value(&capability_text, "has_excel_input", true),
        plain_text_input: status_json_bool_field_has_value(
            &capability_text,
            "has_plain_text_input",
            true,
        ),
        six_lane_source_coverage: status_json_bool_field_has_value(
            &capability_text,
            "six_lane_source_coverage",
            true,
        ),
        target_profile_ready: status_json_bool_field_has_value(
            &user_text,
            "target_profile_ready",
            true,
        ) && status_json_bool_field_has_value(
            &real_text,
            "target_profile_ready",
            true,
        ),
        generated_profile_ready: status_json_bool_field_has_value(
            &user_text,
            "generated_profile_ready",
            true,
        ),
        focus_writer: json_object_id_has_bool(&user_text, "focus_writer", "ok", true),
        event_writer: json_object_id_has_bool(&user_text, "event_writer", "ok", true),
        decision_writer: json_object_id_has_bool(&user_text, "decision_writer", "ok", true),
        national_spirit_writer: json_object_id_has_bool(
            &user_text,
            "national_spirit_writer",
            "ok",
            true,
        ),
        dynamic_modifier_writer: json_object_id_has_bool(
            &user_text,
            "dynamic_modifier_writer",
            "ok",
            true,
        ),
        localisation_writer: json_object_id_has_bool(&user_text, "localisation_writer", "ok", true),
        text_alignment_ok: status_json_bool_field_has_value(&user_text, "text_alignment_ok", true),
        real_readiness_validation_ok: status_json_bool_field_has_value(
            &real_text,
            "final_validation_ok",
            true,
        ),
        user_request_validation_ok: status_json_bool_field_has_value(
            &user_text,
            "final_validation_ok",
            true,
        ),
        p30_real_mod_smoke_ready: phase_ready(&phase_text, "P30"),
        p31_lane_isolation_ready: phase_ready(&phase_text, "P31"),
        p32_one_shot_transaction_ready: phase_ready(&phase_text, "P32"),
        p33_template_summary_ready: phase_ready(&phase_text, "P33"),
        p34_ai_insurance_ready: phase_ready(&phase_text, "P34"),
        p35_event_route_ready: phase_ready(&phase_text, "P35"),
        p36_history_transaction_ready: phase_ready(&phase_text, "P36"),
        p37_asset_registry_ready: phase_ready(&phase_text, "P37"),
        p38_localisation_safety_ready: phase_ready(&phase_text, "P38"),
        p39_runtime_gate_ready: phase_ready(&phase_text, "P39"),
        p40_release_export_ready: phase_ready(&phase_text, "P40"),
    };
    let ok = real_result.is_ok() && user_result.is_ok() && phase_result.is_ok() && audit.ok();
    let report = large_mod_completion_audit_report_json(
        &output_dir,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &real_report,
        &capability_report,
        &user_report,
        &phase_report,
        &audit,
        stage_error(&real_result).as_deref(),
        stage_error(&user_result).as_deref(),
        stage_error(&phase_result).as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("large_mod_completion_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "large-mod-completion-audit did not pass".to_string(),
        ));
    }
    Ok(())
}
