use super::*;

pub(crate) fn cmd_gui_runtime_visual_matrix(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let visual_reports = repeated_values(&map, "visual-smoke")
        .into_iter()
        .chain(repeated_values(&map, "gui-visual-smoke"))
        .chain(repeated_values(&map, "visual-report"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let visual_probes = repeated_values(&map, "runtime-visual-probe")
        .into_iter()
        .chain(repeated_values(&map, "gui-runtime-visual-probe"))
        .chain(repeated_values(&map, "visual-probe"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let screenshot_reports = repeated_values(&map, "runtime-screenshot")
        .into_iter()
        .chain(repeated_values(&map, "gui-runtime-screenshot"))
        .chain(repeated_values(&map, "screenshot-report"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let required_resolutions = repeated_values(&map, "require-resolution")
        .into_iter()
        .chain(repeated_values(&map, "resolution"))
        .map(normalize_gui_matrix_token)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let required_scales = repeated_values(&map, "require-ui-scale")
        .into_iter()
        .chain(repeated_values(&map, "ui-scale"))
        .chain(repeated_values(&map, "scale"))
        .map(normalize_gui_matrix_token)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let min_visual_reports = value(&map, "min-visual-reports")
        .or_else(|| value(&map, "min-report-count"))
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or_else(|| required_resolutions.len().max(required_scales.len()).max(1));
    let require_visual_probe = map.flags.contains("require-visual-probe")
        || map.flags.contains("require-runtime-visual-probe");
    let require_screenshot_report = map.flags.contains("require-runtime-screenshot")
        || map.flags.contains("require-screenshot-report");
    let require_screenshot_hash =
        map.flags.contains("require-screenshot-hash") || map.flags.contains("require-hash");
    let report = gui_runtime_visual_matrix_report_json(
        &mod_root,
        &visual_reports,
        &visual_probes,
        &screenshot_reports,
        &required_resolutions,
        &required_scales,
        min_visual_reports,
        require_visual_probe,
        require_screenshot_report,
        require_screenshot_hash,
    );
    let ready = status_json_top_level_bool_field_has_value(&report, "visual_matrix_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-runtime-visual-matrix did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_text_fit_matrix(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let visual_reports = repeated_values(&map, "visual-smoke")
        .into_iter()
        .chain(repeated_values(&map, "gui-visual-smoke"))
        .chain(repeated_values(&map, "visual-report"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let text_fit_reports = repeated_values(&map, "text-fit-report")
        .into_iter()
        .chain(repeated_values(&map, "text-report"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let required_resolutions = repeated_values(&map, "require-resolution")
        .into_iter()
        .chain(repeated_values(&map, "resolution"))
        .map(normalize_gui_matrix_token)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let required_scales = repeated_values(&map, "require-ui-scale")
        .into_iter()
        .chain(repeated_values(&map, "ui-scale"))
        .chain(repeated_values(&map, "scale"))
        .map(normalize_gui_matrix_token)
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let require_no_overflow = !map.flags.contains("allow-overflow");
    let require_reports =
        map.flags.contains("require-text-fit-report") || map.flags.contains("require-text-reports");
    let report = gui_runtime_text_fit_matrix_report_json(
        &mod_root,
        &visual_reports,
        &text_fit_reports,
        &required_resolutions,
        &required_scales,
        require_no_overflow,
        require_reports,
    );
    let ready = status_json_top_level_bool_field_has_value(&report, "text_fit_matrix_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-runtime-text-fit-matrix did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_game_smoke_plan(args: &[String]) -> EngineResult<()> {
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
        .ok_or_else(|| "gui-game-smoke-plan requires --game-root <HOI4 root>".to_string())?;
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
    let visual_smoke_plan = value(&map, "visual-smoke-plan")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("gui_visual_smoke_plan.json")
        });
    let report = gui_request_game_smoke_plan_json(
        &mod_root,
        &game_root,
        &apply_report,
        &visual_smoke_plan,
        code_passed,
    );
    let exe_exists = game_root.join("hoi4.exe").is_file();
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !(code_passed && exe_exists) {
        return Err(EngineError::Analysis(
            "gui-game-smoke-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_launch_plan(args: &[String]) -> EngineResult<()> {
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
        .ok_or_else(|| "gui-runtime-launch-plan requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let report =
        gui_runtime_launch_plan_json(&mod_root, &game_root, apply_report.as_deref(), window_name);
    let launch_plan_ready =
        status_json_top_level_bool_field_has_value(&report, "launch_plan_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !launch_plan_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-launch-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_open_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?;
    let game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    if let Some(game_root) = &game_root {
        if !game_root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "game root does not exist: {}",
                game_root.display()
            )));
        }
    }
    let strict_code_index = map.flags.contains("strict-code-index")
        || map.flags.contains("require-code-index")
        || game_root.is_some();
    if strict_code_index && game_root.is_none() {
        return Err(EngineError::Analysis(
            "gui-runtime-open-plan --strict-code-index requires --game-root <HOI4 root>"
                .to_string(),
        ));
    }
    let code_index = if let Some(game_root) = &game_root {
        let mut code_index_roots =
            dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), true)?;
        code_index_roots.push(mod_root.clone());
        code_index_roots = dedupe_paths(code_index_roots);
        Some(build_game_index_with_mod_paths(
            game_root,
            &code_index_roots,
        )?)
    } else {
        None
    };
    let runtime_launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?;
    let country_tag = value(&map, "country-tag").or_else(|| value(&map, "tag"));
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let gui_kind = value(&map, "gui-kind")
        .or_else(|| value(&map, "kind"))
        .unwrap_or("");
    let parent_window_token = value(&map, "parent-window-token")
        .or_else(|| value(&map, "parent-window"))
        .or_else(|| value(&map, "parent-token"));
    let map_window = value(&map, "map-window").or_else(|| value(&map, "map-window-name"));
    let decision_category = value(&map, "decision-category")
        .or_else(|| value(&map, "decision-category-id"))
        .or_else(|| value(&map, "category"));
    let decision_id = value(&map, "decision-id").or_else(|| value(&map, "decision"));
    let require_decision_route = map.flags.contains("require-decision-route")
        || map.flags.contains("require-decision-gui")
        || gui_kind.eq_ignore_ascii_case("decision_attached")
        || decision_category.is_some();
    let require_decision_id = map.flags.contains("require-decision-id") || decision_id.is_some();
    let open_flag = value(&map, "open-flag").or_else(|| value(&map, "flag"));
    let open_effect = value(&map, "open-effect").or_else(|| value(&map, "effect"));
    let click_target = value(&map, "click-target")
        .or_else(|| value(&map, "target-widget"))
        .or_else(|| value(&map, "button"));
    let expected_tokens = repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let report = gui_runtime_open_plan_json(
        &mod_root,
        apply_report.as_deref(),
        runtime_launch_plan.as_deref(),
        Some(gui_kind),
        country_tag,
        window_name,
        parent_window_token,
        map_window,
        decision_category,
        decision_id,
        open_flag,
        open_effect,
        click_target,
        &expected_tokens,
        map.flags.contains("require-country"),
        require_decision_route,
        require_decision_id,
        strict_code_index,
        code_index.as_ref(),
    )?;
    let open_plan_ready =
        status_json_top_level_bool_field_has_value(&report, "open_plan_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !open_plan_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-open-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_session_plan(args: &[String]) -> EngineResult<()> {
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
        .transpose()?;
    if let Some(game_root) = &game_root {
        if !game_root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "game root does not exist: {}",
                game_root.display()
            )));
        }
    }
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?;
    let launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?;
    let open_plan = value(&map, "runtime-open-plan")
        .or_else(|| value(&map, "open-plan"))
        .or_else(|| value(&map, "gui-runtime-open-plan"))
        .map(normalize_path)
        .transpose()?;
    let runner = value(&map, "runtime-runner")
        .or_else(|| value(&map, "runner-report"))
        .or_else(|| value(&map, "gui-runtime-runner"))
        .map(normalize_path)
        .transpose()?;
    let baseline = value(&map, "baseline")
        .or_else(|| value(&map, "error-log-baseline"))
        .map(normalize_path)
        .transpose()?;
    let error_log = value(&map, "error-log")
        .or_else(|| value(&map, "error-log-input"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(user_documents_hoi4_error_log_path);
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "screenshot-output"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let country_tag = value(&map, "country-tag").or_else(|| value(&map, "tag"));
    let open_flag = value(&map, "open-flag").or_else(|| value(&map, "flag"));
    let open_effect = value(&map, "open-effect").or_else(|| value(&map, "effect"));
    let click_target = value(&map, "click-target")
        .or_else(|| value(&map, "target-widget"))
        .or_else(|| value(&map, "button"));
    let expected_tokens = repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_country = map.flags.contains("require-country")
        || country_tag.is_some()
        || map.flags.contains("country-required");
    let report = gui_runtime_session_plan_json(
        &mod_root,
        game_root.as_deref(),
        apply_report.as_deref(),
        launch_plan.as_deref(),
        open_plan.as_deref(),
        runner.as_deref(),
        baseline.as_deref(),
        &error_log,
        screenshot.as_deref(),
        country_tag,
        window_name,
        open_flag,
        open_effect,
        click_target,
        &expected_tokens,
        require_open_plan,
        require_country,
    )?;
    let ready = status_json_top_level_bool_field_has_value(&report, "session_plan_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-runtime-session-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_runner(args: &[String]) -> EngineResult<()> {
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
        .ok_or_else(|| "gui-runtime-runner requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let runtime_session_plan = value(&map, "runtime-session-plan")
        .or_else(|| value(&map, "session-plan"))
        .or_else(|| value(&map, "gui-runtime-session-plan"))
        .map(normalize_path)
        .transpose()?;
    let session_text = read_optional_existing_report(runtime_session_plan.as_deref())?;
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "apply_report").map(PathBuf::from));
    let runtime_launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            status_json_string_field(&session_text, "runtime_launch_plan").map(PathBuf::from)
        });
    let error_log = value(&map, "error-log")
        .or_else(|| value(&map, "error-log-input"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "error_log").map(PathBuf::from))
        .unwrap_or_else(user_documents_hoi4_error_log_path);
    let baseline_output = value(&map, "baseline-output")
        .or_else(|| value(&map, "error-log-baseline-output"))
        .or_else(|| value(&map, "baseline"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "baseline").map(PathBuf::from))
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("gui_runtime_error_baseline.log")
        });
    let screenshot_output = value(&map, "screenshot-output")
        .or_else(|| value(&map, "screenshot"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "screenshot").map(PathBuf::from));
    let window_name = value(&map, "window-name")
        .or_else(|| value(&map, "window"))
        .map(str::to_string)
        .or_else(|| status_json_string_field(&session_text, "window_name"));
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let execute =
        map.flags.contains("execute") || map.flags.contains("run") || map.flags.contains("launch");
    let extra_args = repeated_values(&map, "arg")
        .into_iter()
        .chain(repeated_values(&map, "extra-arg"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let report = gui_runtime_runner_report_json(
        &mod_root,
        &game_root,
        runtime_session_plan.as_deref(),
        apply_report.as_deref(),
        runtime_launch_plan.as_deref(),
        &error_log,
        &baseline_output,
        screenshot_output.as_deref(),
        window_name.as_deref(),
        &extra_args,
        require_session_plan,
        execute,
    )?;
    let runner_ready = status_json_top_level_bool_field_has_value(&report, "runner_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !runner_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-runner did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_smoke_executor(args: &[String]) -> EngineResult<()> {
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
        .ok_or_else(|| "gui-runtime-smoke-executor requires --game-root <HOI4 root>".to_string())?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let apply_report = normalize_path(&require_value(&map, "apply-report")?)?;
    let runtime_launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "gui-runtime-smoke-executor requires --runtime-launch-plan <json>".to_string()
        })?;
    let runtime_session_plan = value(&map, "runtime-session-plan")
        .or_else(|| value(&map, "session-plan"))
        .or_else(|| value(&map, "gui-runtime-session-plan"))
        .map(normalize_path)
        .transpose()?;
    let runtime_open_plan = value(&map, "runtime-open-plan")
        .or_else(|| value(&map, "open-plan"))
        .or_else(|| value(&map, "gui-runtime-open-plan"))
        .map(normalize_path)
        .transpose()?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("gui_runtime_smoke_executor")
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let error_log = value(&map, "error-log")
        .or_else(|| value(&map, "error-log-input"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(user_documents_hoi4_error_log_path);
    let baseline_output = value(&map, "baseline-output")
        .or_else(|| value(&map, "baseline"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| output_dir.join("gui_runtime_error_baseline.log"));
    let screenshot_output = value(&map, "screenshot-output")
        .or_else(|| value(&map, "screenshot"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| output_dir.join("gui_runtime_screenshot.png"));
    let before_screenshot_output = value(&map, "before-screenshot")
        .or_else(|| value(&map, "before-image"))
        .map(normalize_path)
        .transpose()?;
    let after_screenshot_output = value(&map, "after-screenshot")
        .or_else(|| value(&map, "after-image"))
        .or_else(|| value(&map, "post-click-screenshot"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let runner_report = output_dir.join("gui_runtime_runner.json");
    let window_probe_report = output_dir.join("gui_runtime_window_probe.json");
    let log_probe_report = output_dir.join("gui_runtime_log_probe.json");
    let screenshot_report = output_dir.join("gui_runtime_screenshot.json");
    let layout_probe_report = output_dir.join("gui_runtime_layout_probe.json");
    let click_plan_report = output_dir.join("gui_runtime_click_plan.json");
    let click_probe_report = output_dir.join("gui_runtime_click_probe.json");
    let state_probe_report = output_dir.join("gui_runtime_state_probe.json");
    let evidence_bundle_report = output_dir.join("gui_runtime_evidence_bundle.json");
    let execute = map.flags.contains("execute") || map.flags.contains("run");
    let capture = map.flags.contains("capture")
        || map.flags.contains("capture-screenshot")
        || map.flags.contains("capture-window");
    let wait_window = map.flags.contains("wait-window") || map.flags.contains("wait-for-window");
    let wait_timeout_ms = parse_gui_u64_option(&map, "wait-timeout-ms", 30_000)?;
    let wait_interval_ms = parse_gui_u64_option(&map, "wait-interval-ms", 1_000)?.max(1);
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_executed =
        map.flags.contains("require-executed") || map.flags.contains("require-launched");
    let require_window =
        map.flags.contains("require-window") || map.flags.contains("window-opened");
    let require_log_window =
        map.flags.contains("require-log-window") || map.flags.contains("require-window-log");
    let require_screenshot =
        map.flags.contains("require-screenshot") || map.flags.contains("require-strict-screenshot");
    let strict_screenshot = map.flags.contains("strict-image")
        || map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image");
    let target_widget = value(&map, "target-widget")
        .or_else(|| value(&map, "clicked-widget"))
        .or_else(|| value(&map, "button"));
    let execute_click = map.flags.contains("execute-click");
    let require_click_chain = map.flags.contains("require-click-chain")
        || map.flags.contains("require-post-click-evidence")
        || execute_click
        || map.flags.contains("require-executed-click");
    let require_evidence_consistency = map.flags.contains("require-evidence-consistency")
        || map.flags.contains("require-runtime-consistency")
        || map.flags.contains("require-session-consistency")
        || require_open_plan
        || require_window
        || require_log_window
        || require_click_chain;
    let require_screenshot_delta = map.flags.contains("require-screenshot-delta")
        || map.flags.contains("require-before-after-delta")
        || map.flags.contains("require-post-click-screenshot-delta");
    let click_chain_requested = require_click_chain
        || target_widget.is_some()
        || execute_click
        || map.flags.contains("require-executed-click");
    let before_screenshot_output = before_screenshot_output.unwrap_or_else(|| {
        if click_chain_requested {
            screenshot_output.clone()
        } else {
            output_dir.join("gui_runtime_before_screenshot.png")
        }
    });
    let after_screenshot_output = after_screenshot_output.unwrap_or_else(|| {
        if click_chain_requested {
            output_dir.join("gui_runtime_after_screenshot.png")
        } else {
            screenshot_output.clone()
        }
    });
    let click_evidence = value(&map, "click-evidence")
        .map(str::to_string)
        .or_else(|| target_widget.map(|target| format!("{target} clicked by runtime executor")))
        .unwrap_or_else(|| "runtime executor click evidence".to_string());

    let mut runner_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--error-log".to_string(),
        error_log.display().to_string(),
        "--baseline-output".to_string(),
        baseline_output.display().to_string(),
        "--screenshot-output".to_string(),
        screenshot_output.display().to_string(),
        "--output".to_string(),
        runner_report.display().to_string(),
    ];
    if let Some(path) = &runtime_session_plan {
        runner_args.push("--runtime-session-plan".to_string());
        runner_args.push(path.display().to_string());
    }
    if let Some(window_name) = window_name {
        runner_args.push("--window-name".to_string());
        runner_args.push(window_name.to_string());
    }
    for arg in repeated_values(&map, "arg")
        .into_iter()
        .chain(repeated_values(&map, "extra-arg"))
    {
        runner_args.push("--arg".to_string());
        runner_args.push(arg.to_string());
    }
    if execute {
        runner_args.push("--execute".to_string());
    }
    if require_session_plan {
        runner_args.push("--require-session-plan".to_string());
    }
    let runner_result = cmd_gui_runtime_runner(&runner_args);

    let mut window_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--process-name".to_string(),
        value(&map, "process-name")
            .or_else(|| value(&map, "process"))
            .unwrap_or("hoi4")
            .to_string(),
        "--output".to_string(),
        window_probe_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        window_args.push("--window-name".to_string());
        window_args.push(window_name.to_string());
    }
    if let Some(window_list) = value(&map, "window-list") {
        window_args.push("--window-list".to_string());
        window_args.push(window_list.to_string());
    }
    if require_window {
        window_args.push("--require-window".to_string());
    }
    let wait_started = Instant::now();
    let mut window_attempts = 0usize;
    let window_result = loop {
        window_attempts += 1;
        let result = cmd_gui_runtime_window_probe(&window_args);
        let window_text =
            read_optional_existing_report(Some(&window_probe_report)).unwrap_or_default();
        let window_ready =
            status_json_top_level_bool_field_has_value(&window_text, "window_probe_ready", true);
        if !wait_window
            || window_ready
            || wait_started.elapsed() >= Duration::from_millis(wait_timeout_ms)
        {
            break result;
        }
        thread::sleep(Duration::from_millis(wait_interval_ms));
    };

    let mut log_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--error-log".to_string(),
        error_log.display().to_string(),
        "--output".to_string(),
        log_probe_report.display().to_string(),
    ];
    if let Some(game_log) = value(&map, "game-log").or_else(|| value(&map, "evidence-log")) {
        log_args.push("--game-log".to_string());
        log_args.push(game_log.to_string());
    }
    if let Some(window_name) = window_name {
        log_args.push("--window-name".to_string());
        log_args.push(window_name.to_string());
    }
    if require_log_window || require_window {
        log_args.push("--require-window".to_string());
    }
    let log_result = cmd_gui_runtime_log_probe(&log_args);

    let mut screenshot_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--screenshot".to_string(),
        before_screenshot_output.display().to_string(),
        "--runtime-window-probe".to_string(),
        window_probe_report.display().to_string(),
        "--output".to_string(),
        screenshot_report.display().to_string(),
    ];
    if capture {
        screenshot_args.push("--capture".to_string());
    }
    if capture && require_window {
        screenshot_args.push("--capture-window".to_string());
        screenshot_args.push("--require-window-probe".to_string());
    }
    if strict_screenshot {
        screenshot_args.push("--strict-image".to_string());
    }
    if let Some(min_width) =
        value(&map, "min-screenshot-width").or_else(|| value(&map, "min-width"))
    {
        screenshot_args.push("--min-width".to_string());
        screenshot_args.push(min_width.to_string());
    }
    if let Some(min_height) =
        value(&map, "min-screenshot-height").or_else(|| value(&map, "min-height"))
    {
        screenshot_args.push("--min-height".to_string());
        screenshot_args.push(min_height.to_string());
    }
    let screenshot_result = cmd_gui_runtime_screenshot(&screenshot_args);

    let mut layout_result: EngineResult<()> = Ok(());
    let mut click_plan_result: EngineResult<()> = Ok(());
    let mut click_probe_result: EngineResult<()> = Ok(());
    let mut state_probe_result: EngineResult<()> = Ok(());
    let mut evidence_bundle_result: EngineResult<()> = Ok(());
    if click_chain_requested {
        let mut layout_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            layout_probe_report.display().to_string(),
        ];
        if let Some(window_name) = window_name {
            layout_args.push("--window-name".to_string());
            layout_args.push(window_name.to_string());
        }
        if let Some(target_widget) = target_widget {
            layout_args.push("--expected-widget".to_string());
            layout_args.push(target_widget.to_string());
        }
        layout_result = cmd_gui_runtime_layout_probe(&layout_args);

        let mut click_plan_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--layout-probe".to_string(),
            layout_probe_report.display().to_string(),
            "--after-log".to_string(),
            error_log.display().to_string(),
            "--after-screenshot".to_string(),
            after_screenshot_output.display().to_string(),
            "--output".to_string(),
            click_plan_report.display().to_string(),
        ];
        if let Some(path) = &runtime_session_plan {
            click_plan_args.push("--runtime-session-plan".to_string());
            click_plan_args.push(path.display().to_string());
        }
        if let Some(target_widget) = target_widget {
            click_plan_args.push("--target-widget".to_string());
            click_plan_args.push(target_widget.to_string());
        }
        if execute_click {
            click_plan_args.push("--execute".to_string());
            if capture {
                click_plan_args.push("--capture-after-screenshot".to_string());
            }
        }
        if require_session_plan {
            click_plan_args.push("--require-session-plan".to_string());
        }
        click_plan_result = cmd_gui_runtime_click_plan(&click_plan_args);

        let mut click_probe_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--click-plan".to_string(),
            click_plan_report.display().to_string(),
            "--click-evidence".to_string(),
            click_evidence.clone(),
            "--before-log".to_string(),
            baseline_output.display().to_string(),
            "--after-log".to_string(),
            error_log.display().to_string(),
            "--output".to_string(),
            click_probe_report.display().to_string(),
        ];
        if let Some(target_widget) = target_widget {
            click_probe_args.push("--target-widget".to_string());
            click_probe_args.push(target_widget.to_string());
        }
        if map.flags.contains("require-executed-click") || execute_click {
            click_probe_args.push("--require-executed-click".to_string());
        }
        if map.flags.contains("require-click-log-change") {
            click_probe_args.push("--require-log-change".to_string());
        }
        click_probe_result = cmd_gui_runtime_click_probe(&click_probe_args);

        let mut state_probe_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--before-log".to_string(),
            baseline_output.display().to_string(),
            "--after-log".to_string(),
            error_log.display().to_string(),
            "--before-screenshot".to_string(),
            before_screenshot_output.display().to_string(),
            "--after-screenshot".to_string(),
            after_screenshot_output.display().to_string(),
            "--output".to_string(),
            state_probe_report.display().to_string(),
        ];
        if let Some(path) = &runtime_session_plan {
            state_probe_args.push("--runtime-session-plan".to_string());
            state_probe_args.push(path.display().to_string());
        }
        if let Some(target_widget) = target_widget {
            state_probe_args.push("--target-widget".to_string());
            state_probe_args.push(target_widget.to_string());
        }
        for token in repeated_values(&map, "expect-log-token")
            .into_iter()
            .chain(repeated_values(&map, "expect-state-token"))
        {
            state_probe_args.push("--expect-log-token".to_string());
            state_probe_args.push(token.to_string());
        }
        if require_session_plan {
            state_probe_args.push("--require-session-plan".to_string());
        }
        state_probe_result = cmd_gui_runtime_state_probe(&state_probe_args);

        let mut bundle_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--click-plan".to_string(),
            click_plan_report.display().to_string(),
            "--click-probe".to_string(),
            click_probe_report.display().to_string(),
            "--state-probe".to_string(),
            state_probe_report.display().to_string(),
            "--before-log".to_string(),
            baseline_output.display().to_string(),
            "--after-log".to_string(),
            error_log.display().to_string(),
            "--before-screenshot".to_string(),
            before_screenshot_output.display().to_string(),
            "--after-screenshot".to_string(),
            after_screenshot_output.display().to_string(),
            "--require-click-plan".to_string(),
            "--require-click-probe".to_string(),
            "--require-state-probe".to_string(),
            "--output".to_string(),
            evidence_bundle_report.display().to_string(),
        ];
        if let Some(path) = &runtime_session_plan {
            bundle_args.push("--runtime-session-plan".to_string());
            bundle_args.push(path.display().to_string());
        }
        if let Some(target_widget) = target_widget {
            bundle_args.push("--target-widget".to_string());
            bundle_args.push(target_widget.to_string());
        }
        if require_session_plan {
            bundle_args.push("--require-session-plan".to_string());
        }
        for token in repeated_values(&map, "expect-log-token")
            .into_iter()
            .chain(repeated_values(&map, "expect-state-token"))
        {
            bundle_args.push("--expect-log-token".to_string());
            bundle_args.push(token.to_string());
        }
        evidence_bundle_result = cmd_gui_runtime_evidence_bundle(&bundle_args);
    }

    let report = gui_runtime_smoke_executor_report_json(
        &mod_root,
        &game_root,
        &output_dir,
        &apply_report,
        &runtime_launch_plan,
        runtime_open_plan.as_deref(),
        runtime_session_plan.as_deref(),
        &error_log,
        &baseline_output,
        &screenshot_output,
        &before_screenshot_output,
        &after_screenshot_output,
        window_name,
        target_widget,
        &runner_report,
        stage_error(&runner_result).as_deref(),
        &window_probe_report,
        stage_error(&window_result).as_deref(),
        window_attempts,
        wait_window,
        wait_timeout_ms,
        &log_probe_report,
        stage_error(&log_result).as_deref(),
        &screenshot_report,
        stage_error(&screenshot_result).as_deref(),
        &layout_probe_report,
        stage_error(&layout_result).as_deref(),
        &click_plan_report,
        stage_error(&click_plan_result).as_deref(),
        &click_probe_report,
        stage_error(&click_probe_result).as_deref(),
        &state_probe_report,
        stage_error(&state_probe_result).as_deref(),
        &evidence_bundle_report,
        stage_error(&evidence_bundle_result).as_deref(),
        execute,
        capture,
        require_open_plan,
        require_executed,
        require_window,
        require_log_window,
        require_screenshot,
        click_chain_requested,
        require_click_chain,
        require_evidence_consistency,
        require_screenshot_delta,
    );
    let executor_ready =
        status_json_top_level_bool_field_has_value(&report, "executor_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !executor_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-smoke-executor did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_game_smoke_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let apply_report = normalize_path(&require_value(&map, "apply-report")?)?;
    let apply_text = try_read_utf8_lossy(&apply_report)?;
    let visual_report = value(&map, "gui-visual-smoke")
        .or_else(|| value(&map, "visual-smoke"))
        .or_else(|| value(&map, "visual-report"))
        .map(normalize_path)
        .transpose()?;
    let error_report = value(&map, "gui-error-regression")
        .or_else(|| value(&map, "error-regression"))
        .or_else(|| value(&map, "error-report"))
        .map(normalize_path)
        .transpose()?;
    let runtime_launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?;
    let evidence_log = value(&map, "evidence-log")
        .or_else(|| value(&map, "log-evidence"))
        .map(normalize_path)
        .transpose()?;
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?;
    let strict_image = map.flags.contains("strict-image")
        || map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image");
    let min_dimensions = gui_runtime_min_screenshot_dimensions(&map, None)?;
    let screenshot_probe = screenshot
        .as_ref()
        .and_then(|path| probe_gui_image_asset(path).ok());
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let visual_text = visual_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let error_text = error_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let launch_plan_text = runtime_launch_plan
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let log_text = evidence_log
        .as_ref()
        .filter(|path| path.exists())
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let code_passed = status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
        && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
        && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let visual_passed = visual_text.as_deref().is_some_and(|text| {
        status_json_top_level_bool_field_has_value(text, "visual_passed", true)
    });
    let error_regression_passed = error_text
        .as_deref()
        .is_some_and(|text| status_json_top_level_bool_field_has_value(text, "ok", true));
    let launch_plan_required =
        map.flags.contains("require-launch-plan") || map.flags.contains("require-runtime-plan");
    let launch_plan_passed = match launch_plan_text.as_deref() {
        Some(text) => {
            status_json_string_field(text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_launch_plan.v1")
                && status_json_top_level_bool_field_has_value(text, "launch_plan_ready", true)
        }
        None => !launch_plan_required,
    };
    let window_opened = map.flags.contains("window-opened")
        || map.flags.contains("opened")
        || window_name
            .map(|window| !window.trim().is_empty() && log_text.contains(window))
            .unwrap_or(false);
    let game_launched = map.flags.contains("game-launched")
        || map.flags.contains("launched")
        || !log_text.is_empty();
    let mod_enabled = map.flags.contains("mod-enabled")
        || value(&map, "mod-enabled")
            .map(|value| matches!(value, "true" | "yes" | "1" | "ok"))
            .unwrap_or(false);
    let screenshot_ok = screenshot.as_ref().is_some_and(|path| path.is_file());
    let strict_screenshot_ready = !strict_image
        || screenshot_ok
            && screenshot_probe.as_ref().is_some_and(|probe| {
                probe.width >= min_dimensions.0 && probe.height >= min_dimensions.1
            });
    let text_fit_ok = map.flags.contains("text-fit-ok")
        || visual_text.as_deref().is_some_and(|text| {
            status_json_top_level_bool_field_has_value(text, "visual_passed", true)
        });
    let click_evidence_ok = map.flags.contains("button-clicked")
        || map.flags.contains("click-ok")
        || value(&map, "click-evidence")
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false);
    let game_smoke_passed = code_passed
        && visual_passed
        && error_regression_passed
        && launch_plan_passed
        && game_launched
        && mod_enabled
        && window_opened
        && screenshot_ok
        && strict_screenshot_ready
        && text_fit_ok
        && click_evidence_ok;
    let report = gui_game_smoke_report_json(
        &mod_root,
        &apply_report,
        visual_report.as_deref(),
        error_report.as_deref(),
        runtime_launch_plan.as_deref(),
        evidence_log.as_deref(),
        screenshot.as_deref(),
        window_name,
        strict_image,
        min_dimensions,
        screenshot_probe.as_ref(),
        screenshot
            .as_ref()
            .and_then(|path| gui_file_hash_hex(path))
            .as_deref(),
        strict_screenshot_ready,
        code_passed,
        visual_passed,
        error_regression_passed,
        launch_plan_passed,
        game_launched,
        mod_enabled,
        window_opened,
        screenshot_ok,
        text_fit_ok,
        click_evidence_ok,
        game_smoke_passed,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !game_smoke_passed {
        return Err(EngineError::Analysis(
            "gui-game-smoke-report did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_window_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let process_name = value(&map, "process-name")
        .or_else(|| value(&map, "process"))
        .unwrap_or("hoi4");
    let window_list = value(&map, "window-list")
        .or_else(|| value(&map, "input"))
        .map(normalize_path)
        .transpose()?;
    let probe_error;
    let source;
    let candidates_text = if let Some(path) = &window_list {
        source = path.display().to_string();
        probe_error = None;
        try_read_utf8_lossy(path)?
    } else {
        source = "windows_process_probe".to_string();
        match probe_windows_process_list_json(process_name, window_name) {
            Ok(text) => {
                probe_error = None;
                text
            }
            Err(error) => {
                probe_error = Some(String::from(error));
                String::new()
            }
        }
    };
    let require_window = map.flags.contains("require-window") || window_name.is_some();
    let report = gui_runtime_window_probe_report_json(
        &mod_root,
        window_name,
        process_name,
        &source,
        &candidates_text,
        probe_error.as_deref(),
        require_window,
    );
    let ready = status_json_top_level_bool_field_has_value(&report, "window_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-runtime-window-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_window_capture_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let runner_report = value(&map, "runtime-runner")
        .or_else(|| value(&map, "runner-report"))
        .or_else(|| value(&map, "gui-runtime-runner"))
        .map(normalize_path)
        .transpose()?;
    let window_probe = value(&map, "runtime-window-probe")
        .or_else(|| value(&map, "window-probe"))
        .or_else(|| value(&map, "gui-runtime-window-probe"))
        .map(normalize_path)
        .transpose()?;
    let log_probe = value(&map, "runtime-log-probe")
        .or_else(|| value(&map, "gui-runtime-log-probe"))
        .or_else(|| value(&map, "log-probe"))
        .map(normalize_path)
        .transpose()?;
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "screenshot-output"))
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let require_window_log =
        map.flags.contains("require-window-log") || map.flags.contains("require-log-window");
    let require_window_probe =
        map.flags.contains("require-window-probe") || map.flags.contains("require-window-match");
    let require_runner =
        map.flags.contains("require-runner") || map.flags.contains("require-runtime-runner");
    let report = gui_runtime_window_capture_plan_json(
        &mod_root,
        runner_report.as_deref(),
        window_probe.as_deref(),
        log_probe.as_deref(),
        screenshot.as_deref(),
        window_name,
        require_runner,
        require_window_probe,
        require_window_log,
    )?;
    let ready = status_json_top_level_bool_field_has_value(&report, "capture_plan_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-runtime-window-capture-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_log_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let error_log = value(&map, "error-log")
        .or_else(|| value(&map, "input"))
        .or_else(|| value(&map, "error-log-input"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(user_documents_hoi4_error_log_path);
    let game_log = value(&map, "game-log")
        .or_else(|| value(&map, "evidence-log"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let require_window = map.flags.contains("require-window")
        || map.flags.contains("window-opened")
        || window_name.is_some();
    let report = gui_runtime_log_probe_report_json(
        &mod_root,
        &error_log,
        game_log.as_deref(),
        window_name,
        require_window,
    );
    let log_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "log_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !log_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-log-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_screenshot(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "screenshot-output"))
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-runtime-screenshot requires --screenshot <path>".to_string())?;
    let window_probe = value(&map, "runtime-window-probe")
        .or_else(|| value(&map, "window-probe"))
        .or_else(|| value(&map, "gui-runtime-window-probe"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let process_name = value(&map, "process-name")
        .or_else(|| value(&map, "process"))
        .unwrap_or("hoi4");
    let require_window_probe =
        map.flags.contains("require-window-probe") || map.flags.contains("require-window-match");
    let capture = map.flags.contains("capture") || map.flags.contains("execute");
    let capture_window = map.flags.contains("capture-window")
        || map.flags.contains("window-capture")
        || (capture && (window_probe.is_some() || window_name.is_some()));
    let window_probe_text = read_optional_existing_report(window_probe.as_deref())?;
    let resolved_window_name = window_name
        .map(str::to_string)
        .or_else(|| status_json_string_field(&window_probe_text, "matched_window_title"))
        .or_else(|| status_json_string_field(&window_probe_text, "window_name"));
    let capture_error = if capture {
        if capture_window {
            capture_window_to_png(&screenshot, resolved_window_name.as_deref(), process_name).err()
        } else {
            capture_primary_screen_to_png(&screenshot).err()
        }
    } else {
        None
    };
    let capture_mode = if capture_window {
        "window"
    } else {
        "primary_screen"
    };
    let strict_image = map.flags.contains("strict-image")
        || map.flags.contains("require-image-header")
        || map.flags.contains("require-strict-image");
    let min_byte_len = value(&map, "min-bytes")
        .or_else(|| value(&map, "min-byte-len"))
        .map(|raw| {
            raw.parse::<u64>()
                .map_err(|_| EngineError::Analysis(format!("invalid --min-bytes `{raw}`")))
        })
        .unwrap_or(Ok(64))?;
    let min_width = value(&map, "min-width")
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| EngineError::Analysis(format!("invalid --min-width `{raw}`")))
        })
        .unwrap_or(Ok(1))?;
    let min_height = value(&map, "min-height")
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| EngineError::Analysis(format!("invalid --min-height `{raw}`")))
        })
        .unwrap_or(Ok(1))?;
    let report = gui_runtime_screenshot_report_json(
        &mod_root,
        &screenshot,
        capture,
        capture_error.map(String::from),
        capture_mode,
        window_probe.as_deref(),
        &window_probe_text,
        resolved_window_name.as_deref(),
        process_name,
        require_window_probe,
        strict_image,
        min_byte_len,
        (min_width, min_height),
    );
    let screenshot_ready =
        status_json_top_level_bool_field_has_value(&report, "screenshot_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !screenshot_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-screenshot did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_visual_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?;
    let screenshot_report = value(&map, "runtime-screenshot")
        .or_else(|| value(&map, "gui-runtime-screenshot"))
        .or_else(|| value(&map, "screenshot-report"))
        .map(normalize_path)
        .transpose()?;
    let layout_probe = value(&map, "runtime-layout-probe")
        .or_else(|| value(&map, "gui-runtime-layout-probe"))
        .or_else(|| value(&map, "layout-probe"))
        .map(normalize_path)
        .transpose()?;
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name")
        .or_else(|| value(&map, "window"))
        .map(str::to_string)
        .or_else(|| {
            apply_report
                .as_ref()
                .and_then(|path| try_read_utf8_lossy(path).ok())
                .and_then(|text| status_json_string_field(&text, "window_name"))
        });
    let mut expected_widgets: Vec<String> = repeated_values(&map, "expected-widget")
        .into_iter()
        .map(str::to_string)
        .collect();
    if expected_widgets.is_empty() {
        expected_widgets.extend(
            repeated_values(&map, "widget")
                .into_iter()
                .map(str::to_string),
        );
    }
    let resolution = value(&map, "resolution")
        .and_then(parse_gui_resolution)
        .unwrap_or((1920, 1080));
    let report = gui_runtime_visual_probe_report_json(
        &mod_root,
        apply_report.as_deref(),
        screenshot_report.as_deref(),
        layout_probe.as_deref(),
        screenshot.as_deref(),
        window_name.as_deref(),
        &expected_widgets,
        resolution,
    );
    let visual_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "visual_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !visual_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-visual-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_style_match(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let style_template_package = value(&map, "style-template-package")
        .or_else(|| value(&map, "gui-style-template-package"))
        .or_else(|| value(&map, "style-package"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "gui-runtime-style-match requires --style-template-package <gui_style_template_package.json>"
                .to_string()
        })?;
    let runtime_layout_probe = value(&map, "runtime-layout-probe")
        .or_else(|| value(&map, "gui-runtime-layout-probe"))
        .or_else(|| value(&map, "layout-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_visual_probe = value(&map, "runtime-visual-probe")
        .or_else(|| value(&map, "gui-runtime-visual-probe"))
        .or_else(|| value(&map, "visual-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_pixel_probe = value(&map, "runtime-pixel-probe")
        .or_else(|| value(&map, "gui-runtime-pixel-probe"))
        .or_else(|| value(&map, "pixel-probe"))
        .map(normalize_path)
        .transpose()?;
    let expected_components = repeated_values(&map, "expected-component")
        .into_iter()
        .chain(repeated_values(&map, "component"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let expected_visual_roles = repeated_values(&map, "expected-visual-role")
        .into_iter()
        .chain(repeated_values(&map, "visual-role"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let expected_visual_tokens = repeated_values(&map, "expected-sprite")
        .into_iter()
        .chain(repeated_values(&map, "expected-visual-token"))
        .chain(repeated_values(&map, "sprite"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let expected_fonts = repeated_values(&map, "expected-font")
        .into_iter()
        .chain(repeated_values(&map, "font"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let expected_structures = repeated_values(&map, "expected-structure")
        .into_iter()
        .chain(repeated_values(&map, "structure"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let require_layout_probe = !map.flags.contains("allow-missing-layout-probe");
    let require_visual_probe = map.flags.contains("require-visual-probe");
    let require_pixel_probe = map.flags.contains("require-pixel-probe");
    let require_visual_tokens = map.flags.contains("require-visual-tokens")
        || map.flags.contains("require-sprite-style")
        || map.flags.contains("require-sprites");
    let require_fonts =
        map.flags.contains("require-fonts") || map.flags.contains("require-font-style");
    let require_structure =
        map.flags.contains("require-structure") || map.flags.contains("require-structure-style");
    let require_visual_template = map.flags.contains("require-visual-template")
        || map.flags.contains("require-visual-templates")
        || map.flags.contains("require-template-examples");
    let report = gui_runtime_style_match_report_json(
        &mod_root,
        &style_template_package,
        runtime_layout_probe.as_deref(),
        runtime_visual_probe.as_deref(),
        runtime_pixel_probe.as_deref(),
        &expected_components,
        &expected_visual_roles,
        &expected_visual_tokens,
        &expected_fonts,
        &expected_structures,
        require_layout_probe,
        require_visual_probe,
        require_pixel_probe,
        require_visual_tokens,
        require_fonts,
        require_structure,
        require_visual_template,
    )?;
    let style_match_ready =
        status_json_top_level_bool_field_has_value(&report, "style_match_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !style_match_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-style-match did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_layout_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let window_name = value(&map, "window-name")
        .or_else(|| value(&map, "window"))
        .map(str::to_string);
    let expected_widgets = repeated_values(&map, "expected-widget")
        .into_iter()
        .chain(repeated_values(&map, "widget"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let interface_files = if let Some(input) = value(&map, "input").or_else(|| value(&map, "gui")) {
        vec![normalize_path(input)?]
    } else {
        collect_profile_files_relative(&mod_root, &mod_root.join("interface"), &["gui"], 5000)?
            .into_iter()
            .map(|relative| mod_root.join(slash_path_to_native(&relative)))
            .collect()
    };
    let report = gui_runtime_layout_probe_report_json(
        &mod_root,
        &interface_files,
        window_name.as_deref(),
        &expected_widgets,
    )?;
    let layout_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "layout_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !layout_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-layout-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_click_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let layout_probe = value(&map, "layout-probe")
        .or_else(|| value(&map, "gui-runtime-layout-probe"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-runtime-click-plan requires --layout-probe <json>".to_string())?;
    let runtime_session_plan = value(&map, "runtime-session-plan")
        .or_else(|| value(&map, "session-plan"))
        .or_else(|| value(&map, "gui-runtime-session-plan"))
        .map(normalize_path)
        .transpose()?;
    let session_text = read_optional_existing_report(runtime_session_plan.as_deref())?;
    let target_widget = value(&map, "target-widget")
        .or_else(|| value(&map, "button"))
        .or_else(|| value(&map, "widget"))
        .map(str::to_string)
        .or_else(|| status_json_string_field(&session_text, "click_target"));
    let after_log = value(&map, "after-log")
        .or_else(|| value(&map, "post-click-log"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "error_log").map(PathBuf::from));
    let after_screenshot = value(&map, "after-screenshot")
        .or_else(|| value(&map, "post-click-screenshot"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "screenshot").map(PathBuf::from));
    let capture_after_screenshot = map.flags.contains("capture-after-screenshot")
        || map.flags.contains("capture-screenshot-after-click");
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let execute = map.flags.contains("execute");
    let report = gui_runtime_click_plan_report_json(
        &mod_root,
        &layout_probe,
        runtime_session_plan.as_deref(),
        target_widget.as_deref(),
        after_log.as_deref(),
        after_screenshot.as_deref(),
        capture_after_screenshot,
        require_session_plan,
        execute,
    )?;
    let click_plan_ready =
        status_json_top_level_bool_field_has_value(&report, "click_plan_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !click_plan_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-click-plan did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_pixel_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-runtime-pixel-probe requires --screenshot <png>".to_string())?;
    let layout_probe = value(&map, "layout-probe")
        .or_else(|| value(&map, "gui-runtime-layout-probe"))
        .or_else(|| value(&map, "runtime-layout-probe"))
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "gui-runtime-pixel-probe requires --layout-probe <json>".to_string())?;
    let mut target_widgets = repeated_values(&map, "target-widget")
        .into_iter()
        .chain(repeated_values(&map, "expected-widget"))
        .chain(repeated_values(&map, "widget"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    target_widgets.sort();
    target_widgets.dedup();
    let min_opaque_ratio = parse_gui_f64_option(&map, "min-opaque-ratio", 0.01)?;
    let min_color_range = parse_gui_u8_option(&map, "min-color-range", 4)?;
    let report = gui_runtime_pixel_probe_report_json(
        &mod_root,
        &screenshot,
        &layout_probe,
        &target_widgets,
        min_opaque_ratio,
        min_color_range,
    )?;
    let pixel_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "pixel_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !pixel_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-pixel-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_click_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let target_widget = value(&map, "target-widget")
        .or_else(|| value(&map, "clicked-widget"))
        .or_else(|| value(&map, "button"))
        .map(str::to_string);
    let click_plan = value(&map, "click-plan")
        .or_else(|| value(&map, "runtime-click-plan"))
        .or_else(|| value(&map, "gui-runtime-click-plan"))
        .map(normalize_path)
        .transpose()?;
    let require_executed_click = map.flags.contains("require-executed-click")
        || map.flags.contains("require-click-executed");
    let click_evidence = value(&map, "click-evidence")
        .or_else(|| value(&map, "evidence"))
        .map(str::to_string)
        .unwrap_or_default();
    let before_log = value(&map, "before-log")
        .or_else(|| value(&map, "baseline-log"))
        .map(normalize_path)
        .transpose()?;
    let after_log = value(&map, "after-log")
        .or_else(|| value(&map, "post-log"))
        .or_else(|| value(&map, "error-log"))
        .map(normalize_path)
        .transpose()?;
    let require_log_change = map.flags.contains("require-log-change");
    let report = gui_runtime_click_probe_report_json(
        &mod_root,
        target_widget.as_deref(),
        click_plan.as_deref(),
        require_executed_click,
        &click_evidence,
        before_log.as_deref(),
        after_log.as_deref(),
        require_log_change,
    );
    let click_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "click_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !click_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-click-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_state_probe(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let runtime_session_plan = value(&map, "runtime-session-plan")
        .or_else(|| value(&map, "session-plan"))
        .or_else(|| value(&map, "gui-runtime-session-plan"))
        .map(normalize_path)
        .transpose()?;
    let session_text = read_optional_existing_report(runtime_session_plan.as_deref())?;
    let target_widget = value(&map, "target-widget")
        .or_else(|| value(&map, "clicked-widget"))
        .or_else(|| value(&map, "button"))
        .map(str::to_string)
        .or_else(|| status_json_string_field(&session_text, "click_target"));
    let before_log = value(&map, "before-log")
        .or_else(|| value(&map, "baseline-log"))
        .or_else(|| value(&map, "baseline"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "baseline").map(PathBuf::from));
    let after_log = value(&map, "after-log")
        .or_else(|| value(&map, "post-log"))
        .or_else(|| value(&map, "error-log"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "error_log").map(PathBuf::from));
    let before_screenshot = value(&map, "before-screenshot")
        .or_else(|| value(&map, "before-image"))
        .map(normalize_path)
        .transpose()?;
    let after_screenshot = value(&map, "after-screenshot")
        .or_else(|| value(&map, "after-image"))
        .or_else(|| value(&map, "screenshot"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| status_json_string_field(&session_text, "screenshot").map(PathBuf::from));
    let mut expected_tokens = repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
        .chain(repeated_values(&map, "expect-token"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    for token in parse_json_string_array_field(&session_text, "expected_runtime_tokens") {
        push_capped_unique(&mut expected_tokens, token, 24);
    }
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let report = gui_runtime_state_probe_report_json(
        &mod_root,
        runtime_session_plan.as_deref(),
        target_widget.as_deref(),
        before_log.as_deref(),
        after_log.as_deref(),
        before_screenshot.as_deref(),
        after_screenshot.as_deref(),
        &expected_tokens,
        require_session_plan,
    );
    let state_probe_ready =
        status_json_top_level_bool_field_has_value(&report, "state_probe_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !state_probe_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-state-probe did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_evidence_bundle(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let runtime_session_plan = value(&map, "runtime-session-plan")
        .or_else(|| value(&map, "session-plan"))
        .or_else(|| value(&map, "gui-runtime-session-plan"))
        .map(normalize_path)
        .transpose()?;
    let click_plan = value(&map, "click-plan")
        .or_else(|| value(&map, "runtime-click-plan"))
        .or_else(|| value(&map, "gui-runtime-click-plan"))
        .map(normalize_path)
        .transpose()?;
    let click_probe = value(&map, "click-probe")
        .or_else(|| value(&map, "runtime-click-probe"))
        .or_else(|| value(&map, "gui-runtime-click-probe"))
        .map(normalize_path)
        .transpose()?;
    let state_probe = value(&map, "state-probe")
        .or_else(|| value(&map, "runtime-state-probe"))
        .or_else(|| value(&map, "gui-runtime-state-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_style_match = value(&map, "runtime-style-match")
        .or_else(|| value(&map, "gui-runtime-style-match"))
        .or_else(|| value(&map, "style-match"))
        .map(normalize_path)
        .transpose()?;
    let target_widget = value(&map, "target-widget")
        .or_else(|| value(&map, "clicked-widget"))
        .or_else(|| value(&map, "button"))
        .map(str::to_string);
    let before_log = value(&map, "before-log")
        .or_else(|| value(&map, "baseline-log"))
        .or_else(|| value(&map, "baseline"))
        .map(normalize_path)
        .transpose()?;
    let after_log = value(&map, "after-log")
        .or_else(|| value(&map, "post-log"))
        .or_else(|| value(&map, "error-log"))
        .map(normalize_path)
        .transpose()?;
    let before_screenshot = value(&map, "before-screenshot")
        .or_else(|| value(&map, "before-image"))
        .map(normalize_path)
        .transpose()?;
    let after_screenshot = value(&map, "after-screenshot")
        .or_else(|| value(&map, "post-click-screenshot"))
        .or_else(|| value(&map, "screenshot"))
        .map(normalize_path)
        .transpose()?;
    let expected_tokens = repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
        .chain(repeated_values(&map, "expect-token"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let require_click_plan = map.flags.contains("require-click-plan")
        || map.flags.contains("require-runtime-click-plan");
    let require_click_probe = map.flags.contains("require-click-probe")
        || map.flags.contains("require-runtime-click-probe");
    let require_state_probe = map.flags.contains("require-state-probe")
        || map.flags.contains("require-runtime-state-probe");
    let require_style_match = map.flags.contains("require-style-match")
        || map.flags.contains("require-runtime-style-match");
    let report = gui_runtime_evidence_bundle_report_json(
        &mod_root,
        runtime_session_plan.as_deref(),
        click_plan.as_deref(),
        click_probe.as_deref(),
        state_probe.as_deref(),
        runtime_style_match.as_deref(),
        target_widget.as_deref(),
        before_log.as_deref(),
        after_log.as_deref(),
        before_screenshot.as_deref(),
        after_screenshot.as_deref(),
        &expected_tokens,
        require_session_plan,
        require_click_plan,
        require_click_probe,
        require_state_probe,
        require_style_match,
    );
    let bundle_ready = status_json_top_level_bool_field_has_value(&report, "bundle_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !bundle_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-bundle did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_evidence_manifest(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_runtime_evidence"));
    let path_for = |keys: &[&str], default_name: &str| -> EngineResult<PathBuf> {
        for key in keys {
            if let Some(raw) = value(&map, key) {
                return normalize_path(raw);
            }
        }
        Ok(output_dir.join(default_name))
    };
    let report = gui_runtime_evidence_manifest_json(
        &mod_root,
        &output_dir,
        &path_for(
            &["runtime-evidence-collect", "collect-report"],
            "gui_runtime_evidence_collect.json",
        )?,
        &path_for(
            &["runtime-evidence-contract", "contract-report"],
            "gui_runtime_evidence_contract.json",
        )?,
        &path_for(
            &["runtime-evidence-bundle", "bundle-report"],
            "gui_runtime_evidence_bundle.json",
        )?,
        &path_for(
            &["playability-gate", "playability-report"],
            "gui_playability_gate.json",
        )?,
        &path_for(
            &["runtime-evidence-timeline", "timeline-report"],
            "gui_runtime_evidence_timeline.json",
        )?,
        &path_for(
            &["runtime-screenshot", "screenshot-report"],
            "gui_runtime_screenshot.json",
        )?,
        &path_for(
            &["runtime-click-probe", "click-probe"],
            "gui_runtime_click_probe.json",
        )?,
        &path_for(
            &["runtime-state-probe", "state-probe"],
            "gui_runtime_state_probe.json",
        )?,
        &path_for(
            &["runtime-log-probe", "log-probe"],
            "gui_runtime_log_probe.json",
        )?,
        &path_for(
            &["runtime-text-fit-matrix", "text-fit-matrix"],
            "gui_runtime_text_fit_matrix.json",
        )?,
        &path_for(
            &["gui-visual-smoke", "visual-smoke"],
            "gui_visual_smoke.json",
        )?,
        &path_for(&["gui-game-smoke", "game-smoke"], "gui_game_smoke.json")?,
    )?;
    let output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| output_dir.join("gui_runtime_evidence_manifest.json"));
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, &report).map_err(|e| format!("write {}: {e}", output.display()))?;
    let manifest_ready =
        status_json_top_level_bool_field_has_value(&report, "runtime_manifest_ready", true);
    if map.flags.contains("require-passed") && !manifest_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-manifest did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_evidence_contract(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let apply_report = value(&map, "apply-report")
        .map(normalize_path)
        .transpose()?;
    let runtime_launch_plan = value(&map, "runtime-launch-plan")
        .or_else(|| value(&map, "launch-plan"))
        .or_else(|| value(&map, "gui-runtime-launch-plan"))
        .map(normalize_path)
        .transpose()?;
    let runtime_open_plan = value(&map, "runtime-open-plan")
        .or_else(|| value(&map, "open-plan"))
        .or_else(|| value(&map, "gui-runtime-open-plan"))
        .map(normalize_path)
        .transpose()?;
    let runtime_runner = value(&map, "runtime-runner")
        .or_else(|| value(&map, "runner-report"))
        .or_else(|| value(&map, "gui-runtime-runner"))
        .map(normalize_path)
        .transpose()?;
    let runtime_log_probe = value(&map, "runtime-log-probe")
        .or_else(|| value(&map, "gui-runtime-log-probe"))
        .or_else(|| value(&map, "log-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_screenshot = value(&map, "runtime-screenshot")
        .or_else(|| value(&map, "gui-runtime-screenshot"))
        .or_else(|| value(&map, "screenshot-report"))
        .map(normalize_path)
        .transpose()?;
    let runtime_layout_probe = value(&map, "runtime-layout-probe")
        .or_else(|| value(&map, "gui-runtime-layout-probe"))
        .or_else(|| value(&map, "layout-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_click_plan = value(&map, "runtime-click-plan")
        .or_else(|| value(&map, "gui-runtime-click-plan"))
        .or_else(|| value(&map, "click-plan"))
        .map(normalize_path)
        .transpose()?;
    let runtime_visual_probe = value(&map, "runtime-visual-probe")
        .or_else(|| value(&map, "gui-runtime-visual-probe"))
        .or_else(|| value(&map, "visual-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_pixel_probe = value(&map, "runtime-pixel-probe")
        .or_else(|| value(&map, "gui-runtime-pixel-probe"))
        .or_else(|| value(&map, "pixel-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_style_match = value(&map, "runtime-style-match")
        .or_else(|| value(&map, "gui-runtime-style-match"))
        .or_else(|| value(&map, "style-match"))
        .map(normalize_path)
        .transpose()?;
    let runtime_visual_matrix = value(&map, "runtime-visual-matrix")
        .or_else(|| value(&map, "gui-runtime-visual-matrix"))
        .or_else(|| value(&map, "visual-matrix"))
        .map(normalize_path)
        .transpose()?;
    let runtime_text_fit_matrix = value(&map, "runtime-text-fit-matrix")
        .or_else(|| value(&map, "gui-runtime-text-fit-matrix"))
        .or_else(|| value(&map, "text-fit-matrix"))
        .map(normalize_path)
        .transpose()?;
    let runtime_smoke_executor = value(&map, "runtime-smoke-executor")
        .or_else(|| value(&map, "gui-runtime-smoke-executor"))
        .or_else(|| value(&map, "smoke-executor"))
        .map(normalize_path)
        .transpose()?;
    let runtime_click_probe = value(&map, "runtime-click-probe")
        .or_else(|| value(&map, "gui-runtime-click-probe"))
        .or_else(|| value(&map, "click-probe"))
        .map(normalize_path)
        .transpose()?;
    let runtime_state_probe = value(&map, "runtime-state-probe")
        .or_else(|| value(&map, "gui-runtime-state-probe"))
        .or_else(|| value(&map, "state-probe"))
        .map(normalize_path)
        .transpose()?;
    let error_report = value(&map, "gui-error-regression")
        .or_else(|| value(&map, "error-regression"))
        .or_else(|| value(&map, "error-report"))
        .map(normalize_path)
        .transpose()?;
    let visual_report = value(&map, "gui-visual-smoke")
        .or_else(|| value(&map, "visual-smoke"))
        .or_else(|| value(&map, "visual-report"))
        .map(normalize_path)
        .transpose()?;
    let game_smoke_report = value(&map, "game-smoke")
        .or_else(|| value(&map, "runtime-smoke"))
        .or_else(|| value(&map, "game-smoke-report"))
        .or_else(|| value(&map, "runtime-report"))
        .map(normalize_path)
        .transpose()?;
    let require_executed_click = map.flags.contains("require-executed-click")
        || map.flags.contains("require-click-executed");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_strict_screenshot = map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image")
        || map.flags.contains("strict-image");
    let require_screenshot_consistency = map.flags.contains("require-screenshot-consistency")
        || map.flags.contains("require-image-consistency")
        || map.flags.contains("require-same-screenshot");
    let require_style_match = map.flags.contains("require-style-match")
        || map.flags.contains("require-runtime-style-match");
    let require_visual_matrix = map.flags.contains("require-visual-matrix")
        || map.flags.contains("require-runtime-visual-matrix")
        || map.flags.contains("require-multi-resolution");
    let require_text_fit_matrix = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix")
        || map.flags.contains("require-text-fit-reports");
    let require_runtime_smoke_executor = map.flags.contains("require-runtime-smoke-executor")
        || map.flags.contains("require-smoke-executor");
    let require_smoke_consistency = map.flags.contains("require-smoke-consistency")
        || map.flags.contains("require-runtime-consistency")
        || map.flags.contains("require-smoke-evidence-consistency");
    let require_screenshot_delta = map.flags.contains("require-screenshot-delta")
        || map.flags.contains("require-before-after-delta")
        || map.flags.contains("require-post-click-screenshot-delta");
    let report = gui_runtime_evidence_contract_json(
        &mod_root,
        apply_report.as_deref(),
        runtime_launch_plan.as_deref(),
        runtime_open_plan.as_deref(),
        runtime_runner.as_deref(),
        runtime_log_probe.as_deref(),
        runtime_screenshot.as_deref(),
        runtime_layout_probe.as_deref(),
        runtime_click_plan.as_deref(),
        runtime_visual_probe.as_deref(),
        runtime_pixel_probe.as_deref(),
        runtime_style_match.as_deref(),
        runtime_visual_matrix.as_deref(),
        runtime_text_fit_matrix.as_deref(),
        runtime_smoke_executor.as_deref(),
        runtime_click_probe.as_deref(),
        runtime_state_probe.as_deref(),
        error_report.as_deref(),
        visual_report.as_deref(),
        game_smoke_report.as_deref(),
        require_open_plan,
        require_executed_click,
        require_strict_screenshot,
        require_screenshot_consistency,
        require_style_match,
        require_visual_matrix,
        require_text_fit_matrix,
        require_runtime_smoke_executor,
        require_smoke_consistency,
        require_screenshot_delta,
    )?;
    let evidence_ready =
        status_json_top_level_bool_field_has_value(&report, "runtime_evidence_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !evidence_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-contract did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_evidence_timeline(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_runtime_evidence"));
    let path_for = |keys: &[&str], default_name: &str| -> EngineResult<PathBuf> {
        for key in keys {
            if let Some(raw) = value(&map, key) {
                return normalize_path(raw);
            }
        }
        Ok(output_dir.join(default_name))
    };
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_executed_click = map.flags.contains("require-executed-click")
        || map.flags.contains("require-click-executed");
    let require_strict_screenshot = map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image")
        || map.flags.contains("strict-image");
    let require_screenshot_consistency = map.flags.contains("require-screenshot-consistency")
        || map.flags.contains("require-image-consistency")
        || map.flags.contains("require-same-screenshot")
        || require_strict_screenshot;
    let require_capture_plan = map.flags.contains("require-capture-plan")
        || map.flags.contains("require-window-capture-plan");
    let require_session_plan =
        map.flags.contains("require-session-plan") || map.flags.contains("require-runtime-session");
    let require_style_match = map.flags.contains("require-style-match")
        || map.flags.contains("require-runtime-style-match");
    let require_visual_matrix = map.flags.contains("require-visual-matrix")
        || map.flags.contains("require-runtime-visual-matrix")
        || map.flags.contains("require-multi-resolution");
    let require_runtime_smoke_executor = map.flags.contains("require-runtime-smoke-executor")
        || map.flags.contains("require-smoke-executor");
    let report = gui_runtime_evidence_timeline_json(
        &mod_root,
        &path_for(
            &["runtime-launch-plan", "launch-plan"],
            "gui_runtime_launch_plan.json",
        )?,
        &path_for(
            &["runtime-open-plan", "open-plan"],
            "gui_runtime_open_plan.json",
        )?,
        &path_for(
            &["runtime-session-plan", "session-plan"],
            "gui_runtime_session_plan.json",
        )?,
        &path_for(
            &["runtime-runner", "runner-report"],
            "gui_runtime_runner.json",
        )?,
        &path_for(
            &["runtime-window-probe", "window-probe"],
            "gui_runtime_window_probe.json",
        )?,
        &path_for(
            &[
                "runtime-window-capture-plan",
                "window-capture-plan",
                "capture-plan",
            ],
            "gui_runtime_window_capture_plan.json",
        )?,
        &path_for(
            &["runtime-log-probe", "log-probe"],
            "gui_runtime_log_probe.json",
        )?,
        &path_for(
            &["runtime-screenshot", "screenshot-report"],
            "gui_runtime_screenshot.json",
        )?,
        &path_for(
            &["runtime-layout-probe", "layout-probe"],
            "gui_runtime_layout_probe.json",
        )?,
        &path_for(
            &["runtime-click-plan", "click-plan"],
            "gui_runtime_click_plan.json",
        )?,
        &path_for(
            &["runtime-visual-probe", "visual-probe"],
            "gui_runtime_visual_probe.json",
        )?,
        &path_for(
            &["runtime-pixel-probe", "pixel-probe"],
            "gui_runtime_pixel_probe.json",
        )?,
        &path_for(
            &["runtime-style-match", "style-match"],
            "gui_runtime_style_match.json",
        )?,
        &path_for(
            &[
                "runtime-visual-matrix",
                "gui-runtime-visual-matrix",
                "visual-matrix",
            ],
            "gui_runtime_visual_matrix.json",
        )?,
        &path_for(
            &[
                "runtime-smoke-executor",
                "gui-runtime-smoke-executor",
                "smoke-executor",
            ],
            "gui_runtime_smoke_executor.json",
        )?,
        &path_for(
            &["runtime-click-probe", "click-probe"],
            "gui_runtime_click_probe.json",
        )?,
        &path_for(
            &["runtime-state-probe", "state-probe"],
            "gui_runtime_state_probe.json",
        )?,
        &path_for(
            &["gui-error-regression", "error-report"],
            "gui_error_regression.json",
        )?,
        &path_for(
            &["gui-visual-smoke", "visual-smoke"],
            "gui_visual_smoke.json",
        )?,
        &path_for(&["game-smoke", "game-smoke-report"], "gui_game_smoke.json")?,
        &path_for(
            &["runtime-evidence-contract", "contract-report"],
            "gui_runtime_evidence_contract.json",
        )?,
        &path_for(
            &["playability-gate", "playability-report"],
            "gui_playability_gate.json",
        )?,
        require_open_plan,
        require_executed_click,
        require_strict_screenshot,
        require_screenshot_consistency,
        require_capture_plan,
        require_session_plan,
        require_style_match,
        require_visual_matrix,
        require_runtime_smoke_executor,
    )?;
    let timeline_ready =
        status_json_top_level_bool_field_has_value(&report, "timeline_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !timeline_ready {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-timeline did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_evidence_collect(args: &[String]) -> EngineResult<()> {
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
            "gui-runtime-evidence-collect requires --game-root <HOI4 root>".to_string()
        })?;
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root does not exist: {}",
            game_root.display()
        )));
    }
    let apply_report = normalize_path(&require_value(&map, "apply-report")?)?;
    let runtime_launch_plan = normalize_path(
        value(&map, "runtime-launch-plan")
            .or_else(|| value(&map, "launch-plan"))
            .or_else(|| value(&map, "gui-runtime-launch-plan"))
            .ok_or_else(|| {
                "gui-runtime-evidence-collect requires --runtime-launch-plan <json>".to_string()
            })?,
    )?;
    let runtime_runner = normalize_path(
        value(&map, "runtime-runner")
            .or_else(|| value(&map, "runner-report"))
            .or_else(|| value(&map, "gui-runtime-runner"))
            .ok_or_else(|| {
                "gui-runtime-evidence-collect requires --runtime-runner <json>".to_string()
            })?,
    )?;
    let provided_runtime_open_plan = value(&map, "runtime-open-plan")
        .or_else(|| value(&map, "open-plan"))
        .or_else(|| value(&map, "gui-runtime-open-plan"))
        .map(normalize_path)
        .transpose()?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_runtime_evidence"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let error_log = value(&map, "error-log")
        .or_else(|| value(&map, "input"))
        .or_else(|| value(&map, "error-log-input"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(user_documents_hoi4_error_log_path);
    let game_log = value(&map, "game-log")
        .or_else(|| value(&map, "evidence-log"))
        .map(normalize_path)
        .transpose()?;
    let baseline = value(&map, "baseline")
        .or_else(|| value(&map, "error-log-baseline"))
        .map(normalize_path)
        .transpose()?;
    let screenshot = value(&map, "screenshot")
        .or_else(|| value(&map, "image"))
        .map(normalize_path)
        .transpose()?;
    let window_name = value(&map, "window-name").or_else(|| value(&map, "window"));
    let click_evidence = value(&map, "click-evidence")
        .map(str::to_string)
        .unwrap_or_else(|| "button clicked in runtime evidence collection".to_string());
    let require_executed_click = map.flags.contains("require-executed-click")
        || map.flags.contains("require-click-executed");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_strict_screenshot = map.flags.contains("require-strict-screenshot")
        || map.flags.contains("require-strict-image")
        || map.flags.contains("strict-image");
    let require_screenshot_consistency = map.flags.contains("require-screenshot-consistency")
        || map.flags.contains("require-image-consistency")
        || map.flags.contains("require-same-screenshot")
        || require_strict_screenshot;
    let require_capture_plan = map.flags.contains("require-capture-plan")
        || map.flags.contains("require-window-capture-plan");
    let require_window_log = map.flags.contains("require-window-log")
        || map.flags.contains("require-log-window")
        || require_capture_plan;
    let require_runtime_smoke_executor = map.flags.contains("require-runtime-smoke-executor")
        || map.flags.contains("require-smoke-executor");
    let require_style_match = map.flags.contains("require-style-match")
        || map.flags.contains("require-runtime-style-match");
    let require_visual_matrix = map.flags.contains("require-visual-matrix")
        || map.flags.contains("require-runtime-visual-matrix")
        || map.flags.contains("require-multi-resolution");
    let require_text_fit_matrix = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix")
        || map.flags.contains("require-text-fit-reports");
    let require_style_visual_tokens = map.flags.contains("require-visual-tokens")
        || map.flags.contains("require-sprite-style")
        || map.flags.contains("require-sprites");
    let require_style_fonts =
        map.flags.contains("require-fonts") || map.flags.contains("require-font-style");
    let require_style_structure =
        map.flags.contains("require-structure") || map.flags.contains("require-structure-style");
    let require_style_visual_template = map.flags.contains("require-visual-template")
        || map.flags.contains("require-visual-templates")
        || map.flags.contains("require-template-examples");
    let workflow_dir = value(&map, "workflow-dir")
        .or_else(|| value(&map, "gui-request-workflow-dir"))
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
    let execute_click = map.flags.contains("execute-click");
    let screenshot_for_probe = screenshot
        .clone()
        .unwrap_or_else(|| output_dir.join("runtime_screenshot.png"));
    let click_target = value(&map, "target-widget")
        .or_else(|| value(&map, "clicked-widget"))
        .or_else(|| value(&map, "button"))
        .map(str::to_string)
        .unwrap_or_else(|| "button".to_string());
    let runtime_open_plan =
        provided_runtime_open_plan.unwrap_or_else(|| output_dir.join("gui_runtime_open_plan.json"));
    let session_plan_report = output_dir.join("gui_runtime_session_plan.json");
    let log_probe_report = output_dir.join("gui_runtime_log_probe.json");
    let window_probe_report = output_dir.join("gui_runtime_window_probe.json");
    let capture_plan_report = output_dir.join("gui_runtime_window_capture_plan.json");
    let screenshot_report = output_dir.join("gui_runtime_screenshot.json");
    let layout_probe_report = output_dir.join("gui_runtime_layout_probe.json");
    let click_plan_report = output_dir.join("gui_runtime_click_plan.json");
    let visual_probe_report = output_dir.join("gui_runtime_visual_probe.json");
    let pixel_probe_report = output_dir.join("gui_runtime_pixel_probe.json");
    let style_match_report = output_dir.join("gui_runtime_style_match.json");
    let visual_matrix_report = output_dir.join("gui_runtime_visual_matrix.json");
    let text_fit_matrix_report = output_dir.join("gui_runtime_text_fit_matrix.json");
    let click_probe_report = output_dir.join("gui_runtime_click_probe.json");
    let state_probe_report = output_dir.join("gui_runtime_state_probe.json");
    let error_report = output_dir.join("gui_error_regression.json");
    let visual_report = output_dir.join("gui_visual_smoke.json");
    let game_smoke_report = output_dir.join("gui_game_smoke.json");
    let contract_report = output_dir.join("gui_runtime_evidence_contract.json");
    let evidence_bundle_report = output_dir.join("gui_runtime_evidence_bundle.json");
    let evidence_manifest_report = output_dir.join("gui_runtime_evidence_manifest.json");
    let provided_runtime_smoke_executor = value(&map, "runtime-smoke-executor")
        .or_else(|| value(&map, "gui-runtime-smoke-executor"))
        .or_else(|| value(&map, "smoke-executor"))
        .map(normalize_path)
        .transpose()?;
    let runtime_smoke_executor_report = provided_runtime_smoke_executor
        .clone()
        .unwrap_or_else(|| output_dir.join("gui_runtime_smoke_executor.json"));
    let auto_runtime_smoke_executor = provided_runtime_smoke_executor.is_none()
        && (require_runtime_smoke_executor
            || map.flags.contains("auto-runtime-smoke-executor")
            || map.flags.contains("auto-smoke-executor"));
    let playability_report = output_dir.join("gui_playability_gate.json");
    let timeline_report = output_dir.join("gui_runtime_evidence_timeline.json");

    let mut steps = Vec::new();
    if provided_runtime_smoke_executor.is_some() {
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_smoke_executor",
            &runtime_smoke_executor_report,
            None,
        ));
    }
    if !runtime_open_plan.is_file() {
        let mut open_plan_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--apply-report".to_string(),
            apply_report.display().to_string(),
            "--runtime-launch-plan".to_string(),
            runtime_launch_plan.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--click-target".to_string(),
            click_target.clone(),
            "--output".to_string(),
            runtime_open_plan.display().to_string(),
        ];
        if let Some(window_name) = window_name {
            open_plan_args.push("--window-name".to_string());
            open_plan_args.push(window_name.to_string());
        }
        if let Some(country_tag) = value(&map, "country-tag").or_else(|| value(&map, "tag")) {
            open_plan_args.push("--country-tag".to_string());
            open_plan_args.push(country_tag.to_string());
        }
        if let Some(open_flag) = value(&map, "open-flag").or_else(|| value(&map, "flag")) {
            open_plan_args.push("--open-flag".to_string());
            open_plan_args.push(open_flag.to_string());
        }
        if let Some(open_effect) = value(&map, "open-effect").or_else(|| value(&map, "effect")) {
            open_plan_args.push("--open-effect".to_string());
            open_plan_args.push(open_effect.to_string());
        }
        for token in repeated_values(&map, "expect-log-token")
            .into_iter()
            .chain(repeated_values(&map, "expect-state-token"))
        {
            open_plan_args.push("--expect-log-token".to_string());
            open_plan_args.push(token.to_string());
        }
        if require_open_plan || map.flags.contains("require-country") {
            open_plan_args.push("--require-country".to_string());
        }
        if require_open_plan {
            open_plan_args.push("--strict-code-index".to_string());
        }
        let open_plan_result = cmd_gui_runtime_open_plan(&open_plan_args);
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_open_plan",
            &runtime_open_plan,
            stage_error(&open_plan_result).as_deref(),
        ));
    } else {
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_open_plan",
            &runtime_open_plan,
            None,
        ));
    }

    let mut session_plan_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--runtime-open-plan".to_string(),
        runtime_open_plan.display().to_string(),
        "--runtime-runner".to_string(),
        runtime_runner.display().to_string(),
        "--error-log".to_string(),
        error_log.display().to_string(),
        "--screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--click-target".to_string(),
        click_target.clone(),
        "--output".to_string(),
        session_plan_report.display().to_string(),
    ];
    if let Some(baseline) = &baseline {
        session_plan_args.push("--baseline".to_string());
        session_plan_args.push(baseline.display().to_string());
    }
    if let Some(window_name) = window_name {
        session_plan_args.push("--window-name".to_string());
        session_plan_args.push(window_name.to_string());
    }
    if let Some(country_tag) = value(&map, "country-tag").or_else(|| value(&map, "tag")) {
        session_plan_args.push("--country-tag".to_string());
        session_plan_args.push(country_tag.to_string());
    }
    if let Some(open_flag) = value(&map, "open-flag").or_else(|| value(&map, "flag")) {
        session_plan_args.push("--open-flag".to_string());
        session_plan_args.push(open_flag.to_string());
    }
    if let Some(open_effect) = value(&map, "open-effect").or_else(|| value(&map, "effect")) {
        session_plan_args.push("--open-effect".to_string());
        session_plan_args.push(open_effect.to_string());
    }
    for token in repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
    {
        session_plan_args.push("--expect-log-token".to_string());
        session_plan_args.push(token.to_string());
    }
    if require_open_plan {
        session_plan_args.push("--require-open-plan".to_string());
    }
    if map.flags.contains("require-country") {
        session_plan_args.push("--require-country".to_string());
    }
    let session_plan_result = cmd_gui_runtime_session_plan(&session_plan_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_session_plan",
        &session_plan_report,
        stage_error(&session_plan_result).as_deref(),
    ));

    if auto_runtime_smoke_executor {
        let smoke_executor_dir = output_dir.join("gui_runtime_smoke_executor_reports");
        let mut smoke_executor_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--apply-report".to_string(),
            apply_report.display().to_string(),
            "--runtime-launch-plan".to_string(),
            runtime_launch_plan.display().to_string(),
            "--runtime-session-plan".to_string(),
            session_plan_report.display().to_string(),
            "--error-log".to_string(),
            error_log.display().to_string(),
            "--screenshot".to_string(),
            screenshot_for_probe.display().to_string(),
            "--target-widget".to_string(),
            click_target.clone(),
            "--click-evidence".to_string(),
            click_evidence.clone(),
            "--output-dir".to_string(),
            smoke_executor_dir.display().to_string(),
            "--output".to_string(),
            runtime_smoke_executor_report.display().to_string(),
        ];
        if let Some(baseline) = &baseline {
            smoke_executor_args.push("--baseline-output".to_string());
            smoke_executor_args.push(baseline.display().to_string());
        }
        if let Some(window_name) = window_name {
            smoke_executor_args.push("--window-name".to_string());
            smoke_executor_args.push(window_name.to_string());
        }
        if let Some(game_log) = &game_log {
            smoke_executor_args.push("--game-log".to_string());
            smoke_executor_args.push(game_log.display().to_string());
        }
        if let Some(window_list) =
            value(&map, "window-list").or_else(|| value(&map, "window-probe-input"))
        {
            smoke_executor_args.push("--window-list".to_string());
            smoke_executor_args.push(window_list.to_string());
        }
        if let Some(process_name) = value(&map, "process-name").or_else(|| value(&map, "process")) {
            smoke_executor_args.push("--process-name".to_string());
            smoke_executor_args.push(process_name.to_string());
        }
        for token in repeated_values(&map, "expect-log-token")
            .into_iter()
            .chain(repeated_values(&map, "expect-state-token"))
        {
            smoke_executor_args.push("--expect-log-token".to_string());
            smoke_executor_args.push(token.to_string());
        }
        if map.flags.contains("execute-runtime-smoke-executor")
            || map.flags.contains("execute-smoke-executor")
        {
            smoke_executor_args.push("--execute".to_string());
        }
        if map.flags.contains("capture-runtime-smoke-executor")
            || map.flags.contains("capture-smoke-executor")
            || map.flags.contains("capture")
            || map.flags.contains("capture-screenshot")
        {
            smoke_executor_args.push("--capture".to_string());
        }
        if map.flags.contains("wait-runtime-window") || map.flags.contains("wait-window") {
            smoke_executor_args.push("--wait-window".to_string());
        }
        if require_open_plan {
            smoke_executor_args.push("--require-session-plan".to_string());
        }
        if map.flags.contains("require-executed-runtime-smoke")
            || map.flags.contains("require-executed-smoke")
        {
            smoke_executor_args.push("--require-executed".to_string());
        }
        if map.flags.contains("require-window-probe") || require_capture_plan {
            smoke_executor_args.push("--require-window".to_string());
        }
        if require_window_log || map.flags.contains("window-opened") || map.flags.contains("opened")
        {
            smoke_executor_args.push("--require-log-window".to_string());
        }
        if require_runtime_smoke_executor || require_strict_screenshot {
            smoke_executor_args.push("--require-screenshot".to_string());
        }
        if require_strict_screenshot {
            smoke_executor_args.push("--require-strict-screenshot".to_string());
        }
        if require_runtime_smoke_executor {
            smoke_executor_args.push("--require-click-chain".to_string());
            smoke_executor_args.push("--require-passed".to_string());
        }
        if execute_click {
            smoke_executor_args.push("--execute-click".to_string());
        }
        let smoke_executor_result = cmd_gui_runtime_smoke_executor(&smoke_executor_args);
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_smoke_executor",
            &runtime_smoke_executor_report,
            stage_error(&smoke_executor_result).as_deref(),
        ));
    }

    let mut log_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--error-log".to_string(),
        error_log.display().to_string(),
        "--output".to_string(),
        log_probe_report.display().to_string(),
    ];
    if let Some(game_log) = &game_log {
        log_probe_args.push("--game-log".to_string());
        log_probe_args.push(game_log.display().to_string());
    }
    if let Some(window_name) = window_name {
        log_probe_args.push("--window-name".to_string());
        log_probe_args.push(window_name.to_string());
    }
    if map.flags.contains("window-opened") || map.flags.contains("opened") {
        log_probe_args.push("--require-window".to_string());
    }
    let log_probe_result = cmd_gui_runtime_log_probe(&log_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_log_probe",
        &log_probe_report,
        stage_error(&log_probe_result).as_deref(),
    ));

    let mut window_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--process-name".to_string(),
        value(&map, "process-name")
            .or_else(|| value(&map, "process"))
            .unwrap_or("hoi4")
            .to_string(),
        "--output".to_string(),
        window_probe_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        window_probe_args.push("--window-name".to_string());
        window_probe_args.push(window_name.to_string());
    }
    if let Some(window_list) =
        value(&map, "window-list").or_else(|| value(&map, "window-probe-input"))
    {
        window_probe_args.push("--window-list".to_string());
        window_probe_args.push(window_list.to_string());
    }
    if require_capture_plan {
        window_probe_args.push("--require-window".to_string());
    }
    let window_probe_result = cmd_gui_runtime_window_probe(&window_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_window_probe",
        &window_probe_report,
        stage_error(&window_probe_result).as_deref(),
    ));

    let mut capture_plan_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--runtime-runner".to_string(),
        runtime_runner.display().to_string(),
        "--runtime-window-probe".to_string(),
        window_probe_report.display().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe_report.display().to_string(),
        "--screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--output".to_string(),
        capture_plan_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        capture_plan_args.push("--window-name".to_string());
        capture_plan_args.push(window_name.to_string());
    }
    if require_capture_plan {
        capture_plan_args.push("--require-runner".to_string());
        capture_plan_args.push("--require-window-probe".to_string());
    }
    if require_window_log {
        capture_plan_args.push("--require-window-log".to_string());
    }
    let capture_plan_result = cmd_gui_runtime_window_capture_plan(&capture_plan_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_window_capture_plan",
        &capture_plan_report,
        stage_error(&capture_plan_result).as_deref(),
    ));

    let mut screenshot_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--runtime-window-probe".to_string(),
        window_probe_report.display().to_string(),
        "--output".to_string(),
        screenshot_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        screenshot_args.push("--window-name".to_string());
        screenshot_args.push(window_name.to_string());
    }
    if require_strict_screenshot {
        screenshot_args.push("--strict-image".to_string());
    }
    if require_capture_plan {
        screenshot_args.push("--require-window-probe".to_string());
    }
    if let Some(min_bytes) =
        value(&map, "min-screenshot-bytes").or_else(|| value(&map, "min-bytes"))
    {
        screenshot_args.push("--min-bytes".to_string());
        screenshot_args.push(min_bytes.to_string());
    }
    if let Some(min_width) =
        value(&map, "min-screenshot-width").or_else(|| value(&map, "min-width"))
    {
        screenshot_args.push("--min-width".to_string());
        screenshot_args.push(min_width.to_string());
    }
    if let Some(min_height) =
        value(&map, "min-screenshot-height").or_else(|| value(&map, "min-height"))
    {
        screenshot_args.push("--min-height".to_string());
        screenshot_args.push(min_height.to_string());
    }
    let screenshot_result = cmd_gui_runtime_screenshot(&screenshot_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_screenshot",
        &screenshot_report,
        stage_error(&screenshot_result).as_deref(),
    ));

    let mut layout_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--expected-widget".to_string(),
        click_target.clone(),
        "--output".to_string(),
        layout_probe_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        layout_probe_args.push("--window-name".to_string());
        layout_probe_args.push(window_name.to_string());
    }
    let layout_probe_result = cmd_gui_runtime_layout_probe(&layout_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_layout_probe",
        &layout_probe_report,
        stage_error(&layout_probe_result).as_deref(),
    ));

    let mut click_plan_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--layout-probe".to_string(),
        layout_probe_report.display().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan_report.display().to_string(),
        "--target-widget".to_string(),
        click_target.clone(),
        "--output".to_string(),
        click_plan_report.display().to_string(),
    ];
    if execute_click {
        click_plan_args.push("--execute".to_string());
        click_plan_args.push("--after-log".to_string());
        click_plan_args.push(error_log.display().to_string());
        click_plan_args.push("--after-screenshot".to_string());
        click_plan_args.push(screenshot_for_probe.display().to_string());
    }
    if require_open_plan {
        click_plan_args.push("--require-session-plan".to_string());
    }
    let click_plan_result = cmd_gui_runtime_click_plan(&click_plan_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_click_plan",
        &click_plan_report,
        stage_error(&click_plan_result).as_deref(),
    ));

    let mut visual_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.display().to_string(),
        "--layout-probe".to_string(),
        layout_probe_report.display().to_string(),
        "--screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--expected-widget".to_string(),
        click_target.clone(),
        "--resolution".to_string(),
        value(&map, "resolution").unwrap_or("1920x1080").to_string(),
        "--output".to_string(),
        visual_probe_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        visual_probe_args.push("--window-name".to_string());
        visual_probe_args.push(window_name.to_string());
    }
    let visual_probe_result = cmd_gui_runtime_visual_probe(&visual_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_visual_probe",
        &visual_probe_report,
        stage_error(&visual_probe_result).as_deref(),
    ));

    let pixel_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--layout-probe".to_string(),
        layout_probe_report.display().to_string(),
        "--target-widget".to_string(),
        click_target.clone(),
        "--output".to_string(),
        pixel_probe_report.display().to_string(),
    ];
    let pixel_probe_result = cmd_gui_runtime_pixel_probe(&pixel_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_pixel_probe",
        &pixel_probe_report,
        stage_error(&pixel_probe_result).as_deref(),
    ));

    let style_match_result = if let Some(style_template_package) = style_template_package.as_ref() {
        let mut style_match_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--style-template-package".to_string(),
            style_template_package.display().to_string(),
            "--runtime-layout-probe".to_string(),
            layout_probe_report.display().to_string(),
            "--runtime-visual-probe".to_string(),
            visual_probe_report.display().to_string(),
            "--runtime-pixel-probe".to_string(),
            pixel_probe_report.display().to_string(),
            "--output".to_string(),
            style_match_report.display().to_string(),
        ];
        for component in repeated_values(&map, "expected-component")
            .into_iter()
            .chain(repeated_values(&map, "component"))
        {
            style_match_args.push("--expected-component".to_string());
            style_match_args.push(component.to_string());
        }
        if require_style_match {
            style_match_args.push("--require-passed".to_string());
        }
        if require_style_match || map.flags.contains("require-style-layout") {
            style_match_args.push("--require-visual-probe".to_string());
            style_match_args.push("--require-pixel-probe".to_string());
        }
        if require_style_visual_tokens {
            style_match_args.push("--require-visual-tokens".to_string());
        }
        if require_style_fonts {
            style_match_args.push("--require-fonts".to_string());
        }
        if require_style_structure {
            style_match_args.push("--require-structure".to_string());
        }
        if require_style_visual_template {
            style_match_args.push("--require-visual-template".to_string());
        }
        cmd_gui_runtime_style_match(&style_match_args)
    } else if require_style_match {
        let report = gui_runtime_missing_style_match_report_json(
            &mod_root,
            &style_match_report,
            workflow_dir.as_deref(),
        );
        fs::write(&style_match_report, report)
            .map_err(|e| format!("write {}: {e}", style_match_report.display()))?;
        Err(EngineError::Analysis(
            "gui-runtime-style-match did not pass".to_string(),
        ))
    } else {
        Ok(())
    };
    if require_style_match || style_match_report.is_file() {
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_style_match",
            &style_match_report,
            stage_error(&style_match_result).as_deref(),
        ));
    }

    let mut click_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan_report.display().to_string(),
        "--target-widget".to_string(),
        click_target.clone(),
        "--click-plan".to_string(),
        click_plan_report.display().to_string(),
        "--click-evidence".to_string(),
        click_evidence.clone(),
        "--after-log".to_string(),
        error_log.display().to_string(),
        "--output".to_string(),
        click_probe_report.display().to_string(),
    ];
    if let Some(baseline) = &baseline {
        click_probe_args.push("--before-log".to_string());
        click_probe_args.push(baseline.display().to_string());
    }
    if require_executed_click {
        click_probe_args.push("--require-executed-click".to_string());
    }
    let click_probe_result = cmd_gui_runtime_click_probe(&click_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_click_probe",
        &click_probe_report,
        stage_error(&click_probe_result).as_deref(),
    ));

    let mut state_probe_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan_report.display().to_string(),
        "--target-widget".to_string(),
        click_target.clone(),
        "--after-log".to_string(),
        error_log.display().to_string(),
        "--output".to_string(),
        state_probe_report.display().to_string(),
    ];
    if let Some(baseline) = &baseline {
        state_probe_args.push("--before-log".to_string());
        state_probe_args.push(baseline.display().to_string());
    }
    for token in repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
    {
        state_probe_args.push("--expect-log-token".to_string());
        state_probe_args.push(token.to_string());
    }
    if require_open_plan {
        state_probe_args.push("--require-session-plan".to_string());
    }
    let state_probe_result = cmd_gui_runtime_state_probe(&state_probe_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_state_probe",
        &state_probe_report,
        stage_error(&state_probe_result).as_deref(),
    ));

    let mut error_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--input".to_string(),
        error_log.display().to_string(),
        "--output".to_string(),
        error_report.display().to_string(),
    ];
    if let Some(baseline) = &baseline {
        error_args.push("--baseline".to_string());
        error_args.push(baseline.display().to_string());
    }
    for changed in repeated_values(&map, "changed") {
        error_args.push("--changed".to_string());
        error_args.push(changed.to_string());
    }
    let error_result = cmd_gui_error_regression(&error_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_error_regression",
        &error_report,
        stage_error(&error_result).as_deref(),
    ));

    let mut visual_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--resolution".to_string(),
        value(&map, "resolution").unwrap_or("1920x1080").to_string(),
        "--ui-scale".to_string(),
        value(&map, "ui-scale")
            .or_else(|| value(&map, "scale"))
            .unwrap_or("1.0")
            .to_string(),
        "--click-evidence".to_string(),
        click_evidence.clone(),
        "--output".to_string(),
        visual_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        visual_args.push("--window-name".to_string());
        visual_args.push(window_name.to_string());
    }
    if map.flags.contains("window-opened") || map.flags.contains("opened") {
        visual_args.push("--window-opened".to_string());
    }
    if map.flags.contains("text-fit-ok") {
        visual_args.push("--text-fit-ok".to_string());
    }
    if require_strict_screenshot {
        visual_args.push("--strict-image".to_string());
    }
    if let Some(screenshot) = &screenshot {
        visual_args.push("--screenshot".to_string());
        visual_args.push(screenshot.display().to_string());
    }
    let visual_result = cmd_gui_visual_smoke(&visual_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_visual_smoke",
        &visual_report,
        stage_error(&visual_result).as_deref(),
    ));

    let mut game_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--gui-error-regression".to_string(),
        error_report.display().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.display().to_string(),
        "--click-evidence".to_string(),
        click_evidence,
        "--output".to_string(),
        game_smoke_report.display().to_string(),
    ];
    if let Some(window_name) = window_name {
        game_args.push("--window-name".to_string());
        game_args.push(window_name.to_string());
    }
    if map.flags.contains("game-launched") || map.flags.contains("launched") {
        game_args.push("--game-launched".to_string());
    }
    if map.flags.contains("mod-enabled") {
        game_args.push("--mod-enabled".to_string());
    }
    if map.flags.contains("window-opened") || map.flags.contains("opened") {
        game_args.push("--window-opened".to_string());
    }
    if map.flags.contains("text-fit-ok") {
        game_args.push("--text-fit-ok".to_string());
    }
    if require_strict_screenshot {
        game_args.push("--strict-image".to_string());
    }
    if let Some(screenshot) = &screenshot {
        game_args.push("--screenshot".to_string());
        game_args.push(screenshot.display().to_string());
    }
    let game_result = cmd_gui_game_smoke_report(&game_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_game_smoke",
        &game_smoke_report,
        stage_error(&game_result).as_deref(),
    ));

    let mut visual_matrix_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--visual-smoke".to_string(),
        visual_report.display().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe_report.display().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.display().to_string(),
        "--output".to_string(),
        visual_matrix_report.display().to_string(),
    ];
    for resolution in repeated_values(&map, "require-resolution") {
        visual_matrix_args.push("--require-resolution".to_string());
        visual_matrix_args.push(resolution.to_string());
    }
    if let Some(resolution) = value(&map, "resolution") {
        visual_matrix_args.push("--require-resolution".to_string());
        visual_matrix_args.push(resolution.to_string());
    }
    for scale in repeated_values(&map, "require-ui-scale") {
        visual_matrix_args.push("--require-ui-scale".to_string());
        visual_matrix_args.push(scale.to_string());
    }
    if let Some(scale) = value(&map, "ui-scale").or_else(|| value(&map, "scale")) {
        visual_matrix_args.push("--require-ui-scale".to_string());
        visual_matrix_args.push(scale.to_string());
    }
    if require_visual_matrix || map.flags.contains("require-visual-probe") {
        visual_matrix_args.push("--require-visual-probe".to_string());
    }
    if require_visual_matrix || require_strict_screenshot {
        visual_matrix_args.push("--require-runtime-screenshot".to_string());
        visual_matrix_args.push("--require-screenshot-hash".to_string());
    }
    if require_visual_matrix {
        visual_matrix_args.push("--require-passed".to_string());
    }
    let visual_matrix_result = cmd_gui_runtime_visual_matrix(&visual_matrix_args);
    if require_visual_matrix || visual_matrix_report.is_file() {
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_visual_matrix",
            &visual_matrix_report,
            stage_error(&visual_matrix_result).as_deref(),
        ));
    }

    let mut text_fit_matrix_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--visual-smoke".to_string(),
        visual_report.display().to_string(),
        "--require-resolution".to_string(),
        value(&map, "resolution").unwrap_or("1920x1080").to_string(),
        "--require-ui-scale".to_string(),
        value(&map, "ui-scale")
            .or_else(|| value(&map, "scale"))
            .unwrap_or("1.0")
            .to_string(),
        "--output".to_string(),
        text_fit_matrix_report.display().to_string(),
    ];
    for report in repeated_values(&map, "text-fit-report") {
        text_fit_matrix_args.push("--text-fit-report".to_string());
        text_fit_matrix_args.push(report.to_string());
    }
    if require_text_fit_matrix {
        text_fit_matrix_args.push("--require-text-fit-report".to_string());
        text_fit_matrix_args.push("--require-passed".to_string());
    }
    let text_fit_matrix_result = cmd_gui_runtime_text_fit_matrix(&text_fit_matrix_args);
    if require_text_fit_matrix || text_fit_matrix_report.is_file() {
        steps.push(gui_runtime_collect_step_json(
            "gui_runtime_text_fit_matrix",
            &text_fit_matrix_report,
            stage_error(&text_fit_matrix_result).as_deref(),
        ));
    }

    let mut contract_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--runtime-open-plan".to_string(),
        runtime_open_plan.display().to_string(),
        "--runtime-runner".to_string(),
        runtime_runner.display().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe_report.display().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.display().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe_report.display().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan_report.display().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe_report.display().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe_report.display().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe_report.display().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe_report.display().to_string(),
        "--gui-error-regression".to_string(),
        error_report.display().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.display().to_string(),
        "--game-smoke".to_string(),
        game_smoke_report.display().to_string(),
        "--output".to_string(),
        contract_report.display().to_string(),
    ];
    if require_executed_click {
        contract_args.push("--require-executed-click".to_string());
    }
    if require_open_plan {
        contract_args.push("--require-open-plan".to_string());
    }
    if require_strict_screenshot {
        contract_args.push("--require-strict-screenshot".to_string());
    }
    if require_screenshot_consistency {
        contract_args.push("--require-screenshot-consistency".to_string());
    }
    if require_style_match || style_match_report.is_file() {
        contract_args.push("--runtime-style-match".to_string());
        contract_args.push(style_match_report.display().to_string());
    }
    if require_style_match {
        contract_args.push("--require-style-match".to_string());
    }
    if require_visual_matrix || visual_matrix_report.is_file() {
        contract_args.push("--runtime-visual-matrix".to_string());
        contract_args.push(visual_matrix_report.display().to_string());
    }
    if require_visual_matrix {
        contract_args.push("--require-visual-matrix".to_string());
    }
    if require_text_fit_matrix || text_fit_matrix_report.is_file() {
        contract_args.push("--runtime-text-fit-matrix".to_string());
        contract_args.push(text_fit_matrix_report.display().to_string());
    }
    if require_text_fit_matrix {
        contract_args.push("--require-text-fit-matrix".to_string());
    }
    if require_runtime_smoke_executor || runtime_smoke_executor_report.is_file() {
        contract_args.push("--runtime-smoke-executor".to_string());
        contract_args.push(runtime_smoke_executor_report.display().to_string());
    }
    if require_runtime_smoke_executor {
        contract_args.push("--require-runtime-smoke-executor".to_string());
    }
    let contract_result = cmd_gui_runtime_evidence_contract(&contract_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_evidence_contract",
        &contract_report,
        stage_error(&contract_result).as_deref(),
    ));

    let mut evidence_bundle_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan_report.display().to_string(),
        "--click-plan".to_string(),
        click_plan_report.display().to_string(),
        "--click-probe".to_string(),
        click_probe_report.display().to_string(),
        "--state-probe".to_string(),
        state_probe_report.display().to_string(),
        "--target-widget".to_string(),
        click_target.clone(),
        "--before-log".to_string(),
        baseline
            .as_deref()
            .unwrap_or(&error_log)
            .display()
            .to_string(),
        "--after-log".to_string(),
        error_log.display().to_string(),
        "--after-screenshot".to_string(),
        screenshot_for_probe.display().to_string(),
        "--require-click-plan".to_string(),
        "--require-click-probe".to_string(),
        "--require-state-probe".to_string(),
        "--output".to_string(),
        evidence_bundle_report.display().to_string(),
    ];
    if require_open_plan {
        evidence_bundle_args.push("--require-session-plan".to_string());
    }
    if require_style_match || style_match_report.is_file() {
        evidence_bundle_args.push("--runtime-style-match".to_string());
        evidence_bundle_args.push(style_match_report.display().to_string());
    }
    if require_style_match {
        evidence_bundle_args.push("--require-style-match".to_string());
    }
    for token in repeated_values(&map, "expect-log-token")
        .into_iter()
        .chain(repeated_values(&map, "expect-state-token"))
    {
        evidence_bundle_args.push("--expect-log-token".to_string());
        evidence_bundle_args.push(token.to_string());
    }
    let evidence_bundle_result = cmd_gui_runtime_evidence_bundle(&evidence_bundle_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_evidence_bundle",
        &evidence_bundle_report,
        stage_error(&evidence_bundle_result).as_deref(),
    ));

    let mut gate_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--gui-error-regression".to_string(),
        error_report.display().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.display().to_string(),
        "--game-smoke".to_string(),
        game_smoke_report.display().to_string(),
        "--runtime-evidence-bundle".to_string(),
        evidence_bundle_report.display().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix_report.display().to_string(),
        "--require-game-smoke".to_string(),
        "--require-runtime-evidence-bundle".to_string(),
    ];
    if require_text_fit_matrix {
        gate_args.push("--require-text-fit-matrix".to_string());
    }
    gate_args.push("--output".to_string());
    gate_args.push(playability_report.display().to_string());
    let gate_result = cmd_gui_playability_gate(&gate_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_playability_gate",
        &playability_report,
        stage_error(&gate_result).as_deref(),
    ));
    let mut timeline_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan_report.display().to_string(),
        "--runtime-runner".to_string(),
        runtime_runner.display().to_string(),
        "--runtime-window-probe".to_string(),
        window_probe_report.display().to_string(),
        "--runtime-window-capture-plan".to_string(),
        capture_plan_report.display().to_string(),
        "--output".to_string(),
        timeline_report.display().to_string(),
    ];
    if require_open_plan {
        timeline_args.push("--require-open-plan".to_string());
        timeline_args.push("--require-session-plan".to_string());
    }
    if require_executed_click {
        timeline_args.push("--require-executed-click".to_string());
    }
    if require_strict_screenshot {
        timeline_args.push("--require-strict-screenshot".to_string());
    }
    if require_screenshot_consistency {
        timeline_args.push("--require-screenshot-consistency".to_string());
    }
    if require_capture_plan {
        timeline_args.push("--require-capture-plan".to_string());
    }
    if require_style_match || style_match_report.is_file() {
        timeline_args.push("--runtime-style-match".to_string());
        timeline_args.push(style_match_report.display().to_string());
    }
    if require_style_match {
        timeline_args.push("--require-style-match".to_string());
    }
    if require_visual_matrix || visual_matrix_report.is_file() {
        timeline_args.push("--runtime-visual-matrix".to_string());
        timeline_args.push(visual_matrix_report.display().to_string());
    }
    if require_visual_matrix {
        timeline_args.push("--require-visual-matrix".to_string());
    }
    if require_runtime_smoke_executor || runtime_smoke_executor_report.is_file() {
        timeline_args.push("--runtime-smoke-executor".to_string());
        timeline_args.push(runtime_smoke_executor_report.display().to_string());
    }
    if require_runtime_smoke_executor {
        timeline_args.push("--require-runtime-smoke-executor".to_string());
    }
    let timeline_result = cmd_gui_runtime_evidence_timeline(&timeline_args);
    steps.push(gui_runtime_collect_step_json(
        "gui_runtime_evidence_timeline",
        &timeline_report,
        stage_error(&timeline_result).as_deref(),
    ));

    let contract_text = try_read_utf8_lossy(&contract_report).unwrap_or_default();
    let evidence_bundle_text = try_read_utf8_lossy(&evidence_bundle_report).unwrap_or_default();
    let style_match_text = try_read_utf8_lossy(&style_match_report).unwrap_or_default();
    let visual_matrix_text = try_read_utf8_lossy(&visual_matrix_report).unwrap_or_default();
    let text_fit_matrix_text = try_read_utf8_lossy(&text_fit_matrix_report).unwrap_or_default();
    let runtime_smoke_executor_text =
        read_optional_existing_report(Some(&runtime_smoke_executor_report)).unwrap_or_default();
    let gate_text = try_read_utf8_lossy(&playability_report).unwrap_or_default();
    let timeline_text = try_read_utf8_lossy(&timeline_report).unwrap_or_default();
    let runtime_evidence_ready =
        status_json_top_level_bool_field_has_value(&contract_text, "runtime_evidence_ready", true);
    let evidence_bundle_ready =
        status_json_top_level_bool_field_has_value(&evidence_bundle_text, "bundle_ready", true);
    let style_match_ready = !require_style_match
        || status_json_top_level_bool_field_has_value(&style_match_text, "style_match_ready", true);
    let visual_matrix_ready = !require_visual_matrix
        || status_json_top_level_bool_field_has_value(
            &visual_matrix_text,
            "visual_matrix_ready",
            true,
        );
    let text_fit_matrix_ready = !require_text_fit_matrix
        || status_json_top_level_bool_field_has_value(
            &text_fit_matrix_text,
            "text_fit_matrix_ready",
            true,
        );
    let runtime_smoke_executor_ready =
        if require_runtime_smoke_executor || runtime_smoke_executor_report.is_file() {
            status_json_string_field(&runtime_smoke_executor_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_smoke_executor.v1")
                && status_json_top_level_bool_field_has_value(
                    &runtime_smoke_executor_text,
                    "executor_ready",
                    true,
                )
        } else {
            true
        };
    let playable_ready =
        status_json_top_level_bool_field_has_value(&gate_text, "playable_ready", true);
    let timeline_ready =
        status_json_top_level_bool_field_has_value(&timeline_text, "timeline_ready", true);
    let ok = runtime_evidence_ready
        && playable_ready
        && timeline_ready
        && (!require_visual_matrix || visual_matrix_ready)
        && (!require_text_fit_matrix || text_fit_matrix_ready)
        && (!require_runtime_smoke_executor || runtime_smoke_executor_ready);
    let collect_output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| output_dir.join("gui_runtime_evidence_collect.json"));
    let manifest_report = gui_runtime_evidence_manifest_json(
        &mod_root,
        &output_dir,
        &collect_output,
        &contract_report,
        &evidence_bundle_report,
        &playability_report,
        &timeline_report,
        &screenshot_report,
        &click_probe_report,
        &state_probe_report,
        &log_probe_report,
        &text_fit_matrix_report,
        &visual_report,
        &game_smoke_report,
    )?;
    fs::write(&evidence_manifest_report, &manifest_report)
        .map_err(|e| format!("write {}: {e}", evidence_manifest_report.display()))?;
    let manifest_ready = status_json_top_level_bool_field_has_value(
        &manifest_report,
        "runtime_manifest_ready",
        true,
    );
    let manifest_machine_ready = status_json_top_level_bool_field_has_value(
        &manifest_report,
        "machine_runtime_evidence_ready",
        true,
    );
    let report = gui_runtime_evidence_collect_report_json(
        &mod_root,
        &game_root,
        &output_dir,
        &apply_report,
        &runtime_launch_plan,
        &runtime_open_plan,
        &runtime_runner,
        &error_log,
        baseline.as_deref(),
        Some(&screenshot_for_probe),
        &session_plan_report,
        &log_probe_report,
        &window_probe_report,
        &capture_plan_report,
        &screenshot_report,
        &layout_probe_report,
        &click_plan_report,
        &visual_probe_report,
        &pixel_probe_report,
        &style_match_report,
        &visual_matrix_report,
        &text_fit_matrix_report,
        &click_probe_report,
        &state_probe_report,
        &error_report,
        &visual_report,
        &game_smoke_report,
        &contract_report,
        &evidence_bundle_report,
        &evidence_manifest_report,
        if require_runtime_smoke_executor || runtime_smoke_executor_report.is_file() {
            Some(runtime_smoke_executor_report.as_path())
        } else {
            None
        },
        &playability_report,
        &timeline_report,
        runtime_evidence_ready,
        evidence_bundle_ready,
        style_match_ready,
        require_style_match,
        visual_matrix_ready,
        require_visual_matrix,
        text_fit_matrix_ready,
        require_text_fit_matrix,
        runtime_smoke_executor_ready,
        require_runtime_smoke_executor,
        manifest_ready,
        manifest_machine_ready,
        playable_ready,
        timeline_ready,
        &steps,
    );
    fs::write(&collect_output, &report)
        .map_err(|e| format!("write {}: {e}", collect_output.display()))?;
    let manifest_report = gui_runtime_evidence_manifest_json(
        &mod_root,
        &output_dir,
        &collect_output,
        &contract_report,
        &evidence_bundle_report,
        &playability_report,
        &timeline_report,
        &screenshot_report,
        &click_probe_report,
        &state_probe_report,
        &log_probe_report,
        &text_fit_matrix_report,
        &visual_report,
        &game_smoke_report,
    )?;
    fs::write(&evidence_manifest_report, &manifest_report)
        .map_err(|e| format!("write {}: {e}", evidence_manifest_report.display()))?;
    if value(&map, "output").is_none() {
        println!("{report}");
    }
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-runtime-evidence-collect did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_runtime_one_shot_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("gui_runtime_evidence"));
    let collect_report = gui_runtime_one_shot_report_path(
        &map,
        &output_dir,
        &[
            "runtime-evidence-collect",
            "gui-runtime-evidence-collect",
            "collect-report",
        ],
        "gui_runtime_evidence_collect.json",
    )?;
    let contract_report = gui_runtime_one_shot_report_path(
        &map,
        &output_dir,
        &[
            "runtime-evidence-contract",
            "gui-runtime-evidence-contract",
            "contract",
        ],
        "gui_runtime_evidence_contract.json",
    )?;
    let playability_report = gui_runtime_one_shot_report_path(
        &map,
        &output_dir,
        &["playability-gate", "gui-playability-gate", "gate"],
        "gui_playability_gate.json",
    )?;
    let timeline_report = gui_runtime_one_shot_report_path(
        &map,
        &output_dir,
        &[
            "runtime-evidence-timeline",
            "gui-runtime-evidence-timeline",
            "timeline",
        ],
        "gui_runtime_evidence_timeline.json",
    )?;
    let manifest_report = gui_runtime_one_shot_report_path(
        &map,
        &output_dir,
        &[
            "runtime-evidence-manifest",
            "gui-runtime-evidence-manifest",
            "manifest",
        ],
        "gui_runtime_evidence_manifest.json",
    )?;
    let require_playable = map.flags.contains("require-playable")
        || map.flags.contains("require-runtime-evidence")
        || map.flags.contains("require-game-smoke");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_timeline =
        map.flags.contains("require-timeline") || map.flags.contains("require-runtime-timeline");
    let require_text_fit_matrix = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix");
    let output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| output_dir.join("gui_runtime_one_shot_gate.json"));
    let workflow_paths = gui_runtime_one_shot_workflow_paths(&map)?;
    let report = gui_runtime_one_shot_gate_report_json(
        &mod_root,
        &output_dir,
        &collect_report,
        &contract_report,
        &playability_report,
        &timeline_report,
        &manifest_report,
        None,
        None,
        "",
        require_playable,
        require_open_plan,
        require_timeline,
        require_text_fit_matrix,
    )?;
    let mut ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
    write_or_print(&report, Some(&output.display().to_string()))?;
    let (repair_context, repair_markdown, repair_report) =
        if let Some((workflow_report, workflow_dir)) = workflow_paths {
            let repair_context = value(&map, "repair-output")
                .map(PathBuf::from)
                .unwrap_or_else(|| workflow_dir.join("gui_runtime_repair_context.json"));
            let repair_markdown = value(&map, "repair-markdown-output")
                .map(PathBuf::from)
                .unwrap_or_else(|| workflow_dir.join("gui_runtime_repair_context.md"));
            let repair_report = gui_repair_loop_report_json(
                &workflow_report,
                &workflow_dir,
                None,
                Some(&output),
                Some(&playability_report),
            )?;
            fs::write(&repair_context, &repair_report)
                .map_err(|e| format!("write {}: {e}", repair_context.display()))?;
            fs::write(&repair_markdown, gui_repair_loop_markdown(&repair_report))
                .map_err(|e| format!("write {}: {e}", repair_markdown.display()))?;
            (Some(repair_context), Some(repair_markdown), repair_report)
        } else {
            (None, None, String::new())
        };
    if repair_context.is_some() {
        let report = gui_runtime_one_shot_gate_report_json(
            &mod_root,
            &output_dir,
            &collect_report,
            &contract_report,
            &playability_report,
            &timeline_report,
            &manifest_report,
            repair_context.as_deref(),
            repair_markdown.as_deref(),
            &repair_report,
            require_playable,
            require_open_plan,
            require_timeline,
            require_text_fit_matrix,
        )?;
        ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
        write_or_print(&report, Some(&output.display().to_string()))?;
    }
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-runtime-one-shot-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_delivery_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_dir = value(&map, "workflow-dir")
        .or_else(|| value(&map, "output-dir"))
        .map(normalize_path)
        .transpose()?;
    let one_shot = if let Some(path) = value(&map, "one-shot")
        .or_else(|| value(&map, "one-shot-report"))
        .or_else(|| value(&map, "gui-one-shot"))
    {
        normalize_path(path)?
    } else if let Some(dir) = &workflow_dir {
        dir.join("gui_one_shot_gate.json")
    } else {
        return Err(
            EngineError::Analysis("gui-delivery-report requires --workflow-dir <dir> or --one-shot <gui_one_shot_gate.json>"
                .to_string()),
        );
    };
    let workflow_dir = workflow_dir.unwrap_or_else(|| {
        one_shot
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    });
    let runtime_dir = value(&map, "runtime-dir")
        .or_else(|| value(&map, "runtime-output-dir"))
        .map(normalize_path)
        .transpose()?;
    let runtime_one_shot = if let Some(path) = value(&map, "runtime-one-shot")
        .or_else(|| value(&map, "runtime-one-shot-report"))
        .or_else(|| value(&map, "gui-runtime-one-shot"))
    {
        Some(normalize_path(path)?)
    } else {
        runtime_dir.map(|dir| dir.join("gui_runtime_one_shot_gate.json"))
    };
    let repair_context = value(&map, "repair-context")
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_repair_context.json"));
    let goal_gate = value(&map, "goal-gate")
        .or_else(|| value(&map, "gui-goal-gate"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| workflow_dir.join("gui_goal_gate.json"));
    let runtime_repair_context = value(&map, "runtime-repair-context")
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_runtime_repair_context.json"));
    let require_generated = map.flags.contains("require-generated")
        || map.flags.contains("fail-on-safe-blocked")
        || map.flags.contains("no-safe-blocked");
    let require_playable = map.flags.contains("require-playable")
        || map.flags.contains("require-runtime-evidence")
        || map.flags.contains("require-game-smoke");
    let require_open_plan =
        map.flags.contains("require-open-plan") || map.flags.contains("require-runtime-open-plan");
    let require_text_fit_matrix = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix")
        || map.flags.contains("require-text-fit-reports");
    let report = gui_delivery_report_json(
        &workflow_dir,
        &one_shot,
        &goal_gate,
        &repair_context,
        runtime_one_shot.as_deref(),
        &runtime_repair_context,
        require_generated,
        require_playable,
        require_open_plan,
        require_text_fit_matrix,
    )?;
    let delivery_ready =
        status_json_top_level_bool_field_has_value(&report, "delivery_ready", true);
    let output = value(&map, "output")
        .map(PathBuf::from)
        .unwrap_or_else(|| workflow_dir.join("gui_delivery_report.json"));
    write_or_print(&report, Some(&output.display().to_string()))?;
    if !map.flags.contains("no-markdown") && !map.flags.contains("json-only") {
        let markdown = value(&map, "markdown-output")
            .or_else(|| value(&map, "md-output"))
            .map(normalize_path)
            .transpose()?
            .unwrap_or_else(|| workflow_dir.join("gui_delivery_report.md"));
        if let Some(parent) = markdown.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(&markdown, gui_delivery_report_markdown(&report))
            .map_err(|e| format!("write {}: {e}", markdown.display()))?;
    }
    if map.flags.contains("require-passed") && !delivery_ready {
        return Err(EngineError::Analysis(
            "gui-delivery-report did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_playability_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            mod_root.display()
        )));
    }
    let apply_report = normalize_path(&require_value(&map, "apply-report")?)?;
    let apply_text = try_read_utf8_lossy(&apply_report)?;
    let error_report = value(&map, "gui-error-regression")
        .or_else(|| value(&map, "error-regression-report"))
        .or_else(|| value(&map, "error-report"))
        .map(normalize_path)
        .transpose()?;
    let visual_report = value(&map, "gui-visual-smoke")
        .or_else(|| value(&map, "visual-smoke-report"))
        .or_else(|| value(&map, "visual-report"))
        .map(normalize_path)
        .transpose()?;
    let game_smoke_report = value(&map, "game-smoke")
        .or_else(|| value(&map, "runtime-smoke"))
        .or_else(|| value(&map, "game-smoke-report"))
        .or_else(|| value(&map, "runtime-report"))
        .map(normalize_path)
        .transpose()?;
    let runtime_evidence_bundle = value(&map, "runtime-evidence-bundle")
        .or_else(|| value(&map, "gui-runtime-evidence-bundle"))
        .or_else(|| value(&map, "evidence-bundle"))
        .map(normalize_path)
        .transpose()?;
    let text_fit_matrix = value(&map, "runtime-text-fit-matrix")
        .or_else(|| value(&map, "gui-runtime-text-fit-matrix"))
        .or_else(|| value(&map, "text-fit-matrix"))
        .map(normalize_path)
        .transpose()?;
    let error_text = error_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let visual_text = visual_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let game_smoke_text = game_smoke_report
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let runtime_evidence_bundle_text = runtime_evidence_bundle
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let text_fit_matrix_text = text_fit_matrix
        .as_ref()
        .map(|path| try_read_utf8_lossy(path))
        .transpose()?;
    let code_passed = status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
        && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
        && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let error_regression_passed = error_text
        .as_deref()
        .is_some_and(|text| status_json_top_level_bool_field_has_value(text, "ok", true));
    let visual_passed = visual_text.as_deref().is_some_and(|text| {
        status_json_top_level_bool_field_has_value(text, "visual_passed", true)
    });
    let game_smoke_required =
        map.flags.contains("require-game-smoke") || map.flags.contains("require-runtime-smoke");
    let game_smoke_passed_raw = game_smoke_text.as_deref().is_some_and(|text| {
        status_json_string_field(text, "schema").as_deref() == Some("hoi4skill.gui_game_smoke.v1")
            && status_json_top_level_bool_field_has_value(text, "game_smoke_passed", true)
    });
    let game_smoke_launch_plan_passed = game_smoke_text.as_deref().is_some_and(|text| {
        status_json_top_level_bool_field_has_value(text, "launch_plan_passed", true)
    });
    let game_smoke_passed = game_smoke_passed_raw && game_smoke_launch_plan_passed;
    let runtime_evidence_bundle_required = map.flags.contains("require-runtime-evidence-bundle")
        || map.flags.contains("require-evidence-bundle")
        || map.flags.contains("require-bundle");
    let runtime_evidence_bundle_ready = runtime_evidence_bundle_text
        .as_deref()
        .map(|text| {
            status_json_string_field(text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_evidence_bundle.v1")
                && status_json_top_level_bool_field_has_value(text, "bundle_ready", true)
        })
        .unwrap_or(!runtime_evidence_bundle_required);
    let text_fit_matrix_required = map.flags.contains("require-text-fit-matrix")
        || map.flags.contains("require-runtime-text-fit-matrix")
        || map.flags.contains("require-text-fit-reports");
    let text_fit_matrix_ready = text_fit_matrix_text
        .as_deref()
        .map(|text| {
            status_json_string_field(text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_text_fit_matrix.v1")
                && status_json_top_level_bool_field_has_value(text, "text_fit_matrix_ready", true)
        })
        .unwrap_or(!text_fit_matrix_required);
    let runtime_gate_ok = !game_smoke_required || game_smoke_passed;
    let playable_ready = code_passed
        && error_regression_passed
        && visual_passed
        && runtime_gate_ok
        && runtime_evidence_bundle_ready
        && text_fit_matrix_ready;
    let report = gui_playability_gate_report_json(
        &mod_root,
        &apply_report,
        error_report.as_deref(),
        visual_report.as_deref(),
        game_smoke_report.as_deref(),
        runtime_evidence_bundle.as_deref(),
        text_fit_matrix.as_deref(),
        code_passed,
        error_regression_passed,
        visual_passed,
        game_smoke_required,
        game_smoke_passed,
        game_smoke_passed_raw,
        game_smoke_launch_plan_passed,
        runtime_evidence_bundle_required,
        runtime_evidence_bundle_ready,
        text_fit_matrix_required,
        text_fit_matrix_ready,
        playable_ready,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !playable_ready {
        return Err(EngineError::Analysis(
            "gui-playability-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_goal_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_report = if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "input"))
        .or_else(|| value(&map, "report"))
    {
        normalize_path(path)?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        normalize_path(dir)?.join("gui_request_workflow.json")
    } else {
        return Err(
            EngineError::Analysis("gui-goal-gate requires --workflow-report <gui_request_workflow.json> or --workflow-dir <dir>"
                .to_string()),
        );
    };
    let workflow_dir =
        if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
            normalize_path(dir)?
        } else {
            workflow_report
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        };
    let require_generated = map.flags.contains("require-generated")
        || map.flags.contains("fail-on-blocked")
        || map.flags.contains("no-safe-blocked");
    let (report, ok) =
        gui_goal_gate_report_for_workflow(&workflow_report, &workflow_dir, require_generated)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-goal-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_blocked_context_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_report = if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "input"))
        .or_else(|| value(&map, "report"))
    {
        normalize_path(path)?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        normalize_path(dir)?.join("gui_request_workflow.json")
    } else {
        return Err(
            EngineError::Analysis("gui-blocked-context-gate requires --workflow-report <gui_request_workflow.json> or --workflow-dir <dir>"
                .to_string()),
        );
    };
    let workflow_dir =
        if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
            normalize_path(dir)?
        } else {
            workflow_report
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        };
    let (report, ok) =
        gui_blocked_context_gate_report_for_workflow(&workflow_report, &workflow_dir)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-blocked-context-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_unknown_blockers_gate(args: &[String]) -> EngineResult<()> {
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
    let workflow_dir = workflow_report
        .as_ref()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    let apply_report = value(&map, "apply-report")
        .or_else(|| value(&map, "apply"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            workflow_dir
                .as_ref()
                .map(|dir| dir.join("apply_gui_intent.json"))
        });
    let mount_audit = value(&map, "mount-audit")
        .or_else(|| value(&map, "gui-mount-audit"))
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            workflow_dir
                .as_ref()
                .map(|dir| dir.join("gui_mount_audit.json"))
        });
    let output_audit = value(&map, "output-audit")
        .or_else(|| value(&map, "gui-output-audit"))
        .map(normalize_path)
        .transpose()?;
    let report = gui_unknown_blockers_gate_report_json(
        workflow_report.as_deref(),
        apply_report.as_deref(),
        mount_audit.as_deref(),
        output_audit.as_deref(),
    );
    let ready = status_json_top_level_bool_field_has_value(&report, "unknown_blockers_ready", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ready {
        return Err(EngineError::Analysis(
            "gui-unknown-blockers-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_repair_loop(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let (workflow_report, workflow_dir) = gui_repair_loop_workflow_paths(&map)?;
    let output = if let Some(path) = value(&map, "output") {
        normalize_path(path)?
    } else {
        workflow_dir.join("gui_repair_context.json")
    };
    let markdown_output = if let Some(path) = value(&map, "markdown-output")
        .or_else(|| value(&map, "md-output"))
        .or_else(|| value(&map, "prompt-output"))
    {
        Some(normalize_path(path)?)
    } else {
        Some(workflow_dir.join("gui_repair_context.md"))
    };
    let goal_gate = gui_repair_loop_optional_report(
        &map,
        &workflow_dir,
        &["goal-gate", "gui-goal-gate"],
        "gui_goal_gate.json",
    )?;
    let runtime_one_shot = gui_repair_loop_optional_report(
        &map,
        &workflow_dir,
        &[
            "runtime-one-shot",
            "runtime-gate",
            "gui-runtime-one-shot-gate",
        ],
        "gui_runtime_one_shot_gate.json",
    )?;
    let playability_gate = gui_repair_loop_optional_report(
        &map,
        &workflow_dir,
        &["playability-gate", "gui-playability-gate"],
        "gui_playability_gate.json",
    )?;
    let report = gui_repair_loop_report_json(
        &workflow_report,
        &workflow_dir,
        goal_gate.as_deref(),
        runtime_one_shot.as_deref(),
        playability_gate.as_deref(),
    )?;
    let repair_context_ready =
        status_json_top_level_bool_field_has_value(&report, "repair_context_ready", true);
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    write_or_print(&report, Some(&output.display().to_string()))?;
    if let Some(markdown_output) = markdown_output {
        let markdown = gui_repair_loop_markdown(&report);
        if let Some(parent) = markdown_output.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(&markdown_output, markdown)
            .map_err(|e| format!("write {}: {e}", markdown_output.display()))?;
    }
    if (map.flags.contains("require-passed") || map.flags.contains("require-repair"))
        && !repair_context_ready
    {
        return Err(EngineError::Analysis(
            "gui-repair-loop did not produce a safe repair context".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_syntax_safety_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let (report, ok) = if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "workflow"))
        .or_else(|| value(&map, "report"))
    {
        let workflow_report = normalize_path(path)?;
        let workflow_dir = workflow_report.parent().map(Path::to_path_buf);
        gui_syntax_safety_gate_report_for_workflow(&workflow_report, workflow_dir.as_deref())?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        let workflow_dir = normalize_path(dir)?;
        gui_syntax_safety_gate_report_for_workflow(
            &workflow_dir.join("gui_request_workflow.json"),
            Some(&workflow_dir),
        )?
    } else {
        let request = gui_request_workflow_text(&map)?;
        gui_syntax_safety_gate_report_for_request(&request, None)
    };
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-syntax-safety-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_resource_resolution_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let workflow_report = if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "workflow"))
        .or_else(|| value(&map, "report"))
    {
        normalize_path(path)?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        normalize_path(dir)?.join("gui_request_workflow.json")
    } else {
        return Err(
            EngineError::Analysis("gui-resource-resolution-gate requires --workflow-report <gui_request_workflow.json> or --workflow-dir <dir>"
                .to_string()),
        );
    };
    let workflow_dir =
        if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
            normalize_path(dir)?
        } else {
            workflow_report
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        };
    let (report, ok) =
        gui_resource_resolution_gate_report_for_workflow(&workflow_report, &workflow_dir)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-resource-resolution-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_gui_text_alignment_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let (report, ok) = if let Some(path) = value(&map, "apply-report")
        .or_else(|| value(&map, "apply"))
        .or_else(|| value(&map, "input"))
    {
        let apply_report = normalize_path(path)?;
        gui_text_alignment_gate_report_for_apply(&apply_report, None, "apply_report_only", false)?
    } else if let Some(path) = value(&map, "workflow-report")
        .or_else(|| value(&map, "workflow"))
        .or_else(|| value(&map, "report"))
    {
        let workflow_report = normalize_path(path)?;
        let workflow_dir = workflow_report
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        gui_text_alignment_gate_report_for_workflow(&workflow_report, &workflow_dir)?
    } else if let Some(dir) = value(&map, "workflow-dir").or_else(|| value(&map, "output-dir")) {
        let workflow_dir = normalize_path(dir)?;
        gui_text_alignment_gate_report_for_workflow(
            &workflow_dir.join("gui_request_workflow.json"),
            &workflow_dir,
        )?
    } else {
        return Err(
            EngineError::Analysis("gui-text-alignment-gate requires --workflow-report/--workflow-dir or --apply-report <apply_gui_intent.json>"
                .to_string()),
        );
    };
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            "gui-text-alignment-gate did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn gui_repair_loop_workflow_paths(map: &ArgMap) -> EngineResult<(PathBuf, PathBuf)> {
    let workflow_report = if let Some(path) = value(map, "workflow-report")
        .or_else(|| value(map, "workflow"))
        .or_else(|| value(map, "input"))
        .or_else(|| value(map, "report"))
    {
        normalize_path(path)?
    } else if let Some(dir) = value(map, "workflow-dir").or_else(|| value(map, "output-dir")) {
        normalize_path(dir)?.join("gui_request_workflow.json")
    } else {
        return Err(
            EngineError::Analysis("gui-repair-loop requires --workflow-report <gui_request_workflow.json> or --workflow-dir <dir>"
                .to_string()),
        );
    };
    let workflow_dir =
        if let Some(dir) = value(map, "workflow-dir").or_else(|| value(map, "output-dir")) {
            normalize_path(dir)?
        } else {
            workflow_report
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("."))
        };
    Ok((workflow_report, workflow_dir))
}

pub(super) fn gui_repair_loop_optional_report(
    map: &ArgMap,
    workflow_dir: &Path,
    keys: &[&str],
    default_name: &str,
) -> EngineResult<Option<PathBuf>> {
    for key in keys {
        if let Some(path) = value(map, key) {
            return Ok(Some(normalize_path(path)?));
        }
    }
    let default = workflow_dir.join(default_name);
    Ok(default.is_file().then_some(default))
}

pub(super) fn gui_command_changed_files(map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut changed = repeated_values(map, "changed")
        .into_iter()
        .map(|value| value.replace('\\', "/"))
        .collect::<Vec<_>>();
    if let Some(path) = value(map, "changed-file").or_else(|| value(map, "changed-list")) {
        let changed_file = normalize_path(path)?;
        let text = try_read_utf8_lossy(&changed_file)?;
        changed.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(|line| line.replace('\\', "/")),
        );
    }
    changed.sort();
    changed.dedup();
    Ok(changed)
}

