use crate::*;

pub(crate) fn cmd_prepare_edit_context(args: &[String]) -> Result<(), String> {
    cmd_prepare_edit_context_options(parse_args(args))
}

pub(crate) fn cmd_prepare_edit_context_options(map: crate::args::ArgMap) -> Result<(), String> {
    let input = value(&map, "input").map(normalize_path).transpose()?;
    let direct_text = value(&map, "text");
    if input.is_none() && direct_text.is_none() {
        return Err("prepare-edit-context requires --input <file> or --text <request>".to_string());
    }
    let mod_input = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let sheet = value(&map, "sheet");
    let tree_id = value(&map, "tree-id");
    let max_items = parse_usize_option(&map, "max-items", 80)?;
    let max_sprites = parse_usize_option(&map, "max-sprites", 400)?;
    let max_context_files = parse_usize_option(&map, "max-context-files", 24)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_edited_mod(&map, &mod_input, game_root.is_some())?;
    if game_root.is_none() && !dependency_roots.is_empty() {
        return Err("--mod-path requires --game-root during edit-context preparation".to_string());
    }
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_roots))
        .transpose()?;
    let requested_library = value(&map, "code-library")
        .map(normalize_path)
        .transpose()?;
    let code_mod_roots = code_mod_roots(&map)?;
    if !code_mod_roots.is_empty() {
        let request = value(&map, "request").ok_or_else(|| {
            "--code-mod-path requires --request with the user's literal authorization".to_string()
        })?;
        enforce_mod_code_request(request, &code_mod_roots)?;
    }
    let code_libraries = game_root
        .as_ref()
        .map(|root| {
            ensure_clausewitz_libraries(root, &code_mod_roots, requested_library.as_deref())
        })
        .transpose()?
        .or_else(|| requested_library.map(|path| vec![path]));
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;

    let (input_label, workflow_input) = if let Some(text) = direct_text {
        (
            "<inline --text>".to_string(),
            workflow_input_from_text(text),
        )
    } else {
        let input = input.as_deref().expect("input checked above");
        (
            input.display().to_string(),
            workflow_input_from_path(input, sheet, tag, prefix)?,
        )
    };
    let context = prepare_edit_context_markdown_from_workflow_input(
        &input_label,
        workflow_input,
        &mod_input,
        tag,
        prefix,
        sheet,
        tree_id,
        value(&map, "request"),
        &dependency_roots,
        game_root.as_deref(),
        game_index.as_ref(),
        max_items,
        max_sprites,
        max_context_files,
        code_libraries.as_deref(),
        true,
    )?;
    let output = value(&map, "output");
    write_or_print(&context, output)?;
    write_ai_context_contract_sidecar(
        &context,
        &mod_input,
        value(&map, "context-contract-output"),
        output.is_some() && !map.flags.contains("no-context-contract-sidecar"),
    )?;
    Ok(())
}

pub(crate) fn cmd_ai_repair_prompt(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let edit_context_path = value(&map, "edit-context")
        .or_else(|| value(&map, "context"))
        .map(|path| path.to_string())
        .or_else(|| map.positionals.first().cloned())
        .ok_or_else(|| "ai-repair-prompt requires --edit-context <edit_context.md>".to_string())?;
    let edit_context_path = normalize_path(&edit_context_path)?;
    let edit_context = read_utf8_lossy(&edit_context_path)?;
    let repair_context =
        optional_repair_prompt_input(&map, &["repair-context", "validation-context"])?;
    let failed_patch =
        optional_repair_prompt_input(&map, &["failed-patch", "failed-output", "patch", "diff"])?;
    let max_context_chars = parse_usize_option(&map, "max-context-chars", 80_000)?;
    let max_repair_chars = parse_usize_option(&map, "max-repair-chars", 40_000)?;
    let max_patch_chars = parse_usize_option(&map, "max-patch-chars", 40_000)?;
    let prompt = render_ai_repair_prompt(
        value(&map, "request"),
        &edit_context_path,
        &edit_context,
        repair_context.as_ref(),
        failed_patch.as_ref(),
        max_context_chars,
        max_repair_chars,
        max_patch_chars,
    );
    write_or_print(&prompt, value(&map, "output"))
}

