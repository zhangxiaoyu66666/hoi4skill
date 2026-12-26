use super::*;
mod reports;

pub(super) fn work_package_run_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    output_dir: &Path,
    input_templates: &[WorkPackageRunInputTemplate],
    map: &ArgMap,
) -> EngineResult<String> {
    let root = mod_root.display().to_string();
    let package_token = package_token(package);
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    let game_root = value(map, "game-root")
        .map(str::to_string)
        .unwrap_or_else(|| "<HOI4 root>".to_string());
    let mod_paths = repeated_values(map, "mod-path")
        .iter()
        .map(|path| path.to_string())
        .collect::<Vec<_>>();
    let style_mods = repeated_values(map, "style-mod")
        .iter()
        .map(|path| path.to_string())
        .collect::<Vec<_>>();
    let request = value(map, "request").unwrap_or("");
    let changed_file = value(map, "changed-file")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{}.txt", package.id))
                .display()
                .to_string()
        });
    let text_source = value(map, "text-source")
        .or_else(|| value(map, "input"))
        .map(str::to_string)
        .unwrap_or_else(|| "<user request or authoring source>".to_string());
    let authoring_dir = output_dir.join("authoring");
    let lanes =
        work_package_run_content_lanes(package, tag.as_deref(), &namespace, &root, output_dir);
    let evidence_commands = work_package_run_evidence_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        &changed_file,
        &text_source,
    );
    let writer_commands = work_package_run_writer_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        tag.as_deref(),
        output_dir,
        &style_mods,
    );
    let gate_commands = work_package_run_gate_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        &changed_file,
        &text_source,
    );
    let artifacts = work_package_run_artifacts(package, &root, output_dir);
    let stop_conditions = work_package_run_stop_conditions();
    let can_author = start_state.blocked_by.is_empty();
    let requires_game_root = !value(map, "game-root")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);

    Ok(json::report_json(&reports::WorkPackageRun {
        schema: "hoi4skill.work_package_run.v1",
        r#mod: &blueprint.name,
        acronym: &blueprint.acronym,
        mod_root: &root,
        blueprint: &blueprint_path.to_string_lossy(),
        output_dir: &output_dir.to_string_lossy(),
        request,
        game_root: &game_root,
        mod_paths: &mod_paths,
        style_mods: &style_mods,
        package: reports::WorkPackageRunPackage {
            id: &package.id,
            kind: &package.kind,
            title: &package.title,
            token: &package_token,
            tag: tag.as_deref(),
            namespace: &namespace,
            state: &start_state.state,
            can_author,
            blocked_by: &start_state.blocked_by,
        },
        authoring_pack: reports::WorkPackageRunAuthoringPack {
            dir: &authoring_dir.to_string_lossy(),
            start: &authoring_dir.join("start.md").to_string_lossy(),
            plan: &authoring_dir.join("plan.json").to_string_lossy(),
            context: &authoring_dir.join("context.md").to_string_lossy(),
            assets: &authoring_dir.join("assets.md").to_string_lossy(),
            manifest: &authoring_dir.join("manifest.json").to_string_lossy(),
        },
        input_templates,
        content_lanes: json::embedded_rows(&lanes),
        ai_output_contract: json::embedded(&work_package_run_ai_output_contract_json()),
        evidence_commands: &evidence_commands,
        writer_commands: &writer_commands,
        gate_commands: &gate_commands,
        artifacts: json::embedded_rows(&artifacts),
        safety: reports::WorkPackageRunSafety {
            final_code_allowed: false,
            requires_game_root_before_final_code: requires_game_root,
            requires_strict_code_index: true,
            requires_text_alignment: true,
            requires_boundary_gate: true,
            requires_release_gate: true,
            blocked_until_writer_outputs_exist: true,
        },
        stop_conditions: &stop_conditions,
    }) + "\n")
}

