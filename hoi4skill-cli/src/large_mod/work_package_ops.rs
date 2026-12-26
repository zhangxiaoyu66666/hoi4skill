use super::*;

pub(super) fn large_mod_production_evidence_refresh_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let root = mod_root.display().to_string();
    let mut steps = Vec::new();

    let semiauto_json = hoi4skill_dir.join("semiauto_gate.json");
    let semiauto_md = hoi4skill_dir.join("semiauto_gate.md");
    let semiauto_report =
        large_mod_semi_auto_gate_report(blueprint, packages, blueprint_path, mod_root);
    let semiauto_result = semiauto_report.and_then(|report| {
        fs::write(&semiauto_json, &report.json)
            .map_err(|e| format!("write {}: {e}", semiauto_json.display()))?;
        fs::write(&semiauto_md, &report.markdown)
            .map_err(|e| format!("write {}: {e}", semiauto_md.display()))?;
        Ok(())
    });
    steps.push(large_mod_production_evidence_step_json(
        "semiauto_gate",
        &semiauto_json,
        "large-mod-semi-auto-gate",
        semiauto_result,
    ));

    let capability_path = hoi4skill_dir.join("capability_audit.json");
    let capability_json = large_mod_capability_audit_json(
        blueprint,
        packages,
        &packages.iter().collect::<Vec<_>>(),
        blueprint_path,
        mod_root,
        false,
    );
    let capability_result = capability_json.and_then(|json| {
        fs::write(&capability_path, json)
            .map_err(|e| format!("write {}: {e}", capability_path.display()))
            .map_err(hoi4skill_core::EngineError::from)
    });
    steps.push(large_mod_production_evidence_step_json(
        "capability_audit",
        &capability_path,
        "large-mod-capability-audit",
        capability_result,
    ));

    let content_path = hoi4skill_dir.join("content_audit.json");
    let content_json = large_mod_content_audit_json(
        blueprint,
        &packages.iter().collect::<Vec<_>>(),
        blueprint_path,
        mod_root,
    );
    let content_result = content_json.and_then(|json| {
        fs::write(&content_path, json)
            .map_err(|e| format!("write {}: {e}", content_path.display()))
            .map_err(hoi4skill_core::EngineError::from)
    });
    steps.push(large_mod_production_evidence_step_json(
        "content_audit",
        &content_path,
        "large-mod-content-audit",
        content_result,
    ));

    let ownership_path = hoi4skill_dir.join("ownership_map.json");
    let ownership_json =
        large_mod_ownership_map_json(blueprint, packages, blueprint_path, Some(mod_root));
    let ownership_result = fs::write(&ownership_path, ownership_json)
        .map_err(|e| format!("write {}: {e}", ownership_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "ownership_map",
        &ownership_path,
        "large-mod-ownership-map",
        ownership_result.map_err(hoi4skill_core::EngineError::from),
    ));

    let dependency_path = hoi4skill_dir.join("dependency_graph.json");
    let dependency_json =
        large_mod_dependency_graph_json(blueprint, packages, blueprint_path, Some(mod_root));
    let dependency_result = fs::write(&dependency_path, dependency_json)
        .map_err(|e| format!("write {}: {e}", dependency_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "dependency_graph",
        &dependency_path,
        "large-mod-dependency-graph",
        dependency_result.map_err(hoi4skill_core::EngineError::from),
    ));

    let readiness_path = hoi4skill_dir.join("readiness.json");
    let readiness_json =
        work_package_readiness_json(blueprint, packages, blueprint_path, Some(mod_root))?;
    let readiness_result = fs::write(&readiness_path, readiness_json)
        .map_err(|e| format!("write {}: {e}", readiness_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "readiness",
        &readiness_path,
        "work-package-readiness",
        readiness_result.map_err(hoi4skill_core::EngineError::from),
    ));

    let package_context_path = hoi4skill_dir.join("package_context_refresh.json");
    let package_context_json =
        large_mod_package_context_refresh_json(blueprint, packages, blueprint_path, mod_root, map);
    let package_context_result = package_context_json.and_then(|json| {
        fs::write(&package_context_path, json)
            .map_err(|e| format!("write {}: {e}", package_context_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "package_context_refresh",
        &package_context_path,
        "large-mod-package-context-refresh",
        package_context_result.map_err(hoi4skill_core::EngineError::from),
    ));

    let ai_context_contract_path = hoi4skill_dir.join("ai_context_contract.json");
    let ai_context_contract_json =
        large_mod_ai_context_contract_json(blueprint, packages, blueprint_path, mod_root, map);
    let ai_context_contract_result = ai_context_contract_json.and_then(|json| {
        fs::write(&ai_context_contract_path, json)
            .map_err(|e| format!("write {}: {e}", ai_context_contract_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "ai_context_contract",
        &ai_context_contract_path,
        "large-mod-ai-context-contract",
        ai_context_contract_result.map_err(hoi4skill_core::EngineError::from),
    ));

    let validation_changed_paths =
        collect_optional_production_validation_changed_paths(map, mod_root)?;

    if !validation_changed_paths.is_empty() {
        let changed_scope_path = hoi4skill_dir.join("changed_scope.json");
        let changed_scope = large_mod_changed_scope_json(
            blueprint,
            packages,
            blueprint_path,
            mod_root,
            &validation_changed_paths,
        );
        let affected_country_packages =
            parse_json_string_array_field(&changed_scope, "affected_country_packages");
        let changed_scope_result = fs::write(&changed_scope_path, changed_scope)
            .map_err(|e| format!("write {}: {e}", changed_scope_path.display()));
        steps.push(large_mod_production_evidence_step_json(
            "changed_scope",
            &changed_scope_path,
            "identify-work-packages --changed-only-scope",
            changed_scope_result.map_err(hoi4skill_core::EngineError::from),
        ));
        for package_id in affected_country_packages {
            let sample_path = hoi4skill_dir.join(format!("sample_acceptance_{package_id}.json"));
            let sample_output_dir = hoi4skill_dir.join("work_package_runs").join(&package_id);
            let mut sample_args = vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package_id.clone(),
                "--output-dir".to_string(),
                sample_output_dir.display().to_string(),
                "--check-written".to_string(),
                "--output".to_string(),
                sample_path.display().to_string(),
            ];
            if let Some(game_root) = value(map, "game-root") {
                sample_args.push("--game-root".to_string());
                sample_args.push(game_root.to_string());
            }
            steps.push(large_mod_production_evidence_step_json(
                &format!("sample_acceptance_{package_id}"),
                &sample_path,
                "large-mod-sample-acceptance --check-written",
                cmd_large_mod_sample_acceptance(&sample_args)
                    .map_err(hoi4skill_core::EngineError::from),
            ));
        }
    }

    if !map.flags.contains("skip-audits") || !validation_changed_paths.is_empty() {
        let loc_path = hoi4skill_dir.join("loc_audit.json");
        let mut loc_args = vec![
            root.clone(),
            "--output".to_string(),
            loc_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut loc_args);
        steps.push(large_mod_production_evidence_step_json(
            "localisation_audit",
            &loc_path,
            if validation_changed_paths.is_empty() {
                "loc-audit"
            } else {
                "loc-audit --changed-only"
            },
            cmd_loc_audit(&loc_args).map_err(hoi4skill_core::EngineError::from),
        ));

        let gfx_path = hoi4skill_dir.join("gfx_audit.json");
        let mut gfx_args = vec![
            root.clone(),
            "--output".to_string(),
            gfx_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut gfx_args);
        steps.push(large_mod_production_evidence_step_json(
            "gfx_audit",
            &gfx_path,
            if validation_changed_paths.is_empty() {
                "gfx-audit"
            } else {
                "gfx-audit --changed-only"
            },
            cmd_gfx_audit(&gfx_args).map_err(hoi4skill_core::EngineError::from),
        ));

        let logic_path = hoi4skill_dir.join("logic_audit.json");
        let mut logic_args = vec![
            root.clone(),
            "--output".to_string(),
            logic_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut logic_args);
        steps.push(large_mod_production_evidence_step_json(
            "logic_audit",
            &logic_path,
            if validation_changed_paths.is_empty() {
                "logic-audit"
            } else {
                "logic-audit --changed-only"
            },
            cmd_logic_audit(&logic_args).map_err(hoi4skill_core::EngineError::from),
        ));
    }

    let text_alignment_path = hoi4skill_dir.join("text_alignment.json");
    let explicit_text_alignment = production_refresh_has_explicit_text_alignment(map);
    let generated_text_source = hoi4skill_dir.join("package_requests_from_text.md");
    if explicit_text_alignment
        || generated_text_source.exists()
        || !validation_changed_paths.is_empty()
    {
        let text_result = if explicit_text_alignment {
            let mut text_args = vec![
                "--mod-root".to_string(),
                root.clone(),
                "--output".to_string(),
                text_alignment_path.display().to_string(),
            ];
            append_text_alignment_args(map, &mut text_args);
            cmd_check_text_alignment(&text_args)
        } else if validation_changed_paths.is_empty() {
            let text_args = vec![
                "--mod-root".to_string(),
                root.clone(),
                "--input".to_string(),
                generated_text_source.display().to_string(),
                "--output".to_string(),
                text_alignment_path.display().to_string(),
            ];
            cmd_check_text_alignment(&text_args)
        } else {
            write_empty_text_alignment_report(mod_root, &text_alignment_path).map_err(String::from)
        };
        steps.push(large_mod_production_evidence_step_json(
            "text_alignment",
            &text_alignment_path,
            if explicit_text_alignment {
                "check-text-alignment --explicit-user-text"
            } else if validation_changed_paths.is_empty() {
                "check-text-alignment --generated-package-requests"
            } else {
                "check-text-alignment --no-user-text-for-changed-only"
            },
            text_result.map_err(hoi4skill_core::EngineError::from),
        ));
    }
    if let Some(game_root) = value(map, "game-root") {
        let validation_baseline_path = hoi4skill_dir.join("validation_baseline.json");
        let validation_full_path = hoi4skill_dir.join("validation_full.json");
        let validation_path = hoi4skill_dir.join("validation.json");
        let mut baseline_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_baseline_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut baseline_args);
        if validation_changed_paths.is_empty()
            || map.flags.contains("refresh-validation-baseline")
            || map.flags.contains("write-validation-baseline")
        {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                cmd_validation_baseline(&baseline_args).map_err(hoi4skill_core::EngineError::from),
            ));
        } else if !validation_baseline_path.exists() {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                Err("missing pre-change validation baseline; run large-mod-production-evidence-refresh before AI writes, or run validation-baseline before changed-only evidence".to_string().into()),
            ));
        } else {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                Ok(()),
            ));
        }

        let mut full_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_full_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut full_args);
        steps.push(large_mod_production_evidence_step_json(
            "strict_validation_full_snapshot",
            &validation_full_path,
            "validation-baseline --strict-code-index --output validation_full.json",
            cmd_validation_baseline(&full_args).map_err(hoi4skill_core::EngineError::from),
        ));

        let mut validate_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut validate_args);
        let validation_result = if validation_changed_paths.is_empty() {
            cmd_validate(&validate_args)
        } else if validation_baseline_path.exists() {
            validate_args.push("--baseline".to_string());
            validate_args.push(validation_baseline_path.display().to_string());
            validate_args.push("--changed-only".to_string());
            for changed in &validation_changed_paths {
                validate_args.push("--changed".to_string());
                validate_args.push(changed.clone());
            }
            cmd_validate(&validate_args)
        } else {
            Err(
                "changed-only strict validation requires a pre-change validation_baseline.json"
                    .to_string(),
            )
        };
        steps.push(large_mod_production_evidence_step_json(
            "strict_validation",
            &validation_path,
            if validation_changed_paths.is_empty() {
                "validate --strict-code-index"
            } else {
                "validate --strict-code-index --baseline validation_baseline.json --changed-only"
            },
            validation_result.map_err(hoi4skill_core::EngineError::from),
        ));
    }

    let production_path = hoi4skill_dir.join("production_gate.json");
    let production_json =
        large_mod_production_gate_json(blueprint, packages, blueprint_path, mod_root);
    let production_result = production_json.and_then(|json| {
        fs::write(&production_path, json)
            .map_err(|e| format!("write {}: {e}", production_path.display()))
            .map_err(hoi4skill_core::EngineError::from)
    });
    steps.push(large_mod_production_evidence_step_json(
        "production_gate",
        &production_path,
        "large-mod-production-gate",
        production_result,
    ));

    let production_text = read_utf8_lossy(&production_path).ok();
    let semiauto_ready = production_text
        .as_deref()
        .map(|text| status_json_bool_field_has_value(text, "semiauto_ready", true))
        .unwrap_or(false);
    let release_ready = production_text
        .as_deref()
        .map(|text| status_json_bool_field_has_value(text, "release_ready", true))
        .unwrap_or(false);
    let production_blocking_count = production_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "blocking_count"));
    let failed_step_count = steps
        .iter()
        .filter(|step| step.contains("\"ok\": false"))
        .count();
    let status = if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "needs_more_evidence"
    };
    let next_commands = vec![
        format!("hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"),
        format!("hoi4skill prepare-edit-context --input <request-or-workbook> --mod-root {root} --tag <TAG> --prefix <prefix> --game-root <HOI4 root> --context-contract-output .hoi4skill/ai_context_contract.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    let explicit_dependency_count = repeated_values(map, "mod-path").len()
        + repeated_values(map, "dependency-mod").len()
        + repeated_values(map, "dependency-mod-path").len();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\",\n  \"status\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"dependency_mode\": {{\"explicit_dependency_count\": {}, \"auto_mod_paths\": {}, \"resolve_dependencies\": {}, \"launcher_dir\": {}}},\n  \"changed_source_count\": {},\n  \"changed_file_count\": {},\n  \"changed_files\": {},\n  \"step_count\": {},\n  \"failed_step_count\": {},\n  \"production_blocking_count\": {},\n  \"steps\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        explicit_dependency_count,
        json_bool(map.flags.contains("auto-mod-paths")),
        json_bool(map.flags.contains("resolve-dependencies")),
        json_optional_str(value(map, "launcher-dir")),
        validation_changed_paths.len(),
        validation_changed_paths.len(),
        json_array(&validation_changed_paths),
        steps.len(),
        failed_step_count,
        production_blocking_count
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        steps.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_production_evidence_refresh_stop_conditions()),
    ))
}