pub(super) fn apply_gui_intent_style_roots(
    map: &ArgMap,
    mod_root: &Path,
) -> EngineResult<Vec<PathBuf>> {
    let mut style_roots = repeated_values(map, "style-mod")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if style_roots.is_empty() {
        style_roots.push(mod_root.to_path_buf());
    }
    style_roots.sort();
    style_roots.dedup();
    Ok(style_roots)
}

pub(super) fn gui_request_workflow_text(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return try_read_utf8_lossy(&normalize_path(input)?);
    }
    Err(EngineError::Analysis(
        "gui-request-workflow requires --text <GUI request> or --input <file>".to_string(),
    ))
}

pub(super) fn compile_gui_request_to_intent(
    map: &ArgMap,
    request: &str,
    aggregate: &LargeModGuiPatternAggregate,
    code_index: &GameIndex,
    style_tokens: &GuiStyleTemplateTokens,
) -> GuiRequestCompiledIntent {
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    let mut asset_questions = Vec::new();
    let mut asset_todo = Vec::new();
    let mut resource_resolution = Vec::new();
    let mut requested_control_support = Vec::new();
    let explicit_action_requests = unsupported_gui_action_requests(request);
    if gui_request_contains_raw_gui_code(request) {
        blockers.push("raw_gui_code_in_natural_language_request".to_string());
        questions.push(
            "Convert raw GUI code into a natural-language request or hoi4skill.gui_intent.v1 fields; direct Clausewitz GUI code is not accepted as workflow input."
                .to_string(),
        );
    }
    enforce_gui_request_identity_overrides(
        request,
        &mut blockers,
        &mut questions,
        &mut resource_resolution,
    );
    let verified_action_call = resolve_gui_request_action_call(
        request,
        code_index,
        &mut blockers,
        &mut questions,
        &mut resource_resolution,
    );
    for supported_control in gui_request_supported_evidence_controls(request) {
        let control_type = supported_control.intent_type;
        let clausewitz_type = supported_control.clausewitz_type;
        let control_evidence = gui_style_control_type_evidence(style_tokens, control_type);
        let mut evidence = vec![
            format!("supported_widget_type:{control_type}"),
            format!("writer_control_type:{clausewitz_type}"),
        ];
        if control_evidence.is_empty() {
            let blocker = format!("missing_style_control_evidence:{control_type}");
            blockers.push(blocker.clone());
            evidence.push(format!("missing_style_control_evidence:{control_type}"));
            questions.push(format!(
                "The request mentions `{control_type}`, but no parent-mod {clausewitz_type} evidence was found. Provide a parent mod/style sample before final GUI generation."
            ));
            requested_control_support.push(GuiRequestControlSupport {
                intent_type: control_type.to_string(),
                clausewitz_type: clausewitz_type.to_string(),
                requested_evidence: supported_control.evidence.to_string(),
                writer_supported: true,
                requires_style_control_evidence: true,
                style_evidence: Vec::new(),
                status: "blocking_missing_style_control_evidence".to_string(),
                blocker: Some(blocker),
                repair_rule: format!(
                    "Provide indexed parent-mod or vanilla `{clausewitz_type}` evidence, then rerun gui-request-workflow; do not fallback to button/text."
                ),
            });
        } else {
            evidence.extend(control_evidence.clone());
            requested_control_support.push(GuiRequestControlSupport {
                intent_type: control_type.to_string(),
                clausewitz_type: clausewitz_type.to_string(),
                requested_evidence: supported_control.evidence.to_string(),
                writer_supported: true,
                requires_style_control_evidence: true,
                style_evidence: control_evidence,
                status: "resolved_same_control_style_evidence".to_string(),
                blocker: None,
                repair_rule:
                    "Keep this control in gui_intent; Rust writer may emit it after final-check."
                        .to_string(),
            });
        }
        let missing_evidence = evidence
            .iter()
            .any(|item| item == &format!("missing_style_control_evidence:{control_type}"));
        resource_resolution.push(GuiRequestResourceResolution {
            kind: "gui_control_type".to_string(),
            query: control_type.to_string(),
            status: if missing_evidence {
                "blocking"
            } else {
                "resolved"
            }
            .to_string(),
            evidence,
            question: if missing_evidence {
                Some(format!(
                    "Provide an indexed parent-mod {clausewitz_type} example before writing {control_type} GUI code."
                ))
            } else {
                None
            },
        });
    }
    for control in unsupported_gui_request_controls(request) {
        let control_evidence = gui_style_control_type_evidence(style_tokens, &control.control_type);
        let clausewitz_type = gui_unsupported_control_clausewitz_type(&control.control_type);
        let mut evidence = vec![
            "supported_widget_type:button".to_string(),
            "supported_widget_type:text".to_string(),
            "supported_widget_type:icon".to_string(),
            "supported_widget_type:progressbar".to_string(),
            "supported_widget_type:checkbox".to_string(),
            "supported_widget_type:listbox".to_string(),
            "supported_widget_type:scrollbar".to_string(),
            "supported_widget_type:editbox".to_string(),
            "supported_widget_type:gridbox".to_string(),
            "supported_widget_type:dropdown".to_string(),
            "supported_widget_type:overlapping".to_string(),
            format!("unsupported_writer_control_type:{}", control.control_type),
            format!("clausewitz_control_type:{clausewitz_type}"),
        ];
        if control_evidence.is_empty() {
            evidence.push(format!(
                "missing_style_control_evidence:{}",
                control.control_type
            ));
        } else {
            evidence.extend(control_evidence.clone());
        }
        blockers.push(format!(
            "unsupported_gui_control_request:{}",
            control.control_type
        ));
        questions.push(format!(
            "The request mentions unsupported GUI control `{}` via `{}`. Add a dedicated {} writer/template and require same-control style evidence before final GUI generation; do not imitate it with a button or text widget.",
            control.control_type, control.evidence, control.control_type
        ));
        requested_control_support.push(GuiRequestControlSupport {
            intent_type: control.control_type.clone(),
            clausewitz_type: clausewitz_type.to_string(),
            requested_evidence: control.evidence.clone(),
            writer_supported: false,
            requires_style_control_evidence: true,
            style_evidence: control_evidence,
            status: "blocking_writer_missing".to_string(),
            blocker: Some(format!(
                "unsupported_gui_control_request:{}",
                control.control_type
            )),
            repair_rule: format!(
                "Add a dedicated `{}` writer and same-control `{clausewitz_type}` style evidence before generation; keep final Clausewitz code blocked.",
                control.control_type
            ),
        });
        resource_resolution.push(GuiRequestResourceResolution {
            kind: "gui_control_type".to_string(),
            query: control.evidence,
            status: "blocking".to_string(),
            evidence,
            question: Some(format!(
                "Should `{}` be replaced with a button workflow, or should a dedicated {} GUI writer be added first from the listed evidence?",
                control.control_type, control.control_type
            )),
        });
    }
    for tag in extract_gui_request_tag_refs(request) {
        let resolution = resolve_gui_request_tag(&tag, code_index);
        if resolution.status != "resolved" {
            blockers.push(format!(
                "unresolved_country_or_cosmetic_tag_reference:{tag}"
            ));
            if let Some(question) = resolution.question.clone() {
                questions.push(question);
            }
        }
        resource_resolution.push(resolution);
    }
    let gui_kind = value(map, "gui-kind")
        .or_else(|| value(map, "kind"))
        .map(str::to_string)
        .unwrap_or_else(|| infer_gui_kind_from_request(request));
    if !matches!(
        gui_kind.as_str(),
        "standalone" | "topbar_mount" | "decision_attached" | "map_window"
    ) {
        blockers.push(format!("unknown_gui_kind:{gui_kind}"));
        questions.push(
            "Which GUI kind should be used: standalone, topbar_mount, decision_attached, or map_window?"
                .to_string(),
        );
    }
    let decision_category = value(map, "decision-category")
        .map(str::to_string)
        .or_else(|| {
            extract_gui_request_named_token(
                request,
                &[
                    "decision_category",
                    "decision category",
                    "决议分类",
                    "决议类别",
                    "决议目录",
                    "决议组",
                ],
            )
        });
    if gui_kind == "decision_attached" {
        match decision_category.as_deref() {
            Some(category) if code_index.decision_categories.contains(category) => {
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "decision_category_mount".to_string(),
                    query: category.to_string(),
                    status: "resolved".to_string(),
                    evidence: vec![format!("indexed_decision_category:{category}")],
                    question: None,
                });
            }
            Some(category) => {
                blockers.push(format!("unknown_decision_category_mount:{category}"));
                questions.push(format!(
                    "Decision category `{category}` is not indexed. Provide an existing decision category id from the target/game/dependency code."
                ));
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "decision_category_mount".to_string(),
                    query: category.to_string(),
                    status: "blocking".to_string(),
                    evidence: nearest_or_first_string_candidates(
                        category,
                        code_index.decision_categories.iter().map(String::as_str),
                        8,
                    )
                    .into_iter()
                    .map(|candidate| format!("candidate_decision_category:{candidate}"))
                    .collect(),
                    question: Some(format!(
                        "Choose an indexed decision category for `{category}` before final GUI write."
                    )),
                });
            }
            None => {
                blockers.push("unknown_decision_category_mount".to_string());
                questions.push(
                    "Provide the exact existing decision category id to mount this scripted_gui."
                        .to_string(),
                );
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "decision_category_mount".to_string(),
                    query: "missing".to_string(),
                    status: "blocking".to_string(),
                    evidence: style_tokens
                        .window_names
                        .iter()
                        .take(8)
                        .map(|window| format!("style_window:{window}"))
                        .collect(),
                    question: Some(
                        "Provide an indexed decision category id; do not invent one.".to_string(),
                    ),
                });
            }
        }
    }
    let explicit_parent_token = value(map, "parent-window-token")
        .map(str::to_string)
        .or_else(|| {
            extract_gui_request_named_token(
                request,
                &[
                    "parent_window_token",
                    "parent window token",
                    "parent token",
                    "挂载点",
                    "挂载到",
                    "挂到",
                    "父窗口",
                    "父窗口token",
                ],
            )
        });
    let resolved_parent_token = if gui_kind == "topbar_mount" {
        let token = explicit_parent_token
            .clone()
            .or_else(|| preferred_gui_request_parent_window_token(style_tokens));
        match token.as_deref() {
            Some(parent)
                if style_tokens
                    .parent_window_tokens
                    .iter()
                    .any(|known| known == parent) =>
            {
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "parent_window_token_mount".to_string(),
                    query: parent.to_string(),
                    status: "resolved".to_string(),
                    evidence: vec![format!("style_parent_window_token:{parent}")],
                    question: None,
                });
                token
            }
            Some(parent) => {
                blockers.push(format!("unknown_parent_window_token_mount:{parent}"));
                questions.push(format!(
                    "Parent window token `{parent}` was not found in the style mods; provide an exact parent mod example or choose one of the candidates."
                ));
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "parent_window_token_mount".to_string(),
                    query: parent.to_string(),
                    status: "blocking".to_string(),
                    evidence: style_tokens
                        .parent_window_tokens
                        .iter()
                        .take(12)
                        .map(|candidate| format!("candidate_parent_window_token:{candidate}"))
                        .collect(),
                    question: Some(format!(
                        "Choose an indexed parent_window_token for `{parent}` before final GUI write."
                    )),
                });
                None
            }
            None => {
                blockers.push("unknown_parent_window_token_mount".to_string());
                questions.push(
                    "No parent_window_token evidence was found in the style mods; provide an existing token such as top_bar or the exact parent mod example."
                        .to_string(),
                );
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "parent_window_token_mount".to_string(),
                    query: "missing".to_string(),
                    status: "blocking".to_string(),
                    evidence: Vec::new(),
                    question: Some(
                        "Provide a parent_window_token from the parent mod; do not invent one."
                            .to_string(),
                    ),
                });
                None
            }
        }
    } else {
        explicit_parent_token
    };
    if gui_kind == "topbar_mount" && !aggregate.has_mount_points {
        blockers.push("style_context_missing_mount_points".to_string());
    }
    let map_window = value(map, "map-window").map(str::to_string).or_else(|| {
        extract_gui_request_named_token(
            request,
            &[
                "map_window",
                "map window",
                "地图窗口",
                "地图界面",
                "地图GUI",
            ],
        )
    });
    if gui_kind == "map_window" {
        match map_window.as_deref() {
            Some(window)
                if style_tokens
                    .window_names
                    .iter()
                    .any(|known| known == window) =>
            {
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "map_window_mount".to_string(),
                    query: window.to_string(),
                    status: "resolved".to_string(),
                    evidence: vec![format!("style_window:{window}")],
                    question: None,
                });
            }
            Some(window) => {
                blockers.push(format!("unknown_map_window_mount:{window}"));
                questions.push(format!(
                    "Map window `{window}` was not found in the style mods; choose an indexed interface window or provide the parent mod example."
                ));
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "map_window_mount".to_string(),
                    query: window.to_string(),
                    status: "blocking".to_string(),
                    evidence: nearest_or_first_string_candidates(
                        window,
                        style_tokens.window_names.iter().map(String::as_str),
                        12,
                    )
                    .into_iter()
                    .map(|candidate| format!("candidate_style_window:{candidate}"))
                    .collect(),
                    question: Some(format!(
                        "Choose an indexed map/interface window for `{window}` before final GUI write."
                    )),
                });
            }
            None if !aggregate.has_tdr_map_gui => {
                blockers.push("unknown_map_window_mount".to_string());
                questions.push(
                    "Provide the exact map window or parent GUI mount from the style mod before writing map GUI."
                        .to_string(),
                );
                resource_resolution.push(GuiRequestResourceResolution {
                    kind: "map_window_mount".to_string(),
                    query: "missing".to_string(),
                    status: "blocking".to_string(),
                    evidence: style_tokens
                        .window_names
                        .iter()
                        .take(12)
                        .map(|candidate| format!("candidate_style_window:{candidate}"))
                        .collect(),
                    question: Some(
                        "Provide a map/interface window from the parent mod; do not invent one."
                            .to_string(),
                    ),
                });
            }
            None => {}
        }
    }
    for placeholder in extract_author_placeholders(request) {
        let resolution = resolve_gui_request_placeholder(&placeholder, code_index);
        if resolution.status == "blocking" {
            blockers.push(format!(
                "unresolved_gui_placeholder:{}",
                placeholder.replace('\n', " ")
            ));
            if let Some(question) = resolution.question.clone() {
                questions.push(question);
            } else {
                questions.push(gui_placeholder_question(&placeholder));
            }
        }
        resource_resolution.push(resolution);
    }
    let prefix = value(map, "prefix")
        .map(str::to_string)
        .unwrap_or_else(|| "gui_request".to_string());
    let prefix = sanitize_file_stem(&prefix);
    let title_raw = value(map, "title")
        .map(str::to_string)
        .unwrap_or_else(|| infer_gui_title_from_request(request));
    let description_raw = value(map, "description")
        .map(str::to_string)
        .unwrap_or_else(|| infer_gui_description_from_request(request));
    for placeholder in extract_author_placeholders(&title_raw)
        .into_iter()
        .chain(extract_author_placeholders(&description_raw))
    {
        let resolution = resolve_gui_request_placeholder(&placeholder, code_index);
        if resolution.status == "blocking" {
            blockers.push(format!(
                "unresolved_gui_placeholder:{}",
                placeholder.replace('\n', " ")
            ));
            if let Some(question) = resolution.question.clone() {
                questions.push(question);
            }
        }
        resource_resolution.push(resolution);
    }
    let title = compile_gui_request_visible_text(
        "title",
        &title_raw,
        code_index,
        &mut blockers,
        &mut questions,
    );
    let description = compile_gui_request_visible_text(
        "description",
        &description_raw,
        code_index,
        &mut blockers,
        &mut questions,
    );
    let scripted_gui_id = format!("{prefix}_gui");
    let window_name = format!("{prefix}_window");
    let open_flag = format!("open_{prefix}");
    let close_button = format!("close_{prefix}_click");
    let open_effect = format!("open_{prefix}_gui");
    let close_effect = format!("close_{prefix}_gui");
    let button_label_raw = infer_gui_button_label_from_request(request);
    for placeholder in extract_author_placeholders(&button_label_raw) {
        let resolution = resolve_gui_request_placeholder(&placeholder, code_index);
        if resolution.status == "blocking" {
            blockers.push(format!(
                "unresolved_gui_placeholder:{}",
                placeholder.replace('\n', " ")
            ));
            if let Some(question) = resolution.question.clone() {
                questions.push(question);
            }
        }
        resource_resolution.push(resolution);
    }
    let button_label = compile_gui_request_visible_text(
        "widget.localisation",
        &button_label_raw,
        code_index,
        &mut blockers,
        &mut questions,
    );
    let button_id = format!("{}_button", sanitize_file_stem(&button_label));
    let click_effect = if verified_action_call.is_some() {
        format!("{prefix}_button_action")
    } else {
        format!("refresh_{prefix}_gui")
    };
    let button_sprite = resolve_gui_request_widget_sprite(
        request,
        code_index,
        &mut blockers,
        &mut questions,
        &mut asset_questions,
        &mut asset_todo,
        &mut resource_resolution,
    );
    let text_widget_label = extract_gui_request_text_widget_label(request).map(|label| {
        compile_gui_request_visible_text(
            "widget.localisation",
            &label,
            code_index,
            &mut blockers,
            &mut questions,
        )
    });
    let icon_widget_sprite = resolve_gui_request_icon_widget_sprite(
        request,
        code_index,
        &mut blockers,
        &mut questions,
        &mut asset_questions,
        &mut asset_todo,
        &mut resource_resolution,
    );
    let progressbar_label = if gui_request_mentions_progressbar(request) {
        Some(extract_gui_request_progressbar_label(request).unwrap_or_else(|| "进度".to_string()))
    } else {
        None
    };
    let checkbox_label = if gui_request_mentions_checkbox(request) {
        Some(extract_gui_request_checkbox_label(request).unwrap_or_else(|| "启用".to_string()))
    } else {
        None
    };
    let listbox_label = if gui_request_mentions_listbox(request) {
        Some(extract_gui_request_listbox_label(request).unwrap_or_else(|| "列表".to_string()))
    } else {
        None
    };
    let detail_panel_label = if gui_request_mentions_detail_panel(request) {
        let raw = extract_gui_request_detail_panel_label(request)
            .unwrap_or_else(|| "详情信息".to_string());
        Some(compile_gui_request_visible_text(
            "widget.localisation",
            &raw,
            code_index,
            &mut blockers,
            &mut questions,
        ))
    } else {
        None
    };
    let pagination_requested = gui_request_mentions_pagination(request);
    let scrollbar_label = if gui_request_mentions_scrollbar(request) {
        Some(extract_gui_request_scrollbar_label(request).unwrap_or_else(|| "滚动条".to_string()))
    } else {
        None
    };
    let editbox_label = if gui_request_mentions_editbox(request) {
        Some(extract_gui_request_editbox_label(request).unwrap_or_else(|| "输入".to_string()))
    } else {
        None
    };
    let gridbox_label = if gui_request_mentions_gridbox(request) {
        Some(extract_gui_request_gridbox_label(request).unwrap_or_else(|| "网格".to_string()))
    } else {
        None
    };
    let dropdown_label = if gui_request_mentions_dropdown(request) {
        Some(extract_gui_request_dropdown_label(request).unwrap_or_else(|| "选择".to_string()))
    } else {
        None
    };
    let overlapping_label = if gui_request_mentions_overlapping(request) {
        Some(
            extract_gui_request_overlapping_label(request)
                .unwrap_or_else(|| "重叠元素".to_string()),
        )
    } else {
        None
    };
    let component_template_plan = gui_request_component_template_plan(
        request,
        style_tokens,
        listbox_label.is_some(),
        detail_panel_label.is_some(),
        pagination_requested,
        editbox_label.is_some(),
        progressbar_label.is_some(),
    );
    enforce_gui_request_component_template_plan(
        &component_template_plan,
        &mut blockers,
        &mut questions,
        &mut resource_resolution,
    );
    let generated_widgets = gui_request_generated_widgets(
        &prefix,
        &button_id,
        &button_label,
        button_sprite.as_deref(),
        text_widget_label.as_deref(),
        icon_widget_sprite.as_deref(),
        progressbar_label.as_deref(),
        checkbox_label.as_deref(),
        listbox_label.as_deref(),
        detail_panel_label.as_deref(),
        pagination_requested,
        scrollbar_label.as_deref(),
        editbox_label.as_deref(),
        gridbox_label.as_deref(),
        dropdown_label.as_deref(),
        overlapping_label.as_deref(),
        &component_template_plan,
        &click_effect,
        verified_action_call.as_deref(),
    );
    blockers.sort();
    blockers.dedup();
    questions.sort();
    questions.dedup();
    let mut intent = String::new();
    intent.push_str("# hoi4skill.gui_intent.v1\n\n");
    intent.push_str("```yaml\n");
    intent.push_str("schema: hoi4skill.gui_intent.v1\n");
    intent.push_str(&format!("gui_kind: {gui_kind}\n"));
    intent.push_str(&format!("id_prefix: {prefix}\n"));
    intent.push_str(&format!("scripted_gui_id: {scripted_gui_id}\n"));
    intent.push_str(&format!("window_name: {window_name}\n"));
    intent.push_str(&format!("title: {title}\n"));
    intent.push_str(&format!("description: {description}\n"));
    intent.push_str("mount:\n");
    if let Some(category) = decision_category.as_deref() {
        intent.push_str(&format!("  decision_category: {category}\n"));
    }
    if let Some(parent) = resolved_parent_token.as_deref() {
        intent.push_str(&format!("  parent_window_token: {parent}\n"));
    }
    if let Some(map_window) = map_window.as_deref() {
        intent.push_str(&format!("  map_window: {map_window}\n"));
    }
    intent.push_str("state_protocol:\n");
    intent.push_str(&format!("  open_flag: {open_flag}\n"));
    intent.push_str(&format!("  close_button: {close_button}\n"));
    intent.push_str("scripted_effects:\n");
    intent.push_str(&format!("  open_effect: {open_effect}\n"));
    intent.push_str(&format!("  close_effect: {close_effect}\n"));
    intent.push_str("widgets:\n");
    for widget in &generated_widgets {
        intent.push_str(&widget.to_intent_yaml());
    }
    intent.push_str("localisation_placeholders:\n");
    for placeholder in extract_author_placeholders(request) {
        intent.push_str(&format!("  - {placeholder}\n"));
    }
    intent.push_str("questions_for_user:\n");
    if questions.is_empty() {
        intent.push_str("  - []\n");
    } else {
        for question in &questions {
            intent.push_str(&format!("  - {question}\n"));
        }
    }
    intent.push_str("```\n");

    let action_intent = gui_request_action_intent_summary(
        &explicit_action_requests,
        verified_action_call.as_deref(),
        &click_effect,
        &resource_resolution,
        &blockers,
    );
    let asset_pipeline = gui_request_asset_pipeline_summary(&asset_questions, &asset_todo);
    let recommended_game_code = if gui_request_blockers_require_evidence_before_code(&blockers) {
        gui_request_evidence_required_recommended_game_code(&blockers)
    } else {
        gui_request_recommended_game_code(
            &prefix,
            &scripted_gui_id,
            &window_name,
            &title,
            &button_label,
        )
    };
    GuiRequestCompiledIntent {
        ok: blockers.is_empty(),
        intent_markdown: intent,
        blockers,
        questions,
        asset_questions,
        asset_todo,
        action_intent,
        asset_pipeline,
        component_template_plan,
        resource_resolution,
        requested_control_support,
        recommended_game_code,
    }
}