pub(super) fn execute_work_package_run(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: &Path,
    output_dir: &Path,
    input_templates: &[WorkPackageRunInputTemplate],
    map: &ArgMap,
) -> EngineResult<WorkPackageRunExecution> {
    let mut steps = Vec::new();
    let game_root = value(map, "game-root").map(str::to_string);
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    if !start_state.blocked_by.is_empty() && !map.flags.contains("allow-blocked") {
        let error = format!(
            "package is blocked by dependency package(s): {}",
            start_state.blocked_by.join(", ")
        );
        steps.push(WorkPackageRunStep {
            kind: "preflight".to_string(),
            name: "dependency_gate".to_string(),
            command: "work_package_start_state".to_string(),
            status: "blocked".to_string(),
            error: Some(error.clone()),
        });
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            game_root.as_deref(),
            &steps,
            &error,
            map,
        );
    }
    let Some(game_root) = game_root
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    else {
        let error = "run-work-package --execute requires --game-root before writer execution";
        steps.push(WorkPackageRunStep {
            kind: "preflight".to_string(),
            name: "game_root_gate".to_string(),
            command: "require --game-root".to_string(),
            status: "blocked".to_string(),
            error: Some(error.to_string()),
        });
        return finish_failed_work_package_run(
            blueprint, package, mod_root, output_dir, None, &steps, error, map,
        );
    };
    for template in input_templates.iter().filter(|template| template.required) {
        if !template.path.exists() {
            let error = format!(
                "required input template is missing: {}",
                template.path.display()
            );
            steps.push(WorkPackageRunStep {
                kind: "preflight".to_string(),
                name: format!("input_template_{}", template.kind),
                command: template.path.display().to_string(),
                status: "missing".to_string(),
                error: Some(error.clone()),
            });
            return finish_failed_work_package_run(
                blueprint,
                package,
                mod_root,
                output_dir,
                Some(game_root),
                &steps,
                &error,
                map,
            );
        }
    }

    let tag = package_tag(package).unwrap_or_else(|| "TAG".to_string());
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), package_token(package));
    let mod_path_args = work_package_execute_mod_path_args(map);
    let inputs = output_dir.join("inputs");
    let report_dir = output_dir.join("execution");
    fs::create_dir_all(&report_dir).map_err(|e| format!("create {}: {e}", report_dir.display()))?;
    let style_mods = repeated_values(map, "style-mod");
    if !style_mods.is_empty() {
        let mut args = Vec::new();
        for style_mod in &style_mods {
            args.push("--style-mod".to_string());
            args.push(style_mod.to_string());
        }
        args.extend([
            "--language".to_string(),
            "all".to_string(),
            "--template".to_string(),
            "auto".to_string(),
            "--output".to_string(),
            inputs.join("style_context.md").display().to_string(),
        ]);
        let command_text = format!("hoi4skill work-package-style-context {}", args.join(" "));
        match cmd_work_package_style_context(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "pre_writer".to_string(),
                name: "style_context".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "pre_writer".to_string(),
                    name: "style_context".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &report_message(&err),
                    map,
                );
            }
        }
    }
    let before_snapshot = snapshot_work_package_allowed_files(mod_root, package)?;
    let mut writer_steps = vec![
        (
            "author_intent",
            "author-intent",
            vec![
                "--input".to_string(),
                inputs.join("intent.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir.join("author_intent.json").display().to_string(),
            ],
            cmd_author_intent as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "compile_intent",
            "compile-intent",
            vec![
                "--input".to_string(),
                inputs.join("intent.txt").display().to_string(),
                "--kind".to_string(),
                "auto".to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--strict-code-index".to_string(),
                "--require-final-code".to_string(),
                "--output".to_string(),
                report_dir.join("compile_intent.json").display().to_string(),
            ],
            cmd_compile_intent as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "apply_focus_layout",
            "apply-focus-layout",
            vec![
                "--input".to_string(),
                inputs.join("focus_layout.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_focus_layout.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_focus_layout as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "apply_event_cards",
            "apply-event-cards",
            vec![
                "--input".to_string(),
                inputs.join("event_cards.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_event_cards.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_event_cards as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "apply_feature_cards",
            "apply-feature-cards",
            vec![
                "--input".to_string(),
                inputs.join("feature_cards.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_feature_cards.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_feature_cards as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "dynamic_modifier_change",
            "plan-dynamic-modifier-change",
            vec![
                "--input".to_string(),
                inputs
                    .join("dynamic_modifier_intent.txt")
                    .display()
                    .to_string(),
                "--execute".to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("dynamic_modifier_change_plan.json")
                    .display()
                    .to_string(),
            ],
            cmd_plan_dynamic_modifier_change as fn(&[String]) -> EngineResult<()>,
        ),
    ];
    if map.flags.contains("apply-localisation") {
        writer_steps.push((
            "translate_localisation_apply",
            "translate-localisation",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--from".to_string(),
                "english".to_string(),
                "--to".to_string(),
                "simp_chinese".to_string(),
                "--translated-input".to_string(),
                inputs
                    .join("translated_l_simp_chinese.yml")
                    .display()
                    .to_string(),
                "--apply".to_string(),
                "--report".to_string(),
                report_dir
                    .join("translation_apply.json")
                    .display()
                    .to_string(),
            ],
            cmd_translate_localisation as fn(&[String]) -> EngineResult<()>,
        ));
    }
    for (_, _, args, _) in &mut writer_steps {
        args.extend(mod_path_args.clone());
    }
    let mut placeholder_preflight_done = false;
    for (name, command, args, runner) in writer_steps {
        if !placeholder_preflight_done && is_work_package_mutating_writer(name) {
            let placeholder_preflight_text =
                work_package_placeholder_preflight_input(input_templates)?;
            let placeholder_preflight_input = report_dir.join("placeholder_preflight_input.txt");
            fs::write(&placeholder_preflight_input, &placeholder_preflight_text)
                .map_err(|e| format!("write {}: {e}", placeholder_preflight_input.display()))?;
            let mut placeholder_preflight_args = vec![
                "--input".to_string(),
                placeholder_preflight_input.display().to_string(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--output".to_string(),
                report_dir
                    .join("placeholder_plan.json")
                    .display()
                    .to_string(),
            ];
            placeholder_preflight_args.extend(mod_path_args.clone());
            let placeholder_preflight_command = format!(
                "hoi4skill author-placeholder-plan {}",
                placeholder_preflight_args.join(" ")
            );
            match cmd_author_placeholder_plan(&placeholder_preflight_args) {
                Ok(()) => steps.push(WorkPackageRunStep {
                    kind: "pre_writer".to_string(),
                    name: "placeholder_plan".to_string(),
                    command: placeholder_preflight_command,
                    status: "ok".to_string(),
                    error: None,
                }),
                Err(err) => {
                    steps.push(WorkPackageRunStep {
                        kind: "pre_writer".to_string(),
                        name: "placeholder_plan".to_string(),
                        command: placeholder_preflight_command,
                        status: "failed".to_string(),
                        error: Some(err.to_string()),
                    });
                    return finish_failed_work_package_run(
                        blueprint,
                        package,
                        mod_root,
                        output_dir,
                        Some(game_root),
                        &steps,
                        &report_message(&err),
                        map,
                    );
                }
            }
            placeholder_preflight_done = true;
        }
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "writer".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                if is_non_blocking_work_package_writer(name) {
                    steps.push(WorkPackageRunStep {
                        kind: "writer_audit".to_string(),
                        name: name.to_string(),
                        command: command_text,
                        status: "needs_review".to_string(),
                        error: Some(err.to_string()),
                    });
                    continue;
                }
                steps.push(WorkPackageRunStep {
                    kind: "writer".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &report_message(&err),
                    map,
                );
            }
        }
    }
    let plain_localisation_entries =
        plain_localisation_entries_from_request(value(map, "request").unwrap_or_default(), &prefix);
    if !plain_localisation_entries.is_empty() {
        let loc_path = target_localisation_path(mod_root, &tag);
        let command_text = format!(
            "hoi4skill apply-plain-localisation --mod-root {} --tag {} --prefix {} --request <author request>",
            mod_root.display(),
            tag,
            prefix
        );
        match append_localisation_entries(&loc_path, &plain_localisation_entries) {
            Ok(_) => steps.push(WorkPackageRunStep {
                kind: "writer".to_string(),
                name: "apply_plain_localisation".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                let err = err.to_string();
                steps.push(WorkPackageRunStep {
                    kind: "writer".to_string(),
                    name: "apply_plain_localisation".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &err,
                    map,
                );
            }
        }
    }
    let changed_paths = diff_work_package_allowed_files(mod_root, package, &before_snapshot)?;
    let changed_file_path = write_work_package_run_changed_file(mod_root, package, &changed_paths)?;
    steps.push(WorkPackageRunStep {
        kind: "post_gate".to_string(),
        name: "changed_file".to_string(),
        command: changed_file_path.display().to_string(),
        status: "ok".to_string(),
        error: None,
    });
    if let Err(err) = run_work_package_post_gates(
        package,
        mod_root,
        output_dir,
        &changed_file_path,
        &mut steps,
    ) {
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            Some(game_root),
            &steps,
            &report_message(&err),
            map,
        );
    }
    if let Err(err) = run_work_package_success_evidence(
        package,
        mod_root,
        output_dir,
        &changed_file_path,
        &mut steps,
        map,
    ) {
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            Some(game_root),
            &steps,
            &report_message(&err),
            map,
        );
    }
    let report = work_package_run_execution_report_json(
        blueprint,
        package,
        mod_root,
        output_dir,
        Some(game_root),
        "ok",
        &steps,
        None,
        None,
    );
    Ok(WorkPackageRunExecution {
        ok: true,
        report,
        repair_bundle: None,
    })
}

pub(super) fn work_package_execute_mod_path_args(map: &ArgMap) -> Vec<String> {
    repeated_values(map, "mod-path")
        .into_iter()
        .flat_map(|path| ["--mod-path".to_string(), path.to_string()])
        .collect()
}

pub(super) fn run_work_package_post_gates(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    changed_file_path: &Path,
    steps: &mut Vec<WorkPackageRunStep>,
) -> EngineResult<()> {
    let post_dir = output_dir.join("post_gates");
    fs::create_dir_all(&post_dir).map_err(|e| format!("create {}: {e}", post_dir.display()))?;
    let gates: Vec<(&str, &str, Vec<String>, fn(&[String]) -> EngineResult<()>)> = vec![
        (
            "boundary_gate",
            "check-work-package-boundary",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--changed-file".to_string(),
                changed_file_path.display().to_string(),
                "--strict-names".to_string(),
                "--fail-on-violation".to_string(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("boundary_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_check_work_package_boundary as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "package_status",
            "work-package-status",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("status_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_status as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "package_readiness",
            "work-package-readiness",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("readiness_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_readiness as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "package_handoff",
            "work-package-handoff",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("handoff_{}.md", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_handoff as fn(&[String]) -> EngineResult<()>,
        ),
    ];
    for (name, command, args, runner) in gates {
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "post_gate".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "post_gate".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return Err(err);
            }
        }
    }
    let summary_path = post_dir.join("post_gates.json");
    let summary = work_package_run_steps_json("hoi4skill.work_package_post_gates.v1", steps);
    fs::write(&summary_path, summary)
        .map_err(|e| format!("write {}: {e}", summary_path.display()))?;
    Ok(())
}

pub(crate) fn run_work_package_success_evidence(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    changed_file_path: &Path,
    steps: &mut Vec<WorkPackageRunStep>,
    map: &ArgMap,
) -> EngineResult<()> {
    let evidence_dir = output_dir.join("evidence");
    fs::create_dir_all(&evidence_dir)
        .map_err(|e| format!("create {}: {e}", evidence_dir.display()))?;
    let playtest_report = mod_root
        .join(".hoi4skill")
        .join(format!("playtest_{}.json", package.id));
    let playtest_plan = mod_root.join(".hoi4skill").join("playtest_plan.json");
    let playtest_gate = mod_root.join(".hoi4skill").join("playtest_gate.json");
    let package_text_alignment = mod_root
        .join(".hoi4skill")
        .join(format!("text_alignment_{}.json", package.id));
    let package_validation = mod_root
        .join(".hoi4skill")
        .join(format!("validation_{}.json", package.id));
    let package_content_audit = mod_root
        .join(".hoi4skill")
        .join(format!("content_audit_{}.json", package.id));
    let package_sample_acceptance = mod_root
        .join(".hoi4skill")
        .join(format!("sample_acceptance_{}.json", package.id));
    let content_audit = mod_root.join(".hoi4skill").join("content_audit.json");
    let evidence_pack = mod_root.join(".hoi4skill").join("evidence_pack.json");
    let review_brief = mod_root.join(".hoi4skill").join("review_brief.md");
    let release_gate = mod_root.join(".hoi4skill").join("release_gate.json");
    let run_manifest = output_dir.join("run.json");
    let expected_texts =
        author_request_alignment_expectations(value(map, "request").unwrap_or_default());
    if !expected_texts.is_empty() {
        let mut text_alignment_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            package_text_alignment.display().to_string(),
        ];
        for text in &expected_texts {
            text_alignment_args.push("--expect-text".to_string());
            text_alignment_args.push(text.clone());
        }
        let command_text = format!(
            "hoi4skill check-text-alignment {}",
            text_alignment_args.join(" ")
        );
        match cmd_check_text_alignment(&text_alignment_args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: "package_text_alignment".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: "package_text_alignment".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return Err(err);
            }
        }
    }

    let changed_paths = read_changed_paths_file(changed_file_path)?;
    if value(map, "game-root").is_none() {
        steps.push(WorkPackageRunStep {
            kind: "evidence".to_string(),
            name: "package_validation".to_string(),
            command: format!(
                "hoi4skill validate {} --game-root <missing>",
                mod_root.display()
            ),
            status: "skipped".to_string(),
            error: None,
        });
    } else if !changed_paths.is_empty() {
        let mut validation_args = vec![
            mod_root.display().to_string(),
            "--game-root".to_string(),
            require_value(map, "game-root")?.to_string(),
            "--strict-code-index".to_string(),
            "--changed-only".to_string(),
            "--output".to_string(),
            package_validation.display().to_string(),
        ];
        for mod_path in repeated_values(map, "mod-path") {
            validation_args.push("--mod-path".to_string());
            validation_args.push(mod_path.to_string());
        }
        for changed in &changed_paths {
            validation_args.push("--changed".to_string());
            validation_args.push(changed.clone());
        }
        for text in &expected_texts {
            validation_args.push("--expect-text".to_string());
            validation_args.push(text.clone());
        }
        let command_text = format!("hoi4skill validate {}", validation_args.join(" "));
        match cmd_validate(&validation_args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: "package_validation".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: "package_validation".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return Err(err);
            }
        }
    } else {
        steps.push(WorkPackageRunStep {
            kind: "evidence".to_string(),
            name: "package_validation".to_string(),
            command: format!(
                "hoi4skill validate {} --changed-only <no changed files>",
                mod_root.display()
            ),
            status: "skipped".to_string(),
            error: None,
        });
    }

    let args_and_runners: Vec<(&str, &str, Vec<String>, fn(&[String]) -> EngineResult<()>)> = vec![
        (
            "playtest_report_skeleton",
            "work-package-playtest-report",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--result".to_string(),
                "needs_review".to_string(),
                "--summary".to_string(),
                "auto-generated after writer execution; launch HOI4 and verify focus/event/decision/national-spirit/dynamic-modifier/localisation loop before marking passed".to_string(),
                "--finding".to_string(),
                "manual in-game playtest not completed".to_string(),
                "--evidence".to_string(),
                run_manifest.display().to_string(),
                "--evidence".to_string(),
                changed_file_path.display().to_string(),
                "--output".to_string(),
                playtest_report.display().to_string(),
            ],
            cmd_work_package_playtest_report as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "playtest_plan",
            "large-mod-playtest-plan",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                playtest_plan.display().to_string(),
            ],
            cmd_large_mod_playtest_plan as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "playtest_gate",
            "large-mod-playtest-gate",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                playtest_gate.display().to_string(),
            ],
            cmd_large_mod_playtest_gate as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "package_content_audit",
            "large-mod-content-audit",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                package_content_audit.display().to_string(),
            ],
            cmd_large_mod_content_audit as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "content_audit",
            "large-mod-content-audit",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                content_audit.display().to_string(),
            ],
            cmd_large_mod_content_audit as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "package_sample_acceptance",
            "large-mod-sample-acceptance",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--check-written".to_string(),
                "--require-accepted".to_string(),
                "--output".to_string(),
                package_sample_acceptance.display().to_string(),
            ],
            cmd_large_mod_sample_acceptance as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "evidence_pack",
            "large-mod-evidence-pack",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                evidence_pack.display().to_string(),
            ],
            cmd_large_mod_evidence_pack as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "review_brief",
            "large-mod-review-brief",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                review_brief.display().to_string(),
            ],
            cmd_large_mod_review_brief as fn(&[String]) -> EngineResult<()>,
        ),
        (
            "release_gate_snapshot",
            "large-mod-release-gate",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                release_gate.display().to_string(),
            ],
            cmd_large_mod_release_gate as fn(&[String]) -> EngineResult<()>,
        ),
    ];
    for (name, command, args, runner) in args_and_runners {
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.to_string()),
                });
                return Err(err);
            }
        }
    }
    let summary_path = evidence_dir.join("evidence_steps.json");
    let summary = work_package_run_steps_json("hoi4skill.work_package_success_evidence.v1", steps);
    fs::write(&summary_path, summary)
        .map_err(|e| format!("write {}: {e}", summary_path.display()))?;
    if map.flags.contains("require-playtest-pass") {
        return Err(
            EngineError::Analysis("run-work-package generated a needs_review playtest skeleton; rerun after real in-game playtest evidence is attached".to_string()),
        );
    }
    Ok(())
}