pub(super) fn append_validation_dependency_args(map: &ArgMap, args: &mut Vec<String>) {
    for dep in repeated_values(map, "mod-path") {
        args.push("--mod-path".to_string());
        args.push(dep.to_string());
    }
    for dep in repeated_values(map, "dependency-mod") {
        args.push("--dependency-mod".to_string());
        args.push(dep.to_string());
    }
    for dep in repeated_values(map, "dependency-mod-path") {
        args.push("--dependency-mod-path".to_string());
        args.push(dep.to_string());
    }
    if map.flags.contains("auto-mod-paths") {
        args.push("--auto-mod-paths".to_string());
    }
    if map.flags.contains("resolve-dependencies") {
        args.push("--resolve-dependencies".to_string());
    }
    if let Some(launcher_dir) = value(map, "launcher-dir") {
        args.push("--launcher-dir".to_string());
        args.push(launcher_dir.to_string());
    }
}

pub(super) fn workflow_output_path(
    map: &ArgMap,
    mod_root: &Path,
    key: &str,
    default_name: &str,
) -> Result<PathBuf, String> {
    value(map, key)
        .map(normalize_path)
        .transpose()
        .map(|path| path.unwrap_or_else(|| mod_root.join(".hoi4skill").join(default_name)))
        .map_err(String::from)
}

