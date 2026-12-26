use super::*;

pub(crate) fn cmd_large_mod_gui_pattern_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mut roots = repeated_values(&map, "mod-root")
        .into_iter()
        .chain(repeated_values(&map, "style-mod"))
        .chain(map.positionals.iter().map(String::as_str))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    roots.sort();
    roots.dedup();
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "large-mod-gui-pattern-audit requires --mod-root <path>".to_string(),
        ));
    }
    let reports = roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let ok = (!map.flags.contains("require-gui-patterns") || aggregate.required_patterns_ready())
        && (!map.flags.contains("require-decision-gui") || aggregate.has_decision_attached_gui)
        && (!map.flags.contains("require-standalone-gui") || aggregate.has_standalone_gui)
        && (!map.flags.contains("require-mount-points") || aggregate.has_mount_points)
        && (!map.flags.contains("require-scripted-effects") || aggregate.has_scripted_effects)
        && (!map.flags.contains("require-tdr-map-gui") || aggregate.has_tdr_map_gui);
    let report = large_mod_gui_pattern_audit_json(&reports, &aggregate, ok);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "large-mod-gui-pattern-audit did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_gui_authoring_pack(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let mut style_roots = repeated_values(&map, "style-mod")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if style_roots.is_empty() {
        style_roots.push(mod_root.clone());
    }
    style_roots.sort();
    style_roots.dedup();

    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_authoring"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;

    let request = large_mod_gui_authoring_request_text(&map)?;
    let gui_kind = value(&map, "gui-kind")
        .or_else(|| value(&map, "kind"))
        .unwrap_or("decision_attached");
    let reports = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let style_ok =
        !map.flags.contains("require-style-patterns") || aggregate.required_patterns_ready();

    let pattern_audit = output_dir.join("gui_pattern_audit.json");
    let intent_template = output_dir.join("gui_intent_template.md");
    let contract = output_dir.join("gui_ai_contract.md");
    fs::write(
        &pattern_audit,
        large_mod_gui_pattern_audit_json(&reports, &aggregate, style_ok),
    )
    .map_err(|e| format!("write {}: {e}", pattern_audit.display()))?;
    fs::write(
        &intent_template,
        large_mod_gui_authoring_intent_template(&mod_root, &style_roots, gui_kind, &request),
    )
    .map_err(|e| format!("write {}: {e}", intent_template.display()))?;
    fs::write(
        &contract,
        large_mod_gui_authoring_contract_markdown(gui_kind, &aggregate),
    )
    .map_err(|e| format!("write {}: {e}", contract.display()))?;

    let manifest = large_mod_gui_authoring_pack_json(
        &mod_root,
        &style_roots,
        &output_dir,
        &pattern_audit,
        &intent_template,
        &contract,
        gui_kind,
        &request,
        &aggregate,
        style_ok,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("gui_authoring_pack.json")
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))?;
    if map.flags.contains("require-passed") && !style_ok {
        return Err(EngineError::Analysis(
            "large-mod-gui-authoring-pack did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_style_template(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mut roots = repeated_values(&map, "parent-mod")
        .into_iter()
        .chain(repeated_values(&map, "style-mod"))
        .chain(repeated_values(&map, "mod-root"))
        .chain(map.positionals.iter().map(String::as_str))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    roots.sort();
    roots.dedup();
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "gui-style-template requires --parent-mod <path>".to_string(),
        ));
    }
    let gui_kind = value(&map, "gui-kind")
        .or_else(|| value(&map, "kind"))
        .unwrap_or("all");
    let reports = roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let tokens = collect_gui_style_template_tokens(&reports)?;
    let markdown = gui_style_template_markdown(&reports, &aggregate, &tokens, gui_kind);
    let mut artifacts = Vec::new();
    let mut markdown_output = None;
    if let Some(output_dir) = value(&map, "output-dir") {
        let output_dir = normalize_path(output_dir)?;
        fs::create_dir_all(&output_dir)
            .map_err(|e| format!("create {}: {e}", output_dir.display()))?;
        let markdown_path = output_dir.join("gui_style_template.md");
        let audit_path = output_dir.join("gui_pattern_audit.json");
        let style_tokens_path = output_dir.join("style_tokens.json");
        let control_examples_path = output_dir.join("control_examples.json");
        let mount_examples_path = output_dir.join("mount_examples.json");
        let resource_index_path = output_dir.join("resource_index.json");
        let visual_template_examples_path = output_dir.join("visual_template_examples.json");
        let package_manifest_path = output_dir.join("gui_style_template_package.json");
        fs::write(&markdown_path, &markdown)
            .map_err(|e| format!("write {}: {e}", markdown_path.display()))?;
        fs::write(
            &audit_path,
            large_mod_gui_pattern_audit_json(
                &reports,
                &aggregate,
                aggregate.required_patterns_ready(),
            ),
        )
        .map_err(|e| format!("write {}: {e}", audit_path.display()))?;
        fs::write(
            &style_tokens_path,
            gui_style_template_package_style_tokens_json(&roots, &tokens),
        )
        .map_err(|e| format!("write {}: {e}", style_tokens_path.display()))?;
        fs::write(
            &control_examples_path,
            gui_style_template_package_control_examples_json(&roots, &tokens),
        )
        .map_err(|e| format!("write {}: {e}", control_examples_path.display()))?;
        fs::write(
            &mount_examples_path,
            gui_style_template_package_mount_examples_json(&roots, &reports),
        )
        .map_err(|e| format!("write {}: {e}", mount_examples_path.display()))?;
        fs::write(
            &resource_index_path,
            gui_style_template_package_resource_index_json(&roots, &tokens),
        )
        .map_err(|e| format!("write {}: {e}", resource_index_path.display()))?;
        fs::write(
            &visual_template_examples_path,
            gui_style_template_package_visual_template_examples_json(&roots, &tokens),
        )
        .map_err(|e| format!("write {}: {e}", visual_template_examples_path.display()))?;
        fs::write(
            &package_manifest_path,
            gui_request_style_template_package_manifest_json(
                &roots,
                &style_tokens_path,
                &control_examples_path,
                &mount_examples_path,
                &resource_index_path,
                Some(&visual_template_examples_path),
            ),
        )
        .map_err(|e| format!("write {}: {e}", package_manifest_path.display()))?;
        artifacts.push(markdown_path.display().to_string());
        artifacts.push(audit_path.display().to_string());
        artifacts.push(package_manifest_path.display().to_string());
        artifacts.push(style_tokens_path.display().to_string());
        artifacts.push(control_examples_path.display().to_string());
        artifacts.push(mount_examples_path.display().to_string());
        artifacts.push(resource_index_path.display().to_string());
        artifacts.push(visual_template_examples_path.display().to_string());
        markdown_output = Some(markdown_path);
    }
    let ok = gui_style_template_ready_for_kind(&aggregate, gui_kind);
    let json = gui_style_template_json(
        &roots,
        &reports,
        &aggregate,
        &tokens,
        gui_kind,
        ok,
        markdown_output.as_deref(),
        &artifacts,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-style-template did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_style_package_validate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let manifest = value(&map, "input")
        .or_else(|| value(&map, "style-template-package"))
        .or_else(|| value(&map, "package"))
        .ok_or_else(|| {
            "gui-style-package-validate requires --input <gui_style_template_package.json>"
                .to_string()
        })?;
    let manifest = normalize_path(manifest)?;
    let validation = read_gui_style_template_package(&manifest);
    let ok = validation.is_ok();
    let report = gui_style_package_validate_report_json(
        &manifest,
        validation.as_ref().ok(),
        stage_error(&validation).as_deref(),
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-style-package-validate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_style_reuse_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let (report, ok) = if let Some(path) = value(&map, "style-template-package")
        .or_else(|| value(&map, "gui-style-template-package"))
        .or_else(|| value(&map, "style-package"))
        .or_else(|| value(&map, "input"))
    {
        let manifest = normalize_path(path)?;
        gui_style_reuse_gate_report_for_package(&manifest, None, None)?
    } else if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "workflow"))
        .or_else(|| value(&map, "report"))
    {
        let workflow_report = normalize_path(path)?;
        let workflow_dir = workflow_report
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        gui_style_reuse_gate_report_for_workflow(&workflow_report, &workflow_dir)?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        let workflow_dir = normalize_path(dir)?;
        gui_style_reuse_gate_report_for_workflow(
            &workflow_dir.join("gui_request_workflow.json"),
            &workflow_dir,
        )?
    } else {
        return Err(
            EngineError::Analysis("gui-style-reuse-gate requires --style-template-package <package> or --workflow-report/--workflow-dir"
                .to_string()),
        );
    };
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-style-reuse-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_kind_template_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_report = if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "workflow"))
        .or_else(|| value(&map, "report"))
    {
        Some(normalize_path(path)?)
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        Some(normalize_path(dir)?.join("gui_request_workflow.json"))
    } else {
        None
    };
    let workflow_text = workflow_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?
        .unwrap_or_default();
    let workflow_dir = workflow_report
        .as_ref()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let gui_kind = value(&map, "gui-kind")
        .map(str::to_string)
        .or_else(|| status_json_string_field(&workflow_text, "gui_kind"))
        .unwrap_or_else(|| "standalone".to_string());
    let style_template = value(&map, "style-template")
        .or_else(|| value(&map, "gui-style-template"))
        .map(normalize_path)
        .transpose()?;
    let style_template_package = value(&map, "style-template-package")
        .or_else(|| value(&map, "gui-style-template-package"))
        .or_else(|| value(&map, "style-package"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            workflow_dir.as_ref().map(|dir| {
                dir.join("gui_style_template_package")
                    .join("gui_style_template_package.json")
            })
        });
    let report = gui_kind_template_gate_report_json(
        &gui_kind,
        style_template.as_deref(),
        style_template_package.as_deref(),
        workflow_report.as_deref(),
    );
    let ready = status_json_top_level_bool_field_has_value(&report, "kind_template_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-kind-template-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_mount_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let mut style_roots = repeated_values(&map, "style-mod")
        .into_iter()
        .chain(repeated_values(&map, "parent-mod"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    style_roots.sort();
    style_roots.dedup();
    let gui_kind = value(&map, "gui-kind")
        .or_else(|| value(&map, "kind"))
        .unwrap_or("auto")
        .to_string();
    let decision_category = value(&map, "decision-category").map(str::to_string);
    let map_window = value(&map, "map-window").map(str::to_string);
    let scope = gui_mount_audit_scope_from_args(&map)?;
    let strict_index = if map.flags.contains("strict-code-index") {
        let Some(game_root) = value(&map, "game-root").or_else(|| value(&map, "hoi4-path")) else {
            return Err(EngineError::Analysis(
                "gui-mount-audit --strict-code-index requires --game-root <HOI4 root>".to_string(),
            ));
        };
        let game_root = normalize_path(game_root)?;
        let code_index_roots = gui_request_workflow_code_index_roots(&mod_root, &style_roots);
        Some(build_gui_request_game_index_with_mod_paths(
            &game_root,
            &code_index_roots,
        )?)
    } else {
        None
    };
    let report = gui_mount_audit_report(
        &mod_root,
        &style_roots,
        &gui_kind,
        decision_category.as_deref(),
        map_window.as_deref(),
        strict_index.as_ref(),
        &scope,
    )?;
    write_or_print(&gui_mount_audit_report_json(&report), value(&map, "output"))?;
    if map.flags.contains("require-passed") && !report.ok {
        return Err(EngineError::Analysis(
            "gui-mount-audit did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_validate_gui_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = try_read_utf8_lossy(&input)?;
    let intent = parse_gui_intent_fields(&text);
    let mut style_roots = repeated_values(&map, "style-mod")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(mod_root) = value(&map, "mod-root") {
        let mod_root = normalize_path(mod_root)?;
        if style_roots.is_empty() {
            style_roots.push(mod_root);
        }
    }
    style_roots.sort();
    style_roots.dedup();
    let reports = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let validation = validate_gui_intent_fields(&intent, &text, &aggregate);
    let report = gui_intent_validation_json(&input, &intent, &validation, &reports, &aggregate);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !validation.ok {
        return Err(EngineError::Analysis(
            "validate-gui-intent did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_apply_gui_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = try_read_utf8_lossy(&input)?;
    let intent = parse_gui_intent_fields(&text);
    let style_roots = apply_gui_intent_style_roots(&map, &mod_root)?;
    let reports = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let mut validation = validate_gui_intent_fields(&intent, &text, &aggregate);
    let style_template_path = value(&map, "style-template");
    let style_template = load_or_learn_gui_style_runtime_template(style_template_path, &reports)?;
    let style_source = gui_style_runtime_source(&map, style_template_path, style_template.as_ref());
    let strict_style_template = strict_indexed_gui_style_runtime_template(
        &map,
        &mod_root,
        &style_roots,
        style_template.as_ref(),
    )?;
    let plan_style_template = strict_style_template.as_ref().or(style_template.as_ref());
    let plan = build_gui_intent_write_plan(&mod_root, &intent, plan_style_template)?;
    let execute = map.flags.contains("execute");
    let force = map.flags.contains("force");
    let evidence = apply_gui_intent_evidence_contract(&map, &input, &intent)?;
    enforce_gui_apply_execute_final_check(&map, execute, &mut validation);
    enforce_gui_apply_required_evidence(&evidence, execute, &mut validation);
    enforce_gui_apply_prewrite_style_token_evidence(
        &style_source,
        style_template.as_ref(),
        execute,
        &mut validation,
    );
    enforce_gui_apply_prewrite_control_type_evidence(
        style_template.as_ref(),
        execute,
        &intent,
        &mut validation,
    );
    enforce_gui_apply_prewrite_code_index(
        &map,
        &mod_root,
        &style_roots,
        execute,
        &intent,
        &plan,
        &mut validation,
    )?;
    let mut write_error = None;
    let mut rollback = None;
    let mut target_write_allowed = execute && validation.ok && !map.flags.contains("final-check");
    let mut output_audit = if target_write_allowed {
        rollback = Some(capture_gui_write_rollback(&plan)?);
        if let Err(error) = apply_gui_intent_write_plan(&plan, force) {
            write_error = Some(error.to_string());
        }
        Some(run_apply_gui_intent_output_audit(
            &map,
            &mod_root,
            &style_roots,
            style_template.as_ref(),
            &intent,
            &plan
                .files
                .iter()
                .map(|file| file.relative_path.clone())
                .collect::<Vec<_>>(),
        )?)
    } else {
        None
    };
    let final_check = if validation.ok && execute && map.flags.contains("final-check") {
        let staging_root = prepare_gui_intent_staging_root(&mod_root, &intent)?;
        let staging_plan = retarget_gui_intent_write_plan(&plan, &staging_root);
        if let Err(error) = apply_gui_intent_write_plan(&staging_plan, true) {
            write_error = Some(format!("preflight_stage_write_failed:{error}"));
            None
        } else {
            let preflight_style_roots =
                gui_request_workflow_code_index_roots(&mod_root, &style_roots);
            output_audit = Some(run_apply_gui_intent_output_audit(
                &map,
                &staging_root,
                &preflight_style_roots,
                style_template.as_ref(),
                &intent,
                &staging_plan
                    .files
                    .iter()
                    .map(|file| file.relative_path.clone())
                    .collect::<Vec<_>>(),
            )?);
            let preflight_check = run_apply_gui_intent_final_checks(
                &map,
                &staging_root,
                &input,
                &intent,
                &staging_plan,
                output_audit.as_ref(),
                execute,
                write_error.as_deref(),
                &preflight_style_roots,
            )?;
            if output_audit.as_ref().is_some_and(|audit| audit.ok)
                && preflight_check.as_ref().is_none_or(|check| check.ok)
            {
                target_write_allowed = true;
            }
            preflight_check
        }
    } else if validation.ok {
        run_apply_gui_intent_final_checks(
            &map,
            &mod_root,
            &input,
            &intent,
            &plan,
            output_audit.as_ref(),
            execute,
            write_error.as_deref(),
            &style_roots,
        )?
    } else {
        None
    };
    let audit_ok = output_audit.as_ref().is_none_or(|audit| audit.ok);
    let final_check_ok = final_check.as_ref().is_none_or(|check| check.ok);
    if target_write_allowed
        && execute
        && validation.ok
        && write_error.is_none()
        && rollback.is_none()
    {
        rollback = Some(capture_gui_write_rollback(&plan)?);
        if let Err(error) = apply_gui_intent_write_plan(&plan, force) {
            write_error = Some(error.to_string());
        }
    }
    let ok = validation.ok && (!execute || write_error.is_none()) && audit_ok && final_check_ok;
    let rollback_report = if execute && validation.ok && write_error.is_none() && !ok {
        rollback.as_ref().map(restore_gui_write_rollback)
    } else {
        None
    };
    let report = apply_gui_intent_report_json(
        &input,
        &mod_root,
        &intent,
        &validation,
        &plan,
        &style_source,
        style_template.as_ref(),
        output_audit.as_ref(),
        final_check.as_ref(),
        &evidence,
        rollback_report.as_ref(),
        execute,
        ok,
        write_error.as_deref(),
    );
    write_or_print(&report, value(&map, "output"))?;
    if (map.flags.contains("require-passed") || execute) && !ok {
        return Err(EngineError::Analysis(
            "apply-gui-intent did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn apply_gui_intent_evidence_contract(
    map: &ArgMap,
    input: &Path,
    intent: &GuiIntentFields,
) -> EngineResult<ApplyGuiIntentEvidenceContract> {
    let explicit_ai_context_contract = value(map, "ai-context-contract")
        .or_else(|| value(map, "context-contract"))
        .or_else(|| value(map, "gui-ai-context-contract"))
        .map(normalize_path)
        .transpose()?;
    let default_ai_context_contract = input
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("gui_ai_context_contract.json");
    let ai_context_contract = explicit_ai_context_contract.or_else(|| {
        if default_ai_context_contract.is_file() {
            Some(default_ai_context_contract)
        } else {
            None
        }
    });
    let (ai_context_contract_report_available, ai_context_contract_ready) =
        if let Some(path) = ai_context_contract.as_ref() {
            if path.is_file() {
                let text = try_read_utf8_lossy(path)?;
                (true, gui_ai_context_contract_ready(&text))
            } else {
                (false, false)
            }
        } else {
            (false, false)
        };

    let explicit_user_text_source = value(map, "text-source")
        .or_else(|| value(map, "source-file"))
        .or_else(|| value(map, "user-text-source"));
    let user_text_source_explicit = explicit_user_text_source.is_some();
    let user_text_source = explicit_user_text_source
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| input.to_path_buf());
    let user_text_source_exists = user_text_source.is_file();
    let expected_visible_text_count = gui_intent_expected_visible_texts(intent).len();
    let user_text_source_ready = user_text_source_exists && expected_visible_text_count > 0;

    Ok(ApplyGuiIntentEvidenceContract {
        ai_context_contract,
        ai_context_contract_report_available,
        ai_context_contract_ready,
        require_ai_context_contract: map.flags.contains("require-ai-context-contract")
            || map.flags.contains("require-ai-context"),
        user_text_source,
        user_text_source_explicit,
        user_text_source_exists,
        user_text_source_ready,
        require_user_text_source: map.flags.contains("require-user-text-source"),
        expected_visible_text_count,
    })
}

pub(super) fn strict_indexed_gui_style_runtime_template(
    map: &ArgMap,
    mod_root: &Path,
    style_roots: &[PathBuf],
    style_template: Option<&GuiStyleRuntimeTemplate>,
) -> EngineResult<Option<GuiStyleRuntimeTemplate>> {
    let Some(template) = style_template else {
        return Ok(None);
    };
    let Some(game_root) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) else {
        return Ok(None);
    };
    let game_root = normalize_path(game_root)?;
    if !game_root.is_dir() {
        return Ok(None);
    }
    let code_index_roots = gui_request_workflow_code_index_roots(mod_root, style_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(&game_root, &code_index_roots)?;
    Ok(Some(template.filtered_to_indexed_sprites(&code_index)))
}

pub(super) fn enforce_gui_apply_execute_final_check(
    map: &ArgMap,
    execute: bool,
    validation: &mut GuiIntentValidation,
) {
    if execute && !map.flags.contains("final-check") {
        validation.ok = false;
        validation
            .blockers
            .push("execute_requires_final_check".to_string());
        validation.questions.push(
            "Rerun with --final-check --game-root <HOI4 root> so GUI/GFX/text/strict-code-index gates run before any generated GUI files are accepted."
                .to_string(),
        );
        validation.blockers.sort();
        validation.blockers.dedup();
        validation.questions.sort();
        validation.questions.dedup();
    }
}

pub(super) fn enforce_gui_apply_prewrite_code_index(
    map: &ArgMap,
    mod_root: &Path,
    style_roots: &[PathBuf],
    execute: bool,
    intent: &GuiIntentFields,
    plan: &GuiIntentWritePlan,
    validation: &mut GuiIntentValidation,
) -> EngineResult<()> {
    if !execute || !map.flags.contains("final-check") {
        return Ok(());
    }
    let Some(game_root) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) else {
        push_gui_validation_blocker(
            validation,
            "final_check_requires_game_root_for_strict_code_index",
            "Provide --game-root <HOI4 root> before executing GUI writes; unchecked GUI output is not allowed.",
        );
        return Ok(());
    };
    let game_root = normalize_path(game_root)?;
    if !game_root.is_dir() {
        push_gui_validation_blocker(
            validation,
            &format!("game_root_does_not_exist:{}", game_root.display()),
            "Provide an existing Hearts of Iron IV game root before executing GUI writes.",
        );
        return Ok(());
    }
    let code_index_roots = gui_request_workflow_code_index_roots(mod_root, style_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(&game_root, &code_index_roots)?;
    if let Some(category) = intent.decision_category.as_deref() {
        if !gui_intent_value_missing(Some(category))
            && !code_index.decision_categories.contains(category)
        {
            push_gui_validation_blocker(
                validation,
                &format!("unknown_decision_category_mount:{category}"),
                &format!(
                    "Decision category `{category}` is not indexed in game/root/target/style mods. Choose an existing category before writing GUI files."
                ),
            );
        }
    }
    let style_reports = code_index_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let style_tokens = collect_gui_style_template_tokens(&style_reports)?;
    if let Some(parent) = intent.parent_window_token.as_deref() {
        if !gui_intent_value_missing(Some(parent))
            && !style_tokens
                .parent_window_tokens
                .iter()
                .any(|token| token == parent)
        {
            push_gui_validation_blocker(
                validation,
                &format!("unknown_parent_window_token_mount:{parent}"),
                &format!(
                    "Parent window token `{parent}` is not indexed in target/style mods. Choose an existing parent_window_token before writing GUI files."
                ),
            );
        }
    }
    if let Some(window) = intent.map_window.as_deref() {
        if !gui_intent_value_missing(Some(window))
            && !style_tokens
                .window_names
                .iter()
                .any(|known| known == window)
        {
            push_gui_validation_blocker(
                validation,
                &format!("unknown_map_window_mount:{window}"),
                &format!(
                    "Map/interface window `{window}` is not indexed in target/style mods. Choose an existing interface window before writing GUI files."
                ),
            );
        }
    }
    enforce_gui_apply_prewrite_scripted_effect_ids(intent, &code_index, validation);
    enforce_gui_apply_prewrite_sprite_refs(plan, &code_index, validation);
    Ok(())
}

pub(super) fn run_apply_gui_intent_output_audit(
    map: &ArgMap,
    mod_root: &Path,
    style_roots: &[PathBuf],
    style_template: Option<&GuiStyleRuntimeTemplate>,
    intent: &GuiIntentFields,
    changed_files: &[String],
) -> EngineResult<GuiOutputAudit> {
    let expected = gui_output_expected_from_intent(intent);
    let Some(game_root) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) else {
        return gui_output_audit_for_paths_with_style(
            mod_root,
            changed_files,
            style_template,
            Some(&expected),
        );
    };
    let game_root = normalize_path(game_root)?;
    if !game_root.is_dir() {
        return gui_output_audit_for_paths_with_style(
            mod_root,
            changed_files,
            style_template,
            Some(&expected),
        );
    }
    let code_index_roots = gui_request_workflow_code_index_roots(mod_root, style_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(&game_root, &code_index_roots)?;
    gui_output_audit_for_paths_with_index(
        mod_root,
        changed_files,
        Some(&code_index),
        style_template,
        Some(&expected),
    )
}

pub(crate) fn cmd_gui_request_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-request-workflow requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_request_workflow"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let stage_trace = output_dir.join("gui_workflow_stage_trace.json");
    let stage_start = Instant::now();
    let mut completed_stages = Vec::new();
    write_gui_workflow_stage_trace(&stage_trace, "start", &completed_stages, stage_start, None)?;
    let request = gui_request_workflow_text(&map)?;
    completed_stages.push("request_text".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "style_roots",
        &completed_stages,
        stage_start,
        None,
    )?;
    let style_roots = apply_gui_intent_style_roots(&map, &mod_root)?;
    completed_stages.push("style_roots".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "code_index",
        &completed_stages,
        stage_start,
        None,
    )?;
    let code_index_roots = gui_request_workflow_code_index_roots(&mod_root, &style_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(&game_root, &code_index_roots)?;
    completed_stages.push("code_index".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "gui_pattern_profiles",
        &completed_stages,
        stage_start,
        None,
    )?;
    let reports = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    completed_stages.push("gui_pattern_profiles".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "style_tokens",
        &completed_stages,
        stage_start,
        None,
    )?;
    let aggregate = LargeModGuiPatternAggregate::from_reports(&reports);
    let style_tokens = collect_gui_style_template_tokens(&reports)?;
    completed_stages.push("style_tokens".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "compile_intent",
        &completed_stages,
        stage_start,
        None,
    )?;
    let compiled =
        compile_gui_request_to_intent(&map, &request, &aggregate, &code_index, &style_tokens);
    completed_stages.push("compile_intent".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "write_inputs",
        &completed_stages,
        stage_start,
        None,
    )?;
    completed_stages.push("write_inputs".to_string());
    let request_path = output_dir.join("user_request.txt");
    fs::write(&request_path, &request)
        .map_err(|e| format!("write {}: {e}", request_path.display()))?;
    let intent_path = output_dir.join("gui_intent.md");
    let apply_report = output_dir.join("apply_gui_intent.json");
    let mount_audit = output_dir.join("gui_mount_audit.json");
    let mount_catalog = output_dir.join("gui_mount_catalog.json");
    let ai_context_contract = output_dir.join("gui_ai_context_contract.json");
    let related_code_context = output_dir.join("gui_related_code_context.json");
    let visual_smoke_plan = output_dir.join("gui_visual_smoke_plan.json");
    let game_smoke_plan = output_dir.join("gui_game_smoke_plan.json");
    let runtime_launch_plan = output_dir.join("gui_runtime_launch_plan.json");
    let runtime_open_plan = output_dir.join("gui_runtime_open_plan.json");
    let runtime_runner = output_dir.join("gui_runtime_runner.json");
    let runtime_collect_plan = output_dir.join("gui_runtime_evidence_collect_plan.json");
    let runtime_evidence_contract = output_dir.join("gui_runtime_evidence_contract.json");
    let workflow_report_path = output_dir.join("gui_request_workflow.json");
    let syntax_safety_gate = output_dir.join("gui_syntax_safety_gate.json");
    let style_reuse_gate = output_dir.join("gui_style_reuse_gate.json");
    let kind_template_gate = output_dir.join("gui_kind_template_gate.json");
    let resource_resolution_gate = output_dir.join("gui_resource_resolution_gate.json");
    let text_alignment_gate = output_dir.join("gui_text_alignment_gate.json");
    let blocked_context_gate = output_dir.join("gui_blocked_context_gate.json");
    let unknown_blockers_gate = output_dir.join("gui_unknown_blockers_gate.json");
    let goal_gate = output_dir.join("gui_goal_gate.json");
    let runtime_text_fit_matrix = output_dir.join("gui_runtime_text_fit_matrix.json");
    let style_template_package_dir = output_dir.join("gui_style_template_package");
    write_gui_workflow_stage_trace(
        &stage_trace,
        "style_template_package",
        &completed_stages,
        stage_start,
        None,
    )?;
    let style_template_package = resolve_gui_request_style_template_package(
        &map,
        &style_template_package_dir,
        &style_roots,
        &reports,
        &style_tokens,
    )?;
    completed_stages.push("style_template_package".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "apply_gui_intent",
        &completed_stages,
        stage_start,
        None,
    )?;
    let mut apply_error = None;
    if compiled.ok {
        fs::write(&intent_path, &compiled.intent_markdown)
            .map_err(|e| format!("write {}: {e}", intent_path.display()))?;
        write_gui_request_ai_context_contract(
            &ai_context_contract,
            &mod_root,
            &game_root,
            &style_roots,
            &request_path,
            &intent_path,
            &apply_report,
            &mount_catalog,
            &related_code_context,
            &compiled,
            Some("apply-gui-intent final-check pending"),
            false,
        )?;
        let mut apply_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--input".to_string(),
            intent_path.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--text-source".to_string(),
            request_path.display().to_string(),
            "--require-user-text-source".to_string(),
            "--ai-context-contract".to_string(),
            ai_context_contract.display().to_string(),
            "--require-ai-context-contract".to_string(),
            "--execute".to_string(),
            "--final-check".to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            apply_report.display().to_string(),
        ];
        for style_mod in repeated_values(&map, "style-mod") {
            apply_args.push("--style-mod".to_string());
            apply_args.push(style_mod.to_string());
        }
        apply_args.push("--style-template".to_string());
        apply_args.push(style_template_package.style_tokens.display().to_string());
        if map.flags.contains("force") {
            apply_args.push("--force".to_string());
        }
        if let Some(error_log) = value(&map, "error-log").or_else(|| value(&map, "error-log-input"))
        {
            apply_args.push("--error-log".to_string());
            apply_args.push(error_log.to_string());
        }
        if let Some(baseline) = value(&map, "error-log-baseline") {
            apply_args.push("--error-log-baseline".to_string());
            apply_args.push(baseline.to_string());
        }
        if let Some(timeout) = value(&map, "final-check-timeout-seconds")
            .or_else(|| value(&map, "strict-timeout-seconds"))
        {
            apply_args.push("--final-check-timeout-seconds".to_string());
            apply_args.push(timeout.to_string());
        }
        if let Err(error) = cmd_apply_gui_intent(&apply_args) {
            apply_error = Some(String::from(error));
        }
    }
    completed_stages.push("apply_gui_intent".to_string());
    let apply_ok = apply_error.is_none()
        && compiled.ok
        && try_read_utf8_lossy(&apply_report)
            .ok()
            .is_some_and(|text| status_json_bool_field_has_value(&text, "ok", true));
    let mut mount_audit_error = None;
    write_gui_workflow_stage_trace(
        &stage_trace,
        "mount_audit",
        &completed_stages,
        stage_start,
        Some(if apply_ok {
            "apply_passed"
        } else {
            "apply_not_ready"
        }),
    )?;
    if apply_ok {
        let mut mount_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--gui-kind".to_string(),
            value(&map, "gui-kind")
                .or_else(|| value(&map, "kind"))
                .map(str::to_string)
                .unwrap_or_else(|| infer_gui_kind_from_request(&request)),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--strict-code-index".to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            mount_audit.display().to_string(),
            "--apply-report".to_string(),
            apply_report.display().to_string(),
        ];
        for style_mod in repeated_values(&map, "style-mod") {
            mount_args.push("--style-mod".to_string());
            mount_args.push(style_mod.to_string());
        }
        if let Some(category) = value(&map, "decision-category") {
            mount_args.push("--decision-category".to_string());
            mount_args.push(category.to_string());
        }
        if let Some(window) = value(&map, "map-window") {
            mount_args.push("--map-window".to_string());
            mount_args.push(window.to_string());
        }
        if let Err(error) = cmd_gui_mount_audit(&mount_args) {
            mount_audit_error = Some(String::from(error));
        }
        completed_stages.push("mount_audit".to_string());
    }
    let mount_audit_ok = apply_ok
        && mount_audit.is_file()
        && try_read_utf8_lossy(&mount_audit)
            .ok()
            .is_some_and(|text| status_json_bool_field_has_value(&text, "ok", true));
    let ok = compiled.ok && apply_ok && mount_audit_ok;
    write_gui_workflow_stage_trace(
        &stage_trace,
        "sidecars",
        &completed_stages,
        stage_start,
        None,
    )?;
    write_gui_request_mount_catalog(
        &mount_catalog,
        &mod_root,
        &game_root,
        &style_roots,
        &reports,
        &style_tokens,
        &code_index,
    )?;
    write_gui_request_ai_context_contract(
        &ai_context_contract,
        &mod_root,
        &game_root,
        &style_roots,
        &request_path,
        &intent_path,
        &apply_report,
        &mount_catalog,
        &related_code_context,
        &compiled,
        apply_error.as_deref(),
        ok,
    )?;
    write_gui_request_related_code_context(
        &related_code_context,
        &request,
        &compiled,
        &code_index,
        &style_tokens,
        &apply_report,
        apply_error.as_deref(),
    )?;
    fs::write(
        &visual_smoke_plan,
        gui_request_visual_smoke_plan_json(&mod_root, &game_root, &apply_report, ok),
    )
    .map_err(|e| format!("write {}: {e}", visual_smoke_plan.display()))?;
    fs::write(
        &game_smoke_plan,
        gui_request_game_smoke_plan_json(
            &mod_root,
            &game_root,
            &apply_report,
            &visual_smoke_plan,
            ok,
        ),
    )
    .map_err(|e| format!("write {}: {e}", game_smoke_plan.display()))?;
    let launch_window_name = try_read_utf8_lossy(&apply_report)
        .ok()
        .and_then(|text| status_json_string_field(&text, "window_name"));
    let runtime_gui_kind = gui_request_workflow_report_gui_kind_from_compiled(&compiled, &request);
    fs::write(
        &runtime_launch_plan,
        gui_runtime_launch_plan_json(
            &mod_root,
            &game_root,
            Some(&apply_report),
            launch_window_name.as_deref(),
        ),
    )
    .map_err(|e| format!("write {}: {e}", runtime_launch_plan.display()))?;
    fs::write(
        &runtime_runner,
        gui_runtime_runner_report_json(
            &mod_root,
            &game_root,
            None,
            Some(&apply_report),
            Some(&runtime_launch_plan),
            &user_documents_hoi4_error_log_path(),
            &output_dir.join("gui_runtime_error_baseline.log"),
            None,
            launch_window_name.as_deref(),
            &[],
            false,
            false,
        )?,
    )
    .map_err(|e| format!("write {}: {e}", runtime_runner.display()))?;
    fs::write(
        &runtime_open_plan,
        gui_runtime_open_plan_json(
            &mod_root,
            Some(&apply_report),
            Some(&runtime_launch_plan),
            Some(runtime_gui_kind.as_str()),
            value(&map, "country-tag").or_else(|| value(&map, "tag")),
            launch_window_name.as_deref(),
            value(&map, "parent-window-token")
                .or_else(|| value(&map, "parent-window"))
                .or_else(|| value(&map, "parent-token")),
            value(&map, "map-window"),
            value(&map, "decision-category")
                .or_else(|| value(&map, "decision-category-id"))
                .or_else(|| value(&map, "category")),
            value(&map, "decision-id").or_else(|| value(&map, "decision")),
            value(&map, "open-flag"),
            value(&map, "open-effect"),
            value(&map, "click-target").or_else(|| value(&map, "target-widget")),
            &repeated_values(&map, "expect-log-token")
                .into_iter()
                .chain(repeated_values(&map, "expect-state-token"))
                .map(str::to_string)
                .collect::<Vec<_>>(),
            map.flags.contains("require-country"),
            runtime_gui_kind == "decision_attached"
                || map.flags.contains("require-decision-route")
                || map.flags.contains("require-decision-gui")
                || value(&map, "decision-category").is_some(),
            map.flags.contains("require-decision-id") || value(&map, "decision-id").is_some(),
            true,
            Some(&code_index),
        )?,
    )
    .map_err(|e| format!("write {}: {e}", runtime_open_plan.display()))?;
    fs::write(
        &runtime_collect_plan,
        gui_runtime_evidence_collect_plan_json(
            &mod_root,
            &game_root,
            &apply_report,
            &runtime_launch_plan,
            &runtime_open_plan,
            &runtime_runner,
            Some(&style_template_package.manifest),
            launch_window_name.as_deref(),
        ),
    )
    .map_err(|e| format!("write {}: {e}", runtime_collect_plan.display()))?;
    fs::write(
        &runtime_evidence_contract,
        gui_runtime_evidence_contract_json(
            &mod_root,
            Some(&apply_report),
            Some(&runtime_launch_plan),
            Some(&runtime_open_plan),
            Some(&runtime_runner),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
            false,
        )?,
    )
    .map_err(|e| format!("write {}: {e}", runtime_evidence_contract.display()))?;
    let report = gui_request_workflow_report_json(
        &mod_root,
        &game_root,
        &style_roots,
        &request,
        &compiled,
        &intent_path,
        &apply_report,
        &mount_audit,
        &mount_catalog,
        &ai_context_contract,
        &related_code_context,
        &visual_smoke_plan,
        &game_smoke_plan,
        &runtime_launch_plan,
        &runtime_open_plan,
        &runtime_runner,
        &runtime_collect_plan,
        &runtime_evidence_contract,
        &syntax_safety_gate,
        &style_reuse_gate,
        &kind_template_gate,
        &resource_resolution_gate,
        &text_alignment_gate,
        &blocked_context_gate,
        &unknown_blockers_gate,
        &goal_gate,
        &runtime_text_fit_matrix,
        &stage_trace,
        &style_template_package,
        apply_error.as_deref(),
        mount_audit_error.as_deref(),
        ok,
    );
    fs::write(&workflow_report_path, &report)
        .map_err(|e| format!("write {}: {e}", workflow_report_path.display()))?;
    let (syntax_safety_report, _) =
        gui_syntax_safety_gate_report_for_workflow(&workflow_report_path, Some(&output_dir))?;
    fs::write(&syntax_safety_gate, syntax_safety_report)
        .map_err(|e| format!("write {}: {e}", syntax_safety_gate.display()))?;
    let (style_reuse_report, _) =
        gui_style_reuse_gate_report_for_workflow(&workflow_report_path, &output_dir)?;
    fs::write(&style_reuse_gate, style_reuse_report)
        .map_err(|e| format!("write {}: {e}", style_reuse_gate.display()))?;
    let kind_template_report = gui_kind_template_gate_report_json(
        &gui_request_workflow_report_gui_kind(&report, &request),
        None,
        Some(&style_template_package.manifest),
        Some(&workflow_report_path),
    );
    fs::write(&kind_template_gate, kind_template_report)
        .map_err(|e| format!("write {}: {e}", kind_template_gate.display()))?;
    let (resource_resolution_report, _) =
        gui_resource_resolution_gate_report_for_workflow(&workflow_report_path, &output_dir)?;
    fs::write(&resource_resolution_gate, resource_resolution_report)
        .map_err(|e| format!("write {}: {e}", resource_resolution_gate.display()))?;
    let (text_alignment_report, _) =
        gui_text_alignment_gate_report_for_workflow(&workflow_report_path, &output_dir)?;
    fs::write(&text_alignment_gate, text_alignment_report)
        .map_err(|e| format!("write {}: {e}", text_alignment_gate.display()))?;
    let (blocked_context_report, _) =
        gui_blocked_context_gate_report_for_workflow(&workflow_report_path, &output_dir)?;
    fs::write(&blocked_context_gate, blocked_context_report)
        .map_err(|e| format!("write {}: {e}", blocked_context_gate.display()))?;
    let unknown_blockers_report = gui_unknown_blockers_gate_report_json(
        Some(&workflow_report_path),
        Some(&apply_report),
        Some(&mount_audit),
        None,
    );
    fs::write(&unknown_blockers_gate, unknown_blockers_report)
        .map_err(|e| format!("write {}: {e}", unknown_blockers_gate.display()))?;
    let (goal_gate_report, _) =
        gui_goal_gate_report_for_workflow(&workflow_report_path, &output_dir, false)?;
    fs::write(&goal_gate, goal_gate_report)
        .map_err(|e| format!("write {}: {e}", goal_gate.display()))?;
    completed_stages.push("gates".to_string());
    write_gui_workflow_stage_trace(
        &stage_trace,
        "complete",
        &completed_stages,
        stage_start,
        Some(if ok {
            "workflow_passed"
        } else {
            "workflow_blocked"
        }),
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-request-workflow did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_one_shot_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-one-shot-gate requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let style_mods = gui_one_shot_style_mods(&map);
    if style_mods.is_empty() {
        return Err(EngineError::Analysis(
            "gui-one-shot-gate requires --style-mod/--parent-mod <parent mod style source>"
                .to_string(),
        ));
    }
    let probe_cleanup_requested = map.flags.contains("probe-cleanup")
        || map.flags.contains("cleanup-probe")
        || map.flags.contains("clean-probe")
        || map.flags.contains("cleanup-generated-probe");
    let probe_cleanup_snapshot = if probe_cleanup_requested {
        Some(gui_one_shot_probe_cleanup_snapshot(&map, &mod_root)?)
    } else {
        None
    };
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_request_workflow"));
    let workflow_report = output_dir.join("gui_request_workflow.json");
    let mut workflow_args = gui_one_shot_workflow_args(
        &map,
        &mod_root,
        &game_root,
        &output_dir,
        &workflow_report,
        &style_mods,
    )?;
    let workflow_error = run_gui_one_shot_workflow(&map, &workflow_args)
        .err()
        .map(String::from);
    workflow_args.clear();
    let require_generated = map.flags.contains("require-generated")
        || map.flags.contains("fail-on-blocked")
        || map.flags.contains("no-safe-blocked");
    let require_playable = map.flags.contains("require-playable")
        || map.flags.contains("require-runtime-evidence")
        || map.flags.contains("require-playable-ready");
    let delivery_requirements = gui_one_shot_delivery_requirements(&map, &output_dir)?;
    let goal_gate_path = output_dir.join("gui_goal_gate.json");
    let (goal_report, _goal_ok) = if workflow_error.is_none() && workflow_report.is_file() {
        let (goal_report, goal_ok) =
            gui_goal_gate_report_for_workflow(&workflow_report, &output_dir, require_generated)?;
        fs::write(&goal_gate_path, &goal_report)
            .map_err(|e| format!("write {}: {e}", goal_gate_path.display()))?;
        (goal_report, goal_ok)
    } else {
        (String::new(), false)
    };
    let repair_context = output_dir.join("gui_repair_context.json");
    let repair_context_markdown = output_dir.join("gui_repair_context.md");
    let repair_report = if workflow_report.is_file() {
        let report = gui_repair_loop_report_json(
            &workflow_report,
            &output_dir,
            Some(&goal_gate_path),
            None,
            None,
        )?;
        fs::write(&repair_context, &report)
            .map_err(|e| format!("write {}: {e}", repair_context.display()))?;
        fs::write(&repair_context_markdown, gui_repair_loop_markdown(&report))
            .map_err(|e| format!("write {}: {e}", repair_context_markdown.display()))?;
        report
    } else {
        String::new()
    };
    let report_output = gui_one_shot_report_output(&map, &output_dir);
    gui_one_shot_write_runtime_evidence_runbook(
        &output_dir,
        &mod_root,
        &game_root,
        &delivery_requirements,
    )?;
    gui_one_shot_write_runtime_automation_pack(&output_dir, &mod_root, &game_root)?;
    let preliminary_delivery_requirements = GuiOneShotDeliveryRequirements {
        require_playable: false,
        require_open_plan: false,
        require_text_fit_matrix: false,
        runtime_one_shot: delivery_requirements.runtime_one_shot.clone(),
        runtime_repair_context: delivery_requirements.runtime_repair_context.clone(),
    };
    let report = gui_one_shot_gate_report_json(
        &mod_root,
        &game_root,
        &output_dir,
        &report_output,
        &workflow_report,
        workflow_error.as_deref(),
        &goal_report,
        &repair_context,
        &repair_context_markdown,
        &repair_report,
        require_generated,
        &preliminary_delivery_requirements,
    );
    write_or_print(&report, Some(&report_output.display().to_string()))?;
    gui_one_shot_write_delivery_report(
        &output_dir,
        &report_output,
        &goal_gate_path,
        &repair_context,
        require_generated,
        &delivery_requirements,
    )?;
    let report = gui_one_shot_gate_report_json(
        &mod_root,
        &game_root,
        &output_dir,
        &report_output,
        &workflow_report,
        workflow_error.as_deref(),
        &goal_report,
        &repair_context,
        &repair_context_markdown,
        &repair_report,
        require_generated,
        &delivery_requirements,
    );
    write_or_print(&report, Some(&report_output.display().to_string()))?;
    let probe_cleanup_ok = if let Some(snapshot) = probe_cleanup_snapshot.as_ref() {
        let cleanup_report = gui_one_shot_apply_probe_cleanup(&output_dir, snapshot)?;
        let cleanup_output = output_dir.join("gui_probe_cleanup.json");
        fs::write(&cleanup_output, &cleanup_report)
            .map_err(|e| format!("write {}: {e}", cleanup_output.display()))?;
        status_json_top_level_bool_field_has_value(&cleanup_report, "ok", true)
    } else {
        true
    };
    let report = gui_one_shot_gate_report_json(
        &mod_root,
        &game_root,
        &output_dir,
        &report_output,
        &workflow_report,
        workflow_error.as_deref(),
        &goal_report,
        &repair_context,
        &repair_context_markdown,
        &repair_report,
        require_generated,
        &delivery_requirements,
    );
    write_or_print(&report, Some(&report_output.display().to_string()))?;
    let ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-one-shot-gate did not pass".to_string(),
        ));
    }
    if map.flags.contains("require-passed") && !probe_cleanup_ok {
        return Err(EngineError::Analysis(
            "gui-one-shot-gate probe cleanup did not pass".to_string(),
        ));
    }
    let objective_audit = gui_objective_audit_report_for_paths(
        &output_dir,
        Some(&report_output),
        Some(&workflow_report),
        Some(&goal_gate_path),
        require_generated,
        require_playable,
    )?;
    let objective_audit_output = output_dir.join("gui_objective_audit.json");
    fs::write(&objective_audit_output, &objective_audit)
        .map_err(|e| format!("write {}: {e}", objective_audit_output.display()))?;
    Ok(())
}

pub(crate) fn cmd_gui_objective_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_dir = value(&map, "workflow-dir")
        .or_else(|| value(&map, "output-dir"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from("."));
    let one_shot = value(&map, "one-shot")
        .or_else(|| value(&map, "gui-one-shot"))
        .or_else(|| value(&map, "input"))
        .or_else(|| value(&map, "report"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            let path = workflow_dir.join("gui_one_shot_gate.json");
            if path.is_file() {
                Some(path)
            } else {
                None
            }
        });
    let workflow_report = value(&map, "workflow-report")
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            let path = workflow_dir.join("gui_request_workflow.json");
            if path.is_file() {
                Some(path)
            } else {
                None
            }
        });
    let goal_gate = value(&map, "goal-gate")
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            let path = workflow_dir.join("gui_goal_gate.json");
            if path.is_file() {
                Some(path)
            } else {
                None
            }
        });
    let require_generated = map.flags.contains("require-generated")
        || map.flags.contains("fail-on-blocked")
        || map.flags.contains("no-safe-blocked");
    let require_playable = map.flags.contains("require-playable");
    let report = gui_objective_audit_report_for_paths(
        &workflow_dir,
        one_shot.as_deref(),
        workflow_report.as_deref(),
        goal_gate.as_deref(),
        require_generated,
        require_playable,
    )?;
    write_or_print(&report, value(&map, "output"))?;
    let ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-objective-audit did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn gui_one_shot_probe_cleanup_snapshot(
    map: &ArgMap,
    mod_root: &Path,
) -> EngineResult<GuiOneShotProbeCleanupSnapshot> {
    let Some(raw_prefix) = value(map, "prefix") else {
        return Err(EngineError::Analysis(
            "gui-one-shot-gate --probe-cleanup requires an explicit --prefix".to_string(),
        ));
    };
    let prefix = sanitize_file_stem(raw_prefix);
    let scripted_gui_id = format!("{prefix}_gui");
    let window_name = format!("{prefix}_window");
    let candidates = [
        format!("common/scripted_guis/{scripted_gui_id}.txt"),
        format!("common/scripted_effects/{scripted_gui_id}.txt"),
        format!("interface/{window_name}.gui"),
        format!("localisation/simp_chinese/{prefix}_gui_l_simp_chinese.yml"),
        format!("common/decisions/categories/{prefix}_gui_mount.txt"),
    ];
    let mut items = Vec::new();
    for relative_path in candidates {
        let path = mod_root.join(slash_path_to_native(&relative_path));
        let previous_bytes = if path.exists() {
            Some(
                fs::read(&path)
                    .map_err(|e| format!("read {} before probe cleanup: {e}", path.display()))?,
            )
        } else {
            None
        };
        items.push(GuiOneShotProbeCleanupItem {
            relative_path,
            path,
            previous_bytes,
        });
    }
    let staging_root = mod_root
        .join(".hoi4skill")
        .join("gui_staging")
        .join(&scripted_gui_id);
    Ok(GuiOneShotProbeCleanupSnapshot {
        prefix,
        staging_root_existed_before: staging_root.exists(),
        staging_root,
        items,
    })
}

pub(super) fn gui_one_shot_delivery_requirements(
    map: &ArgMap,
    output_dir: &Path,
) -> EngineResult<GuiOneShotDeliveryRequirements> {
    let require_playable = map.flags.contains("require-playable")
        || map.flags.contains("require-runtime-evidence")
        || map.flags.contains("require-game-smoke");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_text_fit_matrix = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix")
        || map.flags.contains("require-text-fit-reports");
    let runtime_dir = value(map, "runtime-dir")
        .or_else(|| value(map, "runtime-output-dir"))
        .map(normalize_path)
        .transpose()?;
    let runtime_one_shot = if let Some(path) = value(map, "runtime-one-shot")
        .or_else(|| value(map, "runtime-one-shot-report"))
        .or_else(|| value(map, "gui-runtime-one-shot"))
    {
        Some(normalize_path(path)?)
    } else {
        runtime_dir
            .as_ref()
            .map(|dir| dir.join("gui_runtime_one_shot_gate.json"))
    };
    let runtime_repair_context = value(map, "runtime-repair-context")
        .or_else(|| value(map, "gui-runtime-repair-context"))
        .map(PathBuf::from)
        .or_else(|| {
            runtime_dir
                .as_ref()
                .map(|dir| dir.join("gui_runtime_repair_context.json"))
        })
        .unwrap_or_else(|| output_dir.join("gui_runtime_repair_context.json"));
    Ok(GuiOneShotDeliveryRequirements {
        require_playable,
        require_open_plan,
        require_text_fit_matrix,
        runtime_one_shot,
        runtime_repair_context,
    })
}

pub(crate) fn cmd_gui_runtime_evidence_runbook(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "gui-runtime-evidence-runbook requires --game-root <HOI4 root>".to_string()
        })?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let output_dir = value(&map, "workflow-dir")
        .or_else(|| value(&map, "output-dir"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_request_workflow"));
    let requirements = gui_one_shot_delivery_requirements(&map, &output_dir)?;
    let report =
        gui_runtime_evidence_runbook_json(&output_dir, &mod_root, &game_root, &requirements);
    let output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| output_dir.join("gui_runtime_evidence_runbook.json"));
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, report).map_err(|e| format!("write {}: {e}", output.display()))?;
    if (map.flags.contains("require-passed")
        || map.flags.contains("require-runtime-inputs")
        || map.flags.contains("require-command-chain"))
        && !status_json_top_level_bool_field_has_value(
            &try_read_utf8_lossy(&output).unwrap_or_default(),
            "runtime_command_chain_ready",
            true,
        )
    {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-runbook command chain is not ready".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_automation_pack(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "gui-runtime-automation-pack requires --game-root <HOI4 root>".to_string()
        })?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let workflow_dir = value(&map, "workflow-dir")
        .or_else(|| value(&map, "output-dir"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_request_workflow"));
    let runtime_output_dir = value(&map, "runtime-output-dir")
        .or_else(|| value(&map, "runtime-dir"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| workflow_dir.join("gui_runtime_evidence"));
    let output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_runtime_automation_pack.json"));
    let script_output = value(&map, "script-output")
        .or_else(|| value(&map, "ps1-output"))
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_runtime_automation_pack.ps1"));
    let evidence_input = value(&map, "evidence-input")
        .or_else(|| value(&map, "runtime-evidence-input"))
        .or_else(|| value(&map, "input"))
        .map(normalize_path)
        .transpose()?;
    let evidence_input_text = evidence_input
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()
        .unwrap_or(None);
    let input_baseline = evidence_input_text
        .as_deref()
        .and_then(|text| top_level_json_string_field(text, "baseline"))
        .map(PathBuf::from);
    let input_screenshot = evidence_input_text
        .as_deref()
        .and_then(|text| top_level_json_string_field(text, "screenshot"))
        .map(PathBuf::from);
    let input_click_evidence = evidence_input_text
        .as_deref()
        .and_then(|text| top_level_json_string_field(text, "click_evidence"));
    let baseline = value(&map, "baseline")
        .map(PathBuf::from)
        .or(input_baseline);
    let screenshot = value(&map, "screenshot")
        .map(PathBuf::from)
        .or(input_screenshot);
    let click_evidence = value(&map, "click-evidence")
        .map(str::to_string)
        .or(input_click_evidence);
    let evidence_input_template = value(&map, "evidence-input-template")
        .or_else(|| value(&map, "template-output"))
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_runtime_evidence_input.json"));
    let (report, script, evidence_template) = gui_runtime_automation_pack_artifacts(
        &workflow_dir,
        &mod_root,
        &game_root,
        &runtime_output_dir,
        &script_output,
        &evidence_input_template,
        evidence_input.as_deref(),
        baseline.as_deref(),
        screenshot.as_deref(),
        click_evidence.as_deref(),
    );
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if let Some(parent) = script_output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if let Some(parent) = evidence_input_template.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, &report).map_err(|e| format!("write {}: {e}", output.display()))?;
    fs::write(&script_output, script)
        .map_err(|e| format!("write {}: {e}", script_output.display()))?;
    fs::write(&evidence_input_template, evidence_template)
        .map_err(|e| format!("write {}: {e}", evidence_input_template.display()))?;
    if map.flags.contains("require-passed")
        && !status_json_top_level_bool_field_has_value(&report, "automation_ready", true)
    {
        return Err(EngineError::Analysis(
            "gui-runtime-automation-pack did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn run_gui_one_shot_workflow(
    map: &ArgMap,
    workflow_args: &[String],
) -> EngineResult<()> {
    let Some(seconds) =
        value(map, "timeout-seconds").or_else(|| value(map, "workflow-timeout-seconds"))
    else {
        return cmd_gui_request_workflow(workflow_args);
    };
    let seconds = seconds
        .parse::<u64>()
        .map_err(|_| format!("invalid --timeout-seconds value `{seconds}`"))?;
    if seconds == 0 {
        return Err(EngineError::Analysis(
            "--timeout-seconds must be greater than 0".to_string(),
        ));
    }
    run_hoi4skill_subcommand_with_timeout(
        "gui-request-workflow",
        workflow_args,
        Duration::from_secs(seconds),
    )
}

pub(super) fn gui_one_shot_workflow_args(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    output_dir: &Path,
    workflow_report: &Path,
    style_mods: &[String],
) -> EngineResult<Vec<String>> {
    let mut args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        workflow_report.display().to_string(),
    ];
    gui_one_shot_push_value(map, &mut args, "text");
    gui_one_shot_push_value(map, &mut args, "request");
    gui_one_shot_push_value(map, &mut args, "input");
    gui_one_shot_push_value(map, &mut args, "prefix");
    gui_one_shot_push_value(map, &mut args, "gui-kind");
    gui_one_shot_push_value(map, &mut args, "decision-category");
    gui_one_shot_push_value(map, &mut args, "decision-category-id");
    gui_one_shot_push_value(map, &mut args, "category");
    gui_one_shot_push_value(map, &mut args, "decision-id");
    gui_one_shot_push_value(map, &mut args, "decision");
    gui_one_shot_push_value(map, &mut args, "map-window");
    gui_one_shot_push_value(map, &mut args, "country-tag");
    gui_one_shot_push_value(map, &mut args, "tag");
    gui_one_shot_push_value(map, &mut args, "parent-window-token");
    gui_one_shot_push_value(map, &mut args, "parent-window");
    gui_one_shot_push_value(map, &mut args, "parent-token");
    gui_one_shot_push_value(map, &mut args, "open-flag");
    gui_one_shot_push_value(map, &mut args, "open-effect");
    gui_one_shot_push_value(map, &mut args, "click-target");
    gui_one_shot_push_value(map, &mut args, "target-widget");
    gui_one_shot_push_repeated_values(map, &mut args, "expect-log-token");
    gui_one_shot_push_repeated_values(map, &mut args, "expect-state-token");
    gui_one_shot_push_value(map, &mut args, "style-template-package");
    gui_one_shot_push_value(map, &mut args, "error-log");
    gui_one_shot_push_value(map, &mut args, "error-log-baseline");
    gui_one_shot_push_value(map, &mut args, "final-check-timeout-seconds");
    gui_one_shot_push_value(map, &mut args, "strict-timeout-seconds");
    for style_mod in style_mods {
        args.push("--style-mod".to_string());
        args.push(style_mod.to_string());
    }
    if map.flags.contains("force") {
        args.push("--force".to_string());
    }
    for flag in [
        "require-country",
        "require-decision-route",
        "require-decision-gui",
        "require-decision-id",
    ] {
        gui_one_shot_push_flag(map, &mut args, flag);
    }
    Ok(args)
}

pub(super) fn gui_one_shot_style_mods(map: &ArgMap) -> Vec<String> {
    let mut out = Vec::new();
    for key in [
        "style-mod",
        "parent-mod",
        "parent-style-mod",
        "style-source",
        "parent-style-source",
    ] {
        for value in repeated_values(map, key) {
            push_capped_unique(&mut out, value.to_string(), 40);
        }
    }
    out
}

pub(super) fn gui_one_shot_report_output(map: &ArgMap, output_dir: &Path) -> PathBuf {
    value(map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| output_dir.join("gui_one_shot_gate.json"))
}

pub(super) fn gui_one_shot_push_value(map: &ArgMap, args: &mut Vec<String>, key: &str) {
    if let Some(value) = value(map, key) {
        args.push(format!("--{key}"));
        args.push(value.to_string());
    }
}

pub(super) fn gui_one_shot_push_repeated_values(map: &ArgMap, args: &mut Vec<String>, key: &str) {
    for value in repeated_values(map, key) {
        args.push(format!("--{key}"));
        args.push(value.to_string());
    }
}

pub(super) fn gui_one_shot_push_flag(map: &ArgMap, args: &mut Vec<String>, key: &str) {
    if map.flags.contains(key) {
        args.push(format!("--{key}"));
    }
}

pub(super) fn resolve_gui_request_style_template_package(
    map: &ArgMap,
    output_dir: &Path,
    style_roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
    tokens: &GuiStyleTemplateTokens,
) -> EngineResult<GuiRequestStyleTemplatePackage> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let manifest = output_dir.join("gui_style_template_package.json");
    let style_tokens_path = output_dir.join("style_tokens.json");
    let control_examples_path = output_dir.join("control_examples.json");
    let mount_examples_path = output_dir.join("mount_examples.json");
    let resource_index_path = output_dir.join("resource_index.json");
    let visual_template_examples_path = output_dir.join("visual_template_examples.json");
    if let Some(source) = value(map, "style-template-package")
        .or_else(|| value(map, "gui-style-template-package"))
        .or_else(|| value(map, "style-package"))
    {
        let source_manifest = normalize_path(source)?;
        let source = read_gui_style_template_package(&source_manifest)?;
        let source_manifest_text = try_read_utf8_lossy(&source_manifest)?;
        let source_parent_mods =
            status_json_string_array_values(&source_manifest_text, "parent_mods");
        let requested_style_roots = style_roots
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>();
        if !gui_one_shot_path_sets_match(&requested_style_roots, &source_parent_mods) {
            return Err(EngineError::Analysis(format!(
                "style-template-package parent_mods do not match requested parent/style sources: package={} requested={}",
                json::report_json(&source_parent_mods),
                json::report_json(&requested_style_roots)
            )));
        }
        fs::write(
            &style_tokens_path,
            try_read_utf8_lossy(&source.style_tokens)?,
        )
        .map_err(|e| format!("write {}: {e}", style_tokens_path.display()))?;
        fs::write(
            &control_examples_path,
            try_read_utf8_lossy(&source.control_examples)?,
        )
        .map_err(|e| format!("write {}: {e}", control_examples_path.display()))?;
        fs::write(
            &mount_examples_path,
            try_read_utf8_lossy(&source.mount_examples)?,
        )
        .map_err(|e| format!("write {}: {e}", mount_examples_path.display()))?;
        fs::write(
            &resource_index_path,
            try_read_utf8_lossy(&source.resource_index)?,
        )
        .map_err(|e| format!("write {}: {e}", resource_index_path.display()))?;
        if let Some(source_visual_examples) = &source.visual_template_examples {
            fs::write(
                &visual_template_examples_path,
                try_read_utf8_lossy(source_visual_examples)?,
            )
            .map_err(|e| format!("write {}: {e}", visual_template_examples_path.display()))?;
        } else {
            fs::write(
                &visual_template_examples_path,
                gui_style_template_package_visual_template_examples_json(style_roots, tokens),
            )
            .map_err(|e| format!("write {}: {e}", visual_template_examples_path.display()))?;
        }
        fs::write(
            &manifest,
            gui_request_style_template_package_manifest_json(
                style_roots,
                &style_tokens_path,
                &control_examples_path,
                &mount_examples_path,
                &resource_index_path,
                Some(&visual_template_examples_path),
            ),
        )
        .map_err(|e| format!("write {}: {e}", manifest.display()))?;
        return Ok(GuiRequestStyleTemplatePackage {
            manifest,
            style_tokens: style_tokens_path,
            control_examples: control_examples_path,
            mount_examples: mount_examples_path,
            resource_index: resource_index_path,
            visual_template_examples: Some(visual_template_examples_path),
            source_status: "provided_package_reused".to_string(),
            source_manifest: Some(source_manifest),
        });
    }
    write_gui_request_style_template_package(output_dir, &manifest, style_roots, reports, tokens)?;
    Ok(GuiRequestStyleTemplatePackage {
        manifest,
        style_tokens: style_tokens_path,
        control_examples: control_examples_path,
        mount_examples: mount_examples_path,
        resource_index: resource_index_path,
        visual_template_examples: Some(visual_template_examples_path),
        source_status: "generated_from_style_mod".to_string(),
        source_manifest: None,
    })
}

pub(crate) fn cmd_gui_output_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let mut changed = repeated_values(&map, "changed")
        .into_iter()
        .map(|value| value.replace('\\', "/"))
        .collect::<Vec<_>>();
    if let Some(path) = value(&map, "changed-file") {
        let changed_file = normalize_path(path)?;
        let text = try_read_utf8_lossy(&changed_file)?;
        changed.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(|line| line.replace('\\', "/")),
        );
    }
    let apply_report_path = value(&map, "apply-report")
        .or_else(|| value(&map, "applied-gui-intent"))
        .map(normalize_path)
        .transpose()?;
    let apply_report_text = apply_report_path
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    if let Some(text) = apply_report_text.as_deref() {
        changed.extend(
            parse_json_string_array_field(text, "changed_files")
                .into_iter()
                .map(|value| value.replace('\\', "/")),
        );
    }
    changed.sort();
    changed.dedup();
    let runtime_open_plan_path = value(&map, "runtime-open-plan")
        .or_else(|| value(&map, "open-plan"))
        .map(normalize_path)
        .transpose()?;
    let runtime_open_plan_text = runtime_open_plan_path
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let expected = gui_output_expected_from_reports(
        apply_report_path.as_deref(),
        apply_report_text.as_deref(),
        runtime_open_plan_path.as_deref(),
        runtime_open_plan_text.as_deref(),
    );
    let strict_index = if map.flags.contains("strict-code-index") {
        let Some(game_root) = value(&map, "game-root").or_else(|| value(&map, "hoi4-path")) else {
            return Err(EngineError::Analysis(
                "gui-output-audit --strict-code-index requires --game-root <HOI4 root>".to_string(),
            ));
        };
        let game_root = normalize_path(game_root)?;
        let style_roots = gui_output_audit_style_roots(&map, &mod_root)?;
        let code_index_roots = gui_request_workflow_code_index_roots(&mod_root, &style_roots);
        Some(build_game_index_with_mod_paths(
            &game_root,
            &code_index_roots,
        )?)
    } else {
        None
    };
    let style_template = gui_output_audit_style_template_from_args(&map, &mod_root)?;
    let audit = gui_output_audit_for_paths_with_index(
        &mod_root,
        &changed,
        strict_index.as_ref(),
        style_template.as_ref(),
        Some(&expected),
    )?;
    write_or_print(
        &gui_output_audit_json(&mod_root, &audit),
        value(&map, "output"),
    )?;
    if map.flags.contains("require-passed") && !audit.ok {
        return Err(EngineError::Analysis(
            "gui-output-audit did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_error_regression(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let input = value(&map, "input")
        .or_else(|| value(&map, "error-log"))
        .or_else(|| value(&map, "error-log-input"))
        .ok_or_else(|| "gui-error-regression requires --input <error.log>".to_string())?;
    let input = normalize_path(input)?;
    let changed = gui_command_changed_files(&map)?;
    let output_path = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("gui_error_regression.json")
        });
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let analysis_report = output_path.with_file_name(format!(
        "{}_error_log_report.json",
        output_path
            .file_stem()
            .and_then(|value| value.to_str())
            .unwrap_or("gui_error_regression")
    ));
    let mut analyze_args = vec![
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        analysis_report.display().to_string(),
    ];
    if let Some(baseline) = value(&map, "baseline").or_else(|| value(&map, "error-log-baseline")) {
        analyze_args.push("--baseline".to_string());
        analyze_args.push(baseline.to_string());
    }
    if !changed.is_empty() || map.flags.contains("changed-only") {
        analyze_args.push("--changed-only".to_string());
    }
    for changed_file in &changed {
        analyze_args.push("--changed".to_string());
        analyze_args.push(changed_file.clone());
    }
    let analyze_result = cmd_analyze_error_log(&analyze_args);
    let analysis_text = try_read_utf8_lossy(&analysis_report).unwrap_or_default();
    let gui_diagnostic_count = gui_error_regression_diagnostic_objects(&analysis_text).len();
    let ok = analyze_result.is_ok() && gui_diagnostic_count == 0;
    let report = gui_error_regression_report_json(
        &mod_root,
        &input,
        &analysis_report,
        &analysis_text,
        &changed,
        value(&map, "baseline").or_else(|| value(&map, "error-log-baseline")),
        stage_error(&analyze_result).as_deref(),
    );
    write_or_print(&report, Some(&output_path.display().to_string()))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-error-regression did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn gui_output_audit_style_roots(
    map: &ArgMap,
    mod_root: &Path,
) -> EngineResult<Vec<PathBuf>> {
    let mut style_roots = repeated_values(map, "style-mod")
        .into_iter()
        .chain(repeated_values(map, "parent-mod"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if style_roots.is_empty() {
        style_roots.push(mod_root.to_path_buf());
    }
    style_roots.sort();
    style_roots.dedup();
    Ok(style_roots)
}

pub(super) fn gui_output_audit_style_template_from_args(
    map: &ArgMap,
    mod_root: &Path,
) -> EngineResult<Option<GuiStyleRuntimeTemplate>> {
    if let Some(package) = value(map, "style-template-package")
        .or_else(|| value(map, "gui-style-template-package"))
        .or_else(|| value(map, "style-package"))
    {
        let package = read_gui_style_template_package(&normalize_path(package)?)?;
        return load_gui_style_runtime_template(Some(&package.style_tokens.display().to_string()));
    }
    let style_template_path = value(map, "style-template");
    let has_style_roots = !repeated_values(map, "style-mod").is_empty()
        || !repeated_values(map, "parent-mod").is_empty();
    if style_template_path.is_none() && !has_style_roots {
        return Ok(None);
    }
    let style_roots = gui_output_audit_style_roots(map, mod_root)?;
    let reports = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    load_or_learn_gui_style_runtime_template(style_template_path, &reports)
}

pub(crate) fn cmd_gui_visual_smoke(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-visual-smoke requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let apply_report = normalize_path(&require_value(&map, "apply-report")?)?;
    let apply_text = try_read_utf8_lossy(&apply_report)?;
    let code_passed = status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
        && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
        && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let evidence_log = value(&map, "evidence-log")
        .or_else(|| value(&map, "log-evidence"))
        .map(normalize_path)
        .transpose()?;
    let evidence_log_ok = evidence_log
        .as_ref()
        .filter(|path| path.exists())
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .is_some_and(|text| {
            window_name
                .map(|window| text.contains(window))
                .unwrap_or_else(|| gui_error_log_text_is_gui_related(&text.to_ascii_lowercase()))
        });
    let window_opened = map.flags.contains("window-opened")
        || map.flags.contains("opened")
        || value(&map, "window-evidence").is_some()
        || evidence_log_ok;
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?;
    let resolution = value(&map, "resolution");
    let strict_image = map.flags.contains("strict-image")
        || map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image");
    let min_dimensions = gui_runtime_min_screenshot_dimensions(&map, resolution)?;
    let screenshot_probe = screenshot
        .as_ref()
        .and_then(|path| probe_gui_image_asset(path).ok());
    let screenshot_ok = screenshot.as_ref().is_some_and(|path| path.is_file());
    let strict_screenshot_ready = !strict_image
        || screenshot_ok
            && screenshot_probe.as_ref().is_some_and(|probe| {
                probe.width >= min_dimensions.0 && probe.height >= min_dimensions.1
            });
    let resolution_ok = resolution
        .map(|value| value.to_ascii_lowercase().contains('x'))
        .unwrap_or(false);
    let ui_scale_ok = value(&map, "ui-scale")
        .or_else(|| value(&map, "scale"))
        .is_some()
        || map.flags.contains("default-ui-scale");
    let text_fit_ok = map.flags.contains("text-fit-ok")
        || value(&map, "text-overflow")
            .map(|value| matches!(value, "none" | "ok" | "false" | "0"))
            .unwrap_or(false)
        || value(&map, "text-fit-report")
            .map(normalize_path)
            .transpose()?
            .filter(|path| path.exists())
            .and_then(|path| try_read_utf8_lossy(&path).ok())
            .is_some_and(|text| !text.to_ascii_lowercase().contains("overflow"));
    let click_evidence_ok = map.flags.contains("button-clicked")
        || map.flags.contains("click-ok")
        || value(&map, "click-evidence")
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false);
    let visual_passed = code_passed
        && window_opened
        && screenshot_ok
        && strict_screenshot_ready
        && resolution_ok
        && ui_scale_ok
        && text_fit_ok
        && click_evidence_ok;
    let report = gui_visual_smoke_report_json(
        &mod_root,
        &game_root,
        &apply_report,
        code_passed,
        visual_passed,
        window_name,
        screenshot.as_deref(),
        evidence_log.as_deref(),
        resolution,
        value(&map, "ui-scale").or_else(|| value(&map, "scale")),
        strict_image,
        min_dimensions,
        screenshot_probe.as_ref(),
        screenshot
            .as_ref()
            .and_then(|path| gui_file_hash_hex(path))
            .as_deref(),
        strict_screenshot_ready,
        window_opened,
        screenshot_ok,
        resolution_ok,
        ui_scale_ok,
        text_fit_ok,
        click_evidence_ok,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !visual_passed {
        return Err(EngineError::Analysis(
            "gui-visual-smoke did not pass".to_string(),
        ));
    }
    Ok(())
}