pub(super) fn finish_failed_work_package_run(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> EngineResult<WorkPackageRunExecution> {
    let repair_bundle = write_work_package_run_repair_bundle(
        blueprint, package, mod_root, output_dir, game_root, steps, error, map,
    )?;
    let report = work_package_run_execution_report_json(
        blueprint,
        package,
        mod_root,
        output_dir,
        game_root,
        "failed",
        steps,
        Some(error),
        Some(&repair_bundle),
    );
    Ok(WorkPackageRunExecution {
        ok: false,
        report,
        repair_bundle: Some(repair_bundle),
    })
}

pub(super) fn write_work_package_run_repair_bundle(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> EngineResult<PathBuf> {
    let repair_dir = mod_root
        .join(".hoi4skill")
        .join(format!("repair_bundle_{}", package.id));
    fs::create_dir_all(&repair_dir).map_err(|e| format!("create {}: {e}", repair_dir.display()))?;
    let failed_output_path = repair_dir.join("failed_output.md");
    let repair_prompt_path = repair_dir.join("repair_prompt.md");
    let input_repair_prompt_path = repair_dir.join("input_repair_prompt.md");
    let repair_bundle_path = repair_dir.join("repair_bundle.json");
    let failed_output = work_package_run_failed_output_markdown(
        blueprint, package, mod_root, output_dir, game_root, steps, error,
    );
    fs::write(&failed_output_path, &failed_output)
        .map_err(|e| format!("write {}: {e}", failed_output_path.display()))?;
    let retrieved_context = write_work_package_run_retrieved_repair_context(
        package,
        mod_root,
        output_dir,
        &repair_dir,
        game_root,
        steps,
        error,
        map,
    )?;
    let edit_context_path = output_dir.join("authoring").join("context.md");
    let edit_context = try_read_utf8_lossy(&edit_context_path).unwrap_or_else(|_| {
        format!(
            "# Work Package {}\n\nNo authoring context was available.",
            package.id
        )
    });
    let failed_output_input = (failed_output_path.clone(), failed_output.clone());
    let retrieved_context_input = (
        retrieved_context.markdown_path.clone(),
        retrieved_context.markdown.clone(),
    );
    let repair_prompt = render_ai_repair_prompt(
        value(map, "request"),
        &edit_context_path,
        &edit_context,
        Some(&retrieved_context_input),
        Some(&failed_output_input),
        80_000,
        40_000,
        40_000,
    );
    fs::write(&repair_prompt_path, repair_prompt)
        .map_err(|e| format!("write {}: {e}", repair_prompt_path.display()))?;
    let input_repair_prompt = work_package_input_repair_prompt_markdown(
        package,
        mod_root,
        output_dir,
        game_root,
        &failed_output_path,
        &retrieved_context.markdown_path,
        &repair_bundle_path,
        value(map, "request"),
    );
    fs::write(&input_repair_prompt_path, input_repair_prompt)
        .map_err(|e| format!("write {}: {e}", input_repair_prompt_path.display()))?;
    let artifacts = [
        ("failed_output_pack", failed_output_path.clone()),
        (
            "retrieved_code_context",
            retrieved_context.markdown_path.clone(),
        ),
        (
            "retrieved_code_context_json",
            retrieved_context.json_path.clone(),
        ),
        ("ai_repair_prompt", repair_prompt_path.clone()),
        ("input_repair_prompt", input_repair_prompt_path.clone()),
        ("run_manifest", output_dir.join("run.json")),
        ("execution_report", output_dir.join("execution_report.json")),
    ]
    .into_iter()
    .map(|(name, path)| reports::RepairArtifact {
        name,
        path: path.display().to_string(),
    })
    .collect::<Vec<_>>();
    let next_commands = vec![
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
            repair_bundle_path.display()
        ),
        format!(
            "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
            mod_root.display(),
            package.id
        ),
        format!(
            "hoi4skill large-mod-release-gate --mod-root {} --output {}",
            mod_root.display(),
            work_package_run_report_path(&mod_root.display().to_string(), "release_gate.json")
        ),
    ];
    let bundle = json::report_json(&reports::AiRepairBundle {
        schema: "hoi4skill.ai_repair_bundle.v1",
        status: "repair_prompt_ready",
        validation_ok: false,
        mod_root: &mod_root.to_string_lossy(),
        game_root,
        output_dir: &repair_dir.to_string_lossy(),
        package: &package.id,
        source: "run-work-package",
        retrieval_status: &retrieved_context.status,
        artifacts: &artifacts,
        next_commands: &next_commands,
    }) + "\n";
    fs::write(&repair_bundle_path, bundle)
        .map_err(|e| format!("write {}: {e}", repair_bundle_path.display()))?;
    Ok(repair_bundle_path)
}

pub(super) fn write_work_package_run_retrieved_repair_context(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    repair_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> EngineResult<WorkPackageRunRetrievedRepairContext> {
    let markdown_path = repair_dir.join("retrieved_code_context.md");
    let json_path = repair_dir.join("retrieved_code_context.json");
    let inputs = output_dir.join("inputs");
    let texts = [
        "intent.txt",
        "focus_layout.txt",
        "event_cards.txt",
        "feature_cards.txt",
        "dynamic_modifier_intent.txt",
        "localisation_placeholders.txt",
    ]
    .into_iter()
    .filter_map(|name| try_read_utf8_lossy(&inputs.join(name)).ok());
    let queries =
        work_package_run_repair_queries(package, steps, error, value(map, "request"), texts);
    let context = build_work_package_run_retrieved_repair_context(
        package, mod_root, game_root, &queries, map,
    );
    fs::write(&markdown_path, &context.markdown)
        .map_err(|e| format!("write {}: {e}", markdown_path.display()))?;
    fs::write(&json_path, &context.json)
        .map_err(|e| format!("write {}: {e}", json_path.display()))?;
    Ok(WorkPackageRunRetrievedRepairContext {
        status: context.status,
        markdown_path,
        json_path,
        markdown: context.markdown,
    })
}

pub(super) fn build_work_package_run_retrieved_repair_context(
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    queries: &[String],
    map: &ArgMap,
) -> WorkPackageRunRetrievedRepairPayload {
    let Some(game_root) = game_root.filter(|value| !value.trim().is_empty()) else {
        return work_package_run_retrieved_repair_unavailable(
            package,
            mod_root,
            None,
            queries,
            "missing_game_root",
            "No --game-root was available, so local HOI4 code retrieval was not possible.",
        );
    };
    let game_root_path = match normalize_path(game_root) {
        Ok(path) => path,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not normalize --game-root: {err}"),
            );
        }
    };
    let dependency_roots = match dependency_mod_roots(map) {
        Ok(paths) => paths,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not resolve --mod-path dependencies: {err}"),
            );
        }
    };
    let index = match build_game_index_with_mod_paths(&game_root_path, &dependency_roots) {
        Ok(index) => index,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not build local strict code index: {err}"),
            );
        }
    };
    let library_path = value(map, "code-library")
        .map(normalize_path)
        .transpose()
        .ok()
        .flatten();
    let libraries = ensure_clausewitz_libraries(&game_root_path, &[], library_path.as_deref())
        .unwrap_or_default();
    let mut symbols = Vec::new();
    push_exact_indexed_symbols_from_queries(&mut symbols, &index, queries);
    for query in queries.iter().take(10) {
        for symbol in related_code_symbol_matches(&index, query, None, 6) {
            if !symbols.iter().any(|existing: &CodeSymbolMatch| {
                existing.category == symbol.category
                    && existing.kind == symbol.kind
                    && existing.symbol == symbol.symbol
            }) {
                symbols.push(symbol);
            }
            if symbols.len() >= 30 {
                break;
            }
        }
        if symbols.len() >= 30 {
            break;
        }
    }
    let mut examples = Vec::new();
    if !libraries.is_empty() {
        for query in queries.iter().take(8) {
            if let Ok(found) = query_clausewitz_libraries(&libraries, query, None, 3) {
                for example in found {
                    if !examples.iter().any(|existing: &ClausewitzExample| {
                        existing.system == example.system
                            && existing.symbol == example.symbol
                            && existing.source == example.source
                    }) {
                        examples.push(example);
                    }
                    if examples.len() >= 12 {
                        break;
                    }
                }
            }
            if examples.len() >= 12 {
                break;
            }
        }
    }
    let status = if symbols.is_empty() && examples.is_empty() {
        "no_matches"
    } else {
        "ok"
    };
    let markdown = work_package_run_retrieved_repair_markdown(
        package,
        mod_root,
        Some(game_root),
        status,
        queries,
        &symbols,
        &examples,
        None,
    );
    let json = work_package_run_retrieved_repair_json(
        package,
        mod_root,
        Some(game_root),
        status,
        queries,
        &symbols,
        &examples,
        None,
    );
    WorkPackageRunRetrievedRepairPayload {
        status: status.to_string(),
        markdown,
        json,
    }
}