pub(super) fn workflow_request_text_source(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Option<PathBuf>, String> {
    if value(map, "text").is_none()
        || production_refresh_has_explicit_text_alignment(map)
        || value(map, "workflow-text-source").is_some()
    {
        return value(map, "workflow-text-source")
            .map(normalize_path)
            .transpose()
            .map_err(String::from);
    }
    let path = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_request.txt");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&path, value(map, "text").unwrap())
        .map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(Some(path))
}

pub(super) fn run_author_intent_workflow_authoring(
    args: &[String],
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    author_output: &Path,
) -> AuthorIntentWorkflowRun {
    let input_text = match intent_text_from_args(map) {
        Ok(text) => text,
        Err(error) => {
            return AuthorIntentWorkflowRun {
                changed_files: Vec::new(),
                result: Err(error.into()),
            };
        }
    };
    let batches = author_intent_workflow_batches(&input_text, mod_root, author_output);
    if batches.is_empty() {
        let author_args = author_intent_workflow_author_args(args, game_root, author_output, None);
        let result = run_author_intent_workflow_author_command(author_args, map);
        let changed_files = if result.is_ok() {
            author_intent_workflow_changed_files(author_output, mod_root).unwrap_or_default()
        } else {
            Vec::new()
        };
        return AuthorIntentWorkflowRun {
            changed_files,
            result: result.map_err(hoi4skill_core::EngineError::from),
        };
    }

    let mut entries = Vec::new();
    let mut changed_files = BTreeSet::new();
    let mut errors = Vec::new();
    for batch in &batches {
        let result = run_author_intent_workflow_batch_command(args, map, game_root, batch);
        let mut batch_error: Option<String> = None;
        if result.is_ok() {
            match author_intent_workflow_changed_files(&batch.output, mod_root) {
                Ok(batch_changed) => {
                    for changed in batch_changed {
                        changed_files.insert(changed);
                    }
                }
                Err(error) => {
                    batch_error = Some(format!("{} changed_files: {error}", batch.id));
                }
            }
        } else if let Err(error) = result {
            batch_error = Some(format!("{}: {error}", batch.id));
        }
        if let Some(error) = batch_error.as_ref() {
            errors.push(error.clone());
        }
        entries.push(author_intent_workflow_batch_entry_json(
            batch,
            batch_error.as_deref(),
        ));
    }
    let manifest = author_intent_workflow_author_manifest_json(&batches, &entries, &errors);
    let write_result = write_or_print(&manifest, Some(&author_output.display().to_string()));
    if let Err(error) = write_result {
        errors.push(error);
    }
    AuthorIntentWorkflowRun {
        changed_files: changed_files.into_iter().collect(),
        result: if errors.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "author-intent workflow batch authoring failed: {}",
                errors.join("; ")
            )
            .into())
        },
    }
}

