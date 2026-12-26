use crate::*;

pub(crate) fn cmd_validate(args: &[String]) -> EngineResult<()> {
    cmd_validate_options(parse_args(args))
}

pub(crate) fn cmd_validate_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let profile_started = std::time::Instant::now();
    let root = map
        .positionals
        .first()
        .cloned()
        .or_else(|| map.values.get("mod-root").cloned())
        .ok_or_else(|| "missing mod root".to_string())?;
    let root = normalize_path(&root)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &root, game_root.is_some())?;
    let scan_options = layered_scan_options_from_args(&map)?;
    let mut game_index = game_root
        .as_ref()
        .map(|path| {
            build_game_index_with_profile_for_target(
                path,
                &dependency_mods,
                &root,
                GameIndexProfile::Validation,
                scan_options,
            )
        })
        .transpose()?;
    validation_profile_phase("game_index", profile_started.elapsed());
    if map.flags.contains("compact-report") {
        if let Some(index) = game_index.as_mut() {
            index.suppress_related_symbol_search = true;
        }
    }
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during validation".to_string(),
        ));
    }
    let options = validation_options_from_args(&map);
    let validation_started = std::time::Instant::now();
    let purpose = if map.flags.contains("project-check") {
        ValidationPurpose::ProjectCheck
    } else {
        ValidationPurpose::Authoring
    };
    let mut reporter = validate_mod_profiled(
        &root,
        game_index.as_ref(),
        options,
        purpose,
        validation_profile_phase,
    )?;
    validation_profile_phase("validation", validation_started.elapsed());
    if let Some(request) = value(&map, "request") {
        check_request_scope_for_new_mod(&root, request, &mut reporter);
    }
    check_text_alignment_from_validate_args(&root, &map, &mut reporter)?;
    let report_started = std::time::Instant::now();
    let report = validation_report_from_args(
        &root,
        &map,
        &reporter,
        game_root.as_deref(),
        &dependency_mods,
        game_index.as_ref(),
    )?;
    validation_profile_phase("report_filter", report_started.elapsed());
    if !map.flags.contains("no-print") && !map.flags.contains("quiet") {
        print_reporter(&report.effective_reporter);
    }
    if let Some(output) = value(&map, "output") {
        write_or_print(&validation_report_json(&report), Some(output))?;
    }
    validation_profile_phase("total", profile_started.elapsed());
    if report.effective_reporter.errors.is_empty() {
        Ok(())
    } else {
        if let (Some(game_root), Some(game_index)) = (game_root.as_deref(), game_index.as_ref()) {
            write_auto_validation_repair_context_artifacts(
                &root,
                game_root,
                &dependency_mods,
                &report,
                game_index,
                &map,
            )?;
        }
        Err(EngineError::Analysis("validation failed".to_string()))
    }
}

fn validation_profile_phase(phase: &str, elapsed: std::time::Duration) {
    if std::env::var_os("HOI4SKILL_PROFILE_VALIDATION").is_some() {
        eprintln!("PROFILE validation {phase} {}ms", elapsed.as_millis());
    }
}

pub(crate) fn cmd_validation_baseline(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let root = map
        .positionals
        .first()
        .cloned()
        .or_else(|| map.values.get("mod-root").cloned())
        .ok_or_else(|| "missing mod root".to_string())?;
    let root = normalize_path(&root)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &root, game_root.is_some())?;
    let scan_options = layered_scan_options_from_args(&map)?;
    let game_index = game_root
        .as_ref()
        .map(|path| {
            build_game_index_with_profile_for_target(
                path,
                &dependency_mods,
                &root,
                GameIndexProfile::Validation,
                scan_options,
            )
        })
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during validation".to_string(),
        ));
    }
    let options = validation_options_from_args(&map);
    let mut reporter = validate_mod_with_options(&root, game_index.as_ref(), options)?;
    if let Some(request) = value(&map, "request") {
        check_request_scope_for_new_mod(&root, request, &mut reporter);
    }
    check_text_alignment_from_validate_args(&root, &map, &mut reporter)?;
    let report = validation_report_from_args(
        &root,
        &map,
        &reporter,
        game_root.as_deref(),
        &dependency_mods,
        game_index.as_ref(),
    )?;
    let output = value(&map, "output")
        .or_else(|| value(&map, "baseline-output"))
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(".hoi4skill").join("validation_baseline.json"));
    let output_string = output.display().to_string();
    write_or_print(&validation_report_json(&report), Some(&output_string))?;
    println!(
        "validation baseline written: {} (errors={}, warnings={})",
        output.display(),
        report.total_errors,
        report.total_warnings
    );
    Ok(())
}