pub(crate) fn ai_output_insurance_queries(
    package: &WorkPackage,
    source: &str,
    map: &ArgMap,
) -> Vec<String> {
    plan_ai_output_insurance_queries(package, source, value(map, "request"))
}

pub(super) fn command_reports(
    mod_root: Option<&Path>,
    map: &ArgMap,
    scope: LargeModReportScope,
) -> EngineResult<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for report in repeated_values(map, "report") {
        paths.push(normalize_path(report)?);
    }
    if let Some(root) = mod_root {
        let found = collect_large_mod_reports(root, scope)?;
        if paths.is_empty() {
            return Ok(found);
        }
        paths.extend(found);
    }
    paths.sort_unstable();
    paths.dedup();
    Ok(paths)
}

pub(super) fn collect_boundary_changed_paths(
    map: &ArgMap,
    mod_root: Option<&Path>,
) -> EngineResult<Vec<String>> {
    let mut changed = repeated_values(map, "changed")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if let Some(changed_file) = value(map, "changed-file") {
        let path = normalize_path(changed_file)?;
        let text = try_read_utf8_lossy(&path)?;
        changed.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_string),
        );
    }
    if map.flags.contains("from-git")
        || map.flags.contains("changed-from-git")
        || map.flags.contains("git")
    {
        let git_root = if let Some(root) = value(map, "git-root") {
            normalize_path(root)?
        } else {
            mod_root
                .ok_or_else(|| "missing --mod-root or --git-root for --from-git".to_string())?
                .to_path_buf()
        };
        changed.extend(collect_git_changed_paths(&git_root)?);
    }
    changed.sort();
    changed.dedup();
    if changed.is_empty() {
        return Err(EngineError::Analysis(
            "missing --changed, --changed-file, or --from-git".to_string(),
        ));
    }
    Ok(changed)
}