pub(super) fn run_author_intent_workflow_author_command(
    mut author_args: Vec<String>,
    map: &ArgMap,
) -> Result<(), String> {
    if !map.flags.contains("execute") {
        author_args.push("--execute".to_string());
    }
    if !map.flags.contains("final-check") {
        author_args.push("--final-check".to_string());
    }
    cmd_author_intent(&author_args)
}

pub(super) fn run_author_intent_workflow_batch_command(
    args: &[String],
    map: &ArgMap,
    game_root: &Path,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    if batch.system == "localisation" {
        return run_author_intent_workflow_localisation_command(map, batch);
    }
    if batch.system == "event" && author_intent_workflow_event_cards_batch(&batch.text) {
        return run_author_intent_workflow_event_cards_command(map, game_root, batch);
    }
    if batch.system == "dynamic_modifier" {
        let mut dynamic_args = author_intent_workflow_author_args(
            args,
            game_root,
            &batch.output,
            Some(batch.text.as_str()),
        );
        if !map.flags.contains("execute") {
            dynamic_args.push("--execute".to_string());
        }
        if !map.flags.contains("final-check") {
            dynamic_args.push("--final-check".to_string());
        }
        return cmd_plan_dynamic_modifier_change(&dynamic_args);
    }
    let author_args = author_intent_workflow_author_args(
        args,
        game_root,
        &batch.output,
        Some(batch.text.as_str()),
    );
    run_author_intent_workflow_author_command(author_args, map)
}