pub(crate) fn cmd_validate_repair_context(args: &[String]) -> EngineResult<()> {
    cmd_validate_repair_context_options(parse_args(args))
}

pub(crate) fn cmd_validate_repair_context_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let root = map
        .positionals
        .first()
        .cloned()
        .or_else(|| map.values.get("mod-root").cloned())
        .ok_or_else(|| "missing mod root".to_string())?;
    let root = normalize_path(&root)?;
    let game_root = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "validate-repair-context requires --game-root".to_string())?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &root, true)?;
    let game_index = build_game_index_with_profile_for_target(
        &game_root,
        &dependency_mods,
        &root,
        GameIndexProfile::Validation,
        layered_scan_options_from_args(&map)?,
    )?;
    let mut options = validation_options_from_args(&map);
    options.strict_code_index = true;
    let mut reporter = validate_mod_with_options(&root, Some(&game_index), options)?;
    if let Some(request) = value(&map, "request") {
        check_request_scope_for_new_mod(&root, request, &mut reporter);
    }
    check_text_alignment_from_validate_args(&root, &map, &mut reporter)?;
    let report = validation_report_from_args(
        &root,
        &map,
        &reporter,
        Some(&game_root),
        &dependency_mods,
        Some(&game_index),
    )?;
    let max_items = value(&map, "max-items")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(20)
        .max(1);
    let max_examples = value(&map, "max-examples")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(3);
    let library_path = value(&map, "code-library")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            root.join(".hoi4skill")
                .join("validation_clausewitz_library")
        });
    let (libraries, retrieval_error) = if map.flags.contains("no-code-examples") {
        (Vec::new(), None)
    } else {
        match ensure_clausewitz_libraries(&game_root, &dependency_mods, Some(&library_path)) {
            Ok(libraries) => (libraries, None),
            Err(err) => (Vec::new(), Some(err.to_string())),
        }
    };
    let json = validation_repair_context_json(
        &root,
        &game_root,
        &dependency_mods,
        &report,
        &game_index,
        &libraries,
        retrieval_error.as_deref(),
        max_items,
        max_examples,
    );
    if let Some(markdown_output) =
        value(&map, "markdown-output").or_else(|| value(&map, "md-output"))
    {
        let markdown = validation_repair_context_markdown(
            &root,
            &game_root,
            &dependency_mods,
            &report,
            &game_index,
            &libraries,
            retrieval_error.as_deref(),
            max_items,
            max_examples,
        );
        write_or_print(&markdown, Some(markdown_output))?;
    }
    write_or_print(&json, value(&map, "output"))?;
    Ok(())
}