pub(crate) fn cmd_repair_failed_output(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = read_utf8_lossy(&input)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let kind = value(&map, "kind").unwrap_or("auto");
    let source_kind = classify_failed_output_source(&text, kind)?;
    let dependency_roots = repair_failed_output_dependency_roots(&map, &text, source_kind)?;
    let changed_files = repair_failed_output_changed_files(&map);
    let max_items = parse_usize_option(&map, "max-items", 80)?.max(1);
    let context = FailedOutputContext {
        mod_root,
        game_root,
        dependency_roots,
        changed_files,
    };
    let pack = render_repair_failed_output_pack(&input, &text, kind, &context, max_items)?;
    write_or_print(&pack, value(&map, "output"))
}

fn repair_failed_output_changed_files(map: &ArgMap) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["changed", "changed-file"] {
        for value in repeated_values(map, key) {
            let value = value.trim();
            if !value.is_empty() && !out.iter().any(|item| item == value) {
                out.push(value.to_string());
            }
        }
    }
    for key in ["changed-list", "changed-files"] {
        for raw in repeated_values(map, key) {
            let path = if Path::new(raw).is_absolute() {
                PathBuf::from(raw)
            } else if let Some(root) =
                value(map, "mod-root").and_then(|item| normalize_path(item).ok())
            {
                root.join(raw)
            } else {
                PathBuf::from(raw)
            };
            if let Ok(items) = read_changed_paths_file(&path) {
                for item in items {
                    if !item.trim().is_empty() && !out.iter().any(|existing| existing == &item) {
                        out.push(item);
                    }
                }
            }
        }
    }
    out
}

fn repair_failed_output_dependency_roots(
    map: &ArgMap,
    text: &str,
    source_kind: &str,
) -> Result<Vec<PathBuf>, String> {
    match dependency_mod_roots(map) {
        Ok(roots) => Ok(roots),
        Err(err)
            if source_kind == "validation_report"
                && err.starts_with("--auto-mod-paths")
                && validation_report_has_embedded_context(text) =>
        {
            Ok(Vec::new())
        }
        Err(err) => Err(err),
    }
}

pub(crate) fn cmd_ai_repair_bundle(args: &[String]) -> Result<(), String> {
    cmd_ai_repair_bundle_options(parse_args(args))
}