pub(super) fn run_author_intent_workflow_event_cards_command(
    map: &ArgMap,
    game_root: &Path,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    let mod_root = normalize_path(&require_value(map, "mod-root")?)?;
    let input_dir = batch
        .output
        .parent()
        .map(|path| path.join("event_card_inputs"))
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("author_intent_event_cards")
        });
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let input = input_dir.join(format!("{}.txt", batch.id));
    fs::write(&input, &batch.text).map_err(|e| format!("write {}: {e}", input.display()))?;

    let mut event_args = vec![
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        value(map, "tag").unwrap_or("TAG").to_string(),
        "--prefix".to_string(),
        value(map, "prefix").unwrap_or("mod").to_string(),
        "--output".to_string(),
        batch.output.display().to_string(),
    ];
    event_args.push("--game-root".to_string());
    event_args.push(game_root.display().to_string());
    for mod_path in repeated_values(map, "mod-path") {
        event_args.push("--mod-path".to_string());
        event_args.push(mod_path.to_string());
    }
    if map.flags.contains("strict-code-index") {
        event_args.push("--strict-code-index".to_string());
    }
    if !map.flags.contains("final-check") {
        event_args.push("--final-check".to_string());
    }
    cmd_apply_event_cards(&event_args)
}

pub(super) fn run_author_intent_workflow_localisation_command(
    map: &ArgMap,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    let mod_root = normalize_path(&require_value(map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let tag = value(map, "tag").unwrap_or("TAG");
    let prefix = value(map, "prefix").unwrap_or("mod");
    let dependency_mods = dependency_mod_roots(map)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let placeholder_plan = author_placeholder_plan_json(&batch.text, &index);
    let mut errors = Vec::new();
    if !placeholder_plan.ok {
        errors.push("author placeholder plan blocked unresolved placeholders".to_string());
    }
    let entries = if errors.is_empty() {
        author_intent_workflow_localisation_entries(&batch.text, prefix, &index)?
    } else {
        BTreeMap::new()
    };
    if errors.is_empty() && entries.is_empty() {
        errors.push(
            "localisation batch requires `本地化：<key> = <text>` or visible text".to_string(),
        );
    }
    let loc_path = target_localisation_path(&mod_root, tag);
    let mut changed_files = Vec::new();
    if errors.is_empty() && append_localisation_entries(&loc_path, &entries)? {
        changed_files.push(relative_slash_path(&mod_root, &loc_path));
    }
    if errors.is_empty() {
        run_post_apply_checks(&mod_root, map, Some(&index), None)?;
    }
    let json = author_intent_workflow_localisation_report_json(
        &batch.text,
        prefix,
        tag,
        &loc_path,
        &entries,
        &changed_files,
        &placeholder_plan.json,
        &errors,
    );
    write_or_print(&json, Some(&batch.output.display().to_string()))?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

pub(super) fn append_author_intent_workflow_text_alignment_args(
    map: &ArgMap,
    request_text_source: Option<&Path>,
    args: &mut Vec<String>,
) {
    if production_refresh_has_explicit_text_alignment(map) {
        append_text_alignment_args(map, args);
    } else if let Some(path) = request_text_source {
        args.push("--text-source".to_string());
        args.push(path.display().to_string());
    }
}

pub(crate) fn run_author_intent_workflow_repair_context_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    baseline_output: &Path,
    changed_files: &[String],
    request_text_source: Option<&Path>,
    evidence_output: &Path,
    evidence_error: Option<&str>,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-context") || map.flags.contains("skip-repair-context") {
        return Ok(());
    }
    if changed_files.is_empty() {
        return Ok(());
    }
    let needs_repair_context = evidence_error.is_some()
        || read_utf8_lossy(evidence_output)
            .ok()
            .as_deref()
            .is_some_and(|text| {
                text.contains("\"id\": \"strict_validation\", \"ok\": false")
                    || !text.contains("\"id\": \"strict_validation\", \"ok\": true")
            });
    if !needs_repair_context {
        return Ok(());
    }
    let mut repair_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--baseline".to_string(),
        baseline_output.display().to_string(),
        "--output".to_string(),
        repair_context_output.display().to_string(),
        "--markdown-output".to_string(),
        repair_context_markdown.display().to_string(),
    ];
    append_validation_dependency_args(map, &mut repair_args);
    append_changed_only_args(changed_files, &mut repair_args);
    append_author_intent_workflow_text_alignment_args(map, request_text_source, &mut repair_args);
    append_author_intent_workflow_repair_tuning_args(map, &mut repair_args);
    cmd_validate_repair_context(&repair_args)
}