fn write_auto_validation_repair_context_artifacts(
    root: &Path,
    game_root: &Path,
    dependency_mods: &[PathBuf],
    report: &ValidationReport,
    index: &GameIndex,
    map: &ArgMap,
) -> EngineResult<()> {
    if map.flags.contains("no-repair-context") || map.flags.contains("skip-repair-context") {
        return Ok(());
    }
    let max_items = value(map, "repair-context-max-items")
        .or_else(|| value(map, "max-items"))
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(20)
        .max(1);
    let max_examples = value(map, "repair-context-max-examples")
        .or_else(|| value(map, "max-examples"))
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(3);
    let library_path = value(map, "code-library")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            root.join(".hoi4skill")
                .join("validation_clausewitz_library")
        });
    let (libraries, retrieval_error) = if map.flags.contains("no-code-examples") {
        (Vec::new(), None)
    } else {
        match ensure_clausewitz_libraries(game_root, dependency_mods, Some(&library_path)) {
            Ok(libraries) => (libraries, None),
            Err(err) => (Vec::new(), Some(err.to_string())),
        }
    };
    let output_dir = root.join(".hoi4skill");
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let json_path = value(map, "repair-context-output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| output_dir.join("ai_repair_context.json"));
    let markdown_path = value(map, "repair-context-markdown-output")
        .or_else(|| value(map, "repair-context-md-output"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| output_dir.join("ai_repair_context.md"));
    let json = validation_repair_context_json(
        root,
        game_root,
        dependency_mods,
        report,
        index,
        &libraries,
        retrieval_error.as_deref(),
        max_items,
        max_examples,
    );
    let markdown = validation_repair_context_markdown(
        root,
        game_root,
        dependency_mods,
        report,
        index,
        &libraries,
        retrieval_error.as_deref(),
        max_items,
        max_examples,
    );
    if let Some(parent) = json_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if let Some(parent) = markdown_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&json_path, json).map_err(|e| format!("write {}: {e}", json_path.display()))?;
    fs::write(&markdown_path, markdown)
        .map_err(|e| format!("write {}: {e}", markdown_path.display()))?;
    Ok(())
}

pub(crate) fn validation_options_from_args(map: &ArgMap) -> ValidationOptions {
    ValidationOptions {
        strict_code_index: map.flags.contains("strict-code-index")
            || map.flags.contains("final-check")
            || map.flags.contains("require-code-index"),
    }
}

pub(crate) fn should_run_final_checks(map: &ArgMap) -> bool {
    validation_options_from_args(map).strict_code_index
        || has_text_alignment_args(map)
        || map.flags.contains("check-output")
        || map.flags.contains("check-output-text")
}

pub(crate) fn run_post_apply_checks(
    mod_root: &Path,
    map: &ArgMap,
    game_index: Option<&GameIndex>,
    default_text_source: Option<&Path>,
) -> EngineResult<()> {
    if !should_run_final_checks(map) {
        return Ok(());
    }
    let mut reporter =
        validate_mod_with_options(mod_root, game_index, validation_options_from_args(map))?;
    if has_text_alignment_args(map) {
        check_text_alignment_from_validate_args(mod_root, map, &mut reporter)?;
    } else if let Some(input) = default_text_source {
        let tag = value(map, "tag").unwrap_or("TAG");
        let prefix = value(map, "prefix").unwrap_or("mod");
        let expected = expected_texts_from_path(input, value(map, "sheet"), tag, prefix)?;
        for item in text_alignment_report(mod_root, expected)?.missing() {
            reporter.error(format!(
                "text alignment missing user-provided text `{}` from {}",
                item.expected.text, item.expected.source
            ));
        }
    }
    print_reporter(&reporter);
    if reporter.errors.is_empty() {
        Ok(())
    } else {
        Err(EngineError::Analysis(
            "post-apply final checks failed; fix the generated output before claiming completion"
                .to_string(),
        ))
    }
}