pub(crate) fn cmd_ai_repair_bundle_options(map: crate::args::ArgMap) -> Result<(), String> {
    let mod_root = map
        .positionals
        .first()
        .cloned()
        .or_else(|| map.values.get("mod-root").cloned())
        .ok_or_else(|| "ai-repair-bundle requires <mod-root> or --mod-root".to_string())?;
    let mod_root = normalize_path(&mod_root)?;
    let game_root = repair_bundle_game_root(&map)?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("repair_bundle"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let edit_context = ensure_repair_bundle_edit_context(&map, &mod_root, &game_root, &output_dir)?;
    let validation_path = output_dir.join("validation.json");
    let repair_context_path = output_dir.join("ai_repair_context.json");
    let failed_output_path = output_dir.join("failed_output.md");
    let error_log_report_path = output_dir.join("error_log_report.json");
    let logic_audit_path = output_dir.join("logic_audit.json");
    let loc_audit_path = output_dir.join("loc_audit.json");
    let gfx_audit_path = output_dir.join("gfx_audit.json");
    let boundary_path = output_dir.join("boundary.json");
    let repair_prompt_path = output_dir.join("repair_prompt.md");
    let manifest_path = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| output_dir.join("repair_bundle.json"));
    let max_items = parse_usize_option(&map, "max-items", 80)?.max(1);

    let mut validate_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        validation_path.display().to_string(),
    ];
    push_common_repair_bundle_validation_args(&mut validate_args, &map);
    let validation_result = cmd_validate(&validate_args);
    let validation_ok = match validation_result {
        Ok(()) => true,
        Err(err) if err == "validation failed" => false,
        Err(err) => return Err(err),
    };
    let mut repair_findings = !validation_ok;

    let mut repair_context_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--max-items".to_string(),
        max_items.to_string(),
        "--output".to_string(),
        repair_context_path.display().to_string(),
    ];
    push_common_repair_bundle_validation_args(&mut repair_context_args, &map);
    cmd_validate_repair_context(&repair_context_args)?;

    let has_error_log = value(&map, "error-log")
        .or_else(|| value(&map, "error-log-report"))
        .is_some();
    let has_boundary = value(&map, "package")
        .or_else(|| value(&map, "boundary-package"))
        .is_some();
    let has_logic_audit = map.flags.contains("logic-audit") || map.flags.contains("logic");
    let has_loc_audit = map.flags.contains("loc-audit") || map.flags.contains("localisation-audit");
    let has_gfx_audit = map.flags.contains("gfx-audit") || map.flags.contains("asset-audit");
    let validation_failed_output_path =
        if has_error_log || has_boundary || has_logic_audit || has_loc_audit || has_gfx_audit {
            output_dir.join("validation_failed_output.md")
        } else {
            failed_output_path.clone()
        };
    let mut validation_failed_args = vec![
        "--input".to_string(),
        validation_path.display().to_string(),
        "--kind".to_string(),
        "validation-report".to_string(),
        "--max-items".to_string(),
        max_items.to_string(),
        "--output".to_string(),
        validation_failed_output_path.display().to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
    ];
    push_common_repair_bundle_validation_args(&mut validation_failed_args, &map);
    cmd_repair_failed_output(&validation_failed_args)?;
    let mut failed_output_packs = vec![validation_failed_output_path.clone()];
    let mut optional_artifacts = Vec::new();
    if let Some(package) = value(&map, "package").or_else(|| value(&map, "boundary-package")) {
        let mut boundary_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.to_string(),
            "--strict-names".to_string(),
            "--fail-on-violation".to_string(),
            "--output".to_string(),
            boundary_path.display().to_string(),
        ];
        push_repair_bundle_boundary_args(&mut boundary_args, &map);
        let boundary_result = cmd_check_work_package_boundary(&boundary_args);
        match boundary_result {
            Ok(()) => {}
            Err(err) if err.contains("work-package boundary gate failed") => {
                repair_findings = true;
            }
            Err(err) => return Err(err),
        }
        let boundary_failed_output_path = output_dir.join("boundary_failed_output.md");
        let mut boundary_failed_args = vec![
            "--input".to_string(),
            boundary_path.display().to_string(),
            "--kind".to_string(),
            "boundary-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            boundary_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut boundary_failed_args, &map);
        cmd_repair_failed_output(&boundary_failed_args)?;
        optional_artifacts.push(("boundary_report", boundary_path.display().to_string()));
        optional_artifacts.push((
            "boundary_failed_output_pack",
            boundary_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(boundary_failed_output_path);
    }
    if let Some(error_log_report) = value(&map, "error-log-report") {
        let error_log_report = normalize_path(error_log_report)?;
        let error_log_failed_output_path = output_dir.join("error_log_failed_output.md");
        let mut error_log_failed_args = vec![
            "--input".to_string(),
            error_log_report.display().to_string(),
            "--kind".to_string(),
            "error-log-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            error_log_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut error_log_failed_args, &map);
        cmd_repair_failed_output(&error_log_failed_args)?;
        let error_log_text = read_utf8_lossy(&error_log_report)?;
        if !json_i64_field_is_zero(&error_log_text, "diagnostics_effective") {
            repair_findings = true;
        }
        optional_artifacts.push(("error_log_report", error_log_report.display().to_string()));
        optional_artifacts.push((
            "error_log_failed_output_pack",
            error_log_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(error_log_failed_output_path);
    } else if let Some(error_log) = value(&map, "error-log") {
        let error_log = normalize_path(error_log)?;
        let mut analyze_args = vec![
            "--input".to_string(),
            error_log.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            error_log_report_path.display().to_string(),
        ];
        push_repair_bundle_error_log_args(&mut analyze_args, &map);
        cmd_analyze_error_log(&analyze_args)?;
        let error_log_text = read_utf8_lossy(&error_log_report_path)?;
        if !json_i64_field_is_zero(&error_log_text, "diagnostics_effective") {
            repair_findings = true;
        }
        let error_log_failed_output_path = output_dir.join("error_log_failed_output.md");
        let mut error_log_failed_args = vec![
            "--input".to_string(),
            error_log_report_path.display().to_string(),
            "--kind".to_string(),
            "error-log-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            error_log_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut error_log_failed_args, &map);
        cmd_repair_failed_output(&error_log_failed_args)?;
        optional_artifacts.push((
            "error_log_report",
            error_log_report_path.display().to_string(),
        ));
        optional_artifacts.push((
            "error_log_failed_output_pack",
            error_log_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(error_log_failed_output_path);
    }
    if has_logic_audit {
        let mut logic_audit_args = vec![
            mod_root.display().to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            logic_audit_path.display().to_string(),
        ];
        push_repair_bundle_logic_audit_args(&mut logic_audit_args, &map);
        cmd_logic_audit(&logic_audit_args)?;
        let logic_audit_text = read_utf8_lossy(&logic_audit_path)?;
        if !json_i64_field_is_zero(&logic_audit_text, "issue_count") {
            repair_findings = true;
        }
        let logic_failed_output_path = output_dir.join("logic_audit_failed_output.md");
        let mut logic_failed_args = vec![
            "--input".to_string(),
            logic_audit_path.display().to_string(),
            "--kind".to_string(),
            "logic-audit-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            logic_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut logic_failed_args, &map);
        cmd_repair_failed_output(&logic_failed_args)?;
        optional_artifacts.push(("logic_audit_report", logic_audit_path.display().to_string()));
        optional_artifacts.push((
            "logic_audit_failed_output_pack",
            logic_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(logic_failed_output_path);
    }
    if has_loc_audit {
        let mut loc_audit_args = vec![
            mod_root.display().to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            loc_audit_path.display().to_string(),
        ];
        push_repair_bundle_changed_args(&mut loc_audit_args, &map);
        cmd_loc_audit(&loc_audit_args)?;
        let loc_audit_text = read_utf8_lossy(&loc_audit_path)?;
        if !loc_audit_report_is_clean(&loc_audit_text) {
            repair_findings = true;
        }
        let loc_failed_output_path = output_dir.join("loc_audit_failed_output.md");
        let mut loc_failed_args = vec![
            "--input".to_string(),
            loc_audit_path.display().to_string(),
            "--kind".to_string(),
            "loc-audit-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            loc_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut loc_failed_args, &map);
        cmd_repair_failed_output(&loc_failed_args)?;
        optional_artifacts.push(("loc_audit_report", loc_audit_path.display().to_string()));
        optional_artifacts.push((
            "loc_audit_failed_output_pack",
            loc_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(loc_failed_output_path);
    }
    if has_gfx_audit {
        let mut gfx_audit_args = vec![
            mod_root.display().to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            gfx_audit_path.display().to_string(),
        ];
        push_repair_bundle_changed_args(&mut gfx_audit_args, &map);
        cmd_gfx_audit(&gfx_audit_args)?;
        let gfx_audit_text = read_utf8_lossy(&gfx_audit_path)?;
        if !gfx_audit_report_is_clean(&gfx_audit_text) {
            repair_findings = true;
        }
        let gfx_failed_output_path = output_dir.join("gfx_audit_failed_output.md");
        let mut gfx_failed_args = vec![
            "--input".to_string(),
            gfx_audit_path.display().to_string(),
            "--kind".to_string(),
            "gfx-audit-report".to_string(),
            "--max-items".to_string(),
            max_items.to_string(),
            "--output".to_string(),
            gfx_failed_output_path.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
        ];
        push_common_repair_bundle_validation_args(&mut gfx_failed_args, &map);
        cmd_repair_failed_output(&gfx_failed_args)?;
        optional_artifacts.push(("gfx_audit_report", gfx_audit_path.display().to_string()));
        optional_artifacts.push((
            "gfx_audit_failed_output_pack",
            gfx_failed_output_path.display().to_string(),
        ));
        failed_output_packs.push(gfx_failed_output_path);
    }
    if failed_output_packs.len() > 1 {
        combine_failed_output_packs(&failed_output_packs, &failed_output_path)?;
    }

    let mut repair_prompt_args = vec![
        "--edit-context".to_string(),
        edit_context.display().to_string(),
        "--repair-context".to_string(),
        repair_context_path.display().to_string(),
        "--failed-patch".to_string(),
        failed_output_path.display().to_string(),
        "--output".to_string(),
        repair_prompt_path.display().to_string(),
    ];
    if let Some(request) = value(&map, "request") {
        repair_prompt_args.push("--request".to_string());
        repair_prompt_args.push(request.to_string());
    }
    cmd_ai_repair_prompt(&repair_prompt_args)?;

    let mut artifacts = vec![
        ("validation_report", validation_path.display().to_string()),
        (
            "validation_repair_context",
            repair_context_path.display().to_string(),
        ),
        (
            "failed_output_pack",
            failed_output_path.display().to_string(),
        ),
        ("ai_repair_prompt", repair_prompt_path.display().to_string()),
    ];
    artifacts.extend(optional_artifacts);
    let artifacts_json = artifacts
        .iter()
        .map(|(name, path)| {
            format!(
                "{{\"name\": {}, \"path\": {}}}",
                json_str(name),
                json_str(path)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let dependency_args = repair_bundle_dependency_command_args(&map)?;
    let changed_files_for_commands = repair_failed_output_changed_files(&map);
    let changed_args = failed_output_changed_command_args(&changed_files_for_commands);
    let mut next_commands = vec![
        format!("open {}", command_path_arg(&repair_prompt_path)),
        format!(
            "hoi4skill validate {} --game-root {}{}{} --strict-code-index",
            command_path_arg(&mod_root),
            command_path_arg(&game_root),
            dependency_args,
            changed_args
        ),
    ];
    if has_logic_audit {
        next_commands.push(format!(
            "hoi4skill logic-audit {}{} --output {}",
            command_path_arg(&mod_root),
            changed_args,
            command_path_arg(&logic_audit_path)
        ));
    }
    if has_loc_audit {
        next_commands.push(format!(
            "hoi4skill loc-audit {}{} --output {}",
            command_path_arg(&mod_root),
            changed_args,
            command_path_arg(&loc_audit_path)
        ));
    }
    if has_gfx_audit {
        next_commands.push(format!(
            "hoi4skill gfx-audit {}{} --output {}",
            command_path_arg(&mod_root),
            changed_args,
            command_path_arg(&gfx_audit_path)
        ));
    }
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": {},\n  \"validation_ok\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"edit_context\": {},\n  \"output_dir\": {},\n  \"artifacts\": [{}],\n  \"next_commands\": {}\n}}\n",
        if repair_findings {
            json_str("repair_prompt_ready")
        } else {
            json_str("validation_clean")
        },
        json_bool(validation_ok),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&edit_context.display().to_string()),
        json_str(&output_dir.display().to_string()),
        artifacts_json,
        json_array(&next_commands)
    );
    write_or_print(&manifest, Some(&manifest_path.display().to_string()))
}

fn repair_bundle_game_root(map: &ArgMap) -> Result<PathBuf, String> {
    if let Some(path) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) {
        return normalize_path(path).map_err(String::from);
    }
    detect_selected_hoi4_path(&[]).ok_or_else(|| {
        "ai-repair-bundle requires --game-root <Hearts of Iron IV> because detect-hoi4-path found no valid selected path".to_string()
    })
}

fn ensure_repair_bundle_edit_context(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    output_dir: &Path,
) -> Result<PathBuf, String> {
    if let Some(existing) = value(map, "edit-context").or_else(|| value(map, "context")) {
        return normalize_path(existing).map_err(String::from);
    }
    let input = value(map, "input")
        .or_else(|| value(map, "copy"))
        .ok_or_else(|| {
            "ai-repair-bundle requires --edit-context <edit_context.md> or --input <request file> --tag <TAG> --prefix <prefix>".to_string()
        })?;
    let input = normalize_path(input)?;
    let tag = value(map, "tag")
        .ok_or_else(|| "ai-repair-bundle auto edit-context requires --tag <TAG>".to_string())?;
    let prefix = value(map, "prefix").ok_or_else(|| {
        "ai-repair-bundle auto edit-context requires --prefix <prefix>".to_string()
    })?;
    let dependency_roots = dependency_mod_roots(map)?;
    let game_index = build_game_index_with_mod_paths(game_root, &dependency_roots)?;
    let max_items = parse_usize_option(map, "max-items", 80)?;
    let max_sprites = parse_usize_option(map, "max-sprites", 400)?;
    let max_context_files = parse_usize_option(map, "max-context-files", 24)?;
    let requested_library = value(map, "code-library").map(normalize_path).transpose()?;
    let code_mod_roots = code_mod_roots(map)?;
    if !code_mod_roots.is_empty() {
        let request = value(map, "request").ok_or_else(|| {
            "--code-mod-path requires --request with the user's literal authorization".to_string()
        })?;
        enforce_mod_code_request(request, &code_mod_roots)?;
    }
    let code_libraries =
        ensure_clausewitz_libraries(game_root, &code_mod_roots, requested_library.as_deref())?;
    enforce_tag_request_contract(map, tag, Some(&game_index))?;
    let mut workflow_input = workflow_input_from_path(&input, value(map, "sheet"), tag, prefix)?;
    append_explicit_request(&mut workflow_input, value(map, "request"));
    let context = prepare_edit_context_markdown_from_workflow_input(
        &input.display().to_string(),
        workflow_input,
        mod_root,
        tag,
        prefix,
        value(map, "sheet"),
        value(map, "tree-id"),
        None,
        &dependency_roots,
        Some(game_root),
        Some(&game_index),
        max_items,
        max_sprites,
        max_context_files,
        Some(&code_libraries),
        false,
    )?;
    let edit_context = output_dir.join("edit_context.md");
    write_or_print(&context, Some(&edit_context.display().to_string()))?;
    write_ai_context_contract_sidecar(&context, mod_root, None, true)?;
    Ok(edit_context)
}

fn push_common_repair_bundle_validation_args(args: &mut Vec<String>, map: &ArgMap) {
    for key in [
        "mod-path",
        "dependency-mod",
        "dependency-mod-path",
        "launcher-dir",
        "changed",
        "changed-file",
        "changed-list",
        "changed-files",
        "baseline",
        "text-source",
        "expect-title",
    ] {
        for item in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(item.to_string());
        }
    }
    for flag in [
        "changed-only",
        "check-output",
        "check-output-text",
        "auto-mod-paths",
        "resolve-dependencies",
        "no-code-examples",
    ] {
        if map.flags.contains(flag) {
            args.push(format!("--{flag}"));
        }
    }
    if let Some(request) = value(map, "request") {
        args.push("--request".to_string());
        args.push(request.to_string());
    }
}

fn repair_bundle_dependency_command_args(map: &ArgMap) -> Result<String, String> {
    Ok(dependency_command_args_from_roots(&dependency_mod_roots(
        map,
    )?))
}

fn push_repair_bundle_error_log_args(args: &mut Vec<String>, map: &ArgMap) {
    for key in ["baseline", "changed", "changed-file"] {
        for item in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(item.to_string());
        }
    }
    if map.flags.contains("changed-only") {
        args.push("--changed-only".to_string());
    }
}

fn push_repair_bundle_boundary_args(args: &mut Vec<String>, map: &ArgMap) {
    let mut has_changed = false;
    for key in ["changed", "changed-file"] {
        for item in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(item.to_string());
            has_changed = true;
        }
    }
    if map.flags.contains("from-git") || map.flags.contains("changed-from-git") {
        args.push("--from-git".to_string());
        has_changed = true;
    }
    if !has_changed {
        args.push("--from-git".to_string());
    }
}

fn push_repair_bundle_logic_audit_args(args: &mut Vec<String>, map: &ArgMap) {
    push_repair_bundle_changed_args(args, map);
}

fn push_repair_bundle_changed_args(args: &mut Vec<String>, map: &ArgMap) {
    for key in ["changed", "changed-file"] {
        for item in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(item.to_string());
        }
    }
    if map.flags.contains("changed-only") {
        args.push("--changed-only".to_string());
    }
}

fn combine_failed_output_packs(paths: &[PathBuf], output: &Path) -> Result<(), String> {
    let mut out = String::new();
    out.push_str("# HOI4 Combined Failed Output Pack\n\n");
    out.push_str("- schema: `hoi4skill.combined_failed_output_pack.v1`\n");
    out.push_str(&format!("- source_count: `{}`\n", paths.len()));
    out.push_str("\n## Sources\n\n");
    for path in paths {
        out.push_str(&format!("- `{}`\n", path.display()));
    }
    out.push_str("\n## Packs\n\n");
    for (idx, path) in paths.iter().enumerate() {
        out.push_str(&format!("### {}. `{}`\n\n", idx + 1, path.display()));
        let text = read_utf8_lossy(path)?;
        out.push_str(&markdown_fence("markdown", &text));
    }
    write_or_print(&out, Some(&output.display().to_string()))
}

fn optional_repair_prompt_input(
    map: &ArgMap,
    keys: &[&str],
) -> Result<Option<(PathBuf, String)>, String> {
    for key in keys {
        if let Some(path) = value(map, key) {
            let path = normalize_path(path)?;
            let text = read_utf8_lossy(&path)?;
            return Ok(Some((path, text)));
        }
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub(crate) fn prepare_edit_context_markdown(
    input: &Path,
    mod_input: &Path,
    tag: &str,
    prefix: &str,
    sheet: Option<&str>,
    tree_id: Option<&str>,
    explicit_request: Option<&str>,
    dependency_roots: &[PathBuf],
    game_root: Option<&Path>,
    game_index: Option<&GameIndex>,
    max_items: usize,
    max_sprites: usize,
    max_context_files: usize,
    code_libraries: Option<&[PathBuf]>,
) -> Result<String, String> {
    let workflow_input = workflow_input_from_path(input, sheet, tag, prefix)?;
    prepare_edit_context_markdown_from_workflow_input(
        &input.display().to_string(),
        workflow_input,
        mod_input,
        tag,
        prefix,
        sheet,
        tree_id,
        explicit_request,
        dependency_roots,
        game_root,
        game_index,
        max_items,
        max_sprites,
        max_context_files,
        code_libraries,
        true,
    )
    .map_err(String::from)
}