pub(crate) fn run_author_intent_workflow_repair_bundle_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    baseline_output: &Path,
    changed_output: &Path,
    changed_files: &[String],
    request_text_source: Option<&Path>,
    evidence_output: &Path,
    evidence_error: Option<&str>,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
    repair_bundle_output: &Path,
    repair_bundle_dir: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-bundle")
        || map.flags.contains("skip-repair-bundle")
        || map.flags.contains("no-repair-context")
        || map.flags.contains("skip-repair-context")
    {
        return Ok(());
    }
    if changed_files.is_empty() {
        return Ok(());
    }
    let needs_repair_bundle = evidence_error.is_some()
        || repair_context_output.exists()
        || repair_context_markdown.exists()
        || read_utf8_lossy(evidence_output)
            .ok()
            .as_deref()
            .is_some_and(|text| {
                text.contains("\"id\": \"strict_validation\", \"ok\": false")
                    || !text.contains("\"id\": \"strict_validation\", \"ok\": true")
            });
    if !needs_repair_bundle {
        return Ok(());
    }
    let mut bundle_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--baseline".to_string(),
        baseline_output.display().to_string(),
        "--changed-only".to_string(),
        "--changed-list".to_string(),
        changed_output.display().to_string(),
        "--output-dir".to_string(),
        repair_bundle_dir.display().to_string(),
        "--output".to_string(),
        repair_bundle_output.display().to_string(),
    ];
    if let Some(edit_context) = value(map, "edit-context").or_else(|| value(map, "context")) {
        bundle_args.push("--edit-context".to_string());
        bundle_args.push(edit_context.to_string());
    } else if let Some(input) = value(map, "input").or_else(|| value(map, "copy")) {
        bundle_args.push("--input".to_string());
        bundle_args.push(input.to_string());
    } else if let Some(source) = request_text_source {
        bundle_args.push("--input".to_string());
        bundle_args.push(source.display().to_string());
    } else if repair_context_markdown.exists() {
        bundle_args.push("--edit-context".to_string());
        bundle_args.push(repair_context_markdown.display().to_string());
    } else {
        return Err(
            "author-intent workflow cannot build repair bundle without --text, --input, or --edit-context"
                .to_string(),
        );
    }
    if !bundle_args.iter().any(|arg| arg == "--edit-context") {
        bundle_args.push("--tag".to_string());
        bundle_args.push(value(map, "tag").unwrap_or("TAG").to_string());
        bundle_args.push("--prefix".to_string());
        bundle_args.push(value(map, "prefix").unwrap_or("mod").to_string());
    }
    append_validation_dependency_args(map, &mut bundle_args);
    append_author_intent_workflow_text_alignment_args(map, request_text_source, &mut bundle_args);
    append_author_intent_workflow_repair_tuning_args(map, &mut bundle_args);
    if map.flags.contains("fast-repair-bundle")
        || map.flags.contains("fast-repair")
        || map.flags.contains("no-repair-code-examples")
    {
        bundle_args.push("--no-code-examples".to_string());
    }
    if let Some(request) = value(map, "request").or_else(|| value(map, "text")) {
        bundle_args.push("--request".to_string());
        bundle_args.push(request.to_string());
    }
    cmd_ai_repair_bundle(&bundle_args)
}

pub(super) fn append_author_intent_workflow_repair_tuning_args(
    map: &ArgMap,
    args: &mut Vec<String>,
) {
    if let Some(max_items) = value(map, "repair-max-items")
        .or_else(|| value(map, "max-repair-items"))
        .or_else(|| value(map, "max-repair-context-items"))
    {
        args.push("--max-items".to_string());
        args.push(max_items.to_string());
    }
    if let Some(max_examples) =
        value(map, "repair-max-examples").or_else(|| value(map, "max-repair-examples"))
    {
        args.push("--max-examples".to_string());
        args.push(max_examples.to_string());
    }
}

pub(super) fn run_author_intent_workflow_retrieved_context_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    request_text_source: Option<&Path>,
    author_output: &Path,
    author_error: Option<&str>,
    retrieved_context_output: &Path,
    retrieved_context_markdown: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-context") || map.flags.contains("skip-repair-context") {
        return Ok(());
    }
    let Some(author_error) = author_error else {
        return Ok(());
    };
    let queries = author_intent_workflow_retrieval_queries(
        map,
        request_text_source,
        author_output,
        author_error,
    );
    if queries.is_empty() {
        return Ok(());
    }
    let package = WorkPackage {
        id: "author_intent_workflow".to_string(),
        kind: "workflow".to_string(),
        title: "Author Intent Workflow Repair".to_string(),
        allowed_paths: vec![
            "common/national_focus".to_string(),
            "common/ideas".to_string(),
            "common/decisions".to_string(),
            "common/dynamic_modifiers".to_string(),
            "common/scripted_effects".to_string(),
            "events".to_string(),
            "localisation".to_string(),
        ],
        deliverables: vec![
            "repair structured author-intent input".to_string(),
            "rerun Rust writer with final-check".to_string(),
        ],
        validation_steps: vec![
            "author-intent-workflow".to_string(),
            "validate --strict-code-index".to_string(),
        ],
    };
    let game_root_text = game_root.display().to_string();
    let context = build_work_package_run_retrieved_repair_context(
        &package,
        mod_root,
        Some(&game_root_text),
        &queries,
        map,
    );
    if let Some(parent) = retrieved_context_output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if let Some(parent) = retrieved_context_markdown.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(retrieved_context_output, context.json)
        .map_err(|e| format!("write {}: {e}", retrieved_context_output.display()))?;
    fs::write(retrieved_context_markdown, context.markdown)
        .map_err(|e| format!("write {}: {e}", retrieved_context_markdown.display()))
}