fn validation_report_from_args(
    root: &Path,
    map: &ArgMap,
    reporter: &Reporter,
    game_root: Option<&Path>,
    dependency_mods: &[PathBuf],
    game_index: Option<&GameIndex>,
) -> EngineResult<ValidationReport> {
    let baseline = value(map, "baseline")
        .map(normalize_path)
        .transpose()?
        .map(|path| read_validation_baseline(&path))
        .transpose()?;
    let changed_files = validation_changed_files(root, map)?;
    let mut errors = reporter.errors.to_vec();
    let mut warnings = reporter.warnings.to_vec();

    let mut baseline_errors = 0;
    let mut baseline_warnings = 0;
    if let Some((baseline_error_set, baseline_warning_set)) = baseline {
        let before = errors.len();
        errors.retain(|error| !baseline_error_set.contains(error));
        baseline_errors = before - errors.len();
        let before = warnings.len();
        warnings.retain(|warning| !baseline_warning_set.contains(warning));
        baseline_warnings = before - warnings.len();
    }

    if map.flags.contains("changed-only") {
        if changed_files.is_empty() {
            return Err(EngineError::Analysis(
                "--changed-only requires at least one --changed <path>".to_string(),
            ));
        }
        errors.retain(|error| validation_message_mentions_changed(root, error, &changed_files));
        warnings
            .retain(|warning| validation_message_mentions_changed(root, warning, &changed_files));
    }

    let mut effective_reporter = reporter.filtered(errors, warnings);
    if map.flags.contains("project-check") {
        effective_reporter.downgrade_non_blocking();
    }

    Ok(ValidationReport {
        mod_root: root.to_path_buf(),
        game_root: game_root.map(Path::to_path_buf),
        dependency_mods: dependency_mods.to_vec(),
        strict_code_index: validation_options_from_args(map).strict_code_index,
        total_errors: reporter.errors.len(),
        total_warnings: reporter.warnings.len(),
        baseline_errors,
        baseline_warnings,
        changed_files,
        layered_scan: game_index.map(|index| index.layered_scan.clone()),
        effective_reporter,
    })
}

fn validation_changed_files(root: &Path, map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut files = BTreeSet::new();
    for key in ["changed", "changed-file"] {
        for raw in repeated_values(map, key) {
            files.insert(validation_normalize_changed_path(root, raw));
        }
    }
    for raw in repeated_values(map, "changed-list")
        .into_iter()
        .chain(repeated_values(map, "changed-files").into_iter())
    {
        let path = validation_changed_list_path(root, raw)?;
        for item in read_changed_paths_file(&path)? {
            files.insert(validation_normalize_changed_path(root, &item));
        }
    }
    for raw in repeated_values(map, "author-report")
        .into_iter()
        .chain(repeated_values(map, "changed-report").into_iter())
        .chain(repeated_values(map, "author-output").into_iter())
    {
        let path = validation_changed_list_path(root, raw)?;
        for item in production_changed_paths_from_author_report(root, &path)? {
            files.insert(item);
        }
    }
    if !map.flags.contains("ignore-default-author-report")
        && !map.flags.contains("no-default-author-report")
    {
        let default = root
            .join(".hoi4skill")
            .join("author_intent_workflow_author.json");
        if default.exists() {
            for item in production_changed_paths_from_author_report(root, &default)? {
                files.insert(item);
            }
        }
    }
    if map.flags.contains("from-git")
        || map.flags.contains("changed-from-git")
        || map.flags.contains("git")
    {
        let git_root = value(map, "git-root")
            .map(normalize_path)
            .transpose()?
            .unwrap_or_else(|| root.to_path_buf());
        for item in collect_git_changed_paths(&git_root)? {
            files.insert(validation_normalize_changed_path(root, &item));
        }
    }
    Ok(files.into_iter().collect())
}

fn print_reporter(reporter: &Reporter) {
    if !reporter.errors.is_empty() {
        println!("ERRORS:");
        for msg in &reporter.errors {
            println!("  - {msg}");
        }
    }
    if !reporter.warnings.is_empty() {
        println!("WARNINGS:");
        for msg in &reporter.warnings {
            println!("  - {msg}");
        }
    }
    if reporter.errors.is_empty() && reporter.warnings.is_empty() {
        println!("OK: no static issues found.");
    } else if reporter.errors.is_empty() {
        println!("WARN: warnings only; review the list above.");
    } else {
        println!("ERROR: validation failed.");
    }
}