pub(crate) fn collect_git_changed_paths(root: &Path) -> EngineResult<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("status")
        .arg("--porcelain=v1")
        .arg("-z")
        .arg("--untracked-files=all")
        .output()
        .map_err(|err| format!("run git status in {}: {err}", root.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(EngineError::Analysis(format!(
            "git status failed in {}{}",
            root.display(),
            if stderr.is_empty() {
                String::new()
            } else {
                format!(": {stderr}")
            }
        )));
    }
    Ok(parse_git_porcelain_z_changed_paths(&output.stdout))
}

pub(super) fn work_package_playtest_report_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    map: &ArgMap,
    result: &str,
    findings: &[String],
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let ok = result == "passed";
    let status = if ok { "ok" } else { "needs_review" };
    let mut summary = repeated_values(map, "summary")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if summary.is_empty() {
        summary.push(if ok {
            "package playtest passed".to_string()
        } else {
            "package playtest needs review".to_string()
        });
    }
    let evidence = repeated_values(map, "evidence")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let focus = large_mod_playtest_focus(package);
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"
        ),
        format!(
            "hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"
        ),
        format!(
            "hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"
        ),
    ];
    json::report_json(&reports::PlaytestReport {
        schema: "hoi4skill.playtest_report.v1",
        ok,
        status,
        result,
        r#mod: &blueprint.name,
        acronym: &blueprint.acronym,
        mod_root: &root,
        blueprint: &blueprint_path.to_string_lossy(),
        package: &package.id,
        kind: &package.kind,
        title: &package.title,
        tester: value(map, "tester"),
        summary: &summary,
        finding_count: findings.len(),
        findings,
        evidence: &evidence,
        playtest_focus: &focus,
        validation_report: value(map, "validation-report"),
        error_log_report: value(map, "error-log-report"),
        save_file: value(map, "save"),
        next_commands: &next_commands,
        stop_conditions: &work_package_playtest_report_stop_conditions(),
    }) + "\n"
}