pub(super) fn author_intent_workflow_retrieval_queries(
    map: &ArgMap,
    request_text_source: Option<&Path>,
    author_output: &Path,
    author_error: &str,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, "author-intent workflow strict-code-index");
    push_work_package_repair_query(&mut queries, author_error);
    push_author_intent_workflow_backtick_queries(&mut queries, author_error);
    for query in ai_output_insurance_error_queries(author_error) {
        push_work_package_repair_query(&mut queries, &query);
    }
    if let Some(text) = value(map, "text") {
        for line in text.lines() {
            push_work_package_repair_query(&mut queries, line);
            for query in ai_output_insurance_error_queries(line) {
                push_work_package_repair_query(&mut queries, &query);
            }
        }
    }
    if let Some(input) = value(map, "input").and_then(|path| normalize_path(path).ok()) {
        if let Ok(text) = read_text_document(&input) {
            for line in text.lines() {
                push_work_package_repair_query(&mut queries, line);
            }
        }
    }
    if let Some(path) = request_text_source {
        if let Ok(text) = read_utf8_lossy(path) {
            for line in text.lines() {
                push_work_package_repair_query(&mut queries, line);
            }
        }
    }
    if let Ok(text) = read_utf8_lossy(author_output) {
        for line in text.lines() {
            push_author_intent_workflow_backtick_queries(&mut queries, line);
            push_work_package_repair_query(&mut queries, line);
            for query in ai_output_insurance_error_queries(line) {
                push_work_package_repair_query(&mut queries, &query);
            }
            for token in ai_output_insurance_code_tokens(line) {
                push_work_package_repair_query(&mut queries, &token);
            }
        }
    }
    queries.truncate(60);
    queries
}

pub(super) fn production_refresh_has_explicit_text_alignment(map: &ArgMap) -> bool {
    [
        "text-source",
        "source-file",
        "input",
        "expect-title",
        "expect-text",
    ]
    .iter()
    .any(|key| !repeated_values(map, key).is_empty())
}

pub(super) fn append_text_alignment_args(map: &ArgMap, args: &mut Vec<String>) {
    for key in ["text-source", "source-file", "input"] {
        for value in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for key in ["expect-title", "expect-text"] {
        for value in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for key in ["sheet", "tag", "prefix"] {
        if let Some(value) = value(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
}

pub(super) fn collect_optional_production_validation_changed_paths(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Vec<String>, String> {
    let mut changed = BTreeSet::new();
    for raw in repeated_values(map, "changed") {
        changed.insert(normalize_production_validation_changed_path(mod_root, raw)?);
    }
    for raw in repeated_values(map, "changed-file") {
        let path = production_changed_list_path(mod_root, raw)?;
        if path.exists() && production_changed_file_arg_is_list(raw, &path) {
            for item in read_changed_paths_file(&path)? {
                changed.insert(normalize_production_validation_changed_path(
                    mod_root, &item,
                )?);
            }
        } else {
            changed.insert(normalize_production_validation_changed_path(mod_root, raw)?);
        }
    }
    for raw in repeated_values(map, "changed-list")
        .into_iter()
        .chain(repeated_values(map, "changed-files").into_iter())
    {
        let path = production_changed_list_path(mod_root, raw)?;
        for item in read_changed_paths_file(&path)? {
            changed.insert(normalize_production_validation_changed_path(
                mod_root, &item,
            )?);
        }
    }
    for report_path in production_author_report_paths(map, mod_root)? {
        for item in production_changed_paths_from_author_report(mod_root, &report_path)? {
            changed.insert(item);
        }
    }
    Ok(changed.into_iter().collect())
}

pub(super) fn production_author_report_paths(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for raw in repeated_values(map, "author-report")
        .into_iter()
        .chain(repeated_values(map, "author-output").into_iter())
    {
        paths.push(production_changed_list_path(mod_root, raw)?);
    }
    if !map.flags.contains("ignore-default-author-report")
        && !map.flags.contains("no-default-author-report")
    {
        let default = mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author.json");
        if default.exists() {
            paths.push(default);
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn large_mod_package_context_refresh_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let selected_package = value(map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        ));
    }
    let runs_dir = mod_root.join(".hoi4skill").join("work_package_runs");
    fs::create_dir_all(&runs_dir).map_err(|e| format!("create {}: {e}", runs_dir.display()))?;
    let mut generated_count = 0usize;
    let mut entries = Vec::new();
    for package in selected {
        let output_dir = runs_dir.join(&package.id).join("authoring");
        let result = write_work_package_authoring_pack(
            blueprint,
            package,
            packages,
            blueprint_path,
            Some(mod_root),
            &output_dir,
        );
        let context_path = output_dir.join("context.md");
        let manifest_path = output_dir.join("manifest.json");
        match result {
            Ok(_) => {
                generated_count += 1;
                entries.push(format!(
                    "    {{\"package\": {}, \"ok\": true, \"context\": {}, \"manifest\": {}, \"error\": null}}",
                    json_str(&package.id),
                    json_str(&context_path.display().to_string()),
                    json_str(&manifest_path.display().to_string()),
                ));
            }
            Err(error) => entries.push(format!(
                "    {{\"package\": {}, \"ok\": false, \"context\": {}, \"manifest\": {}, \"error\": {}}}",
                json_str(&package.id),
                json_str(&context_path.display().to_string()),
                json_str(&manifest_path.display().to_string()),
                json_str(&error.to_string()),
            )),
        }
    }
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!("hoi4skill large-mod-package-context-refresh --mod-root {root} --output .hoi4skill/package_context_refresh.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_package_context_refresh.v1\",\n  \"status\": {},\n  \"context_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"selected_package_count\": {},\n  \"generated_count\": {},\n  \"entries\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if generated_count == entries.len() {
            "context_ready"
        } else {
            "needs_review"
        }),
        json_bool(generated_count == entries.len()),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        entries.len(),
        generated_count,
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_package_context_refresh_stop_conditions()),
    ))
}

pub(super) fn large_mod_ai_context_contract_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let (package_context_ok, _item, package_context_blockers) =
        large_mod_production_gate_package_context_json(mod_root, blueprint_path, packages)?;
    let mut allowed_edit_surface = packages
        .iter()
        .flat_map(work_package_boundary_allowed_prefixes)
        .collect::<Vec<_>>();
    allowed_edit_surface.sort();
    allowed_edit_surface.dedup();
    if allowed_edit_surface.is_empty() {
        allowed_edit_surface.push(".hoi4skill/work_package_runs/".to_string());
    }
    let root = mod_root.display().to_string();
    let mut missing_evidence = Vec::new();
    let mut unknown_facts = Vec::new();
    let mut blocked_until_verified = Vec::new();
    if !package_context_ok {
        missing_evidence.push(
            "package_context_refresh must generate current authoring contexts for every package"
                .to_string(),
        );
        blocked_until_verified.extend(package_context_blockers.clone());
    }
    let game_root_valid = if let Some(game_root) = value(map, "game-root") {
        let game_root = normalize_path(game_root)?;
        game_root.join("common").is_dir() && game_root.join("localisation").is_dir()
    } else {
        false
    };
    let strict_code_index = game_root_valid
        || mod_root.join(".hoi4skill").join("validation.json").exists()
        || map.flags.contains("strict-code-index-ready");
    if !strict_code_index {
        unknown_facts
            .push("Valid HOI4 game root or strict validation evidence is not current".to_string());
        blocked_until_verified.push(
            "rerun with --game-root <HOI4 root> or validate --strict-code-index first".to_string(),
        );
    }
    let status = if package_context_ok && strict_code_index {
        "READY_FOR_NARROW_WRITE"
    } else if package_context_ok {
        "VERIFY_FIRST"
    } else {
        "BLOCKED"
    };
    let verification_steps = vec![
        format!("hoi4skill large-mod-package-context-refresh --mod-root {root} --output .hoi4skill/package_context_refresh.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill check-text-alignment --mod-root {root} --input <request-or-workbook> --output .hoi4skill/text_alignment.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    let write_gate = EditContextWriteGate {
        status,
        verified_evidence: Vec::new(),
        allowed_edit_surface,
        missing_evidence,
        verification_steps,
        stop_conditions: large_mod_ai_context_contract_stop_conditions(),
    };
    let tag = value(map, "tag").unwrap_or("PROJECT");
    let prefix_storage;
    let prefix = if let Some(prefix) = value(map, "prefix") {
        prefix
    } else {
        prefix_storage = slugify(&blueprint.acronym, "mod");
        &prefix_storage
    };
    Ok(edit_context_ai_context_contract_json(
        mod_root,
        tag,
        prefix,
        strict_code_index,
        &write_gate,
        &unknown_facts,
        &blocked_until_verified,
    ))
}

pub(super) fn work_package_placeholder_preflight_input(
    input_templates: &[WorkPackageRunInputTemplate],
) -> Result<String, String> {
    let mut chunks = Vec::new();
    for template in input_templates {
        if !template.path.exists() {
            continue;
        }
        let text = read_text_document(&template.path)?;
        if text.contains('【') || text.contains('】') {
            chunks.push(format!(
                "# source: {}\n{}",
                template.path.display(),
                text.trim_end()
            ));
        }
    }
    Ok(chunks.join("\n\n"))
}

pub(super) fn large_mod_request_text_from_args(map: &ArgMap) -> Result<String, String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    Err("ingest-work-package-request requires --text, --request, or --input".to_string())
}

pub(crate) fn cmd_lane_isolation_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = large_mod_request_text_from_args(&map)
        .map_err(|_| "lane-isolation-audit requires --text, --request, or --input".to_string())?;
    let report = lane_isolation_audit_json(&text);
    let ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(
            "lane isolation audit failed; fix blockers before ingesting weak-AI output".to_string(),
        );
    }
    Ok(())
}
