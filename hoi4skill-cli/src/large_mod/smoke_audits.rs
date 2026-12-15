#[allow(unused_imports)]
use super::*;

pub(super) fn read_optional_existing_report(path: Option<&Path>) -> Result<String, String> {
    match path {
        Some(path) if path.is_file() => read_utf8_lossy(path),
        _ => Ok(String::new()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_game_smoke_report_json(
    mod_root: &Path,
    apply_report: &Path,
    visual_report: Option<&Path>,
    error_report: Option<&Path>,
    runtime_launch_plan: Option<&Path>,
    evidence_log: Option<&Path>,
    screenshot: Option<&Path>,
    window_name: Option<&str>,
    strict_image_required: bool,
    min_dimensions: (u32, u32),
    screenshot_probe: Option<&GuiImageProbe>,
    screenshot_hash: Option<&str>,
    strict_screenshot_ready: bool,
    code_passed: bool,
    visual_passed: bool,
    error_regression_passed: bool,
    launch_plan_passed: bool,
    game_launched: bool,
    mod_enabled: bool,
    window_opened: bool,
    screenshot_ok: bool,
    text_fit_ok: bool,
    click_evidence_ok: bool,
    game_smoke_passed: bool,
) -> String {
    let status = if game_smoke_passed {
        "passed"
    } else if !code_passed {
        "blocked_code"
    } else if !visual_passed {
        "blocked_visual"
    } else if !error_regression_passed {
        "blocked_error_regression"
    } else if !launch_plan_passed {
        "blocked_launch_plan"
    } else {
        "needs_runtime_evidence"
    };
    let objective = [
        gui_request_acceptance_item_json(
            "code_final_check",
            "Generated GUI code passed final checks before runtime smoke.",
            code_passed,
            "apply_report.ok + final_check_ok + strict_validation_ok",
        ),
        gui_request_acceptance_item_json(
            "visual_smoke",
            "Visual smoke report already proves window, screenshot, text-fit, and click evidence.",
            visual_passed,
            "gui_visual_smoke.visual_passed",
        ),
        gui_request_acceptance_item_json(
            "error_regression",
            "No new GUI-related error.log diagnostics remain.",
            error_regression_passed,
            "gui_error_regression.ok",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "Runtime launch preconditions were checked before accepting game smoke.",
            launch_plan_passed,
            "gui_runtime_launch_plan.launch_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "game_runtime",
            "HOI4 was launched with the target mod and generated GUI opened.",
            game_launched && mod_enabled && window_opened,
            "game_launched + mod_enabled + window_opened",
        ),
        gui_request_acceptance_item_json(
            "runtime_interaction",
            "Runtime screenshot, text-fit, and click evidence are present.",
            screenshot_ok && strict_screenshot_ready && text_fit_ok && click_evidence_ok,
            "screenshot + text_fit + click_evidence",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"game_smoke_passed\": {},\n  \"mod_root\": {},\n  \"apply_report\": {},\n  \"gui_visual_smoke\": {},\n  \"gui_error_regression\": {},\n  \"runtime_launch_plan\": {},\n  \"launch_plan_passed\": {},\n  \"evidence_log\": {},\n  \"screenshot\": {},\n  \"screenshot_hash\": {},\n  \"window_name\": {},\n  \"strict_image_required\": {},\n  \"strict_screenshot_ready\": {},\n  \"min_width\": {},\n  \"min_height\": {},\n  \"image_probe\": {},\n  \"checks\": {{\"code_passed\": {}, \"visual_passed\": {}, \"error_regression_passed\": {}, \"launch_plan_passed\": {}, \"game_launched\": {}, \"mod_enabled\": {}, \"window_opened\": {}, \"screenshot_ok\": {}, \"strict_screenshot_ready\": {}, \"text_fit_ok\": {}, \"click_evidence_ok\": {}}},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(game_smoke_passed),
        json_bool(game_smoke_passed),
        json_str(&mod_root.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_optional_str(visual_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(error_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(launch_plan_passed),
        json_optional_str(evidence_log.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(screenshot.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(screenshot_hash),
        json_optional_str(window_name),
        json_bool(strict_image_required),
        json_bool(strict_screenshot_ready),
        min_dimensions.0,
        min_dimensions.1,
        gui_runtime_image_probe_json(screenshot_probe),
        json_bool(code_passed),
        json_bool(visual_passed),
        json_bool(error_regression_passed),
        json_bool(launch_plan_passed),
        json_bool(game_launched),
        json_bool(mod_enabled),
        json_bool(window_opened),
        json_bool(screenshot_ok),
        json_bool(strict_screenshot_ready),
        json_bool(text_fit_ok),
        json_bool(click_evidence_ok),
        objective.join(",\n"),
        json_array(&[
            "Do not set game_smoke_passed=true unless HOI4 was actually launched with the target mod enabled and the generated GUI opened.".to_string(),
            "A runtime report without visual smoke and error regression evidence is not playable acceptance.".to_string(),
        ]),
    )
}

pub(super) fn user_documents_hoi4_error_log_path() -> PathBuf {
    std::env::var("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("%USERPROFILE%"))
        .join("Documents")
        .join("Paradox Interactive")
        .join("Hearts of Iron IV")
        .join("logs")
        .join("error.log")
}

pub(super) fn gui_request_style_template_package_source_json(
    package: &GuiRequestStyleTemplatePackage,
) -> String {
    format!(
        "{{\"status\": {}, \"manifest\": {}, \"source_manifest\": {}, \"style_tokens\": {}, \"control_examples\": {}, \"mount_examples\": {}, \"resource_index\": {}, \"visual_template_examples\": {}}}",
        json_str(&package.source_status),
        json_str(&package.manifest.display().to_string()),
        json_optional_str(
            package
                .source_manifest
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&package.style_tokens.display().to_string()),
        json_str(&package.control_examples.display().to_string()),
        json_str(&package.mount_examples.display().to_string()),
        json_str(&package.resource_index.display().to_string()),
        json_optional_str(
            package
                .visual_template_examples
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
    )
}

pub(super) fn gui_request_action_intent_json(action: &GuiRequestActionIntent) -> String {
    format!(
        "{{\"requested\": {}, \"status\": {}, \"verified_scripted_effect\": {}, \"generated_click_effect\": {}, \"blocker_count\": {}, \"blockers\": {}, \"evidence\": {}}}",
        json_bool(action.requested),
        json_str(&action.status),
        json_optional_str(action.verified_scripted_effect.as_deref()),
        json_str(&action.generated_click_effect),
        action.blocker_count,
        json_array(&action.blockers),
        json_array(&action.evidence),
    )
}

pub(super) fn gui_request_asset_pipeline_json(asset: &GuiRequestAssetPipeline) -> String {
    format!(
        "{{\"status\": {}, \"blocking\": {}, \"missing_sprite_count\": {}, \"question_count\": {}, \"todo_count\": {}}}",
        json_str(&asset.status),
        json_bool(asset.blocking),
        asset.missing_sprite_count,
        asset.question_count,
        asset.todo_count,
    )
}

pub(super) fn gui_request_component_template_plan_json(
    plan: &GuiRequestComponentTemplatePlan,
) -> String {
    format!(
        "{{\"status\": {}, \"component_reuse_planned\": {}, \"selected_count\": {}, \"missing_count\": {}, \"requested\": {}, \"selected\": {}, \"missing\": {}, \"available\": {}}}",
        json_str(&plan.status),
        json_bool(!plan.selected.is_empty()),
        plan.selected.len(),
        plan.missing.len(),
        json_array(&plan.requested),
        json_array(&plan.selected),
        json_array(&plan.missing),
        json_array(&plan.available),
    )
}

pub(super) fn gui_error_regression_report_json(
    mod_root: &Path,
    input: &Path,
    analysis_report: &Path,
    analysis_text: &str,
    changed_files: &[String],
    baseline: Option<&str>,
    analysis_error: Option<&str>,
) -> String {
    let gui_diagnostics = gui_error_regression_diagnostic_objects(analysis_text);
    let effective = status_json_i64_field(analysis_text, "diagnostics_effective").unwrap_or(0);
    let baseline_filtered = status_json_i64_field(analysis_text, "baseline_filtered").unwrap_or(0);
    let gui_count = gui_diagnostics.len();
    let non_gui_effective = effective.saturating_sub(gui_count as i64);
    let baseline_separated = baseline.is_none() || analysis_error.is_none();
    let changed_file_attribution = changed_files.is_empty()
        || gui_diagnostics.iter().all(|object| {
            status_json_string_field(object, "file").is_some()
                || status_json_string_field(object, "resolved_file").is_some()
        });
    let ok = analysis_error.is_none() && gui_count == 0;
    let status = if ok {
        "passed"
    } else if analysis_error.is_some() {
        "analysis_failed"
    } else {
        "blocked"
    };
    let objective = [gui_request_acceptance_item_json(
            "baseline_separation",
            "Existing error.log diagnostics are separated from new GUI regressions when a baseline is supplied.",
            baseline_separated,
            "analyze-error-log.baseline_filtered",
        ),
        gui_request_acceptance_item_json(
            "gui_error_classification",
            "GUI-related diagnostics are classified separately from unrelated log noise.",
            analysis_error.is_none(),
            "gui_error_diagnostics",
        ),
        gui_request_acceptance_item_json(
            "changed_file_attribution",
            "GUI diagnostics are attributable to changed files when changed-only mode is used.",
            changed_file_attribution,
            "changed_files + diagnostic.file/resolved_file",
        ),
        gui_request_acceptance_item_json(
            "no_new_gui_errors",
            "No new GUI-related error.log diagnostics remain after baseline and changed-file filtering.",
            ok,
            "gui_error_diagnostic_count == 0",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_error_regression.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"input\": {},\n  \"baseline\": {},\n  \"analysis_report\": {},\n  \"analysis_error\": {},\n  \"changed_files\": {},\n  \"diagnostics_effective\": {},\n  \"baseline_filtered\": {},\n  \"non_gui_effective_count\": {},\n  \"gui_error_diagnostic_count\": {},\n  \"gui_error_diagnostics\": [\n{}\n  ],\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&mod_root.display().to_string()),
        json_str(&input.display().to_string()),
        json_optional_str(baseline),
        json_str(&analysis_report.display().to_string()),
        json_optional_str(analysis_error),
        json_array(changed_files),
        effective,
        baseline_filtered,
        non_gui_effective,
        gui_count,
        gui_diagnostics
            .iter()
            .map(|object| format!("    {object}"))
            .collect::<Vec<_>>()
            .join(",\n"),
        objective.join(",\n"),
        json_array(&[
            format!(
                "hoi4skill repair-failed-output --input {} --kind error-log-report --mod-root {} --output .hoi4skill/gui_error_repair.md",
                analysis_report.display(),
                mod_root.display(),
            ),
            format!(
                "hoi4skill gui-request-workflow --mod-root {} --game-root <HOI4 root> --error-log {} --error-log-baseline <baseline> --require-passed",
                mod_root.display(),
                input.display(),
            ),
        ]),
        json_array(&[
            "Do not claim GUI runtime cleanliness while gui_error_diagnostic_count > 0.".to_string(),
            "Old baseline errors are not release blockers, but new GUI-related diagnostics are.".to_string(),
            "If changed_files is empty, this is a full GUI log scan rather than a changed-only attribution proof.".to_string(),
        ]),
    )
}

pub(super) fn gui_error_regression_diagnostic_objects(report_text: &str) -> Vec<String> {
    json_objects_in_array_field(report_text, "diagnostics")
        .into_iter()
        .filter(|object| {
            let category = status_json_string_field(object, "category").unwrap_or_default();
            let file = status_json_string_field(object, "file")
                .or_else(|| status_json_string_field(object, "resolved_file"))
                .unwrap_or_default();
            let message = status_json_string_field(object, "message").unwrap_or_default();
            gui_error_log_text_is_gui_related(
                &format!("{category} {file} {message}").to_ascii_lowercase(),
            )
        })
        .take(80)
        .collect()
}

pub(super) fn gui_visual_smoke_report_json(
    mod_root: &Path,
    game_root: &Path,
    apply_report: &Path,
    code_passed: bool,
    visual_passed: bool,
    window_name: Option<&str>,
    screenshot: Option<&Path>,
    evidence_log: Option<&Path>,
    resolution: Option<&str>,
    ui_scale: Option<&str>,
    strict_image_required: bool,
    min_dimensions: (u32, u32),
    screenshot_probe: Option<&GuiImageProbe>,
    screenshot_hash: Option<&str>,
    strict_screenshot_ready: bool,
    window_opened: bool,
    screenshot_ok: bool,
    resolution_ok: bool,
    ui_scale_ok: bool,
    text_fit_ok: bool,
    click_evidence_ok: bool,
) -> String {
    let status = if visual_passed {
        "passed"
    } else if code_passed {
        "code_only_needs_visual_evidence"
    } else {
        "blocked_until_code_passes"
    };
    let objective = [gui_request_acceptance_item_json(
            "code_passed",
            "GUI code already passed apply-gui-intent final checks.",
            code_passed,
            "apply_report.ok + final_check_ok + strict_validation_ok",
        ),
        gui_request_acceptance_item_json(
            "window_open_evidence",
            "The generated GUI window was opened in game or by an automation run.",
            window_opened,
            "window-opened flag, window evidence, or evidence log",
        ),
        gui_request_acceptance_item_json(
            "visual_evidence",
            "A screenshot or equivalent visual artifact exists for the opened GUI.",
            screenshot_ok,
            "screenshot path exists",
        ),
        gui_request_acceptance_item_json(
            "strict_screenshot",
            "When requested, visual smoke screenshot is a readable image with sufficient dimensions.",
            strict_screenshot_ready,
            "screenshot image header + dimensions",
        ),
        gui_request_acceptance_item_json(
            "resolution_and_scale",
            "Resolution and UI scale evidence were supplied.",
            resolution_ok && ui_scale_ok,
            "resolution + ui-scale/default-ui-scale",
        ),
        gui_request_acceptance_item_json(
            "text_fit",
            "Visible GUI text was checked for overflow.",
            text_fit_ok,
            "text-fit-ok or text-fit report",
        ),
        gui_request_acceptance_item_json(
            "click_evidence",
            "Key GUI button click/effect path has evidence.",
            click_evidence_ok,
            "click-evidence or button-clicked flag",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"code_passed\": {},\n  \"visual_passed\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"apply_report\": {},\n  \"window_name\": {},\n  \"screenshot\": {},\n  \"screenshot_hash\": {},\n  \"evidence_log\": {},\n  \"resolution\": {},\n  \"ui_scale\": {},\n  \"strict_image_required\": {},\n  \"strict_screenshot_ready\": {},\n  \"min_width\": {},\n  \"min_height\": {},\n  \"image_probe\": {},\n  \"checks\": {{\"window_opened\": {}, \"screenshot_ok\": {}, \"strict_screenshot_ready\": {}, \"resolution_ok\": {}, \"ui_scale_ok\": {}, \"text_fit_ok\": {}, \"click_evidence_ok\": {}}},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(visual_passed),
        json_bool(code_passed),
        json_bool(visual_passed),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_optional_str(window_name),
        screenshot
            .map(|path| json_str(&path.display().to_string()))
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(screenshot_hash),
        evidence_log
            .map(|path| json_str(&path.display().to_string()))
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(resolution),
        json_optional_str(ui_scale),
        json_bool(strict_image_required),
        json_bool(strict_screenshot_ready),
        min_dimensions.0,
        min_dimensions.1,
        gui_runtime_image_probe_json(screenshot_probe),
        json_bool(window_opened),
        json_bool(screenshot_ok),
        json_bool(strict_screenshot_ready),
        json_bool(resolution_ok),
        json_bool(ui_scale_ok),
        json_bool(text_fit_ok),
        json_bool(click_evidence_ok),
        objective.join(",\n"),
        json_array(&[
            "Do not claim playable GUI acceptance while visual_passed=false.".to_string(),
            "Code-passed GUI can still fail visual smoke if no screenshot/window/text/click evidence is supplied.".to_string(),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_visual_matrix_report_json(
    mod_root: &Path,
    visual_reports: &[PathBuf],
    visual_probes: &[PathBuf],
    screenshot_reports: &[PathBuf],
    required_resolutions: &[String],
    required_scales: &[String],
    min_visual_reports: usize,
    require_visual_probe: bool,
    require_screenshot_report: bool,
    require_screenshot_hash: bool,
) -> String {
    let mut entries = Vec::new();
    let mut ready_visual_reports = 0usize;
    let mut available_resolutions = BTreeSet::new();
    let mut available_scales = BTreeSet::new();
    let mut screenshot_hashes = BTreeSet::new();
    let mut blockers = Vec::new();
    for path in visual_reports {
        let text = read_utf8_lossy(path).unwrap_or_default();
        let schema_ok = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.gui_visual_smoke.v1");
        let visual_passed =
            status_json_top_level_bool_field_has_value(&text, "visual_passed", true);
        let hash = status_json_string_field(&text, "screenshot_hash");
        let hash_ready = !require_screenshot_hash || hash.as_deref().is_some_and(|v| !v.is_empty());
        let ready = schema_ok && visual_passed && hash_ready;
        if ready {
            ready_visual_reports += 1;
        }
        if let Some(resolution) = status_json_string_field(&text, "resolution") {
            available_resolutions.insert(normalize_gui_matrix_token(&resolution));
        }
        if let Some(scale) = status_json_string_field(&text, "ui_scale") {
            available_scales.insert(normalize_gui_matrix_token(&scale));
        }
        if let Some(hash) = &hash {
            if !hash.trim().is_empty() {
                screenshot_hashes.insert(hash.clone());
            }
        }
        if !ready {
            blockers.push(format!("visual_smoke_not_ready:{}", path.display()));
        }
        entries.push(gui_runtime_visual_matrix_entry_json(
            "visual_smoke",
            path,
            ready,
            status_json_string_field(&text, "status").as_deref(),
            status_json_string_field(&text, "resolution").as_deref(),
            status_json_string_field(&text, "ui_scale").as_deref(),
            hash.as_deref(),
        ));
    }

    let mut ready_visual_probes = 0usize;
    for path in visual_probes {
        let text = read_utf8_lossy(path).unwrap_or_default();
        let ready = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_visual_probe.v1")
            && status_json_top_level_bool_field_has_value(&text, "visual_probe_ready", true);
        if ready {
            ready_visual_probes += 1;
        } else {
            blockers.push(format!("runtime_visual_probe_not_ready:{}", path.display()));
        }
        entries.push(gui_runtime_visual_matrix_entry_json(
            "runtime_visual_probe",
            path,
            ready,
            status_json_string_field(&text, "status").as_deref(),
            status_json_string_field(&text, "resolution").as_deref(),
            None,
            None,
        ));
    }

    let mut ready_screenshot_reports = 0usize;
    for path in screenshot_reports {
        let text = read_utf8_lossy(path).unwrap_or_default();
        let hash = status_json_string_field(&text, "screenshot_hash");
        let hash_ready = !require_screenshot_hash || hash.as_deref().is_some_and(|v| !v.is_empty());
        let ready = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_screenshot.v1")
            && status_json_top_level_bool_field_has_value(&text, "screenshot_ready", true)
            && hash_ready;
        if ready {
            ready_screenshot_reports += 1;
        } else {
            blockers.push(format!("runtime_screenshot_not_ready:{}", path.display()));
        }
        if let Some(hash) = &hash {
            if !hash.trim().is_empty() {
                screenshot_hashes.insert(hash.clone());
            }
        }
        entries.push(gui_runtime_visual_matrix_entry_json(
            "runtime_screenshot",
            path,
            ready,
            status_json_string_field(&text, "status").as_deref(),
            None,
            None,
            hash.as_deref(),
        ));
    }

    let missing_resolutions = required_resolutions
        .iter()
        .filter(|value| !available_resolutions.contains(*value))
        .cloned()
        .collect::<Vec<_>>();
    let missing_scales = required_scales
        .iter()
        .filter(|value| !available_scales.contains(*value))
        .cloned()
        .collect::<Vec<_>>();
    if visual_reports.is_empty() {
        blockers.push("gui_visual_smoke_report_required".to_string());
    }
    if ready_visual_reports < min_visual_reports {
        blockers.push(format!(
            "ready_visual_smoke_reports_below_min:{ready_visual_reports}/{min_visual_reports}"
        ));
    }
    for resolution in &missing_resolutions {
        blockers.push(format!("missing_required_resolution:{resolution}"));
    }
    for scale in &missing_scales {
        blockers.push(format!("missing_required_ui_scale:{scale}"));
    }
    if require_visual_probe && ready_visual_probes == 0 {
        blockers.push("gui_runtime_visual_probe.visual_probe_ready=true".to_string());
    }
    if require_screenshot_report && ready_screenshot_reports == 0 {
        blockers.push("gui_runtime_screenshot.screenshot_ready=true".to_string());
    }
    if require_screenshot_hash && screenshot_hashes.is_empty() {
        blockers.push("screenshot_hash_required".to_string());
    }
    blockers.sort();
    blockers.dedup();

    let report_count_ready = ready_visual_reports >= min_visual_reports;
    let resolution_matrix_ready = missing_resolutions.is_empty();
    let scale_matrix_ready = missing_scales.is_empty();
    let visual_probe_ready = !require_visual_probe || ready_visual_probes > 0;
    let screenshot_report_ready = !require_screenshot_report || ready_screenshot_reports > 0;
    let screenshot_hash_ready = !require_screenshot_hash || !screenshot_hashes.is_empty();
    let visual_matrix_ready = !visual_reports.is_empty()
        && report_count_ready
        && resolution_matrix_ready
        && scale_matrix_ready
        && visual_probe_ready
        && screenshot_report_ready
        && screenshot_hash_ready;
    let status = if visual_matrix_ready {
        "visual_matrix_ready"
    } else if visual_reports.is_empty() {
        "blocked_missing_visual_smoke"
    } else if !report_count_ready {
        "blocked_visual_report_count"
    } else if !resolution_matrix_ready {
        "blocked_resolution_matrix"
    } else if !scale_matrix_ready {
        "blocked_ui_scale_matrix"
    } else if !visual_probe_ready {
        "blocked_runtime_visual_probe"
    } else if !screenshot_report_ready {
        "blocked_runtime_screenshot"
    } else {
        "blocked_screenshot_hash"
    };
    let available_resolutions_vec = available_resolutions.into_iter().collect::<Vec<_>>();
    let available_scales_vec = available_scales.into_iter().collect::<Vec<_>>();
    let screenshot_hashes_vec = screenshot_hashes.into_iter().collect::<Vec<_>>();
    let objective = [
        gui_request_acceptance_item_json(
            "visual_smoke_reports",
            "Every accepted visual matrix starts from machine-readable visual smoke reports.",
            !visual_reports.is_empty() && report_count_ready,
            "gui_visual_smoke.visual_passed",
        ),
        gui_request_acceptance_item_json(
            "resolution_matrix",
            "Required resolutions are represented by passing visual smoke reports.",
            resolution_matrix_ready,
            "require-resolution",
        ),
        gui_request_acceptance_item_json(
            "ui_scale_matrix",
            "Required UI scales are represented by passing visual smoke reports.",
            scale_matrix_ready,
            "require-ui-scale",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_probe",
            "When requested, visual smoke is tied to target-aware runtime visual probe evidence.",
            visual_probe_ready,
            "gui_runtime_visual_probe.visual_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_screenshot",
            "When requested, visual matrix has a ready runtime screenshot report.",
            screenshot_report_ready,
            "gui_runtime_screenshot.screenshot_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_hash",
            "When requested, visual matrix records screenshot hashes for evidence consistency.",
            screenshot_hash_ready,
            "screenshot_hash",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_visual_matrix.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"visual_matrix_ready\": {},\n  \"mod_root\": {},\n  \"min_visual_reports\": {},\n  \"ready_visual_reports\": {},\n  \"ready_visual_probes\": {},\n  \"ready_screenshot_reports\": {},\n  \"require_visual_probe\": {},\n  \"require_screenshot_report\": {},\n  \"require_screenshot_hash\": {},\n  \"required_resolutions\": {},\n  \"available_resolutions\": {},\n  \"missing_resolutions\": {},\n  \"required_ui_scales\": {},\n  \"available_ui_scales\": {},\n  \"missing_ui_scales\": {},\n  \"screenshot_hashes\": {},\n  \"checks\": {{\"report_count_ready\": {}, \"resolution_matrix_ready\": {}, \"ui_scale_matrix_ready\": {}, \"visual_probe_ready\": {}, \"screenshot_report_ready\": {}, \"screenshot_hash_ready\": {}}},\n  \"reports\": [\n{}\n  ],\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(visual_matrix_ready),
        json_bool(visual_matrix_ready),
        json_str(&mod_root.display().to_string()),
        min_visual_reports,
        ready_visual_reports,
        ready_visual_probes,
        ready_screenshot_reports,
        json_bool(require_visual_probe),
        json_bool(require_screenshot_report),
        json_bool(require_screenshot_hash),
        json_array(required_resolutions),
        json_array(&available_resolutions_vec),
        json_array(&missing_resolutions),
        json_array(required_scales),
        json_array(&available_scales_vec),
        json_array(&missing_scales),
        json_array(&screenshot_hashes_vec),
        json_bool(report_count_ready),
        json_bool(resolution_matrix_ready),
        json_bool(scale_matrix_ready),
        json_bool(visual_probe_ready),
        json_bool(screenshot_report_ready),
        json_bool(screenshot_hash_ready),
        entries.join(",\n"),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim multi-resolution GUI acceptance from one visual smoke report unless the target matrix has only one resolution.".to_string(),
            "Weak AI may add report paths or rerun visual smoke, but must not handwrite visual_matrix_ready=true.".to_string(),
            "Use runtime visual probe and screenshot reports when matrix acceptance needs target-widget and hash evidence.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_visual_matrix_entry_json(
    kind: &str,
    path: &Path,
    ready: bool,
    status: Option<&str>,
    resolution: Option<&str>,
    ui_scale: Option<&str>,
    screenshot_hash: Option<&str>,
) -> String {
    format!(
        "    {{\"kind\": {}, \"path\": {}, \"ready\": {}, \"status\": {}, \"resolution\": {}, \"ui_scale\": {}, \"screenshot_hash\": {}}}",
        json_str(kind),
        json_str(&path.display().to_string()),
        json_bool(ready),
        json_optional_str(status),
        json_optional_str(resolution),
        json_optional_str(ui_scale),
        json_optional_str(screenshot_hash),
    )
}

pub(super) fn gui_runtime_text_fit_matrix_report_json(
    mod_root: &Path,
    visual_reports: &[PathBuf],
    text_fit_reports: &[PathBuf],
    required_resolutions: &[String],
    required_scales: &[String],
    require_no_overflow: bool,
    require_reports: bool,
) -> String {
    let mut entries = Vec::new();
    let mut ready_visual_reports = 0usize;
    let mut ready_text_fit_reports = 0usize;
    let mut available_resolutions = BTreeSet::new();
    let mut available_scales = BTreeSet::new();
    let mut blockers = Vec::new();

    for path in visual_reports {
        let text = read_utf8_lossy(path).unwrap_or_default();
        let schema_ok = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.gui_visual_smoke.v1");
        let visual_passed =
            status_json_top_level_bool_field_has_value(&text, "visual_passed", true);
        let text_fit_true = status_json_bool_field_has_value(&text, "text_fit_ok", true);
        let text_fit_false = status_json_bool_field_has_value(&text, "text_fit_ok", false);
        let text_fit_ready = if require_no_overflow {
            text_fit_true && !text_fit_false
        } else {
            !text_fit_false || text_fit_true
        };
        let ready = schema_ok && visual_passed && text_fit_ready;
        if ready {
            ready_visual_reports += 1;
        } else if text_fit_false && require_no_overflow {
            blockers.push(format!("text_fit_overflow:{}", path.display()));
        } else {
            blockers.push(format!("visual_text_fit_not_ready:{}", path.display()));
        }
        if let Some(resolution) = status_json_string_field(&text, "resolution") {
            available_resolutions.insert(normalize_gui_matrix_token(&resolution));
        }
        if let Some(scale) = status_json_string_field(&text, "ui_scale") {
            available_scales.insert(normalize_gui_matrix_token(&scale));
        }
        entries.push(gui_runtime_text_fit_entry_json(
            "visual_smoke",
            path,
            ready,
            status_json_string_field(&text, "status").as_deref(),
            status_json_string_field(&text, "resolution").as_deref(),
            status_json_string_field(&text, "ui_scale").as_deref(),
            Some(text_fit_ready),
        ));
    }

    for path in text_fit_reports {
        let text = read_utf8_lossy(path).unwrap_or_default();
        let lower = text.to_ascii_lowercase();
        let explicit_failed = lower.contains("\"ok\": false")
            || lower.contains("\"text_fit_ok\": false")
            || lower.contains("\"overflow\": true")
            || lower.contains("text_overflow");
        let overflow_word = lower.contains("overflow") && !lower.contains("no overflow");
        let ready = !text.trim().is_empty() && !explicit_failed && !overflow_word;
        if ready {
            ready_text_fit_reports += 1;
        } else {
            blockers.push(format!("text_fit_report_not_ready:{}", path.display()));
        }
        entries.push(gui_runtime_text_fit_entry_json(
            "text_fit_report",
            path,
            ready,
            status_json_string_field(&text, "status").as_deref(),
            status_json_string_field(&text, "resolution").as_deref(),
            status_json_string_field(&text, "ui_scale").as_deref(),
            Some(ready),
        ));
    }

    let missing_resolutions = required_resolutions
        .iter()
        .filter(|value| !available_resolutions.contains(*value))
        .cloned()
        .collect::<Vec<_>>();
    let missing_scales = required_scales
        .iter()
        .filter(|value| !available_scales.contains(*value))
        .cloned()
        .collect::<Vec<_>>();
    if visual_reports.is_empty() {
        blockers.push("gui_visual_smoke_report_required".to_string());
    }
    if require_reports && text_fit_reports.is_empty() {
        blockers.push("text_fit_report_required".to_string());
    }
    for resolution in &missing_resolutions {
        blockers.push(format!("missing_required_resolution:{resolution}"));
    }
    for scale in &missing_scales {
        blockers.push(format!("missing_required_ui_scale:{scale}"));
    }
    blockers.sort();
    blockers.dedup();

    let visual_report_count_ready =
        !visual_reports.is_empty() && ready_visual_reports == visual_reports.len();
    let text_report_ready = !require_reports || ready_text_fit_reports > 0;
    let resolution_matrix_ready = missing_resolutions.is_empty();
    let scale_matrix_ready = missing_scales.is_empty();
    let text_fit_matrix_ready = visual_report_count_ready
        && text_report_ready
        && resolution_matrix_ready
        && scale_matrix_ready
        && blockers.is_empty();
    let status = if text_fit_matrix_ready {
        "text_fit_matrix_ready"
    } else if visual_reports.is_empty() {
        "blocked_missing_visual_smoke"
    } else if !visual_report_count_ready {
        "blocked_text_overflow"
    } else if !resolution_matrix_ready {
        "blocked_resolution_matrix"
    } else if !scale_matrix_ready {
        "blocked_ui_scale_matrix"
    } else {
        "blocked_text_fit_report"
    };
    let available_resolutions_vec = available_resolutions.into_iter().collect::<Vec<_>>();
    let available_scales_vec = available_scales.into_iter().collect::<Vec<_>>();
    let objective = [
        gui_request_acceptance_item_json(
            "visual_text_fit",
            "Every visual smoke report confirms visible text fits its GUI containers.",
            visual_report_count_ready,
            "gui_visual_smoke.checks.text_fit_ok",
        ),
        gui_request_acceptance_item_json(
            "text_fit_report",
            "When requested, a dedicated text-fit report exists and has no overflow failures.",
            text_report_ready,
            "text-fit-report",
        ),
        gui_request_acceptance_item_json(
            "resolution_matrix",
            "Required resolutions are covered by text-fit visual smoke evidence.",
            resolution_matrix_ready,
            "require-resolution",
        ),
        gui_request_acceptance_item_json(
            "ui_scale_matrix",
            "Required UI scales are covered by text-fit visual smoke evidence.",
            scale_matrix_ready,
            "require-ui-scale",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_text_fit_matrix.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"text_fit_matrix_ready\": {},\n  \"mod_root\": {},\n  \"require_no_overflow\": {},\n  \"require_text_fit_reports\": {},\n  \"ready_visual_reports\": {},\n  \"ready_text_fit_reports\": {},\n  \"required_resolutions\": {},\n  \"available_resolutions\": {},\n  \"missing_resolutions\": {},\n  \"required_ui_scales\": {},\n  \"available_ui_scales\": {},\n  \"missing_ui_scales\": {},\n  \"checks\": {{\"visual_report_count_ready\": {}, \"text_report_ready\": {}, \"resolution_matrix_ready\": {}, \"ui_scale_matrix_ready\": {}}},\n  \"reports\": [\n{}\n  ],\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(text_fit_matrix_ready),
        json_bool(text_fit_matrix_ready),
        json_str(&mod_root.display().to_string()),
        json_bool(require_no_overflow),
        json_bool(require_reports),
        ready_visual_reports,
        ready_text_fit_reports,
        json_array(required_resolutions),
        json_array(&available_resolutions_vec),
        json_array(&missing_resolutions),
        json_array(required_scales),
        json_array(&available_scales_vec),
        json_array(&missing_scales),
        json_bool(visual_report_count_ready),
        json_bool(text_report_ready),
        json_bool(resolution_matrix_ready),
        json_bool(scale_matrix_ready),
        entries
            .iter()
            .map(|entry| format!("    {entry}"))
            .collect::<Vec<_>>()
            .join(",\n"),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not accept GUI runtime evidence when any visual text overflows its container.".to_string(),
            "Required resolution/UI-scale coverage must be proven by visual smoke reports, not inferred from design intent.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_text_fit_entry_json(
    kind: &str,
    path: &Path,
    ready: bool,
    status: Option<&str>,
    resolution: Option<&str>,
    ui_scale: Option<&str>,
    text_fit_ok: Option<bool>,
) -> String {
    format!(
        "{{\"kind\": {}, \"path\": {}, \"ready\": {}, \"status\": {}, \"resolution\": {}, \"ui_scale\": {}, \"text_fit_ok\": {}}}",
        json_str(kind),
        json_str(&path.display().to_string()),
        json_bool(ready),
        json_optional_str(status),
        json_optional_str(resolution),
        json_optional_str(ui_scale),
        text_fit_ok.map(json_bool).unwrap_or("null"),
    )
}

pub(super) fn normalize_gui_matrix_token(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace(' ', "")
}

pub(super) fn gui_playability_gate_report_json(
    mod_root: &Path,
    apply_report: &Path,
    error_report: Option<&Path>,
    visual_report: Option<&Path>,
    game_smoke_report: Option<&Path>,
    runtime_evidence_bundle: Option<&Path>,
    text_fit_matrix: Option<&Path>,
    code_passed: bool,
    error_regression_passed: bool,
    visual_passed: bool,
    game_smoke_required: bool,
    game_smoke_passed: bool,
    game_smoke_passed_raw: bool,
    game_smoke_launch_plan_passed: bool,
    runtime_evidence_bundle_required: bool,
    runtime_evidence_bundle_ready: bool,
    text_fit_matrix_required: bool,
    text_fit_matrix_ready: bool,
    playable_ready: bool,
) -> String {
    let status = if playable_ready {
        "playable_ready"
    } else if !code_passed {
        "blocked_code"
    } else if !error_regression_passed {
        "blocked_error_regression"
    } else if text_fit_matrix_required && !text_fit_matrix_ready {
        "blocked_text_fit_matrix"
    } else if runtime_evidence_bundle_required && !runtime_evidence_bundle_ready {
        "blocked_runtime_evidence_bundle"
    } else if game_smoke_required && !game_smoke_passed {
        "blocked_game_smoke"
    } else {
        "blocked_visual_smoke"
    };
    let mut missing = Vec::new();
    if !code_passed {
        missing.push("apply-gui-intent final-check evidence".to_string());
    }
    if error_report.is_none() {
        missing.push("gui-error-regression report".to_string());
    } else if !error_regression_passed {
        missing.push("passing gui-error-regression report".to_string());
    }
    if visual_report.is_none() {
        missing.push("gui-visual-smoke report".to_string());
    } else if !visual_passed {
        missing.push("passing gui-visual-smoke report".to_string());
    }
    if game_smoke_required && game_smoke_report.is_none() {
        missing.push("gui-game-smoke runtime report".to_string());
    } else if game_smoke_required && !game_smoke_passed_raw {
        missing.push("passing gui-game-smoke runtime report".to_string());
    } else if game_smoke_required && !game_smoke_launch_plan_passed {
        missing.push("gui-game-smoke launch-plan evidence".to_string());
    }
    if runtime_evidence_bundle_required && runtime_evidence_bundle.is_none() {
        missing.push("gui-runtime-evidence-bundle report".to_string());
    } else if runtime_evidence_bundle_required && !runtime_evidence_bundle_ready {
        missing.push("passing gui-runtime-evidence-bundle report".to_string());
    }
    if text_fit_matrix_required && text_fit_matrix.is_none() {
        missing.push("gui-runtime-text-fit-matrix report".to_string());
    } else if text_fit_matrix_required && !text_fit_matrix_ready {
        missing.push("passing gui-runtime-text-fit-matrix report".to_string());
    }
    let next_commands = gui_playability_gate_next_commands(
        mod_root,
        apply_report,
        !error_regression_passed,
        !visual_passed,
        game_smoke_required && !game_smoke_passed,
        runtime_evidence_bundle_required && !runtime_evidence_bundle_ready,
        text_fit_matrix_required && !text_fit_matrix_ready,
    );
    let blocking_details = gui_playability_gate_blocking_details_json(
        apply_report,
        error_report,
        visual_report,
        game_smoke_report,
        runtime_evidence_bundle,
        text_fit_matrix,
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
    );
    let objective = [gui_request_acceptance_item_json(
            "code_final_check",
            "Generated GUI code passed apply-gui-intent final checks and strict-code-index.",
            code_passed,
            "apply_report.ok + final_check_ok + strict_validation_ok",
        ),
        gui_request_acceptance_item_json(
            "gui_error_regression",
            "No new GUI-related error.log diagnostics were introduced after write.",
            error_regression_passed,
            "gui-error-regression.ok",
        ),
        gui_request_acceptance_item_json(
            "visual_smoke",
            "In-game GUI smoke evidence proves the window opens, text fits, and key buttons work.",
            visual_passed,
            "gui-visual-smoke.visual_passed",
        ),
        gui_request_acceptance_item_json(
            "no_missing_evidence",
            "Playable acceptance has code, error-log, and visual evidence.",
            missing.is_empty(),
            "missing_evidence",
        ),
        gui_request_acceptance_item_json(
            "game_runtime_smoke",
            "When required, runtime game smoke evidence proves the generated GUI was opened in HOI4 with launch-plan evidence.",
            !game_smoke_required || game_smoke_passed,
            "gui_game_smoke.game_smoke_passed + launch_plan_passed",
        ),
        gui_request_acceptance_item_json(
            "runtime_text_fit_matrix",
            "When required, runtime text-fit matrix proves visible text does not overflow across required resolution/UI-scale evidence.",
            !text_fit_matrix_required || text_fit_matrix_ready,
            "gui_runtime_text_fit_matrix.text_fit_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_bundle",
            "When required, before/after log, screenshot, click, and state evidence are merged into one ready bundle.",
            !runtime_evidence_bundle_required || runtime_evidence_bundle_ready,
            "gui_runtime_evidence_bundle.bundle_ready",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"playable_ready\": {},\n  \"code_passed\": {},\n  \"error_regression_passed\": {},\n  \"visual_passed\": {},\n  \"game_smoke_required\": {},\n  \"game_smoke_passed\": {},\n  \"game_smoke_report_passed\": {},\n  \"game_smoke_launch_plan_passed\": {},\n  \"runtime_evidence_bundle_required\": {},\n  \"runtime_evidence_bundle_ready\": {},\n  \"text_fit_matrix_required\": {},\n  \"text_fit_matrix_ready\": {},\n  \"mod_root\": {},\n  \"apply_report\": {},\n  \"gui_error_regression\": {},\n  \"gui_visual_smoke\": {},\n  \"gui_game_smoke\": {},\n  \"runtime_evidence_bundle\": {},\n  \"runtime_text_fit_matrix\": {},\n  \"missing_evidence\": {},\n  \"blocking_details\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(playable_ready),
        json_bool(playable_ready),
        json_bool(code_passed),
        json_bool(error_regression_passed),
        json_bool(visual_passed),
        json_bool(game_smoke_required),
        json_bool(game_smoke_passed),
        json_bool(game_smoke_passed_raw),
        json_bool(game_smoke_launch_plan_passed),
        json_bool(runtime_evidence_bundle_required),
        json_bool(runtime_evidence_bundle_ready),
        json_bool(text_fit_matrix_required),
        json_bool(text_fit_matrix_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_optional_str(error_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(visual_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            game_smoke_report
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_evidence_bundle
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(text_fit_matrix.map(|path| path.display().to_string()).as_deref()),
        json_array(&missing),
        blocking_details,
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not claim generated GUI is playable unless playable_ready=true.".to_string(),
            "A passing apply report is code acceptance only; visual smoke and error-log regression are separate release gates.".to_string(),
        ]),
    )
}

pub(super) fn gui_playability_gate_blocking_details_json(
    apply_report: &Path,
    error_report: Option<&Path>,
    visual_report: Option<&Path>,
    game_smoke_report: Option<&Path>,
    runtime_evidence_bundle: Option<&Path>,
    text_fit_matrix: Option<&Path>,
    code_passed: bool,
    error_regression_passed: bool,
    visual_passed: bool,
    game_smoke_required: bool,
    game_smoke_passed: bool,
    game_smoke_passed_raw: bool,
    game_smoke_launch_plan_passed: bool,
    runtime_evidence_bundle_required: bool,
    runtime_evidence_bundle_ready: bool,
    text_fit_matrix_required: bool,
    text_fit_matrix_ready: bool,
) -> String {
    let mut items = vec![
        gui_playability_gate_blocking_detail_json(
            "code_final_check",
            apply_report,
            if code_passed { "passed" } else { "blocking" },
            if code_passed {
                "apply-gui-intent final-check passed"
            } else {
                "rerun apply-gui-intent --execute --final-check --require-passed and inspect blockers"
            },
        ),
        gui_playability_gate_optional_blocking_detail_json(
            "gui_error_regression",
            error_report,
            error_regression_passed,
            "run gui-error-regression with baseline and changed files",
        ),
        gui_playability_gate_optional_blocking_detail_json(
            "visual_smoke",
            visual_report,
            visual_passed,
            "run gui-visual-smoke with window, screenshot, resolution, text-fit, and click evidence",
        ),
    ];
    if game_smoke_required || game_smoke_report.is_some() {
        items.push(gui_playability_gate_optional_blocking_detail_json(
            "game_runtime_smoke",
            game_smoke_report,
            game_smoke_passed,
            if game_smoke_passed_raw && !game_smoke_launch_plan_passed {
                "rerun gui-game-smoke-report with --runtime-launch-plan and --require-launch-plan so launch_plan_passed=true"
            } else {
                "provide gui_game_smoke.json with game_smoke_passed=true and launch_plan_passed=true after launching HOI4 and opening the generated GUI"
            },
        ));
    }
    if runtime_evidence_bundle_required || runtime_evidence_bundle.is_some() {
        items.push(gui_playability_gate_optional_blocking_detail_json(
            "runtime_evidence_bundle",
            runtime_evidence_bundle,
            runtime_evidence_bundle_ready,
            "provide gui_runtime_evidence_bundle.json with bundle_ready=true after collecting before/after log, screenshot, click, and state evidence",
        ));
    }
    if text_fit_matrix_required || text_fit_matrix.is_some() {
        items.push(gui_playability_gate_optional_blocking_detail_json(
            "runtime_text_fit_matrix",
            text_fit_matrix,
            text_fit_matrix_ready,
            "provide gui_runtime_text_fit_matrix.json with text_fit_matrix_ready=true after checking required resolution/UI-scale text overflow evidence",
        ));
    }
    format!("[\n{}\n  ]", items.join(",\n"))
}

pub(super) fn gui_playability_gate_blocking_detail_json(
    id: &str,
    report: &Path,
    status: &str,
    required_action: &str,
) -> String {
    format!(
        "    {{\"id\": {}, \"status\": {}, \"report\": {}, \"required_action\": {}}}",
        json_str(id),
        json_str(status),
        json_str(&report.display().to_string()),
        json_str(required_action),
    )
}

pub(super) fn gui_playability_gate_optional_blocking_detail_json(
    id: &str,
    report: Option<&Path>,
    passed: bool,
    required_action: &str,
) -> String {
    let status = if passed {
        "passed"
    } else if report.is_some() {
        "report_failed"
    } else {
        "missing_report"
    };
    format!(
        "    {{\"id\": {}, \"status\": {}, \"report\": {}, \"required_action\": {}}}",
        json_str(id),
        json_str(status),
        json_optional_str(report.map(|path| path.display().to_string()).as_deref()),
        json_str(required_action),
    )
}

pub(super) fn gui_playability_gate_next_commands(
    mod_root: &Path,
    apply_report: &Path,
    needs_error_regression: bool,
    needs_visual_smoke: bool,
    needs_game_smoke: bool,
    needs_runtime_evidence_bundle: bool,
    needs_text_fit_matrix: bool,
) -> Vec<String> {
    let mut commands = Vec::new();
    if needs_error_regression {
        commands.push(format!(
            "hoi4skill gui-error-regression --mod-root {} --input <error.log> --baseline <baseline error report> --require-passed --output .hoi4skill/gui_error_regression.json",
            mod_root.display(),
        ));
    }
    if needs_visual_smoke {
        commands.push(format!(
            "hoi4skill gui-visual-smoke --mod-root {} --game-root <HOI4 root> --apply-report {} --window-name <generated window> --window-opened --screenshot <screenshot.png> --resolution 1920x1080 --ui-scale 1.0 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
            mod_root.display(),
            apply_report.display(),
        ));
    }
    if needs_game_smoke {
        commands.push(format!(
            "hoi4skill gui-playability-gate --mod-root {} --apply-report {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-smoke .hoi4skill/gui_game_smoke.json --require-game-smoke --require-passed --output .hoi4skill/gui_playability_gate.json",
            mod_root.display(),
            apply_report.display(),
        ));
    }
    if needs_runtime_evidence_bundle {
        commands.push(format!(
            "hoi4skill gui-runtime-evidence-bundle --mod-root {} --runtime-session-plan .hoi4skill/gui_runtime_session_plan.json --click-plan .hoi4skill/gui_runtime_click_plan.json --click-probe .hoi4skill/gui_runtime_click_probe.json --state-probe .hoi4skill/gui_runtime_state_probe.json --require-click-plan --require-click-probe --require-state-probe --require-passed --output .hoi4skill/gui_runtime_evidence_bundle.json",
            mod_root.display(),
        ));
    }
    if needs_text_fit_matrix {
        commands.push(format!(
            "hoi4skill gui-runtime-text-fit-matrix --mod-root {} --visual-smoke .hoi4skill/gui_visual_smoke.json --text-fit-report .hoi4skill/gui_text_fit_report.json --require-resolution 1920x1080 --require-ui-scale 1.0 --require-text-fit-report --require-passed --output .hoi4skill/gui_runtime_text_fit_matrix.json",
            mod_root.display(),
        ));
    }
    commands
}

pub(super) fn gui_request_workflow_objective_acceptance_json(
    compiled: &GuiRequestCompiledIntent,
    smoke: &GuiRequestSmokeSummary,
    apply_report: &Path,
    ai_context_contract: &Path,
    related_code_context: &Path,
    mount_catalog: &Path,
    game_smoke_plan: &Path,
    runtime_launch_plan: &Path,
    runtime_open_plan: &Path,
    runtime_runner: &Path,
    runtime_collect_plan: &Path,
    runtime_evidence_contract: &Path,
    style_template_package: &GuiRequestStyleTemplatePackage,
    apply_error: Option<&str>,
    mount_audit: &Path,
    mount_audit_error: Option<&str>,
    ok: bool,
) -> String {
    let apply_text = read_utf8_lossy(apply_report).unwrap_or_default();
    let contract_exists = ai_context_contract.exists();
    let related_exists = related_code_context.exists();
    let mount_catalog_exists = mount_catalog.is_file()
        && read_utf8_lossy(mount_catalog).ok().is_some_and(|text| {
            status_json_string_field(&text, "schema").as_deref()
                == Some("hoi4skill.gui_mount_catalog.v1")
        });
    let game_smoke_plan_exists = game_smoke_plan.is_file();
    let runtime_launch_plan_exists = runtime_launch_plan.is_file();
    let runtime_open_plan_exists = runtime_open_plan.is_file();
    let runtime_runner_exists = runtime_runner.is_file();
    let runtime_collect_plan_exists = runtime_collect_plan.is_file();
    let runtime_evidence_contract_exists = runtime_evidence_contract.is_file();
    let mount_audit_text = read_utf8_lossy(mount_audit).unwrap_or_default();
    let mount_audit_ok = mount_audit.is_file()
        && status_json_string_field(&mount_audit_text, "schema").as_deref()
            == Some("hoi4skill.gui_mount_audit.v1")
        && status_json_bool_field_has_value(&mount_audit_text, "ok", true)
        && mount_audit_error.is_none();
    let style_package_ready =
        gui_request_style_template_package_ready(&style_template_package.manifest);
    let style_reuse_ok = ok
        && (apply_text.contains("\"style_source\": \"style_mod_auto_learned\"")
            || apply_text.contains("\"style_source\": \"style_template_file\""))
        && status_json_array_has_items(&apply_text, "style_evidence");
    let resource_resolution_ok = compiled
        .resource_resolution
        .iter()
        .all(|item| item.status != "blocking");
    let action_intent_ok = matches!(
        compiled.action_intent.status.as_str(),
        "safe_shell_only" | "verified_scripted_effect"
    );
    let asset_pipeline_ok = compiled.asset_pipeline.status == "no_missing_assets"
        || compiled.asset_pipeline.status == "questions_and_todo_ready";
    let component_template_plan_ok = compiled.component_template_plan.requested.is_empty()
        || !compiled.component_template_plan.selected.is_empty()
        || compiled.component_template_plan.available.is_empty();
    let output_audit_ok = smoke.output_audit_ok == Some(true);
    let output_plan_audit_ready = smoke.output_plan_audit_ready == Some(true);
    let final_check_ok = smoke.final_check_ok == Some(true);
    let text_alignment_ok =
        status_json_bool_field_has_value(&apply_text, "text_alignment_ok", true);
    let strict_code_index_ok =
        status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let final_write_ok = ok
        && smoke.apply_status.as_deref() == Some("applied")
        && smoke.apply_final_code_safety_status.as_deref() == Some("written_after_final_check");
    let no_guessed_code_saved = if ok {
        final_write_ok && output_audit_ok && final_check_ok && strict_code_index_ok
    } else {
        smoke.changed_files.is_empty() && apply_error.is_some()
            || (!compiled.ok && smoke.changed_files.is_empty())
    };
    let blocking_report_ok = ok
        || (!compiled.blockers.is_empty() || apply_error.is_some())
            && contract_exists
            && related_exists
            && compiled
                .recommended_game_code
                .iter()
                .all(|candidate| candidate.status != "candidate_unverified_not_written");
    let items = vec![
        gui_request_acceptance_item_json(
            "structured_intent",
            "Natural-language GUI request produced hoi4skill.gui_intent.v1 fields.",
            compiled.ok,
            if compiled.ok {
                "intent_path"
            } else {
                "intent blocked before write"
            },
        ),
        gui_request_acceptance_item_json(
            "style_reuse",
            "Parent/target mod GUI style evidence was learned and used before final write.",
            style_reuse_ok,
            "apply_report.style_source + style_evidence",
        ),
        gui_request_acceptance_item_json(
            "style_template_package",
            "Workflow wrote a reusable parent-mod GUI style package for future GUI requests.",
            style_package_ready,
            "gui_style_template_package.json + style_tokens/control_examples/mount_examples/resource_index",
        ),
        gui_request_acceptance_item_json(
            "component_template_plan",
            "Requested GUI component layouts reuse parent-mod component templates when available.",
            component_template_plan_ok,
            "component_template_plan.requested + selected + missing",
        ),
        gui_request_acceptance_item_json(
            "resource_resolution",
            "All requested sprites, tags, mount points, and action helpers resolved or blocked.",
            resource_resolution_ok,
            "resource_resolution has no blocking items",
        ),
        gui_request_acceptance_item_json(
            "action_intent",
            "GUI button behavior is either safe shell behavior or an indexed scripted_effect helper.",
            action_intent_ok,
            "action_intent.status",
        ),
        gui_request_acceptance_item_json(
            "asset_pipeline",
            "Missing GUI assets produce asset_questions and asset_todo instead of guessed GFX code.",
            asset_pipeline_ok,
            "asset_pipeline.status + asset_questions + asset_todo",
        ),
        gui_request_acceptance_item_json(
            "text_alignment",
            "Visible GUI text was checked against the original user request.",
            text_alignment_ok,
            "final_check.text_alignment_ok",
        ),
        gui_request_acceptance_item_json(
            "strict_code_index",
            "Final generated GUI files passed strict-code-index validation.",
            strict_code_index_ok,
            "final_check.strict_validation_ok",
        ),
        gui_request_acceptance_item_json(
            "gui_output_audit",
            "Generated GUI/scripted_gui/localisation files passed output audit.",
            output_audit_ok,
            "apply_report.output_audit_ok",
        ),
        gui_request_acceptance_item_json(
            "gui_output_plan_audit",
            "Generated GUI output matches the structured intent/open-plan expectations for window, button, scripted_effect, and open flag.",
            output_plan_audit_ready,
            "apply_report.output_plan_audit_ready + output_audit.plan_audit_ready",
        ),
        gui_request_acceptance_item_json(
            "gui_mount_audit",
            "Generated scripted_gui mounts, window bindings, and parent/decision/map mount evidence passed audit.",
            mount_audit_ok,
            "gui_mount_audit.json",
        ),
        gui_request_acceptance_item_json(
            "final_write",
            "Workflow wrote GUI files only after final checks passed.",
            final_write_ok && mount_audit_ok,
            "smoke_summary.apply_status + changed_files + gui_mount_audit",
        ),
        gui_request_acceptance_item_json(
            "ai_context_contract",
            "Workflow wrote an AI context contract and related code context sidecar.",
            contract_exists && related_exists,
            "gui_ai_context_contract.json + gui_related_code_context.json",
        ),
        gui_request_acceptance_item_json(
            "gui_mount_catalog",
            "Workflow wrote a mount catalog with parent_window_token, decision_category, and map_window candidates.",
            mount_catalog_exists,
            "gui_mount_catalog.json",
        ),
        gui_request_acceptance_item_json(
            "game_smoke_plan",
            "Workflow wrote a runtime game-smoke plan before playable acceptance can be claimed.",
            game_smoke_plan_exists,
            "gui_game_smoke_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "Workflow wrote a HOI4 runtime launch precondition plan before game smoke can be accepted.",
            runtime_launch_plan_exists,
            "gui_runtime_launch_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "Workflow wrote an in-game open-path plan so runtime testing must name country, window, trigger, and expected token.",
            runtime_open_plan_exists,
            "gui_runtime_open_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_runner",
            "Workflow wrote a dry-run runtime runner report so launch execution cannot be confused with visual acceptance.",
            runtime_runner_exists,
            "gui_runtime_runner.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_collect_plan",
            "Workflow wrote a post-run evidence collection plan that aggregates error, visual, game, contract, and playability reports.",
            runtime_collect_plan_exists,
            "gui_runtime_evidence_collect_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_contract",
            "Workflow wrote a runtime evidence contract so AI cannot confuse code acceptance with playable acceptance.",
            runtime_evidence_contract_exists,
            "gui_runtime_evidence_contract.json",
        ),
        gui_request_acceptance_item_json(
            "no_guessed_code_saved",
            "Blocked workflows saved no guessed final GUI code; successful writes passed final gates.",
            no_guessed_code_saved,
            "changed_files empty when blocked, or final gates passed when applied",
        ),
        gui_request_acceptance_item_json(
            "blocking_report",
            "Unknown or unsafe requests report questions/evidence instead of final code.",
            blocking_report_ok,
            "blockers/questions/recommended_game_code/sidecars",
        ),
    ];
    format!("[\n{}\n  ]", items.join(",\n"))
}

pub(super) fn gui_request_acceptance_item_json(
    id: &str,
    requirement: &str,
    ok: bool,
    evidence: &str,
) -> String {
    format!(
        "    {{\"id\": {}, \"requirement\": {}, \"ok\": {}, \"evidence\": {}}}",
        json_str(id),
        json_str(requirement),
        json_bool(ok),
        json_str(evidence),
    )
}

pub(super) fn gui_request_apply_blocked_recommended_game_code_json(
    apply_report: &Path,
    related_code_context: &Path,
    apply_error: Option<&str>,
) -> String {
    let blockers = gui_request_apply_report_blockers(apply_report);
    let blockers_text = if blockers.is_empty() {
        apply_error
            .unwrap_or("apply-gui-intent did not pass")
            .to_string()
    } else {
        blockers.join(", ")
    };
    let candidate = GuiRequestGameCodeCandidate {
        role: "apply_gui_evidence_required".to_string(),
        relative_path: ".hoi4skill/apply_gui_evidence_required.md".to_string(),
        status: "blocked_no_clausewitz_candidate".to_string(),
        reason: "apply_or_final_check_blockers_prevent_top_level_gui_code_candidates".to_string(),
        code: format!(
            "No final Clausewitz GUI code is recommended while apply-gui-intent/final-check blockers are unresolved: `{blockers_text}`. Inspect `{}` and `{}` for exact blockers, indexed candidates, source snippets, and user questions. Repair the GUI intent or provide indexed evidence, then rerun gui-request-workflow; do not use earlier generic scripted_gui/interface/localisation candidates as final code.",
            apply_report.display(),
            related_code_context.display(),
        ),
    };
    gui_request_game_code_candidate_json(&candidate)
}

pub(super) fn gui_request_mount_blocked_recommended_game_code_json(
    mount_audit: &Path,
    mount_audit_error: Option<&str>,
) -> String {
    let audit_text = read_utf8_lossy(mount_audit).unwrap_or_default();
    let blockers = status_json_string_array_values(&audit_text, "blockers");
    let blockers_text = if blockers.is_empty() {
        mount_audit_error
            .unwrap_or("gui-mount-audit did not pass")
            .to_string()
    } else {
        blockers.join(", ")
    };
    let candidate = GuiRequestGameCodeCandidate {
        role: "gui_mount_evidence_required".to_string(),
        relative_path: ".hoi4skill/gui_mount_evidence_required.md".to_string(),
        status: "blocked_no_clausewitz_candidate".to_string(),
        reason: "gui_mount_audit_blockers_prevent_top_level_gui_code_candidates".to_string(),
        code: format!(
            "No final Clausewitz GUI code is recommended while gui-mount-audit blockers are unresolved: `{blockers_text}`. Inspect `{}` for exact missing window bindings, parent_window_token candidates, decision mounts, or map-window evidence. Repair the GUI intent or choose indexed parent/game code, then rerun gui-request-workflow.",
            mount_audit.display(),
        ),
    };
    gui_request_game_code_candidate_json(&candidate)
}

pub(super) fn gui_request_final_code_safety_status(
    compiled: &GuiRequestCompiledIntent,
    ok: bool,
) -> &'static str {
    if ok {
        "applied_after_final_check"
    } else if compiled
        .recommended_game_code
        .iter()
        .any(|candidate| candidate.status == "blocked_no_clausewitz_candidate")
    {
        "blocked_no_clausewitz_candidate"
    } else {
        "candidate_only_requires_apply_gui_intent_final_check"
    }
}

pub(super) fn gui_request_asset_todo_json(values: &[GuiRequestAssetTodo]) -> String {
    let entries = values
        .iter()
        .map(|item| {
            format!(
                "    {{\"sprite\": {}, \"suggested_texturefile\": {}, \"suggested_gfx_file\": {}, \"dimensions\": {}, \"transparent_background\": {}, \"required_action\": {}, \"register_command\": {}}}",
                json_str(&item.sprite),
                json_str(&item.suggested_texturefile),
                json_str(&item.suggested_gfx_file),
                json_str(&item.dimensions),
                json_bool(item.transparent_background),
                json_str(&item.required_action),
                json_str(&gui_request_asset_register_command(item)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn gui_request_asset_register_command(item: &GuiRequestAssetTodo) -> String {
    let dimensions = if item.dimensions.contains("123x34") {
        "123x34"
    } else {
        "<verified WxH>"
    };
    format!(
        "hoi4skill register-gui-asset --mod-root \"<target mod>\" --sprite {} --texturefile {} --dimensions {} --gfx-file {} --approve-new-asset --execute --require-passed",
        item.sprite,
        item.suggested_texturefile,
        dimensions,
        item.suggested_gfx_file,
    )
}

pub(super) fn gui_request_resource_resolution_json(
    values: &[GuiRequestResourceResolution],
) -> String {
    let entries = values
        .iter()
        .map(|item| {
            format!(
                "    {{\"kind\": {}, \"query\": {}, \"status\": {}, \"evidence\": {}, \"question\": {}}}",
                json_str(&item.kind),
                json_str(&item.query),
                json_str(&item.status),
                json_array(&item.evidence),
                json_optional_str(item.question.as_deref()),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn gui_request_requested_control_support_json(
    values: &[GuiRequestControlSupport],
) -> String {
    let entries = values
        .iter()
        .map(|item| {
            format!(
                "    {{\"intent_type\": {}, \"clausewitz_type\": {}, \"requested_evidence\": {}, \"writer_supported\": {}, \"requires_style_control_evidence\": {}, \"style_evidence_count\": {}, \"style_evidence\": {}, \"status\": {}, \"blocker\": {}, \"repair_rule\": {}}}",
                json_str(&item.intent_type),
                json_str(&item.clausewitz_type),
                json_str(&item.requested_evidence),
                json_bool(item.writer_supported),
                json_bool(item.requires_style_control_evidence),
                item.style_evidence.len(),
                json_array(&item.style_evidence),
                json_str(&item.status),
                json_optional_str(item.blocker.as_deref()),
                json_str(&item.repair_rule),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn gui_requested_control_support_summary_json(workflow_text: &str) -> String {
    let body = status_json_top_level_array_body(workflow_text, "requested_control_support")
        .unwrap_or_default();
    let intent_types = status_json_string_field_values(&body, "intent_type");
    let statuses = status_json_string_field_values(&body, "status");
    let blockers = status_json_string_field_values(&body, "blocker")
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .collect::<Vec<_>>();
    let blocking_count = gui_requested_control_support_blocking_count(&body);
    let ready = blocking_count == 0;
    format!(
        "{{\"ready\": {}, \"requested_count\": {}, \"blocking_count\": {}, \"requested_controls\": {}, \"statuses\": {}, \"blockers\": {}}}",
        json_bool(ready),
        intent_types.len(),
        blocking_count,
        json_array(&intent_types),
        json_array(&statuses),
        json_array(&blockers),
    )
}

pub(super) fn gui_requested_control_support_blocking_count(body: &str) -> usize {
    status_json_string_field_values(body, "status")
        .into_iter()
        .filter(|status| {
            matches!(
                status.as_str(),
                "blocking_missing_style_control_evidence" | "blocking_writer_missing"
            )
        })
        .count()
}

pub(super) fn gui_request_game_code_candidate_json(
    candidate: &GuiRequestGameCodeCandidate,
) -> String {
    format!(
        "    {{\"role\": {}, \"relative_path\": {}, \"status\": {}, \"written_to_mod\": false, \"must_rerun_final_check\": true, \"reason\": {}, \"code\": {}}}",
        json_str(&candidate.role),
        json_str(&candidate.relative_path),
        json_str(&candidate.status),
        json_str(&candidate.reason),
        json_str(&candidate.code),
    )
}

pub(super) fn gui_control_support_matrix_json() -> String {
    let entries = [
        (
            "button",
            "buttonType",
            true,
            false,
            "clickable_scripted_gui_effect",
        ),
        (
            "text",
            "instantTextBoxType",
            true,
            false,
            "static_localised_text",
        ),
        ("icon", "iconType", true, false, "indexed_sprite_required"),
        (
            "progressbar",
            "progressbarType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "checkbox",
            "checkboxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "listbox",
            "listboxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "scrollbar",
            "scrollbarType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "editbox",
            "editBoxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "gridbox",
            "gridBoxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "dropdown",
            "dropDownBoxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "overlapping",
            "overlappingElementsBoxType",
            true,
            true,
            "same_control_style_evidence_required",
        ),
        (
            "slider",
            "sliderType",
            false,
            true,
            "writer_missing_do_not_fallback_to_button",
        ),
    ]
    .iter()
    .map(|(intent_type, clausewitz_type, writer_supported, requires_style_evidence, rule)| {
        format!(
            "    {{\"intent_type\": {}, \"clausewitz_type\": {}, \"writer_supported\": {}, \"requires_style_control_evidence\": {}, \"rule\": {}}}",
            json_str(intent_type),
            json_str(clausewitz_type),
            json_bool(*writer_supported),
            json_bool(*requires_style_evidence),
            json_str(rule),
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    format!("[\n{}\n  ]", entries)
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiStyleRuntimeTemplate {
    pub(super) fonts: Vec<String>,
    pub(super) sprites: Vec<String>,
    pub(super) button_sprites: Vec<String>,
    pub(super) close_sprites: Vec<String>,
    pub(super) panel_sprites: Vec<String>,
    pub(super) tab_sprites: Vec<String>,
    pub(super) map_sprites: Vec<String>,
    pub(super) parent_window_tokens: Vec<String>,
    pub(super) structure_signatures: Vec<String>,
    pub(super) component_templates: Vec<String>,
    pub(super) style_evidence: Vec<String>,
    pub(super) style_token_evidence: Vec<String>,
    pub(super) control_type_evidence: Vec<String>,
    pub(super) strict_sprite_index: bool,
    pub(super) indexed_sprites: BTreeSet<String>,
}

impl GuiStyleRuntimeTemplate {
    pub(super) fn from_tokens(tokens: GuiStyleTemplateTokens) -> Self {
        Self {
            fonts: tokens.fonts,
            sprites: tokens.sprites,
            button_sprites: tokens.button_sprites,
            close_sprites: tokens.close_sprites,
            panel_sprites: tokens.panel_sprites,
            tab_sprites: tokens.tab_sprites,
            map_sprites: tokens.map_sprites,
            parent_window_tokens: tokens.parent_window_tokens,
            structure_signatures: tokens.structure_signatures,
            component_templates: tokens.component_templates,
            style_evidence: Vec::new(),
            style_token_evidence: tokens.style_token_evidence,
            control_type_evidence: tokens.control_type_evidence,
            strict_sprite_index: false,
            indexed_sprites: BTreeSet::new(),
        }
    }

    pub(super) fn filtered_to_indexed_sprites(&self, code_index: &GameIndex) -> Self {
        let mut filtered = self.clone();
        filtered.button_sprites =
            filter_indexed_gui_style_sprites(&filtered.button_sprites, code_index);
        filtered.close_sprites =
            filter_indexed_gui_style_sprites(&filtered.close_sprites, code_index);
        filtered.panel_sprites =
            filter_indexed_gui_style_sprites(&filtered.panel_sprites, code_index);
        filtered.tab_sprites = filter_indexed_gui_style_sprites(&filtered.tab_sprites, code_index);
        filtered.map_sprites = filter_indexed_gui_style_sprites(&filtered.map_sprites, code_index);
        filtered.strict_sprite_index = true;
        filtered.indexed_sprites = code_index.sprites.clone();
        filtered
    }

    pub(super) fn preferred_font(&self, candidates: &[&str], fallback: &str) -> String {
        for candidate in candidates {
            if self.fonts.iter().any(|font| font == candidate) {
                return (*candidate).to_string();
            }
        }
        self.fonts
            .first()
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub(super) fn preferred_button_sprite(&self, candidates: &[&str], fallback: &str) -> String {
        for candidate in candidates {
            if self.button_sprites.iter().any(|sprite| sprite == candidate) {
                return (*candidate).to_string();
            }
        }
        if let Some(sprite) = self.button_sprites.first() {
            return sprite.clone();
        }
        for candidate in candidates {
            if self.sprites.iter().any(|sprite| sprite == candidate)
                && (!self.strict_sprite_index || self.indexed_sprites.contains(*candidate))
            {
                return (*candidate).to_string();
            }
        }
        if self.strict_sprite_index {
            if self.indexed_sprites.contains(fallback) {
                return fallback.to_string();
            }
            return self
                .sprites
                .first()
                .cloned()
                .unwrap_or_else(|| fallback.to_string());
        }
        self.sprites
            .first()
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub(super) fn preferred_close_sprite(&self, candidates: &[&str], fallback: &str) -> String {
        for candidate in candidates {
            if self.close_sprites.iter().any(|sprite| sprite == candidate) {
                return (*candidate).to_string();
            }
        }
        self.close_sprites
            .first()
            .cloned()
            .unwrap_or_else(|| fallback.to_string())
    }

    pub(super) fn preferred_parent_window_token(&self, fallback: Option<&str>) -> Option<String> {
        fallback
            .filter(|value| !gui_intent_value_missing(Some(value)))
            .map(str::to_string)
            .or_else(|| {
                self.parent_window_tokens
                    .iter()
                    .find(|token| token.as_str() == "top_bar")
                    .cloned()
            })
            .or_else(|| {
                self.parent_window_tokens
                    .iter()
                    .find(|token| token.as_str() == "politics_tab")
                    .cloned()
            })
            .or_else(|| self.parent_window_tokens.first().cloned())
    }
}

pub(super) fn filter_indexed_gui_style_sprites(
    values: &[String],
    code_index: &GameIndex,
) -> Vec<String> {
    values
        .iter()
        .filter(|sprite| code_index.sprites.contains(*sprite))
        .cloned()
        .collect()
}

pub(super) fn load_gui_style_runtime_template(
    path: Option<&str>,
) -> Result<Option<GuiStyleRuntimeTemplate>, String> {
    let Some(path) = path else {
        return Ok(None);
    };
    let template_path = normalize_path(path)?;
    let text = read_utf8_lossy(&template_path)?;
    let mut style_evidence = parse_json_string_array_field(&text, "style_evidence")
        .into_iter()
        .collect::<Vec<_>>();
    if style_evidence.is_empty() {
        style_evidence.push(format!("style_template_file:{}", template_path.display()));
    }
    let style_token_evidence = parse_json_string_array_field(&text, "style_token_evidence")
        .into_iter()
        .collect::<Vec<_>>();
    let control_type_evidence = parse_json_string_array_field(&text, "control_type_evidence")
        .into_iter()
        .collect::<Vec<_>>();
    Ok(Some(GuiStyleRuntimeTemplate {
        fonts: parse_json_string_array_field(&text, "fonts")
            .into_iter()
            .collect(),
        sprites: parse_json_string_array_field(&text, "sprites")
            .into_iter()
            .collect(),
        button_sprites: parse_json_string_array_field(&text, "button_sprites")
            .into_iter()
            .collect(),
        close_sprites: parse_json_string_array_field(&text, "close_sprites")
            .into_iter()
            .collect(),
        panel_sprites: parse_json_string_array_field(&text, "panel_sprites")
            .into_iter()
            .collect(),
        tab_sprites: parse_json_string_array_field(&text, "tab_sprites")
            .into_iter()
            .collect(),
        map_sprites: parse_json_string_array_field(&text, "map_sprites")
            .into_iter()
            .collect(),
        parent_window_tokens: parse_json_string_array_field(&text, "parent_window_tokens")
            .into_iter()
            .collect(),
        structure_signatures: parse_json_string_array_field(&text, "structure_signatures")
            .into_iter()
            .collect(),
        component_templates: parse_json_string_array_field(&text, "component_templates")
            .into_iter()
            .collect(),
        style_evidence,
        style_token_evidence,
        control_type_evidence,
        strict_sprite_index: false,
        indexed_sprites: BTreeSet::new(),
    }))
}

pub(super) fn load_or_learn_gui_style_runtime_template(
    path: Option<&str>,
    reports: &[LargeModGuiPatternProfile],
) -> Result<Option<GuiStyleRuntimeTemplate>, String> {
    if let Some(template) = load_gui_style_runtime_template(path)? {
        return Ok(Some(template));
    }
    if reports.is_empty() {
        return Ok(None);
    }
    let tokens = collect_gui_style_template_tokens(reports)?;
    if tokens.fonts.is_empty()
        && tokens.sprites.is_empty()
        && tokens.button_sprites.is_empty()
        && tokens.close_sprites.is_empty()
        && tokens.panel_sprites.is_empty()
        && tokens.tab_sprites.is_empty()
        && tokens.map_sprites.is_empty()
        && tokens.parent_window_tokens.is_empty()
    {
        return Ok(None);
    }
    let mut template = GuiStyleRuntimeTemplate::from_tokens(tokens);
    template.style_evidence = gui_style_runtime_evidence_from_reports(reports);
    Ok(Some(template))
}

pub(super) fn gui_style_runtime_evidence_from_reports(
    reports: &[LargeModGuiPatternProfile],
) -> Vec<String> {
    let mut evidence = Vec::new();
    for report in reports {
        for path in &report.scripted_gui_files {
            push_capped_unique(
                &mut evidence,
                format!("scripted_gui_file:{}:{}", report.mod_root.display(), path),
                80,
            );
        }
        for path in &report.interface_gui_files {
            push_capped_unique(
                &mut evidence,
                format!("interface_gui_file:{}:{}", report.mod_root.display(), path),
                80,
            );
        }
        for path in &report.scripted_effect_files {
            push_capped_unique(
                &mut evidence,
                format!(
                    "scripted_effect_file:{}:{}",
                    report.mod_root.display(),
                    path
                ),
                80,
            );
        }
        for entry in report.scripted_guis.iter().take(20) {
            push_capped_unique(
                &mut evidence,
                format!(
                    "scripted_gui_entry:{}:{}:{}:line{}",
                    entry.id,
                    report.mod_root.display(),
                    entry.path,
                    entry.line
                ),
                80,
            );
        }
    }
    evidence
}

pub(super) fn gui_style_runtime_source(
    map: &ArgMap,
    path: Option<&str>,
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    if path.is_some() {
        return "style_template_file".to_string();
    }
    if template.is_some() {
        if !repeated_values(map, "style-mod").is_empty() {
            return "style_mod_auto_learned".to_string();
        }
        return "mod_root_auto_learned".to_string();
    }
    "writer_defaults".to_string()
}

#[derive(Clone, Debug)]
pub(super) struct GuiFinalCheckReport {
    pub(super) ok: bool,
    pub(super) required: bool,
    pub(super) reports_dir: PathBuf,
    pub(super) game_root: Option<PathBuf>,
    pub(super) changed_files: Vec<String>,
    pub(super) gui_output_ok: bool,
    pub(super) gfx_audit_ok: bool,
    pub(super) text_alignment_ok: bool,
    pub(super) text_source: PathBuf,
    pub(super) expected_visible_texts: Vec<String>,
    pub(super) text_alignment_missing_count: i64,
    pub(super) strict_validation_ok: bool,
    pub(super) error_log_ok: bool,
    pub(super) error_log_gui_diagnostic_count: usize,
    pub(super) error_log_gui_diagnostics: Vec<String>,
    pub(super) blockers: Vec<String>,
    pub(super) artifacts: Vec<String>,
}

pub(super) fn run_apply_gui_intent_final_checks(
    map: &ArgMap,
    mod_root: &Path,
    input: &Path,
    intent: &GuiIntentFields,
    plan: &GuiIntentWritePlan,
    output_audit: Option<&GuiOutputAudit>,
    execute: bool,
    write_error: Option<&str>,
    extra_mod_paths: &[PathBuf],
) -> Result<Option<GuiFinalCheckReport>, String> {
    if !map.flags.contains("final-check") {
        return Ok(None);
    }
    let changed_files = plan
        .files
        .iter()
        .map(|file| file.relative_path.clone())
        .collect::<Vec<_>>();
    let reports_dir = apply_gui_intent_final_check_reports_dir(map, mod_root, intent)?;
    fs::create_dir_all(&reports_dir)
        .map_err(|e| format!("create {}: {e}", reports_dir.display()))?;
    let mut blockers = Vec::new();
    let mut artifacts = Vec::new();
    let gui_output_ok = output_audit.is_some_and(|audit| audit.ok);
    if !execute {
        blockers.push("final_check_requires_execute".to_string());
    }
    if let Some(error) = write_error {
        blockers.push(format!("write_failed_before_final_check:{error}"));
    }
    if !gui_output_ok {
        blockers.push("gui_output_audit_failed_or_missing".to_string());
    }

    let gfx_report = reports_dir.join("gfx_audit.json");
    let gfx_audit_ok = if execute && write_error.is_none() {
        let mut args = vec![
            mod_root.display().to_string(),
            "--changed-only".to_string(),
            "--output".to_string(),
            gfx_report.display().to_string(),
        ];
        for changed in &changed_files {
            args.push("--changed".to_string());
            args.push(changed.clone());
        }
        let result = cmd_gfx_audit(&args);
        artifacts.push(gfx_report.display().to_string());
        if let Err(error) = &result {
            blockers.push(format!("gfx_audit_command_failed:{error}"));
        }
        result.is_ok()
    } else {
        false
    };

    let text_report = reports_dir.join("text_alignment.json");
    let expected_texts = gui_intent_expected_visible_texts(intent);
    let text_source = value(map, "text-source")
        .or_else(|| value(map, "source-file"))
        .or_else(|| value(map, "user-text-source"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| input.to_path_buf());
    let mut text_alignment_missing_count = 0;
    let text_alignment_ok = if execute && write_error.is_none() {
        let mut args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--input".to_string(),
            text_source.display().to_string(),
            "--output".to_string(),
            text_report.display().to_string(),
        ];
        for text in expected_texts {
            args.push("--expect-text".to_string());
            args.push(text);
        }
        let result = cmd_check_text_alignment(&args);
        artifacts.push(text_report.display().to_string());
        if let Err(error) = &result {
            blockers.push(format!("text_alignment_failed:{error}"));
        }
        if let Ok(text) = read_utf8_lossy(&text_report) {
            text_alignment_missing_count =
                status_json_i64_field(&text, "missing_count").unwrap_or(0);
            if text_alignment_missing_count > 0 {
                blockers.push(format!(
                    "text_alignment_missing_user_visible_text:{text_alignment_missing_count}"
                ));
            }
        }
        result.is_ok()
    } else {
        false
    };

    let game_root = value(map, "game-root")
        .or_else(|| value(map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let validation_report = reports_dir.join("validation_strict_code_index.json");
    let strict_validation_ok = if execute && write_error.is_none() {
        if let Some(game_root) = game_root.as_ref() {
            if !game_root.is_dir() {
                blockers.push(format!("game_root_does_not_exist:{}", game_root.display()));
                false
            } else {
                let mut args = vec![
                    mod_root.display().to_string(),
                    "--game-root".to_string(),
                    game_root.display().to_string(),
                    "--strict-code-index".to_string(),
                    "--changed-only".to_string(),
                    "--output".to_string(),
                    validation_report.display().to_string(),
                ];
                let mut dependency_roots = extra_mod_paths.to_vec();
                dependency_roots.extend(
                    repeated_values(map, "style-mod")
                        .into_iter()
                        .map(normalize_path)
                        .collect::<Result<Vec<_>, _>>()?,
                );
                dependency_roots.sort();
                dependency_roots.dedup();
                for style_mod in dependency_roots {
                    if style_mod != mod_root && style_mod != *game_root {
                        args.push("--mod-path".to_string());
                        args.push(style_mod.display().to_string());
                    }
                }
                for changed in &changed_files {
                    args.push("--changed".to_string());
                    args.push(changed.clone());
                }
                let result = if map.flags.contains("full-validate-final-check") {
                    run_validate_with_optional_timeout(map, &args)
                } else {
                    run_gui_final_strict_validation_report(
                        map,
                        mod_root,
                        game_root,
                        &changed_files,
                        output_audit,
                        extra_mod_paths,
                        &validation_report,
                    )
                };
                artifacts.push(validation_report.display().to_string());
                if let Err(error) = &result {
                    blockers.push(format!("strict_code_index_validation_failed:{error}"));
                }
                result.is_ok()
            }
        } else {
            blockers.push("final_check_requires_game_root_for_strict_code_index".to_string());
            false
        }
    } else {
        false
    };
    let error_log_report = reports_dir.join("error_log_report.json");
    let mut error_log_gui_diagnostics = Vec::new();
    let error_log_ok = if execute && write_error.is_none() {
        if let Some(error_log) = value(map, "error-log").or_else(|| value(map, "error-log-input")) {
            let error_log = normalize_path(error_log)?;
            let mut args = vec![
                "--input".to_string(),
                error_log.display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--changed-only".to_string(),
                "--output".to_string(),
                error_log_report.display().to_string(),
            ];
            if let Some(baseline) = value(map, "error-log-baseline") {
                args.push("--baseline".to_string());
                args.push(baseline.to_string());
            }
            for changed in &changed_files {
                args.push("--changed".to_string());
                args.push(changed.clone());
            }
            let result = cmd_analyze_error_log(&args);
            artifacts.push(error_log_report.display().to_string());
            if let Err(error) = &result {
                blockers.push(format!("error_log_analysis_failed:{error}"));
                false
            } else {
                let text = read_utf8_lossy(&error_log_report)?;
                let effective = status_json_i64_field(&text, "diagnostics_effective").unwrap_or(0);
                error_log_gui_diagnostics = gui_error_log_diagnostic_summaries(&text);
                if !error_log_gui_diagnostics.is_empty() {
                    blockers.push(format!(
                        "error_log_gui_diagnostics_effective:{}",
                        error_log_gui_diagnostics.len()
                    ));
                }
                if effective == 0 {
                    true
                } else {
                    blockers.push(format!("error_log_diagnostics_effective:{effective}"));
                    false
                }
            }
        } else {
            true
        }
    } else {
        value(map, "error-log")
            .or_else(|| value(map, "error-log-input"))
            .is_none()
    };
    let ok = blockers.is_empty()
        && gui_output_ok
        && text_alignment_ok
        && strict_validation_ok
        && error_log_ok;
    Ok(Some(GuiFinalCheckReport {
        ok,
        required: true,
        reports_dir,
        game_root,
        changed_files,
        gui_output_ok,
        gfx_audit_ok,
        text_alignment_ok,
        text_source,
        expected_visible_texts: gui_intent_expected_visible_texts(intent),
        text_alignment_missing_count,
        strict_validation_ok,
        error_log_ok,
        error_log_gui_diagnostic_count: error_log_gui_diagnostics.len(),
        error_log_gui_diagnostics,
        blockers,
        artifacts,
    }))
}

pub(super) fn run_gui_final_strict_validation_report(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    changed_files: &[String],
    output_audit: Option<&GuiOutputAudit>,
    extra_mod_paths: &[PathBuf],
    output: &Path,
) -> Result<(), String> {
    let mut dependency_roots = extra_mod_paths.to_vec();
    dependency_roots.extend(
        repeated_values(map, "style-mod")
            .into_iter()
            .map(normalize_path)
            .collect::<Result<Vec<_>, _>>()?,
    );
    dependency_roots.sort();
    dependency_roots.dedup();
    let code_index_roots = gui_request_workflow_code_index_roots(mod_root, &dependency_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(game_root, &code_index_roots)?;
    let mut reporter = Reporter::default();
    let options = ValidationOptions {
        strict_code_index: true,
    };
    if changed_files.is_empty() {
        reporter
            .error("GUI final strict validation requires at least one changed file".to_string());
    }
    for changed in changed_files {
        let path = mod_root.join(slash_path_to_native(changed));
        let ext = path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !path.is_file() {
            reporter.error(format!(
                "{}: changed GUI final-check file does not exist",
                path.display()
            ));
            continue;
        }
        let text = read_utf8_lossy(&path)?;
        if matches!(ext.as_str(), "txt" | "mod" | "gfx" | "gui" | "asset") {
            check_braces(&path, &text, &mut reporter);
            check_script_semantics_with_options(
                &path,
                &text,
                Some(&code_index),
                options,
                &mut reporter,
            );
            check_unresolved_generation_markers(&path, &text, options, &mut reporter);
        } else if matches!(ext.as_str(), "yml" | "yaml") {
            check_localisation(&path, &mut reporter);
            check_localisation_tokens(&path, &text, &mut reporter);
            check_indexed_localisation_tokens(
                &path,
                &text,
                Some(&code_index),
                options,
                &mut reporter,
            );
        } else {
            reporter.warn(format!(
                "{}: changed GUI final-check file has unclassified extension `{ext}`",
                path.display()
            ));
        }
    }
    match output_audit {
        Some(audit) => {
            if !audit.strict_code_index {
                reporter.error(
                    "GUI output audit did not run with strict code index; final GUI write is blocked"
                        .to_string(),
                );
            }
            for blocker in &audit.blockers {
                reporter.error(format!("gui_output_audit:{blocker}"));
            }
            for warning in &audit.warnings {
                reporter.warn(format!("gui_output_audit:{warning}"));
            }
        }
        None => reporter.error(
            "GUI final strict validation requires a GUI output audit before final write"
                .to_string(),
        ),
    }
    let dependency_strings = dependency_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let report = gui_fast_validation_report_json(
        mod_root,
        Some(game_root),
        &dependency_strings,
        changed_files,
        &reporter,
    );
    fs::write(output, report).map_err(|e| format!("write {}: {e}", output.display()))?;
    if reporter.errors.is_empty() {
        Ok(())
    } else {
        Err("GUI final strict validation failed".to_string())
    }
}

pub(super) fn gui_fast_validation_report_json(
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_mods: &[String],
    changed_files: &[String],
    reporter: &Reporter,
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"validation_mode\": \"gui_changed_only_fast_strict_code_index\",\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"dependency_mods\": {},\n  \"strict_code_index\": true,\n  \"total_errors\": {},\n  \"total_warnings\": {},\n  \"effective_errors\": {},\n  \"effective_warnings\": {},\n  \"baseline_errors_filtered\": 0,\n  \"baseline_warnings_filtered\": 0,\n  \"changed_files\": {},\n  \"error_groups\": {},\n  \"warning_groups\": {},\n  \"errors\": {},\n  \"warnings\": {}\n}}\n",
        json_bool(reporter.errors.is_empty()),
        if reporter.errors.is_empty() {
            if reporter.warnings.is_empty() {
                json_str("ok")
            } else {
                json_str("warnings")
            }
        } else {
            json_str("errors")
        },
        json_str(&mod_root.display().to_string()),
        game_root
            .map(|path| json_str(&path.display().to_string()))
            .unwrap_or_else(|| "null".to_string()),
        json_array(dependency_mods),
        reporter.errors.len(),
        reporter.warnings.len(),
        reporter.errors.len(),
        reporter.warnings.len(),
        json_array(changed_files),
        gui_fast_validation_issue_groups_json(&reporter.errors, 40),
        gui_fast_validation_issue_groups_json(&reporter.warnings, 40),
        json_array(&reporter.errors),
        json_array(&reporter.warnings),
    )
}

pub(super) fn gui_fast_validation_issue_groups_json(items: &[String], limit: usize) -> String {
    let mut counts = BTreeMap::<String, usize>::new();
    for item in items {
        let key = item
            .split(':')
            .next()
            .unwrap_or("message")
            .trim()
            .chars()
            .take(120)
            .collect::<String>();
        *counts.entry(key).or_insert(0) += 1;
    }
    let entries = counts
        .into_iter()
        .take(limit)
        .map(|(kind, count)| format!("    {{\"kind\": {}, \"count\": {count}}}", json_str(&kind)))
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{entries}\n  ]")
}

pub(super) fn run_validate_with_optional_timeout(
    map: &ArgMap,
    args: &[String],
) -> Result<(), String> {
    let Some(seconds) =
        value(map, "final-check-timeout-seconds").or_else(|| value(map, "strict-timeout-seconds"))
    else {
        return cmd_validate(args);
    };
    let seconds = seconds
        .parse::<u64>()
        .map_err(|_| format!("invalid --final-check-timeout-seconds value `{seconds}`"))?;
    if seconds == 0 {
        return Err("--final-check-timeout-seconds must be greater than 0".to_string());
    }
    run_hoi4skill_subcommand_with_timeout("validate", args, Duration::from_secs(seconds))
}

pub(super) fn run_hoi4skill_subcommand_with_timeout(
    subcommand: &str,
    args: &[String],
    timeout: Duration,
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("resolve current executable: {e}"))?;
    let mut child = Command::new(&exe)
        .arg(subcommand)
        .args(args)
        .spawn()
        .map_err(|e| format!("spawn {} {subcommand}: {e}", exe.display()))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                return Err(format!("{subcommand} exited with status {status}"));
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "{subcommand} timed out after {} seconds",
                        timeout.as_secs()
                    ));
                }
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("poll {subcommand}: {error}"));
            }
        }
    }
}

pub(super) fn apply_gui_intent_final_check_reports_dir(
    map: &ArgMap,
    mod_root: &Path,
    intent: &GuiIntentFields,
) -> Result<PathBuf, String> {
    if let Some(dir) = value(map, "final-check-dir").or_else(|| value(map, "check-dir")) {
        return normalize_path(dir);
    }
    let id = intent
        .scripted_gui_id
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .unwrap_or("gui_intent");
    Ok(mod_root
        .join(".hoi4skill")
        .join("gui_final_checks")
        .join(sanitize_file_stem(id)))
}

pub(super) fn gui_error_log_diagnostic_summaries(report_text: &str) -> Vec<String> {
    json_objects_in_array_field(report_text, "diagnostics")
        .into_iter()
        .filter_map(|object| {
            let category = status_json_string_field(&object, "category").unwrap_or_default();
            let file = status_json_string_field(&object, "file")
                .or_else(|| status_json_string_field(&object, "resolved_file"))
                .unwrap_or_default();
            let message = status_json_string_field(&object, "message").unwrap_or_default();
            let combined = format!("{category} {file} {message}").to_ascii_lowercase();
            if gui_error_log_text_is_gui_related(&combined) {
                Some(format!(
                    "{}:{}:{}",
                    if category.is_empty() {
                        "error_log"
                    } else {
                        category.as_str()
                    },
                    if file.is_empty() {
                        "<unknown>"
                    } else {
                        file.as_str()
                    },
                    if message.is_empty() {
                        "<no message>"
                    } else {
                        message.as_str()
                    },
                ))
            } else {
                None
            }
        })
        .take(40)
        .collect()
}

pub(super) fn gui_error_log_text_is_gui_related(text: &str) -> bool {
    [
        ".gui",
        "scripted_gui",
        "scripted gui",
        "spritetype",
        "sprite type",
        "window",
        "button",
        "interface",
        "localisation",
        "localization",
        "could not find sprite",
        "failed to create window",
        "unknown window",
        "invalid scripted gui",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

pub(super) fn sanitize_file_stem(value: &str) -> String {
    let mut out = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    while out.contains("__") {
        out = out.replace("__", "_");
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "gui_intent".to_string()
    } else {
        out
    }
}

pub(super) fn gui_intent_expected_visible_texts(intent: &GuiIntentFields) -> Vec<String> {
    let mut out = Vec::new();
    for value in [intent.title.as_deref(), intent.description.as_deref()]
        .into_iter()
        .flatten()
    {
        if !gui_intent_value_missing(Some(value)) {
            push_capped_unique(&mut out, value.to_string(), 64);
        }
    }
    for widget in &intent.widgets {
        if let Some(value) = widget.localisation.as_deref() {
            if !gui_intent_value_missing(Some(value)) {
                push_capped_unique(&mut out, value.to_string(), 64);
            }
        }
        if let Some(value) = widget.placeholder.as_deref() {
            if !gui_intent_value_missing(Some(value)) {
                push_capped_unique(&mut out, value.to_string(), 64);
            }
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiIntentFields {
    pub(super) schema: Option<String>,
    pub(super) gui_kind: Option<String>,
    pub(super) id_prefix: Option<String>,
    pub(super) scripted_gui_id: Option<String>,
    pub(super) window_name: Option<String>,
    pub(super) title: Option<String>,
    pub(super) description: Option<String>,
    pub(super) decision_category: Option<String>,
    pub(super) parent_window_token: Option<String>,
    pub(super) map_window: Option<String>,
    pub(super) open_flag: Option<String>,
    pub(super) close_button: Option<String>,
    pub(super) open_effect: Option<String>,
    pub(super) close_effect: Option<String>,
    pub(super) widget_count: usize,
    pub(super) click_effects: Vec<String>,
    pub(super) widgets: Vec<GuiIntentWidget>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiIntentWidget {
    pub(super) id: String,
    pub(super) widget_type: Option<String>,
    pub(super) localisation: Option<String>,
    pub(super) sprite: Option<String>,
    pub(super) click_effect: Option<String>,
    pub(super) call_scripted_effect: Option<String>,
    pub(super) x: Option<i32>,
    pub(super) y: Option<i32>,
    pub(super) width: Option<i32>,
    pub(super) height: Option<i32>,
    pub(super) rows: Option<i32>,
    pub(super) columns: Option<i32>,
    pub(super) placeholder: Option<String>,
    pub(super) invalid_layout_fields: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiIntentValidation {
    pub(super) ok: bool,
    pub(super) blockers: Vec<String>,
    pub(super) warnings: Vec<String>,
    pub(super) questions: Vec<String>,
    pub(super) asset_questions: Vec<String>,
    pub(super) asset_todo: Vec<GuiRequestAssetTodo>,
}

pub(super) fn parse_gui_intent_fields(text: &str) -> GuiIntentFields {
    let yaml = extract_first_fenced_block(text, "yaml").unwrap_or(text);
    let mut fields = GuiIntentFields::default();
    let mut section = "";
    let mut current_widget: Option<usize> = None;
    for raw in yaml.lines() {
        let line = raw.split('#').next().unwrap_or("").trim_end();
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed == "---" {
            continue;
        }
        let indent = line.chars().take_while(|ch| ch.is_whitespace()).count();
        if indent == 0 && trimmed.ends_with(':') {
            section = trimmed.trim_end_matches(':').trim();
            if section != "widgets" {
                current_widget = None;
            }
            continue;
        }
        let Some((key, value)) = gui_intent_yaml_assignment(trimmed) else {
            continue;
        };
        if indent == 0 {
            section = "";
            current_widget = None;
        }
        if section == "widgets" && key == "id" {
            fields.widget_count += 1;
            fields.widgets.push(GuiIntentWidget {
                id: value.clone(),
                widget_type: None,
                localisation: None,
                sprite: None,
                click_effect: None,
                call_scripted_effect: None,
                x: None,
                y: None,
                width: None,
                height: None,
                rows: None,
                columns: None,
                placeholder: None,
                invalid_layout_fields: Vec::new(),
            });
            current_widget = Some(fields.widgets.len() - 1);
            continue;
        }
        match (section, key.as_str()) {
            ("", "schema") => fields.schema = Some(value),
            ("", "gui_kind") => fields.gui_kind = Some(value),
            ("", "id_prefix") => fields.id_prefix = Some(value),
            ("", "scripted_gui_id") => fields.scripted_gui_id = Some(value),
            ("", "window_name") => fields.window_name = Some(value),
            ("", "title") => fields.title = Some(value),
            ("", "description") => fields.description = Some(value),
            ("mount", "decision_category") => fields.decision_category = Some(value),
            ("mount", "parent_window_token") => fields.parent_window_token = Some(value),
            ("mount", "map_window") => fields.map_window = Some(value),
            ("state_protocol", "open_flag") => fields.open_flag = Some(value),
            ("state_protocol", "close_button") => fields.close_button = Some(value),
            ("scripted_effects", "open_effect") => fields.open_effect = Some(value),
            ("scripted_effects", "close_effect") => fields.close_effect = Some(value),
            ("widgets", "type") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].widget_type = Some(value);
                }
            }
            ("widgets", "localisation") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].localisation = Some(value);
                }
            }
            ("widgets", "sprite") | ("widgets", "spriteType") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].sprite = Some(value);
                }
            }
            ("widgets", "click_effect") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].click_effect = Some(value.clone());
                }
                push_capped_unique(&mut fields.click_effects, value, 30)
            }
            ("widgets", "call_scripted_effect") | ("widgets", "scripted_effect") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].call_scripted_effect = Some(value);
                }
            }
            ("widgets", "x") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].x = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("x".to_string()),
                    }
                }
            }
            ("widgets", "y") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].y = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("y".to_string()),
                    }
                }
            }
            ("widgets", "width") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].width = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("width".to_string()),
                    }
                }
            }
            ("widgets", "height") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].height = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("height".to_string()),
                    }
                }
            }
            ("widgets", "rows") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].rows = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("rows".to_string()),
                    }
                }
            }
            ("widgets", "columns") => {
                if let Some(idx) = current_widget {
                    match value.parse::<i32>() {
                        Ok(parsed) => fields.widgets[idx].columns = Some(parsed),
                        Err(_) => fields.widgets[idx]
                            .invalid_layout_fields
                            .push("columns".to_string()),
                    }
                }
            }
            ("widgets", "placeholder") => {
                if let Some(idx) = current_widget {
                    fields.widgets[idx].placeholder = Some(value);
                }
            }
            _ => {}
        }
    }
    fields
}

pub(super) fn extract_first_fenced_block<'a>(text: &'a str, language: &str) -> Option<&'a str> {
    let marker = format!("```{language}");
    let start = text.find(&marker)?;
    let rest = text.get(start + marker.len()..)?;
    let rest = rest.strip_prefix('\r').unwrap_or(rest);
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let end = rest.find("```")?;
    Some(&rest[..end])
}

pub(super) fn gui_intent_yaml_assignment(line: &str) -> Option<(String, String)> {
    let (key, value) = line.split_once(':')?;
    let key = key.trim().trim_start_matches("- ").trim().to_string();
    let value = value.trim().trim_matches('"').trim_matches('\'').trim();
    if key.is_empty() || value.is_empty() {
        return None;
    }
    Some((key, value.to_string()))
}

pub(super) fn validate_gui_intent_fields(
    intent: &GuiIntentFields,
    source: &str,
    aggregate: &LargeModGuiPatternAggregate,
) -> GuiIntentValidation {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    let mut questions = Vec::new();
    let gui_kind = intent.gui_kind.as_deref().unwrap_or("");
    if intent.schema.as_deref() != Some("hoi4skill.gui_intent.v1") {
        blockers.push("schema_missing_or_not_hoi4skill_gui_intent_v1".to_string());
    }
    if !matches!(
        gui_kind,
        "decision_attached" | "standalone" | "topbar_mount" | "map_window"
    ) {
        blockers.push(
            "gui_kind_invalid_expected_decision_attached_standalone_topbar_mount_or_map_window"
                .to_string(),
        );
    }
    for (field, value) in [
        ("id_prefix", intent.id_prefix.as_deref()),
        ("scripted_gui_id", intent.scripted_gui_id.as_deref()),
        ("window_name", intent.window_name.as_deref()),
        ("title", intent.title.as_deref()),
        ("description", intent.description.as_deref()),
    ] {
        if gui_intent_value_missing(value) {
            blockers.push(format!("missing_required_field:{field}"));
        }
    }
    for (field, value) in [
        ("id_prefix", intent.id_prefix.as_deref()),
        ("scripted_gui_id", intent.scripted_gui_id.as_deref()),
        ("window_name", intent.window_name.as_deref()),
        ("state_protocol.open_flag", intent.open_flag.as_deref()),
        (
            "state_protocol.close_button",
            intent.close_button.as_deref(),
        ),
        (
            "scripted_effects.open_effect",
            intent.open_effect.as_deref(),
        ),
        (
            "scripted_effects.close_effect",
            intent.close_effect.as_deref(),
        ),
        (
            "mount.decision_category",
            intent.decision_category.as_deref(),
        ),
        (
            "mount.parent_window_token",
            intent.parent_window_token.as_deref(),
        ),
        ("mount.map_window", intent.map_window.as_deref()),
    ] {
        validate_gui_intent_identifier_field(field, value, &mut blockers, &mut questions);
    }
    validate_gui_intent_visible_text_field(
        "title",
        intent.title.as_deref(),
        &mut blockers,
        &mut questions,
    );
    validate_gui_intent_visible_text_field(
        "description",
        intent.description.as_deref(),
        &mut blockers,
        &mut questions,
    );
    match gui_kind {
        "decision_attached" => {
            if gui_intent_value_missing(intent.decision_category.as_deref()) {
                blockers.push("missing_mount:decision_category".to_string());
            }
            if !aggregate.has_decision_attached_gui {
                blockers.push("style_context_missing_decision_attached_gui_pattern".to_string());
            }
        }
        "standalone" => {
            require_gui_open_close_protocol(intent, &mut blockers);
            if !aggregate.has_standalone_gui {
                blockers.push("style_context_missing_standalone_gui_pattern".to_string());
            }
        }
        "topbar_mount" => {
            require_gui_open_close_protocol(intent, &mut blockers);
            if gui_intent_value_missing(intent.parent_window_token.as_deref()) {
                blockers.push("missing_mount:parent_window_token".to_string());
            }
            if !aggregate.has_mount_points {
                blockers.push("style_context_missing_mount_point_pattern".to_string());
            }
        }
        "map_window" => {
            require_gui_open_close_protocol(intent, &mut blockers);
            if gui_intent_value_missing(intent.map_window.as_deref())
                && gui_intent_value_missing(intent.parent_window_token.as_deref())
            {
                blockers.push("missing_mount:map_window_or_parent_window_token".to_string());
            }
            if !aggregate.has_tdr_map_gui {
                blockers.push("style_context_missing_tdr_map_gui_pattern".to_string());
            }
        }
        _ => {}
    }
    if intent.widget_count == 0 {
        blockers.push("missing_widgets".to_string());
    }
    if !intent.widgets.iter().any(gui_intent_widget_is_clickable) {
        blockers.push("missing_widget_click_effects".to_string());
    }
    for widget in &intent.widgets {
        validate_gui_intent_widget_type_field(widget, &mut blockers, &mut questions);
        validate_gui_intent_identifier_field(
            "widget.id",
            Some(widget.id.as_str()),
            &mut blockers,
            &mut questions,
        );
        validate_gui_intent_visible_text_field(
            "widget.localisation",
            widget.localisation.as_deref(),
            &mut blockers,
            &mut questions,
        );
        validate_gui_intent_identifier_field(
            "widget.sprite",
            widget.sprite.as_deref(),
            &mut blockers,
            &mut questions,
        );
        if gui_intent_widget_requires_sprite(widget)
            && gui_intent_value_missing(widget.sprite.as_deref())
        {
            blockers.push(format!("missing_widget_sprite:{}", widget.id));
            questions.push(format!(
                "Widget `{}` is an icon and must provide an indexed GFX sprite or an approved registered GUI asset before final GUI write.",
                widget.id
            ));
        }
        validate_gui_intent_identifier_field(
            "widget.click_effect",
            widget.click_effect.as_deref(),
            &mut blockers,
            &mut questions,
        );
        validate_gui_intent_identifier_field(
            "widget.call_scripted_effect",
            widget.call_scripted_effect.as_deref(),
            &mut blockers,
            &mut questions,
        );
        validate_gui_intent_widget_layout_fields(widget, &mut blockers, &mut questions);
    }
    for click in &intent.click_effects {
        if click.contains('{') || click.contains('=') || click.contains('}') {
            blockers.push("widget_click_effect_contains_inline_code".to_string());
            break;
        }
    }
    if gui_request_contains_raw_gui_code(source) {
        blockers.push("raw_clausewitz_gui_code_detected_use_intent_fields_only".to_string());
    }
    if gui_intent_value_missing(intent.open_flag.as_deref())
        && matches!(gui_kind, "standalone" | "topbar_mount" | "map_window")
    {
        questions.push("Which country flag should open this GUI?".to_string());
    }
    if source.contains('<') && source.contains('>') {
        questions.push("Replace template placeholders or ask the user for missing GUI ids, mounts, icons, flags, leaders, or cosmetic tags.".to_string());
    }
    if !aggregate.has_scripted_effects {
        warnings.push("style_context_has_no_scripted_effect_gui_bridge_examples".to_string());
    }
    blockers.sort();
    blockers.dedup();
    questions.sort();
    questions.dedup();
    warnings.sort();
    warnings.dedup();
    GuiIntentValidation {
        ok: blockers.is_empty(),
        blockers,
        warnings,
        questions,
        asset_questions: Vec::new(),
        asset_todo: Vec::new(),
    }
}

pub(super) fn validate_gui_intent_widget_layout_fields(
    widget: &GuiIntentWidget,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) {
    let id = if widget.id.is_empty() {
        "<unknown_widget>"
    } else {
        widget.id.as_str()
    };
    for field in &widget.invalid_layout_fields {
        blockers.push(format!("invalid_widget_layout_number:{id}:{field}"));
        questions.push(format!(
            "Widget `{id}` layout field `{field}` must be an integer; repair the GUI intent instead of writing raw .gui code."
        ));
    }
    for (field, value, min, max) in [
        ("x", widget.x, 0, 4096),
        ("y", widget.y, 0, 4096),
        ("width", widget.width, 1, 4096),
        ("height", widget.height, 1, 4096),
        ("rows", widget.rows, 1, 200),
        ("columns", widget.columns, 1, 200),
    ] {
        let Some(value) = value else {
            continue;
        };
        if value < min || value > max {
            blockers.push(format!("widget_layout_out_of_range:{id}:{field}:{value}"));
            questions.push(format!(
                "Widget `{id}` layout field `{field}` must be between {min} and {max}; use bounded structured layout fields only."
            ));
        }
    }
}

pub(super) fn validate_gui_intent_identifier_field(
    field: &str,
    value: Option<&str>,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) {
    let Some(value) = value.map(str::trim) else {
        return;
    };
    if gui_intent_value_missing(Some(value)) {
        return;
    }
    if gui_intent_identifier_unsafe(value) {
        blockers.push(format!("unsafe_identifier_field:{field}"));
        questions.push(format!(
            "Replace `{field}` with an existing ASCII Clausewitz id/token from indexed evidence; do not use prose, placeholders, inline code, or invented syntax."
        ));
    }
}

pub(super) fn validate_gui_intent_widget_type_field(
    widget: &GuiIntentWidget,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) {
    let id = if widget.id.is_empty() {
        "<unknown_widget>"
    } else {
        widget.id.as_str()
    };
    let Some(value) = widget.widget_type.as_deref().map(str::trim) else {
        blockers.push(format!("missing_widget_type:{id}"));
        questions.push(format!(
            "Widget `{id}` must declare type `button`; other GUI controls need explicit writer support before final GUI write."
        ));
        return;
    };
    if gui_intent_value_missing(Some(value)) {
        blockers.push(format!("missing_widget_type:{id}"));
        questions.push(format!(
            "Widget `{id}` must declare type `button`; placeholders are not accepted as GUI control types."
        ));
        return;
    }
    if !gui_intent_widget_type_supported(value) {
        blockers.push(format!("unsupported_widget_type:{id}:{value}"));
        questions.push(format!(
            "Widget `{id}` requested unsupported type `{value}`. This writer supports `button`, `text`, `icon`, `progressbar`, `checkbox`, `listbox`, `scrollbar`, `editbox`, `gridbox`, `dropdown`, and `overlapping`; add a dedicated writer before generating `{value}` GUI code."
        ));
    }
}

pub(super) fn gui_intent_widget_type_supported(value: &str) -> bool {
    matches!(
        value,
        "button"
            | "buttonType"
            | "text"
            | "instantTextBoxType"
            | "icon"
            | "iconType"
            | "progressbar"
            | "progressbarType"
            | "checkbox"
            | "checkboxType"
            | "listbox"
            | "listboxType"
            | "scrollbar"
            | "scrollbarType"
            | "editbox"
            | "editBoxType"
            | "gridbox"
            | "gridBoxType"
            | "dropdown"
            | "dropDownBoxType"
            | "dropdownType"
            | "comboBoxType"
            | "overlapping"
            | "overlappingElementsBoxType"
    )
}

pub(super) fn gui_intent_widget_is_clickable(widget: &GuiIntentWidget) -> bool {
    widget
        .widget_type
        .as_deref()
        .is_some_and(|value| matches!(value, "button" | "buttonType"))
        && widget
            .click_effect
            .as_deref()
            .is_some_and(|value| !gui_intent_value_missing(Some(value)))
}

pub(super) fn gui_intent_widget_requires_sprite(widget: &GuiIntentWidget) -> bool {
    widget
        .widget_type
        .as_deref()
        .is_some_and(|value| matches!(value, "icon" | "iconType"))
}

pub(super) fn gui_intent_widget_requires_style_control_evidence(
    widget: &GuiIntentWidget,
) -> Option<&'static str> {
    match widget.widget_type.as_deref() {
        Some("progressbar" | "progressbarType") => Some("progressbar"),
        Some("checkbox" | "checkboxType") => Some("checkbox"),
        Some("listbox" | "listboxType") => Some("listbox"),
        Some("scrollbar" | "scrollbarType") => Some("scrollbar"),
        Some("editbox" | "editBoxType") => Some("editbox"),
        Some("gridbox" | "gridBoxType") => Some("gridbox"),
        Some("dropdown" | "dropDownBoxType" | "dropdownType" | "comboBoxType") => Some("dropdown"),
        Some("overlapping" | "overlappingElementsBoxType") => Some("overlapping"),
        _ => None,
    }
}

pub(super) fn gui_intent_identifier_unsafe(value: &str) -> bool {
    value.is_empty()
        || value.contains("【")
        || value.contains("】")
        || value.contains('<')
        || value.contains('>')
        || value.contains('{')
        || value.contains('}')
        || value.contains('=')
        || value.contains('"')
        || value.contains('\'')
        || value
            .chars()
            .any(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.')))
}

pub(super) fn validate_gui_intent_visible_text_field(
    field: &str,
    value: Option<&str>,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) {
    let Some(value) = value else {
        return;
    };
    if gui_intent_value_missing(Some(value)) {
        if value.contains('<') && value.contains('>') {
            blockers.push(format!("unresolved_visible_text_template:{field}"));
            questions.push(format!(
                "Resolve `{field}` visible text before writing final GUI files; template placeholders are not user-visible localisation."
            ));
        }
        return;
    }
    if value.contains('<') && value.contains('>') {
        blockers.push(format!("unresolved_visible_text_template:{field}"));
        questions.push(format!(
            "Resolve `{field}` visible text before writing final GUI files; template placeholders are not user-visible localisation."
        ));
    }
    for placeholder in extract_author_placeholders(value) {
        if gui_placeholder_requires_evidence(&placeholder) {
            blockers.push(format!("unresolved_visible_text_placeholder:{field}"));
            questions.push(gui_placeholder_question(&placeholder));
        }
    }
}

pub(super) fn require_gui_open_close_protocol(
    intent: &GuiIntentFields,
    blockers: &mut Vec<String>,
) {
    for (field, value) in [
        ("state_protocol.open_flag", intent.open_flag.as_deref()),
        (
            "state_protocol.close_button",
            intent.close_button.as_deref(),
        ),
        (
            "scripted_effects.open_effect",
            intent.open_effect.as_deref(),
        ),
        (
            "scripted_effects.close_effect",
            intent.close_effect.as_deref(),
        ),
    ] {
        if gui_intent_value_missing(value) {
            blockers.push(format!("missing_required_field:{field}"));
        }
    }
}

pub(super) fn gui_intent_value_missing(value: Option<&str>) -> bool {
    let Some(value) = value.map(str::trim) else {
        return true;
    };
    value.is_empty()
        || value == "[]"
        || value.starts_with('<')
        || value.ends_with('>')
        || value.eq_ignore_ascii_case("todo")
        || value.eq_ignore_ascii_case("null")
}

pub(super) fn gui_intent_validation_json(
    input: &Path,
    intent: &GuiIntentFields,
    validation: &GuiIntentValidation,
    reports: &[LargeModGuiPatternProfile],
    aggregate: &LargeModGuiPatternAggregate,
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_intent_validation.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"input\": {},\n  \"gui_kind\": {},\n  \"scripted_gui_id\": {},\n  \"window_name\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"warnings\": {},\n  \"questions\": {},\n  \"style_patterns\": {{\"decision_attached_gui\": {}, \"standalone_gui\": {}, \"mount_points\": {}, \"scripted_effects\": {}, \"tdr_map_gui\": {}}},\n  \"semantic_context\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if validation.ok { "passed" } else { "blocked" }),
        json_bool(validation.ok),
        json_str(&input.display().to_string()),
        json_optional_str(intent.gui_kind.as_deref()),
        json_optional_str(intent.scripted_gui_id.as_deref()),
        json_optional_str(intent.window_name.as_deref()),
        validation.blockers.len(),
        json_array(&validation.blockers),
        json_array(&validation.warnings),
        json_array(&validation.questions),
        json_bool(aggregate.has_decision_attached_gui),
        json_bool(aggregate.has_standalone_gui),
        json_bool(aggregate.has_mount_points),
        json_bool(aggregate.has_scripted_effects),
        json_bool(aggregate.has_tdr_map_gui),
        gui_intent_semantic_context_json(intent.gui_kind.as_deref(), reports),
        json_array(&large_mod_gui_authoring_stop_conditions()),
    )
}

pub(super) fn gui_intent_semantic_context_json(
    gui_kind: Option<&str>,
    reports: &[LargeModGuiPatternProfile],
) -> String {
    let examples = reports
        .iter()
        .flat_map(|report| report.scripted_guis.iter())
        .filter(|entry| match gui_kind {
            Some("decision_attached") => entry.context_type.as_deref() == Some("decision_category"),
            Some("standalone" | "topbar_mount" | "map_window") => {
                entry.context_type.as_deref() == Some("player_context")
            }
            _ => true,
        })
        .take(8)
        .map(scripted_gui_entry_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let decision_mounts = reports
        .iter()
        .flat_map(|report| report.decision_mounts.iter())
        .take(8)
        .map(gui_decision_mount_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let scripted_effects = gui_intent_scripted_effect_context(reports);
    format!(
        "{{\"scripted_gui_examples\": [{}], \"decision_mount_examples\": [{}], \"scripted_effect_bridge_examples\": {}}}",
        examples,
        decision_mounts,
        json_array(&scripted_effects),
    )
}

pub(super) fn gui_intent_scripted_effect_context(
    reports: &[LargeModGuiPatternProfile],
) -> Vec<String> {
    let all = reports
        .iter()
        .flat_map(|report| report.scripted_effect_gui_entries.iter())
        .cloned()
        .collect::<Vec<_>>();
    let mut selected = all
        .iter()
        .filter(|entry| scripted_effect_entry_looks_gui_relevant(entry))
        .take(20)
        .cloned()
        .collect::<Vec<_>>();
    if selected.is_empty() {
        selected = all.into_iter().take(20).collect();
    }
    selected
}

pub(super) fn scripted_effect_entry_looks_gui_relevant(entry: &str) -> bool {
    let lower = entry.to_ascii_lowercase();
    [
        "gui",
        "investment",
        "money",
        "progress",
        "window",
        "button",
        "click",
        "open_",
        "close_",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

pub(super) struct GuiIntentWriteFile {
    pub(super) role: String,
    pub(super) path: PathBuf,
    pub(super) relative_path: String,
    pub(super) text: String,
}

pub(super) struct GuiIntentWritePlan {
    pub(super) files: Vec<GuiIntentWriteFile>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiWriteRollback {
    pub(super) items: Vec<GuiWriteRollbackItem>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiWriteRollbackItem {
    pub(super) path: PathBuf,
    pub(super) relative_path: String,
    pub(super) previous_bytes: Option<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiRollbackReport {
    pub(super) attempted: bool,
    pub(super) ok: bool,
    pub(super) restored_files: Vec<String>,
    pub(super) deleted_files: Vec<String>,
    pub(super) blockers: Vec<String>,
}

pub(super) fn build_gui_intent_write_plan(
    mod_root: &Path,
    intent: &GuiIntentFields,
    style_template: Option<&GuiStyleRuntimeTemplate>,
) -> Result<GuiIntentWritePlan, String> {
    let prefix = required_gui_intent_value(intent.id_prefix.as_deref(), "id_prefix")?;
    let scripted_gui_id =
        required_gui_intent_value(intent.scripted_gui_id.as_deref(), "scripted_gui_id")?;
    let window_name = required_gui_intent_value(intent.window_name.as_deref(), "window_name")?;
    let gui_kind = required_gui_intent_value(intent.gui_kind.as_deref(), "gui_kind")?;
    let mut files = Vec::new();
    let scripted_gui_rel = format!("common/scripted_guis/{scripted_gui_id}.txt");
    let scripted_effect_rel = format!("common/scripted_effects/{scripted_gui_id}.txt");
    let interface_rel = format!("interface/{window_name}.gui");
    let loc_rel = format!("localisation/simp_chinese/{prefix}_gui_l_simp_chinese.yml");
    files.push(GuiIntentWriteFile {
        role: "scripted_gui".to_string(),
        path: mod_root.join(slash_path_to_native(&scripted_gui_rel)),
        relative_path: scripted_gui_rel,
        text: render_gui_intent_scripted_gui(intent, style_template)?,
    });
    files.push(GuiIntentWriteFile {
        role: "scripted_effects".to_string(),
        path: mod_root.join(slash_path_to_native(&scripted_effect_rel)),
        relative_path: scripted_effect_rel,
        text: render_gui_intent_scripted_effects(intent)?,
    });
    files.push(GuiIntentWriteFile {
        role: "interface_gui".to_string(),
        path: mod_root.join(slash_path_to_native(&interface_rel)),
        relative_path: interface_rel,
        text: render_gui_intent_interface(intent, style_template)?,
    });
    files.push(GuiIntentWriteFile {
        role: "localisation".to_string(),
        path: mod_root.join(slash_path_to_native(&loc_rel)),
        relative_path: loc_rel,
        text: render_gui_intent_localisation(intent)?,
    });
    if gui_kind == "decision_attached" {
        let decision_category =
            required_gui_intent_value(intent.decision_category.as_deref(), "decision_category")?;
        let mount_rel = format!("common/decisions/categories/{prefix}_gui_mount.txt");
        files.push(GuiIntentWriteFile {
            role: "decision_category_mount".to_string(),
            path: mod_root.join(slash_path_to_native(&mount_rel)),
            relative_path: mount_rel,
            text: render_gui_intent_decision_mount(&decision_category, &scripted_gui_id),
        });
    }
    Ok(GuiIntentWritePlan { files })
}

pub(super) fn slash_path_to_native(path: &str) -> PathBuf {
    path.split('/').collect()
}

pub(super) fn required_gui_intent_value(
    value: Option<&str>,
    field: &str,
) -> Result<String, String> {
    if gui_intent_value_missing(value) {
        Err(format!("missing required GUI intent field: {field}"))
    } else {
        Ok(value.unwrap_or("").trim().to_string())
    }
}

pub(super) fn render_gui_intent_scripted_gui(
    intent: &GuiIntentFields,
    style_template: Option<&GuiStyleRuntimeTemplate>,
) -> Result<String, String> {
    let id = required_gui_intent_value(intent.scripted_gui_id.as_deref(), "scripted_gui_id")?;
    let window_name = required_gui_intent_value(intent.window_name.as_deref(), "window_name")?;
    let gui_kind = required_gui_intent_value(intent.gui_kind.as_deref(), "gui_kind")?;
    let context_type = if gui_kind == "decision_attached" {
        "decision_category"
    } else {
        "player_context"
    };
    let mut out = String::new();
    out.push_str("scripted_gui = {\n");
    out.push_str(&format!("\t{id} = {{\n"));
    out.push_str(&format!("\t\tcontext_type = {context_type}\n"));
    let parent_window_token = style_template
        .and_then(|template| {
            template.preferred_parent_window_token(intent.parent_window_token.as_deref())
        })
        .or_else(|| {
            intent
                .parent_window_token
                .as_deref()
                .filter(|parent| !gui_intent_value_missing(Some(parent)))
                .map(str::to_string)
        });
    if let Some(parent) = parent_window_token.as_deref() {
        if gui_kind != "decision_attached" {
            out.push_str(&format!("\t\tparent_window_token = {parent}\n"));
        }
    }
    out.push_str(&format!("\t\twindow_name = \"{window_name}\"\n"));
    if gui_kind != "decision_attached" {
        let open_flag = required_gui_intent_value(intent.open_flag.as_deref(), "open_flag")?;
        out.push_str("\t\tvisible = {\n");
        out.push_str(&format!("\t\t\thas_country_flag = {open_flag}\n"));
        out.push_str("\t\t}\n");
    }
    out.push_str("\t\teffects = {\n");
    if let Some(close_button) = intent.close_button.as_deref() {
        if !gui_intent_value_missing(Some(close_button)) {
            let close_effect =
                required_gui_intent_value(intent.close_effect.as_deref(), "close_effect")?;
            out.push_str(&format!("\t\t\t{close_button} = {{\n"));
            out.push_str(&format!("\t\t\t\t{close_effect} = yes\n"));
            out.push_str("\t\t\t}\n");
        }
    }
    for widget in &intent.widgets {
        if !gui_intent_widget_is_clickable(widget) {
            continue;
        }
        if let Some(click_effect) = widget.click_effect.as_deref() {
            if gui_intent_value_missing(Some(click_effect)) {
                continue;
            }
            let click_id = gui_widget_click_handler_id(&widget.id);
            if Some(click_id.as_str()) == intent.close_button.as_deref() {
                continue;
            }
            out.push_str(&format!("\t\t\t{click_id} = {{\n"));
            out.push_str(&format!("\t\t\t\t{click_effect} = yes\n"));
            out.push_str("\t\t\t}\n");
        }
    }
    out.push_str("\t\t}\n");
    out.push_str("\t}\n");
    out.push_str("}\n");
    Ok(out)
}

pub(super) fn render_gui_intent_scripted_effects(
    intent: &GuiIntentFields,
) -> Result<String, String> {
    let open_flag = intent.open_flag.as_deref().unwrap_or("");
    let prefix = intent.id_prefix.as_deref().unwrap_or("");
    let mut out = String::new();
    if let Some(open_effect) = intent.open_effect.as_deref() {
        if !gui_intent_value_missing(Some(open_effect))
            && !gui_intent_value_missing(Some(open_flag))
        {
            out.push_str(&format!("{open_effect} = {{\n"));
            out.push_str(&format!("\tset_country_flag = {open_flag}\n"));
            out.push_str("}\n\n");
        }
    }
    if let Some(close_effect) = intent.close_effect.as_deref() {
        if !gui_intent_value_missing(Some(close_effect))
            && !gui_intent_value_missing(Some(open_flag))
        {
            out.push_str(&format!("{close_effect} = {{\n"));
            out.push_str(&format!("\tclr_country_flag = {open_flag}\n"));
            out.push_str("}\n\n");
        }
    }
    let mut emitted = BTreeSet::new();
    if let Some(open_effect) = intent.open_effect.as_deref() {
        emitted.insert(open_effect.to_string());
    }
    if let Some(close_effect) = intent.close_effect.as_deref() {
        emitted.insert(close_effect.to_string());
    }
    for widget in &intent.widgets {
        if !gui_intent_widget_is_clickable(widget) {
            continue;
        }
        let Some(click_effect) = widget.click_effect.as_deref() else {
            continue;
        };
        if gui_intent_value_missing(Some(click_effect)) || emitted.contains(click_effect) {
            continue;
        }
        if let Some(call) = widget.call_scripted_effect.as_deref() {
            if !gui_intent_value_missing(Some(call)) {
                out.push_str(&format!("{click_effect} = {{\n"));
                out.push_str(&format!("\t{call} = yes\n"));
                out.push_str("}\n\n");
                emitted.insert(click_effect.to_string());
            }
        } else if gui_click_effect_is_auto_shell(prefix, click_effect) {
            out.push_str(&format!("{click_effect} = {{\n"));
            out.push_str("}\n\n");
            emitted.insert(click_effect.to_string());
        }
    }
    Ok(out)
}

pub(super) fn gui_click_effect_is_auto_shell(prefix: &str, click_effect: &str) -> bool {
    click_effect == format!("refresh_{prefix}")
        || click_effect == format!("refresh_{prefix}_gui")
        || click_effect == format!("prev_{prefix}_page")
        || click_effect == format!("next_{prefix}_page")
}

pub(super) fn render_gui_intent_interface(
    intent: &GuiIntentFields,
    style_template: Option<&GuiStyleRuntimeTemplate>,
) -> Result<String, String> {
    let prefix = required_gui_intent_value(intent.id_prefix.as_deref(), "id_prefix")?;
    let window_name = required_gui_intent_value(intent.window_name.as_deref(), "window_name")?;
    let title_font = style_template
        .map(|template| {
            template.preferred_font(
                &["hoi_30header", "hoi_36header", "aldrich_32_outline"],
                "hoi_30header",
            )
        })
        .unwrap_or_else(|| "hoi_30header".to_string());
    let button_font = style_template
        .map(|template| {
            template.preferred_font(
                &["Main_14_black", "hoi_18mbs", "hoi_16mbs"],
                "Main_14_black",
            )
        })
        .unwrap_or_else(|| "Main_14_black".to_string());
    let button_sprite = style_template
        .map(|template| {
            template.preferred_button_sprite(
                &[
                    "GFX_button_123x34",
                    "GFX_tno_button_148x34",
                    "GFX_generic_button_wide",
                ],
                "GFX_button_123x34",
            )
        })
        .unwrap_or_else(|| "GFX_button_123x34".to_string());
    let close_sprite = style_template
        .map(|template| {
            template.preferred_close_sprite(
                &[
                    "GFX_closebutton",
                    "GFX_tno_close_button",
                    "GFX_collapse_or_close_large",
                    "GFX_crt_closebutton",
                ],
                "GFX_closebutton",
            )
        })
        .unwrap_or_else(|| "GFX_closebutton".to_string());
    let close_button = intent
        .close_button
        .as_deref()
        .map(gui_button_name_from_click)
        .unwrap_or_else(|| format!("{prefix}_close_button"));
    let mut out = String::new();
    out.push_str("guiTypes = {\n");
    out.push_str("\tcontainerWindowType = {\n");
    out.push_str(&format!("\t\tname = \"{window_name}\"\n"));
    out.push_str("\t\tposition = { x = 0 y = 0 }\n");
    out.push_str("\t\torientation = center\n");
    out.push_str("\t\torigo = center\n");
    out.push_str("\t\tmoveable = yes\n\n");
    out.push_str("\t\tinstantTextBoxType = {\n");
    out.push_str(&format!("\t\t\tname = \"{prefix}_title\"\n"));
    out.push_str("\t\t\tposition = { x = 20 y = 20 }\n");
    out.push_str(&format!("\t\t\tfont = \"{title_font}\"\n"));
    out.push_str(&format!("\t\t\ttext = \"{prefix}_title\"\n"));
    out.push_str("\t\t\tmaxWidth = 420\n");
    out.push_str("\t\t\tmaxHeight = 40\n");
    out.push_str("\t\t\tfixedsize = yes\n");
    out.push_str("\t\t}\n\n");
    out.push_str("\t\tbuttonType = {\n");
    out.push_str(&format!("\t\t\tname = \"{close_button}\"\n"));
    out.push_str("\t\t\tposition = { x = 440 y = 20 }\n");
    out.push_str(&format!("\t\t\tquadTextureSprite = \"{close_sprite}\"\n"));
    out.push_str(&format!("\t\t\tbuttonFont = \"{button_font}\"\n"));
    out.push_str("\t\t\tshortcut = \"ESCAPE\"\n");
    out.push_str("\t\t\tclicksound = click_close\n");
    out.push_str("\t\t}\n\n");
    let mut widget_y = 90;
    for widget in &intent.widgets {
        if widget.id.is_empty() || gui_intent_value_missing(Some(&widget.id)) {
            continue;
        }
        out.push_str(&render_gui_intent_widget_interface(
            &prefix,
            widget,
            widget_y,
            &button_sprite,
            &button_font,
            &title_font,
        ));
        let rendered_y = widget.y.unwrap_or(widget_y);
        widget_y = widget_y.max(rendered_y + gui_intent_widget_layout_height(widget) + 12);
    }
    out.push_str("\t}\n");
    out.push_str("}\n");
    Ok(out)
}

pub(super) fn gui_intent_widget_layout_height(widget: &GuiIntentWidget) -> i32 {
    if let Some(height) = widget.height.filter(|height| *height > 0) {
        return height;
    }
    match widget.widget_type.as_deref().unwrap_or("button") {
        "listbox"
        | "listboxType"
        | "scrollbar"
        | "scrollbarType"
        | "gridbox"
        | "gridBoxType"
        | "overlapping"
        | "overlappingElementsBoxType" => 160,
        "text" | "instantTextBoxType" => 36,
        "progressbar" | "progressbarType" => 20,
        "checkbox" | "checkboxType" => 28,
        "editbox" | "editBoxType" => 28,
        "dropdown" | "dropDownBoxType" | "dropdownType" | "comboBoxType" => 32,
        "icon" | "iconType" => 32,
        _ => 34,
    }
}

pub(super) fn render_gui_intent_widget_interface(
    prefix: &str,
    widget: &GuiIntentWidget,
    y: i32,
    button_sprite: &str,
    button_font: &str,
    text_font: &str,
) -> String {
    let widget_type = widget.widget_type.as_deref().unwrap_or("button");
    let key = gui_widget_localisation_key(prefix, &widget.id);
    let x = widget
        .x
        .unwrap_or_else(|| gui_intent_widget_default_x(widget));
    let y = widget.y.unwrap_or(y);
    let width = widget
        .width
        .unwrap_or_else(|| gui_intent_widget_default_width(widget));
    let height = widget
        .height
        .unwrap_or_else(|| gui_intent_widget_layout_height(widget));
    let placeholder_key = widget
        .placeholder
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .map(|_| format!("{key}_placeholder"));
    match widget_type {
        "text" | "instantTextBoxType" => format!(
            "\t\tinstantTextBoxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tfont = \"{}\"\n\t\t\ttext = \"{}\"\n\t\t\tmaxWidth = {width}\n\t\t\tmaxHeight = {height}\n\t\t\tfixedsize = yes\n\t\t}}\n",
            widget.id, text_font, key
        ),
        "icon" | "iconType" => {
            let sprite = widget
                .sprite
                .as_deref()
                .filter(|value| !gui_intent_value_missing(Some(value)))
                .unwrap_or("<indexed_GFX_icon_sprite>");
            format!(
                "\t\ticonType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tspriteType = \"{}\"\n\t\t}}\n",
                widget.id, sprite
            )
        }
        "progressbar" | "progressbarType" => format!(
            "\t\tprogressbarType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t}}\n",
            widget.id
        ),
        "checkbox" | "checkboxType" => format!(
            "\t\tcheckboxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\ttext = \"{}\"\n\t\t}}\n",
            widget.id, key
        ),
        "listbox" | "listboxType" => {
            format!(
                "\t\tlistboxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t}}\n",
                widget.id
            )
        }
        "scrollbar" | "scrollbarType" => format!(
            "\t\tscrollbarType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t}}\n",
            widget.id
        ),
        "editbox" | "editBoxType" => {
            let text_key = placeholder_key.as_deref().unwrap_or(&key);
            format!(
                "\t\teditBoxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t\ttext = \"{}\"\n\t\t}}\n",
                widget.id, text_key
            )
        }
        "gridbox" | "gridBoxType" => {
            format!(
                "\t\tgridBoxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t}}\n",
                widget.id
            )
        }
        "dropdown" | "dropDownBoxType" | "dropdownType" | "comboBoxType" => {
            let clausewitz_type = match widget_type {
                "dropdownType" | "comboBoxType" | "dropDownBoxType" => widget_type,
                _ => "dropDownBoxType",
            };
            format!(
                "\t\t{clausewitz_type} = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t\ttext = \"{}\"\n\t\t}}\n",
                widget.id, key
            )
        }
        "overlapping" | "overlappingElementsBoxType" => format!(
            "\t\toverlappingElementsBoxType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t}}\n",
            widget.id
        ),
        _ => {
            let widget_sprite = widget.sprite.as_deref().unwrap_or(button_sprite);
            format!(
                "\t\tbuttonType = {{\n\t\t\tname = \"{}\"\n\t\t\tposition = {{ x = {x} y = {y} }}\n\t\t\tsize = {{ width = {width} height = {height} }}\n\t\t\tspriteType = \"{}\"\n\t\t\tbuttonFont = \"{}\"\n\t\t\ttext = \"{}\"\n\t\t\tclicksound = click_default\n\t\t}}\n",
                widget.id, widget_sprite, button_font, key
            )
        }
    }
}

pub(super) fn gui_intent_widget_default_x(widget: &GuiIntentWidget) -> i32 {
    match widget.widget_type.as_deref().unwrap_or("button") {
        "scrollbar" | "scrollbarType" => 410,
        _ => 40,
    }
}

pub(super) fn gui_intent_widget_default_width(widget: &GuiIntentWidget) -> i32 {
    match widget.widget_type.as_deref().unwrap_or("button") {
        "text" | "instantTextBoxType" => 420,
        "progressbar" | "progressbarType" => 300,
        "checkbox" | "checkboxType" => 220,
        "scrollbar" | "scrollbarType" => 18,
        "editbox" | "editBoxType" => 300,
        "dropdown" | "dropDownBoxType" | "dropdownType" | "comboBoxType" => 260,
        "icon" | "iconType" => 32,
        "button" | "buttonType" => 180,
        _ => 360,
    }
}

pub(super) fn render_gui_intent_localisation(intent: &GuiIntentFields) -> Result<String, String> {
    let prefix = required_gui_intent_value(intent.id_prefix.as_deref(), "id_prefix")?;
    let title = required_gui_intent_value(intent.title.as_deref(), "title")?;
    let description = required_gui_intent_value(intent.description.as_deref(), "description")?;
    let mut out = String::new();
    out.push_str("l_simp_chinese:\n");
    out.push_str(&format!(
        " {prefix}_title:0 \"{}\"\n",
        escape_loc_text(&title)
    ));
    out.push_str(&format!(
        " {prefix}_desc:0 \"{}\"\n",
        escape_loc_text(&description)
    ));
    for widget in &intent.widgets {
        if widget.id.is_empty() {
            continue;
        }
        let key = gui_widget_localisation_key(&prefix, &widget.id);
        let text = widget
            .localisation
            .as_deref()
            .filter(|value| !gui_intent_value_missing(Some(value)))
            .unwrap_or(&widget.id);
        out.push_str(&format!(" {key}:0 \"{}\"\n", escape_loc_text(text)));
        if let Some(placeholder) = widget
            .placeholder
            .as_deref()
            .filter(|value| !gui_intent_value_missing(Some(value)))
        {
            out.push_str(&format!(
                " {key}_placeholder:0 \"{}\"\n",
                escape_loc_text(placeholder)
            ));
        }
    }
    Ok(out)
}

pub(super) fn render_gui_intent_decision_mount(
    decision_category: &str,
    scripted_gui_id: &str,
) -> String {
    format!(
        "{decision_category} = {{\n\ticon = GFX_decision_generic_political_discourse\n\tscripted_gui = {scripted_gui_id}\n\tvisible_when_empty = yes\n}}\n"
    )
}

pub(super) fn apply_gui_intent_write_plan(
    plan: &GuiIntentWritePlan,
    force: bool,
) -> Result<(), String> {
    for file in &plan.files {
        if file.path.exists() && !force {
            return Err(format!(
                "refusing to overwrite existing file without --force: {}",
                file.path.display()
            ));
        }
    }
    for file in &plan.files {
        if let Some(parent) = file.path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        if file.role == "localisation" {
            let mut bytes = vec![0xef, 0xbb, 0xbf];
            bytes.extend_from_slice(file.text.as_bytes());
            fs::write(&file.path, bytes)
                .map_err(|e| format!("write {}: {e}", file.path.display()))?;
        } else {
            fs::write(&file.path, &file.text)
                .map_err(|e| format!("write {}: {e}", file.path.display()))?;
        }
    }
    Ok(())
}

pub(super) fn prepare_gui_intent_staging_root(
    mod_root: &Path,
    intent: &GuiIntentFields,
) -> Result<PathBuf, String> {
    let scripted_gui_id =
        required_gui_intent_value(intent.scripted_gui_id.as_deref(), "scripted_gui_id")?;
    let staging_parent = mod_root.join(".hoi4skill").join("gui_staging");
    let staging_root = staging_parent.join(sanitize_file_stem(&scripted_gui_id));
    let canonical_parent = staging_parent
        .canonicalize()
        .or_else(|_| {
            fs::create_dir_all(&staging_parent)
                .map(|_| staging_parent.clone())
                .and_then(|path| path.canonicalize())
        })
        .map_err(|e| {
            format!(
                "prepare GUI staging parent {}: {e}",
                staging_parent.display()
            )
        })?;
    if staging_root.exists() {
        let canonical_staging = staging_root.canonicalize().map_err(|e| {
            format!(
                "canonicalize GUI staging root before cleanup {}: {e}",
                staging_root.display()
            )
        })?;
        if !canonical_staging.starts_with(&canonical_parent) {
            return Err(format!(
                "refusing to clean GUI staging root outside staging parent: {}",
                canonical_staging.display()
            ));
        }
        fs::remove_dir_all(&canonical_staging).map_err(|e| {
            format!(
                "clean GUI staging root {}: {e}",
                canonical_staging.display()
            )
        })?;
    }
    fs::create_dir_all(&staging_root)
        .map_err(|e| format!("create GUI staging root {}: {e}", staging_root.display()))?;
    Ok(staging_root)
}

pub(super) fn retarget_gui_intent_write_plan(
    plan: &GuiIntentWritePlan,
    mod_root: &Path,
) -> GuiIntentWritePlan {
    GuiIntentWritePlan {
        files: plan
            .files
            .iter()
            .map(|file| GuiIntentWriteFile {
                role: file.role.clone(),
                path: mod_root.join(slash_path_to_native(&file.relative_path)),
                relative_path: file.relative_path.clone(),
                text: file.text.clone(),
            })
            .collect(),
    }
}

pub(super) fn capture_gui_write_rollback(
    plan: &GuiIntentWritePlan,
) -> Result<GuiWriteRollback, String> {
    let mut items = Vec::new();
    for file in &plan.files {
        let previous_bytes = if file.path.exists() {
            Some(
                fs::read(&file.path)
                    .map_err(|e| format!("read {} before GUI write: {e}", file.path.display()))?,
            )
        } else {
            None
        };
        items.push(GuiWriteRollbackItem {
            path: file.path.clone(),
            relative_path: file.relative_path.clone(),
            previous_bytes,
        });
    }
    Ok(GuiWriteRollback { items })
}

pub(super) fn restore_gui_write_rollback(rollback: &GuiWriteRollback) -> GuiRollbackReport {
    let mut restored_files = Vec::new();
    let mut deleted_files = Vec::new();
    let mut blockers = Vec::new();
    for item in rollback.items.iter().rev() {
        match &item.previous_bytes {
            Some(bytes) => match fs::write(&item.path, bytes) {
                Ok(()) => restored_files.push(item.relative_path.clone()),
                Err(error) => {
                    blockers.push(format!("restore_failed:{}:{error}", item.relative_path))
                }
            },
            None => {
                if item.path.exists() {
                    match fs::remove_file(&item.path) {
                        Ok(()) => deleted_files.push(item.relative_path.clone()),
                        Err(error) => blockers.push(format!(
                            "delete_generated_file_failed:{}:{error}",
                            item.relative_path
                        )),
                    }
                } else {
                    deleted_files.push(item.relative_path.clone());
                }
            }
        }
    }
    GuiRollbackReport {
        attempted: true,
        ok: blockers.is_empty(),
        restored_files,
        deleted_files,
        blockers,
    }
}

pub(super) fn gui_widget_click_handler_id(widget_id: &str) -> String {
    if widget_id.ends_with("_click") {
        widget_id.to_string()
    } else {
        format!("{widget_id}_click")
    }
}

pub(super) fn gui_button_name_from_click(click_id: &str) -> String {
    click_id
        .strip_suffix("_click")
        .unwrap_or(click_id)
        .to_string()
}

pub(super) fn gui_widget_localisation_key(prefix: &str, widget_id: &str) -> String {
    format!("{prefix}_{widget_id}_text")
}

pub(super) fn escape_loc_text(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

pub(super) fn apply_gui_intent_report_json(
    input: &Path,
    mod_root: &Path,
    intent: &GuiIntentFields,
    validation: &GuiIntentValidation,
    plan: &GuiIntentWritePlan,
    style_source: &str,
    style_template: Option<&GuiStyleRuntimeTemplate>,
    output_audit: Option<&GuiOutputAudit>,
    final_check: Option<&GuiFinalCheckReport>,
    evidence: &ApplyGuiIntentEvidenceContract,
    rollback: Option<&GuiRollbackReport>,
    execute: bool,
    ok: bool,
    write_error: Option<&str>,
) -> String {
    let files = plan
        .files
        .iter()
        .map(|file| {
            format!(
                "    {{\"role\": {}, \"path\": {}, \"relative_path\": {}, \"bytes\": {}, \"preview\": {}}}",
                json_str(&file.role),
                json_str(&file.path.display().to_string()),
                json_str(&file.relative_path),
                file.text.len(),
                json_str(&file.text),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let changed_files = if execute && ok {
        plan.files
            .iter()
            .map(|file| file.relative_path.clone())
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let mut blockers = validation.blockers.clone();
    if let Some(check) = final_check {
        blockers.extend(
            check
                .blockers
                .iter()
                .map(|blocker| format!("final_check:{blocker}")),
        );
    }
    if let Some(rollback) = rollback {
        blockers.extend(
            rollback
                .blockers
                .iter()
                .map(|blocker| format!("rollback:{blocker}")),
        );
    }
    blockers.sort();
    blockers.dedup();
    let final_code_safety_status =
        apply_gui_intent_final_code_safety_status(validation, final_check, ok);
    let output_plan_audit_ready = output_audit
        .map(|audit| !audit.plan_audit_requested || audit.plan_audit_ready)
        .unwrap_or(!execute || !ok);
    let final_text_source = final_check
        .map(|check| check.text_source.display().to_string())
        .unwrap_or_else(|| evidence.user_text_source.display().to_string());
    let expected_visible_text_count = final_check
        .map(|check| check.expected_visible_texts.len())
        .unwrap_or(evidence.expected_visible_text_count);
    let text_alignment_missing_count = final_check
        .map(|check| check.text_alignment_missing_count)
        .unwrap_or(-1);
    let text_alignment_ready = final_check.is_some_and(|check| {
        check.text_alignment_ok
            && check.text_alignment_missing_count == 0
            && check.text_source.is_file()
    });
    let user_text_source_ready = evidence.user_text_source_ready && text_alignment_ready;
    format!(
        "{{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"final_code_safety_status\": {},\n  \"executed\": {},\n  \"input\": {},\n  \"mod_root\": {},\n  \"gui_kind\": {},\n  \"scripted_gui_id\": {},\n  \"window_name\": {},\n  \"validation_ok\": {},\n  \"style_source\": {},\n  \"style_token_summary\": {},\n  \"style_evidence\": {},\n  \"style_token_evidence\": {},\n  \"control_type_evidence\": {},\n  \"control_support_matrix\": {},\n  \"ai_context_contract\": {},\n  \"ai_context_contract_report_available\": {},\n  \"ai_context_contract_ready\": {},\n  \"require_ai_context_contract\": {},\n  \"user_text_source\": {},\n  \"user_text_source_explicit\": {},\n  \"user_text_source_exists\": {},\n  \"user_text_source_ready\": {},\n  \"require_user_text_source\": {},\n  \"expected_visible_text_count\": {},\n  \"text_alignment_missing_count\": {},\n  \"text_alignment_ready\": {},\n  \"output_audit_ok\": {},\n  \"output_plan_audit_ready\": {},\n  \"final_check_ok\": {},\n  \"rollback_ok\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"asset_question_count\": {},\n  \"asset_questions\": {},\n  \"asset_todo\": {},\n  \"write_error\": {},\n  \"planned_files\": [\n{}\n  ],\n  \"changed_files\": {},\n  \"output_audit\": {},\n  \"final_check\": {},\n  \"rollback\": {},\n  \"recommended_actions\": {},\n  \"recommended_code\": {},\n  \"recommended_game_code\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok && execute {
            "applied"
        } else if ok {
            "planned"
        } else {
            "blocked"
        }),
        json_bool(ok),
        json_str(final_code_safety_status),
        json_bool(execute && ok),
        json_str(&input.display().to_string()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(intent.gui_kind.as_deref()),
        json_optional_str(intent.scripted_gui_id.as_deref()),
        json_optional_str(intent.window_name.as_deref()),
        json_bool(validation.ok),
        json_str(style_source),
        gui_style_runtime_template_summary_json(style_template),
        gui_style_runtime_template_evidence_json(style_template),
        gui_style_runtime_template_token_evidence_json(style_template),
        gui_style_runtime_template_control_type_evidence_json(style_template),
        gui_control_support_matrix_json(),
        json_optional_str(
            evidence
                .ai_context_contract
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref(),
        ),
        json_bool(evidence.ai_context_contract_report_available),
        json_bool(evidence.ai_context_contract_ready),
        json_bool(evidence.require_ai_context_contract),
        json_str(&final_text_source),
        json_bool(evidence.user_text_source_explicit),
        json_bool(evidence.user_text_source_exists),
        json_bool(user_text_source_ready),
        json_bool(evidence.require_user_text_source),
        expected_visible_text_count,
        text_alignment_missing_count,
        json_bool(text_alignment_ready),
        json_bool(output_audit.is_none_or(|audit| audit.ok)),
        json_bool(output_plan_audit_ready),
        json_bool(final_check.is_none_or(|check| check.ok)),
        json_bool(rollback.is_none_or(|rollback| rollback.ok)),
        blockers.len(),
        json_array(&blockers),
        json_array(&validation.questions),
        validation.asset_questions.len(),
        json_array(&validation.asset_questions),
        gui_request_asset_todo_json(&validation.asset_todo),
        json_optional_str(write_error),
        files,
        json_array(&changed_files),
        output_audit
            .map(gui_output_audit_summary_json)
            .unwrap_or_else(|| "null".to_string()),
        final_check
            .map(gui_final_check_report_json)
            .unwrap_or_else(|| "null".to_string()),
        rollback
            .map(gui_rollback_report_json)
            .unwrap_or_else(|| "null".to_string()),
        json_array(&apply_gui_intent_recommended_actions(
            final_check,
            evidence,
            rollback,
            write_error,
        )),
        json_array(&apply_gui_intent_recommended_code(
            intent,
            final_check,
            rollback,
            write_error,
        )),
        apply_gui_intent_recommended_game_code_json(
            plan,
            validation,
            final_check,
            rollback,
            ok,
        ),
        json_array(&["hoi4skill gui-output-audit --mod-root <mod-root> --changed-file <changed files> --require-passed".to_string(),
            "hoi4skill apply-gui-intent --mod-root <mod-root> --input <gui intent> --style-mod <parent mod> --game-root <HOI4 root> --execute --final-check --require-passed".to_string(),
            "hoi4skill validate <mod-root> --game-root <HOI4 root> --strict-code-index".to_string(),
            "hoi4skill check-text-alignment --mod-root <mod-root> --input <original user GUI request>".to_string()]),
        json_array(&large_mod_gui_authoring_stop_conditions()),
    )
}

pub(super) fn apply_gui_intent_final_code_safety_status(
    validation: &GuiIntentValidation,
    final_check: Option<&GuiFinalCheckReport>,
    ok: bool,
) -> &'static str {
    if ok {
        "written_after_final_check"
    } else if !validation.ok {
        "blocked_no_clausewitz_candidate"
    } else if final_check.is_some_and(|check| check.strict_validation_ok) {
        "candidate_verified_before_rollback"
    } else {
        "candidate_only_requires_final_check"
    }
}

pub(super) fn gui_rollback_report_json(report: &GuiRollbackReport) -> String {
    format!(
        "{{\"attempted\": {}, \"ok\": {}, \"restored_files\": {}, \"deleted_files\": {}, \"blocking_count\": {}, \"blockers\": {}}}",
        json_bool(report.attempted),
        json_bool(report.ok),
        json_array(&report.restored_files),
        json_array(&report.deleted_files),
        report.blockers.len(),
        json_array(&report.blockers),
    )
}

pub(super) fn apply_gui_intent_recommended_actions(
    final_check: Option<&GuiFinalCheckReport>,
    evidence: &ApplyGuiIntentEvidenceContract,
    rollback: Option<&GuiRollbackReport>,
    write_error: Option<&str>,
) -> Vec<String> {
    let mut actions = Vec::new();
    if let Some(error) = write_error {
        actions.push(format!(
            "Fix the write failure before rerun; no final GUI code is acceptable while write_error is `{error}`."
        ));
    }
    if let Some(check) = final_check {
        if check
            .blockers
            .iter()
            .any(|blocker| blocker.contains("final_check_requires_game_root"))
        {
            actions.push(
                "Rerun with --game-root <valid Hearts of Iron IV root>; strict-code-index is mandatory for final GUI writes."
                    .to_string(),
            );
        }
        if check
            .blockers
            .iter()
            .any(|blocker| blocker.contains("strict_code_index_validation_failed"))
        {
            actions.push(
                "Open final_check.artifacts validation_strict_code_index.json, fix every reported syntax/resource/localisation error in the GUI intent or style evidence, then rerun apply-gui-intent --execute --final-check."
                    .to_string(),
            );
        }
        if !check.text_alignment_ok {
            actions.push(
                "Restore every user-visible GUI title, description, and widget label from the intent; do not rename or drop text to make validation pass."
                    .to_string(),
            );
        }
        if !check.gui_output_ok {
            actions.push(
                "Fix scripted_gui window_name, button handler, and localisation key bindings before any file can be accepted."
                    .to_string(),
            );
        }
    }
    if evidence.require_ai_context_contract && !evidence.ai_context_contract_ready {
        actions.push(
            "Run gui-request-workflow or pass --ai-context-contract <gui_ai_context_contract.json>; final GUI writes are blocked until the AI context proves structured-intent-only authority, related-code context, strict gates, and a final-write boundary."
                .to_string(),
        );
    } else if evidence.ai_context_contract_report_available && !evidence.ai_context_contract_ready {
        actions.push(
            "Regenerate gui_ai_context_contract.json; the current contract is present but does not prove the allowed edit surface, forbidden raw Clausewitz output, related-code context, and strict final gates."
                .to_string(),
        );
    }
    if evidence.require_user_text_source
        && (!evidence.user_text_source_explicit || !evidence.user_text_source_ready)
    {
        actions.push(
            "Pass --text-source <original user GUI request> and rerun --final-check so visible GUI strings cannot drift from the user's requested wording."
                .to_string(),
        );
    }
    if let Some(rollback) = rollback {
        if rollback.ok {
            actions.push(
                "Generated files were rolled back because final checks failed; repair the intent or missing evidence before writing again."
                    .to_string(),
            );
        } else {
            actions.push(
                "Rollback failed for at least one file; inspect rollback.blockers before continuing and restore the listed files manually from version control or backups."
                    .to_string(),
            );
        }
    }
    if actions.is_empty() {
        actions.push(
            "If new GUI art, tags, icons, or mount points are required, provide indexed evidence or explicit user approval before rerunning."
                .to_string(),
        );
    }
    actions
}

pub(super) fn apply_gui_intent_recommended_code(
    intent: &GuiIntentFields,
    final_check: Option<&GuiFinalCheckReport>,
    rollback: Option<&GuiRollbackReport>,
    write_error: Option<&str>,
) -> Vec<String> {
    let mut snippets = Vec::new();
    if write_error.is_some() {
        snippets.push(
            "Do not edit final GUI files by hand. Fix the path/overwrite issue, then rerun the same hoi4skill apply-gui-intent command with --force only if overwriting is intentional."
                .to_string(),
        );
    }
    if let Some(check) = final_check {
        if check
            .blockers
            .iter()
            .any(|blocker| blocker.contains("final_check_requires_game_root"))
        {
            snippets.push(
                "hoi4skill apply-gui-intent --mod-root <target mod> --input <gui_intent.md> --style-mod <parent mod> --game-root <valid HOI4 root> --execute --final-check --require-passed"
                    .to_string(),
            );
        }
        if check
            .blockers
            .iter()
            .any(|blocker| blocker.contains("strict_code_index_validation_failed"))
        {
            snippets.push(apply_gui_intent_repair_intent_snippet(intent));
        }
    }
    if rollback.is_some_and(|report| report.ok) {
        snippets.push(
            "The failed generated files were removed/restored. Apply only a repaired hoi4skill.gui_intent.v1; do not paste recovered final Clausewitz into common/, interface/, or localisation/."
                .to_string(),
        );
    }
    if snippets.is_empty() {
        snippets.push(
            "No blocking repair code is needed. Keep future changes in hoi4skill.gui_intent.v1 and rerun --final-check."
                .to_string(),
        );
    }
    snippets
}

pub(super) fn apply_gui_intent_recommended_game_code_json(
    plan: &GuiIntentWritePlan,
    validation: &GuiIntentValidation,
    final_check: Option<&GuiFinalCheckReport>,
    _rollback: Option<&GuiRollbackReport>,
    ok: bool,
) -> String {
    if ok {
        return "[]".to_string();
    }
    if !validation.ok {
        let mut entries = apply_gui_validation_evidence_required_game_code(validation);
        append_apply_gui_asset_registration_candidates(validation, &mut entries);
        return format!("[\n{}\n  ]", entries.join(",\n"));
    }
    let status = if final_check.is_some_and(|check| check.strict_validation_ok) {
        "candidate_verified_before_rollback"
    } else {
        "candidate_unverified_not_written"
    };
    let reason = if final_check.is_some_and(|check| !check.strict_validation_ok) {
        "final_check_failed_or_incomplete"
    } else {
        "rolled_back_after_blocking_gate"
    };
    let mut entries = plan
        .files
        .iter()
        .map(|file| {
            format!(
                "    {{\"role\": {}, \"relative_path\": {}, \"status\": {}, \"written_to_mod\": false, \"must_rerun_final_check\": true, \"reason\": {}, \"code\": {}}}",
                json_str(&file.role),
                json_str(&file.relative_path),
                json_str(status),
                json_str(reason),
                json_str(&file.text),
            )
        })
        .collect::<Vec<_>>();
    append_apply_gui_asset_registration_candidates(validation, &mut entries);
    let entries = entries.join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn apply_gui_validation_evidence_required_game_code(
    validation: &GuiIntentValidation,
) -> Vec<String> {
    let evidence_text = if validation.blockers.is_empty() {
        "missing apply-gui-intent evidence".to_string()
    } else {
        validation.blockers.join(", ")
    };
    vec![format!(
        "    {{\"role\": {}, \"relative_path\": {}, \"status\": {}, \"written_to_mod\": false, \"must_rerun_final_check\": true, \"reason\": {}, \"code\": {}}}",
        json_str("apply_gui_evidence_required"),
        json_str(".hoi4skill/apply_gui_evidence_required.md"),
        json_str("blocked_no_clausewitz_candidate"),
        json_str("validation_blockers_prevent_final_gui_code_candidates"),
        json_str(&format!(
            "No final GUI code is recommended while apply-gui-intent validation blockers are unresolved: `{evidence_text}`. Fix the intent, choose indexed resources, register approved assets, or provide parent-mod style evidence, then rerun apply-gui-intent --execute --final-check."
        )),
    )]
}

pub(super) fn append_apply_gui_asset_registration_candidates(
    validation: &GuiIntentValidation,
    entries: &mut Vec<String>,
) {
    for todo in &validation.asset_todo {
        entries.push(format!(
            "    {{\"role\": {}, \"relative_path\": {}, \"status\": {}, \"written_to_mod\": false, \"must_rerun_final_check\": true, \"reason\": {}, \"code\": {}}}",
            json_str("gui_asset_registration_candidate"),
            json_str(&todo.suggested_gfx_file),
            json_str("candidate_only_not_written"),
            json_str("new_gui_asset_requires_user_authorization_and_image_file"),
            json_str(&format!(
                "spriteTypes = {{\n\tspriteType = {{\n\t\tname = \"{}\"\n\t\ttexturefile = \"{}\"\n\t}}\n}}\n# Required before use: create/approve the transparent image asset, verify dimensions, then rerun strict-code-index and GUI output audit.\n",
                todo.sprite,
                todo.suggested_texturefile,
            )),
        ));
    }
}

pub(super) fn apply_gui_intent_repair_intent_snippet(intent: &GuiIntentFields) -> String {
    let gui_kind = intent.gui_kind.as_deref().unwrap_or("standalone");
    let id_prefix = intent.id_prefix.as_deref().unwrap_or("<safe_prefix>");
    let scripted_gui_id = intent.scripted_gui_id.as_deref().unwrap_or("<prefix>_gui");
    let window_name = intent.window_name.as_deref().unwrap_or("<prefix>_window");
    let title = intent.title.as_deref().unwrap_or("<visible title>");
    let description = intent
        .description
        .as_deref()
        .unwrap_or("<visible description>");
    let open_flag = intent.open_flag.as_deref().unwrap_or("open_<prefix>");
    let close_button = intent
        .close_button
        .as_deref()
        .unwrap_or("close_<prefix>_click");
    let open_effect = intent.open_effect.as_deref().unwrap_or("open_<prefix>_gui");
    let close_effect = intent
        .close_effect
        .as_deref()
        .unwrap_or("close_<prefix>_gui");
    format!(
        "```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: {gui_kind}\nid_prefix: {id_prefix}\nscripted_gui_id: {scripted_gui_id}\nwindow_name: {window_name}\ntitle: {title}\ndescription: {description}\nstate_protocol:\n  open_flag: {open_flag}\n  close_button: {close_button}\nscripted_effects:\n  open_effect: {open_effect}\n  close_effect: {close_effect}\nwidgets:\n  - id: <verified_button_id>\n    type: button\n    localisation: <visible label preserved from user request>\n    sprite: <indexed_GFX_sprite_or_omit>\n    click_effect: <verified_scripted_effect_id>\nlocalisation_placeholders:\n  - <only unresolved icons flags leaders colors cosmetic tags>\nquestions_for_user:\n  - <ask for exact missing sprite/tag/mount evidence instead of guessing>\n```"
    )
}

pub(super) fn gui_final_check_report_json(report: &GuiFinalCheckReport) -> String {
    format!(
        "{{\"ok\": {}, \"required\": {}, \"reports_dir\": {}, \"game_root\": {}, \"changed_files\": {}, \"gui_output_ok\": {}, \"gfx_audit_ok\": {}, \"text_alignment_ok\": {}, \"text_source\": {}, \"expected_visible_text_count\": {}, \"expected_visible_texts\": {}, \"text_alignment_missing_count\": {}, \"strict_validation_ok\": {}, \"error_log_ok\": {}, \"error_log_gui_diagnostic_count\": {}, \"error_log_gui_diagnostics\": {}, \"blocking_count\": {}, \"blockers\": {}, \"artifacts\": {}}}",
        json_bool(report.ok),
        json_bool(report.required),
        json_str(&report.reports_dir.display().to_string()),
        json_optional_str(report.game_root.as_ref().map(|path| path.display().to_string()).as_deref()),
        json_array(&report.changed_files),
        json_bool(report.gui_output_ok),
        json_bool(report.gfx_audit_ok),
        json_bool(report.text_alignment_ok),
        json_str(&report.text_source.display().to_string()),
        report.expected_visible_texts.len(),
        json_array(&report.expected_visible_texts),
        report.text_alignment_missing_count,
        json_bool(report.strict_validation_ok),
        json_bool(report.error_log_ok),
        report.error_log_gui_diagnostic_count,
        json_array(&report.error_log_gui_diagnostics),
        report.blockers.len(),
        json_array(&report.blockers),
        json_array(&report.artifacts),
    )
}

pub(super) fn gui_style_runtime_template_summary_json(
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    let Some(template) = template else {
        return "null".to_string();
    };
    let fonts = template.fonts.iter().take(8).cloned().collect::<Vec<_>>();
    let sprites = template.sprites.iter().take(8).cloned().collect::<Vec<_>>();
    let button_sprites = template
        .button_sprites
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let close_sprites = template
        .close_sprites
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let panel_sprites = template
        .panel_sprites
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let tab_sprites = template
        .tab_sprites
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let map_sprites = template
        .map_sprites
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let parent_window_tokens = template
        .parent_window_tokens
        .iter()
        .take(8)
        .cloned()
        .collect::<Vec<_>>();
    let structure_signatures = template
        .structure_signatures
        .iter()
        .take(16)
        .cloned()
        .collect::<Vec<_>>();
    let component_templates = template
        .component_templates
        .iter()
        .take(16)
        .cloned()
        .collect::<Vec<_>>();
    let style_evidence = template
        .style_evidence
        .iter()
        .take(12)
        .cloned()
        .collect::<Vec<_>>();
    let style_token_evidence = template
        .style_token_evidence
        .iter()
        .take(20)
        .cloned()
        .collect::<Vec<_>>();
    let control_type_evidence = template
        .control_type_evidence
        .iter()
        .take(20)
        .cloned()
        .collect::<Vec<_>>();
    format!(
        "{{\"fonts\": {}, \"sprites\": {}, \"button_sprites\": {}, \"close_sprites\": {}, \"panel_sprites\": {}, \"tab_sprites\": {}, \"map_sprites\": {}, \"parent_window_tokens\": {}, \"structure_signatures\": {}, \"component_templates\": {}, \"style_evidence\": {}, \"style_token_evidence\": {}, \"control_type_evidence\": {}}}",
        json_array(&fonts),
        json_array(&sprites),
        json_array(&button_sprites),
        json_array(&close_sprites),
        json_array(&panel_sprites),
        json_array(&tab_sprites),
        json_array(&map_sprites),
        json_array(&parent_window_tokens),
        json_array(&structure_signatures),
        json_array(&component_templates),
        json_array(&style_evidence),
        json_array(&style_token_evidence),
        json_array(&control_type_evidence),
    )
}

pub(super) fn gui_style_runtime_template_evidence_json(
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    template
        .map(|template| {
            json_array(
                &template
                    .style_evidence
                    .iter()
                    .take(40)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or_else(|| "[]".to_string())
}

pub(super) fn gui_style_runtime_template_token_evidence_json(
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    template
        .map(|template| {
            json_array(
                &template
                    .style_token_evidence
                    .iter()
                    .take(80)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or_else(|| "[]".to_string())
}

pub(super) fn gui_style_runtime_template_control_type_evidence_json(
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    template
        .map(|template| {
            json_array(
                &template
                    .control_type_evidence
                    .iter()
                    .take(80)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .unwrap_or_else(|| "[]".to_string())
}

#[derive(Clone, Debug)]
pub(super) struct GuiOutputAudit {
    pub(super) ok: bool,
    pub(super) strict_code_index: bool,
    pub(super) style_audit_requested: bool,
    pub(super) plan_audit_requested: bool,
    pub(super) plan_audit_ready: bool,
    pub(super) plan_audit_matches: Vec<String>,
    pub(super) plan_audit_missing: Vec<String>,
    pub(super) style_token_reuse_ready: bool,
    pub(super) style_token_match_count: usize,
    pub(super) style_token_matches: Vec<String>,
    pub(super) style_token_missing: Vec<String>,
    pub(super) style_structure_reuse_ready: bool,
    pub(super) style_structure_match_count: usize,
    pub(super) style_structure_matches: Vec<String>,
    pub(super) style_structure_missing: Vec<String>,
    pub(super) style_component_reuse_ready: bool,
    pub(super) style_component_match_count: usize,
    pub(super) style_component_matches: Vec<String>,
    pub(super) style_component_missing: Vec<String>,
    pub(super) checked_scripted_gui_files: Vec<String>,
    pub(super) scripted_gui_count: usize,
    pub(super) interface_name_count: usize,
    pub(super) interface_control_type_counts: Vec<(String, usize)>,
    pub(super) interface_layout_issues: Vec<String>,
    pub(super) localisation_key_count: usize,
    pub(super) interface_sprite_ref_count: usize,
    pub(super) blockers: Vec<String>,
    pub(super) questions: Vec<String>,
    pub(super) recommended_syntax: Vec<String>,
    pub(super) recommended_game_code: Vec<GuiRequestGameCodeCandidate>,
    pub(super) warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiOutputAuditExpected {
    pub(super) scripted_gui_id: Option<String>,
    pub(super) window_name: Option<String>,
    pub(super) click_targets: Vec<String>,
    pub(super) open_effect: Option<String>,
    pub(super) close_effect: Option<String>,
    pub(super) open_flag: Option<String>,
    pub(super) source_reports: Vec<String>,
}

impl GuiOutputAuditExpected {
    pub(super) fn has_any(&self) -> bool {
        self.scripted_gui_id.is_some()
            || self.window_name.is_some()
            || !self.click_targets.is_empty()
            || self.open_effect.is_some()
            || self.close_effect.is_some()
            || self.open_flag.is_some()
    }
}

#[derive(Clone, Debug)]
pub(super) struct GuiLayoutWidget {
    pub(super) relative_path: String,
    pub(super) control_type: String,
    pub(super) name: Option<String>,
    pub(super) line: usize,
    pub(super) x: Option<i32>,
    pub(super) y: Option<i32>,
    pub(super) width: Option<i32>,
    pub(super) height: Option<i32>,
}

impl GuiLayoutWidget {
    pub(super) fn location(&self) -> String {
        format!("{}:line{}", self.relative_path, self.line)
    }

    pub(super) fn display_name(&self) -> String {
        self.name
            .clone()
            .unwrap_or_else(|| format!("{}@{}", self.control_type, self.location()))
    }
}

pub(super) fn gui_output_audit_for_paths_with_style(
    mod_root: &Path,
    changed_paths: &[String],
    style_template: Option<&GuiStyleRuntimeTemplate>,
    expected: Option<&GuiOutputAuditExpected>,
) -> Result<GuiOutputAudit, String> {
    gui_output_audit_for_paths_with_index(mod_root, changed_paths, None, style_template, expected)
}

pub(super) fn gui_output_audit_for_paths_with_index(
    mod_root: &Path,
    changed_paths: &[String],
    strict_index: Option<&GameIndex>,
    style_template: Option<&GuiStyleRuntimeTemplate>,
    expected: Option<&GuiOutputAuditExpected>,
) -> Result<GuiOutputAudit, String> {
    let changed = changed_paths
        .iter()
        .map(|path| path.replace('\\', "/"))
        .collect::<BTreeSet<_>>();
    let all_scripted_gui_files = collect_profile_files_relative(
        mod_root,
        &mod_root.join("common").join("scripted_guis"),
        &["txt"],
        5000,
    )?;
    let scripted_gui_files = if changed.is_empty() {
        all_scripted_gui_files.clone()
    } else {
        all_scripted_gui_files
            .into_iter()
            .filter(|path| changed.contains(path))
            .collect::<Vec<_>>()
    };
    let interface_files =
        collect_profile_files_relative(mod_root, &mod_root.join("interface"), &["gui"], 5000)?;
    let loc_files = collect_profile_files_relative(
        mod_root,
        &mod_root.join("localisation"),
        &["yml", "yaml"],
        10000,
    )?;
    let scripted_effect_files = collect_profile_files_relative(
        mod_root,
        &mod_root.join("common").join("scripted_effects"),
        &["txt"],
        5000,
    )?;

    let mut scripted_guis = Vec::new();
    for relative in &scripted_gui_files {
        scripted_guis.extend(parse_scripted_gui_entries(
            mod_root,
            &mod_root.join(slash_path_to_native(relative)),
        )?);
    }
    let mut interface_window_names = Vec::new();
    let mut interface_element_names = BTreeSet::new();
    let mut interface_text_keys = BTreeSet::new();
    let mut interface_sprite_refs = BTreeSet::new();
    let mut interface_font_refs = BTreeSet::new();
    let mut interface_structure_signatures = BTreeSet::new();
    let mut interface_component_templates = BTreeSet::new();
    let mut interface_control_type_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut interface_layout_widgets = Vec::new();
    for relative in &interface_files {
        let path = mod_root.join(slash_path_to_native(relative));
        let text = read_utf8_lossy(&path)?;
        interface_layout_widgets.extend(parse_gui_layout_widgets(&text, relative));
        for name in parse_gui_window_names(&path)? {
            push_capped_unique(&mut interface_window_names, name.clone(), 10000);
            interface_element_names.insert(name);
        }
        for text_key in parse_gui_text_keys(&text) {
            interface_text_keys.insert(text_key);
        }
        for sprite in parse_gui_sprite_refs(&text) {
            interface_sprite_refs.insert(sprite);
        }
        for font in parse_gui_font_refs(&text) {
            interface_font_refs.insert(font);
        }
        for signature in gui_style_structure_signatures_from_text(&text) {
            interface_structure_signatures.insert(signature);
        }
        for component in gui_style_component_templates_from_text(&text) {
            interface_component_templates.insert(component);
        }
        for control_type in parse_gui_control_type_refs(&text) {
            *interface_control_type_counts
                .entry(control_type)
                .or_insert(0) += 1;
        }
    }
    let mut localisation_keys = BTreeSet::new();
    for relative in &loc_files {
        let text = read_utf8_lossy(&mod_root.join(slash_path_to_native(relative)))?;
        localisation_keys.extend(parse_localisation_keys(&text));
    }
    let scripted_effect_ids =
        gui_output_collect_scripted_effect_ids(mod_root, &scripted_effect_files)?;
    let scripted_effect_text = gui_output_collect_text(mod_root, &scripted_effect_files)?;
    let enforce_action_helper_registration =
        expected.is_some_and(GuiOutputAuditExpected::has_any) || !scripted_effect_files.is_empty();
    let interface_container_names = interface_layout_widgets
        .iter()
        .filter(|widget| widget.control_type == "containerWindowType")
        .filter_map(|widget| widget.name.clone())
        .collect::<BTreeSet<_>>();

    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    let mut warnings = Vec::new();
    if scripted_gui_files.is_empty() {
        warnings.push("no_changed_scripted_gui_files_to_audit".to_string());
    }
    let (style_token_reuse_ready, style_token_matches, style_token_missing) =
        gui_output_style_token_usage(
            style_template,
            &interface_font_refs,
            &interface_sprite_refs,
            &interface_control_type_counts,
            &scripted_guis,
        );
    if style_template.is_some() && !style_token_reuse_ready {
        blockers.push("style_token_reuse_not_observed_in_output".to_string());
        for missing in &style_token_missing {
            blockers.push(format!("style_reuse_missing:{missing}"));
        }
        questions.push(
            "Generated GUI output did not reuse enough parent-mod style tokens. Rerun apply-gui-intent with the style template package or choose indexed parent-mod font/sprite/control evidence before accepting final files."
                .to_string(),
        );
    }
    let (style_structure_reuse_ready, style_structure_matches, style_structure_missing) =
        gui_output_style_structure_usage(style_template, &interface_structure_signatures);
    if style_template.is_some() && !style_structure_reuse_ready {
        blockers.push("style_structure_reuse_not_observed_in_output".to_string());
        for missing in &style_structure_missing {
            blockers.push(format!("style_structure_missing:{missing}"));
        }
        questions.push(
            "Generated GUI output does not match enough parent-mod structural signatures. Reuse an indexed parent-mod window/control family, close/action button pattern, text area, or panel sprite before accepting final files."
                .to_string(),
        );
    }
    let (style_component_reuse_ready, style_component_matches, style_component_missing) =
        gui_output_style_component_usage(style_template, &interface_component_templates);
    if style_template.is_some() && !style_component_reuse_ready {
        blockers.push("style_component_reuse_not_observed_in_output".to_string());
        for missing in &style_component_missing {
            blockers.push(format!("style_component_missing:{missing}"));
        }
        questions.push(
            "Generated GUI output does not match enough parent-mod component templates. Reuse an indexed parent-mod component family such as titlebar_close, list_detail_scroll, pagination_buttons, filter_list, or progress_action before accepting final files."
                .to_string(),
        );
    }
    let interface_layout_issues = gui_output_layout_issues(&interface_layout_widgets);
    for issue in &interface_layout_issues {
        blockers.push(issue.clone());
    }
    for control_type in interface_control_type_counts.keys() {
        if !gui_output_audit_control_type_supported(control_type) {
            blockers.push(format!("interface_control_type_unsupported:{control_type}"));
            questions.push(format!(
                "Interface control `{control_type}` is not in the GUI writer support matrix. Add a writer and same-control style evidence before accepting this output."
            ));
        }
    }
    for entry in &scripted_guis {
        match entry.window_name.as_deref() {
            Some(window) if interface_window_names.iter().any(|name| name == window) => {}
            Some(window) => blockers.push(format!(
                "scripted_gui_window_missing_interface:{}:{}",
                entry.id, window
            )),
            None => blockers.push(format!("scripted_gui_missing_window_name:{}", entry.id)),
        }
        for effect in &entry.effect_tokens {
            let element = gui_button_name_from_click(effect);
            if !interface_element_names.contains(&element) {
                blockers.push(format!(
                    "scripted_gui_click_handler_missing_interface_button:{}:{}",
                    entry.id, effect
                ));
            }
        }
        for call in &entry.action_effect_calls {
            if enforce_action_helper_registration && !scripted_effect_ids.contains(call) {
                blockers.push(format!(
                    "scripted_gui_action_helper_missing_scripted_effect:{}:{}",
                    entry.id, call
                ));
                questions.push(format!(
                    "scripted_gui `{}` calls action helper `{call}`, but common/scripted_effects does not define `{call}`. Register it before accepting this GUI.",
                    entry.id
                ));
            }
        }
    }
    let scripted_gui_window_refs = scripted_guis
        .iter()
        .filter_map(|entry| entry.window_name.as_deref())
        .collect::<BTreeSet<_>>();
    let changed_interface_files = changed
        .iter()
        .any(|path| path.starts_with("interface/") && path.ends_with(".gui"));
    if changed_interface_files
        && scripted_gui_window_refs.is_empty()
        && !interface_window_names.is_empty()
    {
        for window in &interface_window_names {
            blockers.push(format!(
                "interface_window_unregistered_in_scripted_guis:{window}"
            ));
            questions.push(format!(
                "Interface window `{window}` exists but no changed common/scripted_guis entry references it. Register it through scripted_gui window_name before accepting the GUI."
            ));
        }
    }
    for key in &interface_text_keys {
        if looks_like_gui_localisation_key(key) && !localisation_keys.contains(key) {
            blockers.push(format!("interface_text_missing_localisation:{key}"));
        }
    }
    for sprite in &interface_sprite_refs {
        if gui_output_sprite_ref_unresolved_template(sprite) {
            blockers.push(format!("interface_sprite_unresolved_template:{sprite}"));
        } else if gui_output_sprite_ref_invalid_token(sprite) {
            blockers.push(format!("interface_sprite_invalid_token:{sprite}"));
        } else if let Some(index) = strict_index {
            if !index.sprites.contains(sprite) {
                blockers.push(format!(
                    "interface_sprite_unknown_in_strict_code_index:{sprite}"
                ));
                let candidates = nearest_or_first_string_candidates(
                    sprite,
                    index.sprites.iter().map(String::as_str),
                    8,
                );
                let candidate_text = if candidates.is_empty() {
                    "No indexed GUI sprite candidates were found.".to_string()
                } else {
                    format!("Candidate indexed sprites: {}.", candidates.join(", "))
                };
                questions.push(format!(
                    "GUI sprite `{sprite}` is not indexed by strict-code-index. {candidate_text} Choose an existing sprite or register the asset before accepting this GUI output."
                ));
            }
        }
    }
    let (plan_audit_ready, plan_audit_matches, plan_audit_missing) = gui_output_plan_audit(
        expected,
        &scripted_guis,
        &interface_container_names,
        &interface_element_names,
        &scripted_effect_ids,
        &scripted_effect_text,
        &mut blockers,
        &mut questions,
    );
    blockers.sort();
    blockers.dedup();
    questions.sort();
    questions.dedup();
    let recommended_syntax = gui_output_audit_recommended_syntax(&blockers);
    let recommended_game_code = gui_output_audit_recommended_game_code(&blockers);
    warnings.sort();
    warnings.dedup();
    Ok(GuiOutputAudit {
        ok: blockers.is_empty(),
        strict_code_index: strict_index.is_some(),
        style_audit_requested: style_template.is_some(),
        plan_audit_requested: expected.is_some_and(GuiOutputAuditExpected::has_any),
        plan_audit_ready,
        plan_audit_matches,
        plan_audit_missing,
        style_token_reuse_ready,
        style_token_match_count: style_token_matches.len(),
        style_token_matches,
        style_token_missing,
        style_structure_reuse_ready,
        style_structure_match_count: style_structure_matches.len(),
        style_structure_matches,
        style_structure_missing,
        style_component_reuse_ready,
        style_component_match_count: style_component_matches.len(),
        style_component_matches,
        style_component_missing,
        checked_scripted_gui_files: scripted_gui_files,
        scripted_gui_count: scripted_guis.len(),
        interface_name_count: interface_element_names.len(),
        interface_control_type_counts: interface_control_type_counts.into_iter().collect(),
        interface_layout_issues,
        localisation_key_count: localisation_keys.len(),
        interface_sprite_ref_count: interface_sprite_refs.len(),
        blockers,
        questions,
        recommended_syntax,
        recommended_game_code,
        warnings,
    })
}

pub(super) fn parse_gui_text_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        for value in assignment_values(line, "text") {
            push_capped_unique(&mut keys, value, 10000);
        }
    }
    keys
}

pub(super) fn gui_output_style_token_usage(
    style_template: Option<&GuiStyleRuntimeTemplate>,
    interface_font_refs: &BTreeSet<String>,
    interface_sprite_refs: &BTreeSet<String>,
    interface_control_type_counts: &BTreeMap<String, usize>,
    scripted_guis: &[ScriptedGuiEntry],
) -> (bool, Vec<String>, Vec<String>) {
    let Some(template) = style_template else {
        return (true, Vec::new(), Vec::new());
    };
    let mut matches = Vec::new();
    let mut missing = Vec::new();
    let font_match = template
        .fonts
        .iter()
        .find(|font| interface_font_refs.contains(*font));
    if let Some(font) = font_match {
        matches.push(format!("font:{font}"));
    } else if !template.fonts.is_empty() {
        missing.push("font".to_string());
    }
    let mut style_sprites = BTreeSet::new();
    for sprite in template
        .sprites
        .iter()
        .chain(template.button_sprites.iter())
        .chain(template.close_sprites.iter())
        .chain(template.panel_sprites.iter())
        .chain(template.tab_sprites.iter())
        .chain(template.map_sprites.iter())
    {
        style_sprites.insert(sprite.as_str());
    }
    let sprite_match = style_sprites
        .iter()
        .find(|sprite| interface_sprite_refs.contains(**sprite));
    if let Some(sprite) = sprite_match {
        matches.push(format!("sprite:{sprite}"));
    } else if !style_sprites.is_empty() {
        missing.push("sprite".to_string());
    }
    let control_match = interface_control_type_counts.keys().find(|control_type| {
        template
            .control_type_evidence
            .iter()
            .any(|item| gui_output_style_control_evidence_matches(control_type, item))
    });
    if let Some(control_type) = control_match {
        matches.push(format!("control_type:{control_type}"));
    } else if !template.control_type_evidence.is_empty() {
        missing.push("control_type".to_string());
    }
    let output_parent_tokens = scripted_guis
        .iter()
        .filter_map(|entry| entry.parent_window_token.as_deref())
        .collect::<BTreeSet<_>>();
    if !output_parent_tokens.is_empty() {
        if let Some(parent) = template
            .parent_window_tokens
            .iter()
            .find(|token| output_parent_tokens.contains(token.as_str()))
        {
            matches.push(format!("parent_window_token:{parent}"));
        } else {
            missing.push("parent_window_token".to_string());
        }
    }
    missing.sort();
    missing.dedup();
    matches.sort();
    matches.dedup();
    (missing.is_empty(), matches, missing)
}

pub(super) fn gui_output_style_control_evidence_matches(
    output_control_type: &str,
    evidence: &str,
) -> bool {
    if evidence.starts_with(&format!("control_type:{output_control_type}:")) {
        return true;
    }
    let Some(rest) = evidence.strip_prefix("control_type:") else {
        return false;
    };
    let Some((intent_type, _)) = rest.split_once(':') else {
        return false;
    };
    gui_control_type_clausewitz_nodes()
        .into_iter()
        .find(|(candidate, _)| *candidate == intent_type)
        .is_some_and(|(_, nodes)| nodes.contains(&output_control_type))
}

pub(super) fn gui_output_style_structure_usage(
    style_template: Option<&GuiStyleRuntimeTemplate>,
    output_signatures: &BTreeSet<String>,
) -> (bool, Vec<String>, Vec<String>) {
    let Some(template) = style_template else {
        return (true, Vec::new(), Vec::new());
    };
    if template.structure_signatures.is_empty() {
        return (true, Vec::new(), Vec::new());
    }
    let mut matches = template
        .structure_signatures
        .iter()
        .filter(|signature| output_signatures.contains(*signature))
        .cloned()
        .collect::<Vec<_>>();
    matches.sort();
    matches.dedup();
    let mut missing = template
        .structure_signatures
        .iter()
        .filter(|signature| !output_signatures.contains(*signature))
        .take(24)
        .cloned()
        .collect::<Vec<_>>();
    missing.sort();
    missing.dedup();
    let required_matches = template.structure_signatures.len().min(2);
    (matches.len() >= required_matches, matches, missing)
}

pub(super) fn gui_output_style_component_usage(
    style_template: Option<&GuiStyleRuntimeTemplate>,
    output_components: &BTreeSet<String>,
) -> (bool, Vec<String>, Vec<String>) {
    let Some(template) = style_template else {
        return (true, Vec::new(), Vec::new());
    };
    if template.component_templates.is_empty() {
        return (true, Vec::new(), Vec::new());
    }
    let mut matches = template
        .component_templates
        .iter()
        .filter(|component| output_components.contains(*component))
        .cloned()
        .collect::<Vec<_>>();
    matches.sort();
    matches.dedup();
    let mut missing = template
        .component_templates
        .iter()
        .filter(|component| !output_components.contains(*component))
        .take(24)
        .cloned()
        .collect::<Vec<_>>();
    missing.sort();
    missing.dedup();
    (!matches.is_empty(), matches, missing)
}

pub(super) fn parse_gui_sprite_refs(text: &str) -> Vec<String> {
    let mut sprites = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        for key in ["spriteType", "quadTextureSprite"] {
            for value in assignment_values(line, key) {
                push_capped_unique(&mut sprites, value, 10000);
            }
        }
    }
    sprites
}

pub(super) fn parse_gui_font_refs(text: &str) -> Vec<String> {
    let mut fonts = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        for key in ["font", "buttonFont"] {
            for value in assignment_values(line, key) {
                push_capped_unique(&mut fonts, value, 10000);
            }
        }
    }
    fonts
}

pub(super) fn parse_gui_control_type_refs(text: &str) -> Vec<String> {
    let mut controls = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("");
        let bytes = line.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i].is_ascii_alphabetic() {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let token = &line[start..i];
                let mut after_token = i;
                while after_token < bytes.len() && bytes[after_token].is_ascii_whitespace() {
                    after_token += 1;
                }
                if token.ends_with("Type")
                    && after_token < bytes.len()
                    && bytes[after_token] == b'='
                    && gui_control_assignment_opens_block(bytes, after_token + 1)
                    && controls.len() < 10000
                {
                    controls.push(token.to_string());
                }
            } else {
                i += 1;
            }
        }
    }
    controls
}

pub(super) fn parse_gui_layout_widgets(text: &str, relative_path: &str) -> Vec<GuiLayoutWidget> {
    let mut widgets = Vec::new();
    let mut stack: Vec<(GuiLayoutWidget, i32)> = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(control_type) = gui_control_type_assignment_on_line(line) {
            stack.push((
                GuiLayoutWidget {
                    relative_path: relative_path.to_string(),
                    control_type,
                    name: None,
                    line: idx + 1,
                    x: None,
                    y: None,
                    width: None,
                    height: None,
                },
                0,
            ));
        }
        if let Some((widget, _)) = stack.last_mut() {
            gui_layout_widget_absorb_line(widget, line);
        }
        let delta = brace_delta(line);
        for (_, depth) in &mut stack {
            *depth += delta;
        }
        while stack.last().is_some_and(|(_, depth)| *depth <= 0) {
            if let Some((widget, _)) = stack.pop() {
                widgets.push(widget.clone());
            }
        }
    }
    while let Some((widget, _)) = stack.pop() {
        widgets.push(widget);
    }
    widgets
}

pub(super) fn gui_control_type_assignment_on_line(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let token = &line[start..i];
            let mut after_token = i;
            while after_token < bytes.len() && bytes[after_token].is_ascii_whitespace() {
                after_token += 1;
            }
            if token.ends_with("Type")
                && after_token < bytes.len()
                && bytes[after_token] == b'='
                && gui_control_assignment_opens_block(bytes, after_token + 1)
            {
                return Some(token.to_string());
            }
        } else {
            i += 1;
        }
    }
    None
}

pub(super) fn gui_layout_widget_absorb_line(widget: &mut GuiLayoutWidget, line: &str) {
    if widget.name.is_none() {
        widget.name = large_mod_assignment_value(line, "name");
    }
    if widget.x.is_none() || widget.y.is_none() {
        if let Some((x, y)) = gui_assignment_xy_pair(line, "position", "x", "y") {
            widget.x = Some(x);
            widget.y = Some(y);
        }
    }
    if widget.width.is_none() || widget.height.is_none() {
        if let Some((width, height)) = gui_assignment_xy_pair(line, "size", "width", "height") {
            widget.width = Some(width);
            widget.height = Some(height);
        } else if let (Some(width), Some(height)) = (
            gui_assignment_i32(line, "maxWidth"),
            gui_assignment_i32(line, "maxHeight"),
        ) {
            widget.width = Some(width);
            widget.height = Some(height);
        }
    }
}

pub(super) fn gui_assignment_xy_pair(
    line: &str,
    key: &str,
    x_key: &str,
    y_key: &str,
) -> Option<(i32, i32)> {
    let idx = line.find(key)?;
    let tail = &line[idx + key.len()..];
    let x = gui_assignment_i32(tail, x_key)?;
    let y = gui_assignment_i32(tail, y_key)?;
    Some((x, y))
}

pub(super) fn gui_assignment_i32(line: &str, key: &str) -> Option<i32> {
    large_mod_assignment_value(line, key)?.parse::<i32>().ok()
}

pub(super) fn gui_output_layout_issues(widgets: &[GuiLayoutWidget]) -> Vec<String> {
    let mut issues = Vec::new();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for widget in widgets {
        let location = widget.location();
        let Some(name) = widget.name.as_deref() else {
            push_capped_unique(
                &mut issues,
                format!(
                    "interface_layout_missing_name:{location}:{}",
                    widget.control_type
                ),
                2000,
            );
            continue;
        };
        if let Some(first) = names.insert(name.to_string(), location.clone()) {
            push_capped_unique(
                &mut issues,
                format!("interface_layout_duplicate_name:{name}:{first}:{location}"),
                2000,
            );
        }
        if widget.x.is_some_and(|x| x < 0) || widget.y.is_some_and(|y| y < 0) {
            push_capped_unique(
                &mut issues,
                format!("interface_layout_negative_position:{name}:{location}"),
                2000,
            );
        }
        if widget.width.is_some_and(|width| width <= 0)
            || widget.height.is_some_and(|height| height <= 0)
        {
            push_capped_unique(
                &mut issues,
                format!("interface_layout_invalid_size:{name}:{location}"),
                2000,
            );
        }
    }
    for (idx, left) in widgets.iter().enumerate() {
        for right in widgets.iter().skip(idx + 1) {
            if left.relative_path != right.relative_path {
                continue;
            }
            if gui_layout_widgets_overlap(left, right) {
                push_capped_unique(
                    &mut issues,
                    format!(
                        "interface_layout_rect_overlap:{}:{}:{}",
                        left.relative_path,
                        left.display_name(),
                        right.display_name()
                    ),
                    2000,
                );
            }
        }
    }
    issues
}

pub(super) fn gui_layout_widgets_overlap(left: &GuiLayoutWidget, right: &GuiLayoutWidget) -> bool {
    if left.control_type == "containerWindowType" || right.control_type == "containerWindowType" {
        return false;
    }
    let (Some(lx), Some(ly), Some(lw), Some(lh), Some(rx), Some(ry), Some(rw), Some(rh)) = (
        left.x,
        left.y,
        left.width,
        left.height,
        right.x,
        right.y,
        right.width,
        right.height,
    ) else {
        return false;
    };
    if lw <= 0 || lh <= 0 || rw <= 0 || rh <= 0 {
        return false;
    }
    lx < rx + rw && lx + lw > rx && ly < ry + rh && ly + lh > ry
}

pub(super) fn gui_control_assignment_opens_block(bytes: &[u8], mut index: usize) -> bool {
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index < bytes.len() && bytes[index] == b'{'
}

pub(super) fn gui_output_audit_control_type_supported(control_type: &str) -> bool {
    matches!(
        control_type,
        "containerWindowType"
            | "buttonType"
            | "instantTextBoxType"
            | "iconType"
            | "progressbarType"
            | "checkboxType"
            | "listboxType"
            | "scrollbarType"
            | "editBoxType"
            | "gridBoxType"
            | "dropDownBoxType"
            | "dropdownType"
            | "comboBoxType"
            | "overlappingElementsBoxType"
    )
}

pub(super) fn gui_output_audit_control_counts_json(audit: &GuiOutputAudit) -> String {
    let entries = audit
        .interface_control_type_counts
        .iter()
        .map(|(control_type, count)| {
            format!(
                "    {{\"control_type\": {}, \"count\": {}, \"writer_supported\": {}}}",
                json_str(control_type),
                count,
                json_bool(gui_output_audit_control_type_supported(control_type)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn gui_output_sprite_ref_unresolved_template(value: &str) -> bool {
    value.contains('<')
        || value.contains('>')
        || value.eq_ignore_ascii_case("todo")
        || value.eq_ignore_ascii_case("null")
}

pub(super) fn gui_output_sprite_ref_invalid_token(value: &str) -> bool {
    value.is_empty()
        || value.contains("【")
        || value.contains("】")
        || value.contains('{')
        || value.contains('}')
        || value.contains('=')
        || value
            .chars()
            .any(|ch| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.')))
}

pub(super) fn parse_localisation_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("l_") {
            continue;
        }
        if let Some((key, _)) = line.split_once(':') {
            let key = key.trim();
            if !key.is_empty() {
                push_capped_unique(&mut keys, key.to_string(), 20000);
            }
        }
    }
    keys
}

pub(super) fn looks_like_gui_localisation_key(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
        && value.chars().any(|ch| ch == '_')
}

pub(super) fn gui_output_expected_from_intent(intent: &GuiIntentFields) -> GuiOutputAuditExpected {
    let mut expected = GuiOutputAuditExpected::default();
    gui_output_set_expected_value(
        &mut expected.scripted_gui_id,
        intent.scripted_gui_id.as_deref(),
    );
    gui_output_set_expected_value(&mut expected.window_name, intent.window_name.as_deref());
    gui_output_set_expected_value(&mut expected.open_effect, intent.open_effect.as_deref());
    gui_output_set_expected_value(&mut expected.close_effect, intent.close_effect.as_deref());
    gui_output_set_expected_value(&mut expected.open_flag, intent.open_flag.as_deref());
    for widget in &intent.widgets {
        if gui_intent_widget_is_clickable(widget) {
            gui_output_push_expected(&mut expected.click_targets, Some(widget.id.as_str()));
        }
    }
    if expected.has_any() {
        expected
            .source_reports
            .push("apply_gui_intent.in_memory_intent".to_string());
    }
    expected
}

pub(super) fn gui_output_expected_from_reports(
    apply_report_path: Option<&Path>,
    apply_report_text: Option<&str>,
    runtime_open_plan_path: Option<&Path>,
    runtime_open_plan_text: Option<&str>,
) -> GuiOutputAuditExpected {
    let mut expected = GuiOutputAuditExpected::default();
    if let Some(text) = apply_report_text {
        gui_output_set_expected_value(
            &mut expected.scripted_gui_id,
            status_json_string_field(text, "scripted_gui_id").as_deref(),
        );
        gui_output_set_expected_value(
            &mut expected.window_name,
            status_json_string_field(text, "window_name").as_deref(),
        );
        if expected.has_any() {
            expected.source_reports.push(
                apply_report_path
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "apply_report".to_string()),
            );
        }
    }
    if let Some(text) = runtime_open_plan_text {
        gui_output_set_expected_value(
            &mut expected.window_name,
            status_json_string_field(text, "window_name").as_deref(),
        );
        gui_output_push_expected(
            &mut expected.click_targets,
            status_json_string_field(text, "click_target").as_deref(),
        );
        gui_output_set_expected_value(
            &mut expected.open_effect,
            status_json_string_field(text, "open_effect").as_deref(),
        );
        gui_output_set_expected_value(
            &mut expected.open_flag,
            status_json_string_field(text, "open_flag").as_deref(),
        );
        gui_output_set_expected_value(
            &mut expected.scripted_gui_id,
            status_json_string_field(text, "decision_scripted_gui").as_deref(),
        );
        if expected.has_any() {
            expected.source_reports.push(
                runtime_open_plan_path
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "runtime_open_plan".to_string()),
            );
        }
    }
    expected.source_reports.sort();
    expected.source_reports.dedup();
    expected
}

pub(super) fn gui_output_set_expected_value(slot: &mut Option<String>, value: Option<&str>) {
    let Some(value) = gui_output_expected_token(value) else {
        return;
    };
    if slot.is_none() {
        *slot = Some(value);
    }
}

pub(super) fn gui_output_push_expected(values: &mut Vec<String>, value: Option<&str>) {
    let Some(value) = gui_output_expected_token(value) else {
        return;
    };
    push_capped_unique(values, value, 80);
}

pub(super) fn gui_output_expected_token(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() || gui_intent_value_missing(Some(value)) {
        None
    } else {
        Some(value.to_string())
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_output_plan_audit(
    expected: Option<&GuiOutputAuditExpected>,
    scripted_guis: &[ScriptedGuiEntry],
    interface_container_names: &BTreeSet<String>,
    interface_element_names: &BTreeSet<String>,
    scripted_effect_ids: &BTreeSet<String>,
    scripted_effect_text: &str,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) -> (bool, Vec<String>, Vec<String>) {
    let Some(expected) = expected.filter(|expected| expected.has_any()) else {
        return (true, Vec::new(), Vec::new());
    };
    let mut matches = Vec::new();
    let mut missing = Vec::new();
    let scripted_gui = expected.scripted_gui_id.as_ref().and_then(|id| {
        scripted_guis
            .iter()
            .find(|entry| entry.id == *id)
            .map(|entry| (id, entry))
    });
    if let Some(id) = expected.scripted_gui_id.as_deref() {
        if let Some((_, entry)) = scripted_gui {
            matches.push(format!("scripted_gui_id:{id}:{}", entry.path));
        } else {
            let blocker = format!("output_plan_missing_scripted_gui:{id}");
            blockers.push(blocker.clone());
            missing.push(blocker);
            questions.push(format!(
                "Expected scripted_gui `{id}` from apply/open-plan evidence is absent from common/scripted_guis. Rerun apply-gui-intent from structured intent; do not handwrite a replacement scripted_gui."
            ));
        }
    }
    if let Some(window) = expected.window_name.as_deref() {
        if interface_container_names.contains(window) {
            matches.push(format!("window_name:{window}"));
        } else {
            let blocker = format!("output_plan_missing_window:{window}");
            blockers.push(blocker.clone());
            missing.push(blocker);
            questions.push(format!(
                "Expected GUI window `{window}` from apply/open-plan evidence is absent from interface/*.gui containerWindowType names. Rerun the GUI writer or choose an indexed existing window."
            ));
        }
        if let Some((id, entry)) = scripted_gui {
            if entry.window_name.as_deref() == Some(window) {
                matches.push(format!("scripted_gui_window:{id}->{window}"));
            } else {
                let actual = entry.window_name.as_deref().unwrap_or("<missing>");
                let blocker = format!("output_plan_scripted_gui_window_mismatch:{id}:{window}");
                blockers.push(blocker.clone());
                missing.push(blocker);
                questions.push(format!(
                    "scripted_gui `{id}` points to window `{actual}` but apply/open-plan expects `{window}`. Regenerate from the same intent so scripted_guis and interface output stay paired."
                ));
            }
        }
    }
    for target in &expected.click_targets {
        if interface_element_names.contains(target) {
            matches.push(format!("click_target:{target}"));
        } else {
            let blocker = format!("output_plan_missing_click_target:{target}");
            blockers.push(blocker.clone());
            missing.push(blocker);
            questions.push(format!(
                "Expected click target `{target}` from intent/open-plan evidence is absent from interface element names. Fix the structured widget id or regenerate the interface file."
            ));
        }
    }
    for (role, effect) in [
        ("open_effect", expected.open_effect.as_deref()),
        ("close_effect", expected.close_effect.as_deref()),
    ] {
        let Some(effect) = effect else {
            continue;
        };
        if scripted_effect_ids.contains(effect) {
            matches.push(format!("{role}:{effect}"));
        } else {
            let blocker = format!("output_plan_missing_{role}:{effect}");
            blockers.push(blocker.clone());
            missing.push(blocker);
            questions.push(format!(
                "Expected {role} `{effect}` is absent from common/scripted_effects. Rerun apply-gui-intent so scripted effects are emitted by the Rust writer."
            ));
        }
    }
    if let Some(flag) = expected.open_flag.as_deref() {
        let flag_in_scripted_gui = scripted_guis
            .iter()
            .any(|entry| entry.visible_flag_tokens.iter().any(|token| token == flag));
        let flag_in_effects = scripted_effect_text.contains(&format!("set_country_flag = {flag}"))
            || scripted_effect_text.contains(&format!("clr_country_flag = {flag}"));
        if flag_in_scripted_gui || flag_in_effects {
            matches.push(format!("open_flag:{flag}"));
        } else {
            let blocker = format!("output_plan_missing_open_flag:{flag}");
            blockers.push(blocker.clone());
            missing.push(blocker);
            questions.push(format!(
                "Expected open flag `{flag}` is absent from visible/scripted_effect protocol. Regenerate the open/close state protocol instead of treating it as an arbitrary flag."
            ));
        }
    }
    matches.sort();
    matches.dedup();
    missing.sort();
    missing.dedup();
    (missing.is_empty(), matches, missing)
}

pub(super) fn gui_output_collect_scripted_effect_ids(
    mod_root: &Path,
    files: &[String],
) -> Result<BTreeSet<String>, String> {
    let mut ids = BTreeSet::new();
    for relative in files {
        let text = read_utf8_lossy(&mod_root.join(slash_path_to_native(relative)))?;
        let mut depth = 0i32;
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if depth == 0 {
                if let Some(id) = block_header_name(line) {
                    ids.insert(id);
                }
            }
            depth += brace_delta(line);
            if depth <= 0 {
                depth = 0;
            }
        }
    }
    Ok(ids)
}

pub(super) fn gui_output_collect_text(mod_root: &Path, files: &[String]) -> Result<String, String> {
    let mut text = String::new();
    for relative in files {
        text.push_str(&read_utf8_lossy(
            &mod_root.join(slash_path_to_native(relative)),
        )?);
        text.push('\n');
    }
    Ok(text)
}

pub(super) fn gui_output_audit_summary_json(audit: &GuiOutputAudit) -> String {
    format!(
        "{{\"ok\": {}, \"final_code_safety_status\": {}, \"strict_code_index\": {}, \"style_audit_requested\": {}, \"plan_audit_requested\": {}, \"plan_audit_ready\": {}, \"plan_audit_matches\": {}, \"plan_audit_missing\": {}, \"style_token_reuse_ready\": {}, \"style_token_match_count\": {}, \"style_token_matches\": {}, \"style_token_missing\": {}, \"style_structure_reuse_ready\": {}, \"style_structure_match_count\": {}, \"style_structure_matches\": {}, \"style_structure_missing\": {}, \"style_component_reuse_ready\": {}, \"style_component_match_count\": {}, \"style_component_matches\": {}, \"style_component_missing\": {}, \"scripted_gui_count\": {}, \"interface_name_count\": {}, \"interface_control_type_counts\": {}, \"interface_layout_issue_count\": {}, \"interface_layout_issues\": {}, \"localisation_key_count\": {}, \"interface_sprite_ref_count\": {}, \"checked_scripted_gui_files\": {}, \"blocking_count\": {}, \"blockers\": {}, \"questions\": {}, \"recommended_syntax_count\": {}, \"recommended_syntax\": {}, \"recommended_game_code_count\": {}, \"recommended_game_code_status\": {}, \"recommended_game_code\": {}, \"warnings\": {}}}",
        json_bool(audit.ok),
        json_str(gui_output_audit_final_code_safety_status(audit)),
        json_bool(audit.strict_code_index),
        json_bool(audit.style_audit_requested),
        json_bool(audit.plan_audit_requested),
        json_bool(audit.plan_audit_ready),
        json_array(&audit.plan_audit_matches),
        json_array(&audit.plan_audit_missing),
        json_bool(audit.style_token_reuse_ready),
        audit.style_token_match_count,
        json_array(&audit.style_token_matches),
        json_array(&audit.style_token_missing),
        json_bool(audit.style_structure_reuse_ready),
        audit.style_structure_match_count,
        json_array(&audit.style_structure_matches),
        json_array(&audit.style_structure_missing),
        json_bool(audit.style_component_reuse_ready),
        audit.style_component_match_count,
        json_array(&audit.style_component_matches),
        json_array(&audit.style_component_missing),
        audit.scripted_gui_count,
        audit.interface_name_count,
        gui_output_audit_control_counts_json(audit),
        audit.interface_layout_issues.len(),
        json_array(&audit.interface_layout_issues),
        audit.localisation_key_count,
        audit.interface_sprite_ref_count,
        json_array(&audit.checked_scripted_gui_files),
        audit.blockers.len(),
        json_array(&audit.blockers),
        json_array(&audit.questions),
        audit.recommended_syntax.len(),
        json_array(&audit.recommended_syntax),
        audit.recommended_game_code.len(),
        json_str(gui_output_audit_recommended_game_code_status(audit)),
        gui_output_audit_recommended_game_code_json(audit),
        json_array(&audit.warnings),
    )
}

pub(super) fn gui_output_audit_json(mod_root: &Path, audit: &GuiOutputAudit) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_output_audit.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"final_code_safety_status\": {},\n  \"strict_code_index\": {},\n  \"style_audit_requested\": {},\n  \"plan_audit_requested\": {},\n  \"plan_audit_ready\": {},\n  \"plan_audit_matches\": {},\n  \"plan_audit_missing\": {},\n  \"style_token_reuse_ready\": {},\n  \"style_token_match_count\": {},\n  \"style_token_matches\": {},\n  \"style_token_missing\": {},\n  \"style_structure_reuse_ready\": {},\n  \"style_structure_match_count\": {},\n  \"style_structure_matches\": {},\n  \"style_structure_missing\": {},\n  \"style_component_reuse_ready\": {},\n  \"style_component_match_count\": {},\n  \"style_component_matches\": {},\n  \"style_component_missing\": {},\n  \"mod_root\": {},\n  \"scripted_gui_count\": {},\n  \"interface_name_count\": {},\n  \"interface_control_type_counts\": {},\n  \"interface_layout_issue_count\": {},\n  \"interface_layout_issues\": {},\n  \"localisation_key_count\": {},\n  \"interface_sprite_ref_count\": {},\n  \"checked_scripted_gui_files\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"recommended_syntax_count\": {},\n  \"recommended_syntax\": {},\n  \"recommended_game_code_count\": {},\n  \"recommended_game_code_status\": {},\n  \"recommended_game_code\": {},\n  \"warnings\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if audit.ok { "passed" } else { "blocked" }),
        json_bool(audit.ok),
        json_str(gui_output_audit_final_code_safety_status(audit)),
        json_bool(audit.strict_code_index),
        json_bool(audit.style_audit_requested),
        json_bool(audit.plan_audit_requested),
        json_bool(audit.plan_audit_ready),
        json_array(&audit.plan_audit_matches),
        json_array(&audit.plan_audit_missing),
        json_bool(audit.style_token_reuse_ready),
        audit.style_token_match_count,
        json_array(&audit.style_token_matches),
        json_array(&audit.style_token_missing),
        json_bool(audit.style_structure_reuse_ready),
        audit.style_structure_match_count,
        json_array(&audit.style_structure_matches),
        json_array(&audit.style_structure_missing),
        json_bool(audit.style_component_reuse_ready),
        audit.style_component_match_count,
        json_array(&audit.style_component_matches),
        json_array(&audit.style_component_missing),
        json_str(&mod_root.display().to_string()),
        audit.scripted_gui_count,
        audit.interface_name_count,
        gui_output_audit_control_counts_json(audit),
        audit.interface_layout_issues.len(),
        json_array(&audit.interface_layout_issues),
        audit.localisation_key_count,
        audit.interface_sprite_ref_count,
        json_array(&audit.checked_scripted_gui_files),
        audit.blockers.len(),
        json_array(&audit.blockers),
        json_array(&audit.questions),
        audit.recommended_syntax.len(),
        json_array(&audit.recommended_syntax),
        audit.recommended_game_code.len(),
        json_str(gui_output_audit_recommended_game_code_status(audit)),
        gui_output_audit_recommended_game_code_json(audit),
        json_array(&audit.warnings),
        json_array(&[
            "Do not accept GUI output if any scripted_gui window_name is missing from interface .gui files.".to_string(),
            "Do not accept GUI output if scripted_gui click handlers do not map to interface element names.".to_string(),
            "Do not accept GUI output if generated interface text localisation keys are missing.".to_string(),
            "Do not accept GUI output if interface layout audit reports duplicate names, invalid sizes, negative positions, or obvious rectangle overlap.".to_string(),
            "Do not accept GUI output if apply/open-plan expected scripted_gui, window, click target, open effect, or open flag is absent from the generated files.".to_string(),
            "When a parent-mod style source is provided, do not accept GUI output unless style_token_reuse_ready=true.".to_string(),
            "When parent-mod structure signatures are available, do not accept GUI output unless style_structure_reuse_ready=true.".to_string(),
            "When parent-mod component templates are available, do not accept GUI output unless style_component_reuse_ready=true.".to_string(),
            "Do not treat GUI output as final unless final_code_safety_status is passed_strict_code_index.".to_string(),
        ]),
    )
}

pub(super) fn gui_output_audit_final_code_safety_status(audit: &GuiOutputAudit) -> &'static str {
    if !audit.ok {
        "blocked_no_clausewitz_candidate"
    } else if audit.strict_code_index {
        "passed_strict_code_index"
    } else {
        "candidate_only_requires_strict_code_index"
    }
}

pub(super) fn gui_output_audit_recommended_syntax(blockers: &[String]) -> Vec<String> {
    let mut values = Vec::new();
    for blocker in blockers {
        if blocker.starts_with("scripted_gui_window_missing_interface:")
            || blocker.starts_with("scripted_gui_missing_window_name:")
            || blocker.starts_with("interface_window_unregistered_in_scripted_guis:")
            || blocker.starts_with("output_plan_scripted_gui_window_mismatch:")
        {
            push_capped_unique(
                &mut values,
                "Pair common/scripted_guis/<id>.txt with interface/<window>.gui: scripted_gui = { window_name = <existing_containerWindowType_name> } and keep the same window_name in the interface container.".to_string(),
                64,
            );
        }
        if blocker.starts_with("scripted_gui_click_handler_missing_interface_button:")
            || blocker.starts_with("output_plan_missing_click_target:")
        {
            push_capped_unique(
                &mut values,
                "For every scripted_gui click handler, add a matching interface buttonType name or change the structured widget id; do not leave a click target that has no button.".to_string(),
                64,
            );
        }
        if blocker.starts_with("output_plan_missing_open_effect:")
            || blocker.starts_with("output_plan_missing_close_effect:")
            || blocker.starts_with("scripted_gui_action_helper_missing_scripted_effect:")
        {
            push_capped_unique(
                &mut values,
                "Define the missing open/close helper in common/scripted_effects/<id>.txt, then reference that scripted_effect from the GUI state protocol.".to_string(),
                64,
            );
        }
        if blocker.starts_with("output_plan_missing_open_flag:") {
            push_capped_unique(
                &mut values,
                "Use one open flag consistently: scripted_gui visible trigger checks has_country_flag = <flag>, open_effect sets it, and close_effect clears it.".to_string(),
                64,
            );
        }
        if blocker.starts_with("interface_sprite_unknown_in_strict_code_index:")
            || blocker.starts_with("interface_sprite_unresolved_template:")
            || blocker.starts_with("interface_sprite_invalid_token:")
        {
            push_capped_unique(
                &mut values,
                "Register GUI sprite refs in interface/<name>_sprites.gfx as spriteTypes = { spriteType = { name = \"GFX_name\" texturefile = \"gfx/interface/name.dds\" } }, or replace the ref with an indexed parent/game sprite.".to_string(),
                64,
            );
        }
        if blocker.starts_with("interface_text_missing_localisation:") {
            push_capped_unique(
                &mut values,
                "Add missing GUI localisation under localisation/simp_chinese/<id>_l_simp_chinese.yml with l_simp_chinese: and <key>:0 \"visible text\".".to_string(),
                64,
            );
        }
        if blocker.starts_with("interface_layout_missing_name:")
            || blocker.starts_with("interface_layout_duplicate_name:")
            || blocker.starts_with("interface_layout_invalid_size:")
            || blocker.starts_with("interface_layout_negative_position:")
            || blocker.starts_with("interface_layout_rect_overlap:")
        {
            push_capped_unique(
                &mut values,
                "Fix interface layout before acceptance: every control needs a unique name, positive size, valid position, and no unintended overlap in the same parent window.".to_string(),
                64,
            );
        }
    }
    values.sort();
    values.dedup();
    values
}

pub(super) fn gui_output_audit_recommended_game_code(
    blockers: &[String],
) -> Vec<GuiRequestGameCodeCandidate> {
    let mut candidates = Vec::new();
    for blocker in blockers {
        if let Some(key) = blocker.strip_prefix("interface_text_missing_localisation:") {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "localisation_candidate".to_string(),
                relative_path: "localisation/simp_chinese/<gui>_l_simp_chinese.yml".to_string(),
                status: "candidate_only_not_written".to_string(),
                reason: "interface_text_key_missing_localisation".to_string(),
                code: format!(
                    "l_simp_chinese:\n {key}:0 \"<user-approved visible GUI text>\"\n# Candidate only: fill with the exact user-provided visible text, then rerun check-text-alignment and gui-output-audit --strict-code-index.\n"
                ),
            });
        } else if let Some(sprite) =
            blocker.strip_prefix("interface_sprite_unknown_in_strict_code_index:")
        {
            let todo = gui_request_missing_sprite_asset_todo(sprite);
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_asset_registration_candidate".to_string(),
                relative_path: todo.suggested_gfx_file,
                status: "candidate_only_not_written".to_string(),
                reason: "sprite_ref_missing_from_strict_code_index".to_string(),
                code: format!(
                    "spriteTypes = {{\n\tspriteType = {{\n\t\tname = \"{}\"\n\t\ttexturefile = \"{}\"\n\t}}\n}}\n# Candidate only: create/approve the image file first, then rerun strict-code-index.\n",
                    todo.sprite, todo.suggested_texturefile
                ),
            });
        } else if blocker.starts_with("scripted_gui_click_handler_missing_interface_button:")
            || blocker.starts_with("scripted_gui_window_missing_interface:")
            || blocker.starts_with("scripted_gui_missing_window_name:")
            || blocker.starts_with("output_plan_missing_scripted_gui:")
            || blocker.starts_with("output_plan_scripted_gui_window_mismatch:")
            || blocker.starts_with("output_plan_missing_window:")
            || blocker.starts_with("output_plan_missing_click_target:")
            || blocker.starts_with("output_plan_missing_open_effect:")
            || blocker.starts_with("output_plan_missing_close_effect:")
            || blocker.starts_with("output_plan_missing_open_flag:")
        {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_evidence_required".to_string(),
                relative_path: ".hoi4skill/gui_output_audit_evidence_required.md".to_string(),
                status: "blocked_no_clausewitz_candidate".to_string(),
                reason: "gui_output_structure_mismatch_requires_indexed_window_or_button_evidence"
                    .to_string(),
                code: format!(
                    "No final GUI code is recommended for `{blocker}`. Fix the GUI intent/window/button/effect mapping from indexed parent-mod evidence or rerun gui-request-workflow with the exact runtime open-plan requirement."
                ),
            });
        } else if blocker.starts_with("interface_layout_") {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_layout_repair_candidate".to_string(),
                relative_path: "interface/<gui_window>.gui".to_string(),
                status: "candidate_only_not_written".to_string(),
                reason: "interface_layout_static_audit_failed".to_string(),
                code: "Repair the structured GUI intent/widget layout, then rerun apply-gui-intent --execute --final-check. Use unique name values, non-negative positions, positive sizes, and enough spacing so widget rectangles do not overlap. Candidate only; do not paste guessed .gui code directly.\n".to_string(),
            });
        } else if blocker.starts_with("style_token_reuse_not_observed_in_output")
            || blocker.starts_with("style_reuse_missing:")
        {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_style_reuse_evidence_required".to_string(),
                relative_path: ".hoi4skill/gui_style_reuse_repair_required.md".to_string(),
                status: "blocked_no_clausewitz_candidate".to_string(),
                reason: "generated_gui_did_not_reuse_parent_mod_style_tokens".to_string(),
                code: format!(
                    "No final GUI code is recommended for `{blocker}`. Rerun gui-style-template on the parent mod, choose indexed parent-mod font/sprite/control tokens, then rerun apply-gui-intent --execute --final-check and gui-output-audit with the style package."
                ),
            });
        } else if blocker.starts_with("style_structure_reuse_not_observed_in_output")
            || blocker.starts_with("style_structure_missing:")
        {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_style_structure_evidence_required".to_string(),
                relative_path: ".hoi4skill/gui_style_structure_repair_required.md".to_string(),
                status: "blocked_no_clausewitz_candidate".to_string(),
                reason: "generated_gui_did_not_match_parent_mod_structure_signatures".to_string(),
                code: format!(
                    "No final GUI code is recommended for `{blocker}`. Choose an indexed parent-mod GUI family with matching text/button/close/panel structure, then regenerate structured GUI intent and rerun final-check."
                ),
            });
        } else if blocker.starts_with("style_component_reuse_not_observed_in_output")
            || blocker.starts_with("style_component_missing:")
        {
            candidates.push(GuiRequestGameCodeCandidate {
                role: "gui_style_component_evidence_required".to_string(),
                relative_path: ".hoi4skill/gui_style_component_repair_required.md".to_string(),
                status: "blocked_no_clausewitz_candidate".to_string(),
                reason: "generated_gui_did_not_match_parent_mod_component_templates".to_string(),
                code: format!(
                    "No final GUI code is recommended for `{blocker}`. Choose an indexed parent-mod component template such as list_detail_scroll, titlebar_close, pagination_buttons, filter_list, or progress_action, then regenerate structured GUI intent and rerun final-check."
                ),
            });
        }
    }
    candidates
}

pub(super) fn gui_output_audit_recommended_game_code_json(audit: &GuiOutputAudit) -> String {
    let entries = audit
        .recommended_game_code
        .iter()
        .map(gui_request_game_code_candidate_json)
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

pub(super) fn gui_output_audit_recommended_game_code_status(
    audit: &GuiOutputAudit,
) -> &'static str {
    if audit.recommended_game_code.is_empty() {
        "none"
    } else if audit
        .recommended_game_code
        .iter()
        .all(|candidate| candidate.status == "blocked_no_clausewitz_candidate")
    {
        "evidence_required_only"
    } else if audit
        .recommended_game_code
        .iter()
        .all(|candidate| candidate.status == "candidate_only_not_written")
    {
        "candidate_only_not_written"
    } else {
        "mixed_evidence_and_candidates"
    }
}

pub(super) fn large_mod_gui_authoring_request_text(map: &ArgMap) -> Result<String, String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_utf8_lossy(&normalize_path(input)?);
    }
    Ok(String::new())
}

pub(super) fn large_mod_gui_authoring_intent_template(
    mod_root: &Path,
    style_roots: &[PathBuf],
    gui_kind: &str,
    request: &str,
) -> String {
    let style_mods = style_roots
        .iter()
        .map(|root| format!("- `{}`\n", root.display()))
        .collect::<String>();
    let request = if request.trim().is_empty() {
        "<empty>"
    } else {
        request
    };
    let mut out = String::new();
    out.push_str("# hoi4skill.gui_intent.v1\n\n");
    out.push_str("## User Request\n\n");
    out.push_str(request);
    out.push_str("\n\n## Target\n\n");
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!("- gui_kind: `{gui_kind}`\n"));
    out.push_str("- style_mods:\n");
    out.push_str(&style_mods);
    out.push_str("\n## Intent Fields For The Model\n\n");
    out.push_str("Fill these fields only. Do not output final Clausewitz GUI code.\n\n");
    out.push_str("```yaml\n");
    out.push_str("schema: hoi4skill.gui_intent.v1\n");
    out.push_str(&format!("gui_kind: {gui_kind}\n"));
    out.push_str("id_prefix: <safe_lowercase_prefix>\n");
    out.push_str("scripted_gui_id: <prefix>_gui\n");
    out.push_str("window_name: <prefix>_window\n");
    out.push_str("title: <player visible title>\n");
    out.push_str("description: <player visible description>\n");
    out.push_str("mount:\n");
    out.push_str("  decision_category: <only for decision_attached>\n");
    out.push_str("  parent_window_token: <only for topbar_mount or politics_tab mount>\n");
    out.push_str("  map_window: <only for map_window>\n");
    out.push_str("state_protocol:\n");
    out.push_str("  open_flag: <prefix>_open\n");
    out.push_str("  close_button: close_<prefix>_click\n");
    out.push_str("  variables: []\n");
    out.push_str("scripted_effects:\n");
    out.push_str("  open_effect: open_<prefix>_gui\n");
    out.push_str("  close_effect: close_<prefix>_gui\n");
    out.push_str("  update_effects: []\n");
    out.push_str("widgets:\n");
    out.push_str("  - id: <button_or_text_id>\n");
    out.push_str("    type: button\n");
    out.push_str("    localisation: <visible text or tooltip>\n");
    out.push_str("    click_effect: <scripted effect id, not inline raw code>\n");
    out.push_str("localisation_placeholders:\n");
    out.push_str("  - <icons, flags, leaders, cosmetic tag names, color spans to resolve>\n");
    out.push_str("questions_for_user: []\n");
    out.push_str("```\n");
    out
}

pub(super) fn large_mod_gui_authoring_contract_markdown(
    gui_kind: &str,
    aggregate: &LargeModGuiPatternAggregate,
) -> String {
    let mut out = String::new();
    out.push_str("# hoi4skill.gui_authoring_contract.v1\n\n");
    out.push_str("## Scope\n\n");
    out.push_str(&format!("- requested_gui_kind: `{gui_kind}`\n"));
    out.push_str("- AI may write GUI intent only; Rust writers must emit final HOI4 files.\n");
    out.push_str("- Required file families are `common/scripted_guis`, `common/scripted_effects`, `interface/*.gui`, and optional `common/decisions` category mounts.\n\n");
    out.push_str("## Learned Style Coverage\n\n");
    out.push_str(&format!(
        "- decision_attached_gui: `{}`\n",
        aggregate.has_decision_attached_gui
    ));
    out.push_str(&format!(
        "- standalone_gui: `{}`\n",
        aggregate.has_standalone_gui
    ));
    out.push_str(&format!(
        "- mount_points: `{}`\n",
        aggregate.has_mount_points
    ));
    out.push_str(&format!(
        "- scripted_effects: `{}`\n",
        aggregate.has_scripted_effects
    ));
    out.push_str(&format!(
        "- tdr_map_gui: `{}`\n\n",
        aggregate.has_tdr_map_gui
    ));
    out.push_str("## Stop Conditions\n\n");
    for condition in large_mod_gui_authoring_stop_conditions() {
        out.push_str(&format!("- {condition}\n"));
    }
    out
}

pub(super) fn large_mod_gui_authoring_pack_json(
    mod_root: &Path,
    style_roots: &[PathBuf],
    output_dir: &Path,
    pattern_audit: &Path,
    intent_template: &Path,
    contract: &Path,
    gui_kind: &str,
    request: &str,
    aggregate: &LargeModGuiPatternAggregate,
    ok: bool,
) -> String {
    let style_mods = style_roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    let artifacts = vec![
        pattern_audit.display().to_string(),
        intent_template.display().to_string(),
        contract.display().to_string(),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-gui-pattern-audit --mod-root {} --require-gui-patterns --output {}",
            command_path_arg(mod_root),
            command_path_arg(&output_dir.join("target_gui_patterns.json"))
        ),
        format!(
            "fill {} with hoi4skill.gui_intent.v1 fields; do not write final GUI code by hand",
            intent_template.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_gui_authoring_pack.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"writer_status\": \"intent_pack_only\",\n  \"mod_root\": {},\n  \"style_mods\": {},\n  \"output_dir\": {},\n  \"gui_kind\": {},\n  \"request\": {},\n  \"patterns\": {{\"decision_attached_gui\": {}, \"standalone_gui\": {}, \"mount_points\": {}, \"scripted_effects\": {}, \"tdr_map_gui\": {}}},\n  \"artifacts\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "prepared" } else { "style_patterns_incomplete" }),
        json_bool(ok),
        json_str(&mod_root.display().to_string()),
        json_array(&style_mods),
        json_str(&output_dir.display().to_string()),
        json_str(gui_kind),
        json_str(request),
        json_bool(aggregate.has_decision_attached_gui),
        json_bool(aggregate.has_standalone_gui),
        json_bool(aggregate.has_mount_points),
        json_bool(aggregate.has_scripted_effects),
        json_bool(aggregate.has_tdr_map_gui),
        json_array(&artifacts),
        json_array(&next_commands),
        json_array(&large_mod_gui_authoring_stop_conditions()),
    )
}

pub(super) fn command_path_arg(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

pub(super) fn large_mod_gui_authoring_stop_conditions() -> Vec<String> {
    vec![
        "Do not accept final GUI code directly from the AI; accept only hoi4skill.gui_intent.v1 fields.".to_string(),
        "Decision-attached GUI must declare a decision category mount and a scripted_gui with context_type=decision_category.".to_string(),
        "Standalone GUI must declare an open/close flag protocol and a player_context scripted_gui.".to_string(),
        "Every scripted_gui window_name must resolve to an interface .gui window before final write.".to_string(),
        "Reusable state, variable changes, and button side effects belong in scripted_effects, not copied inline across widgets.".to_string(),
        "Ask the user before inventing missing icons, flags, cosmetic tags, leaders, map windows, parent_window_token values, or GUI art assets.".to_string(),
        "Final GUI writers must run validate with strict code index and text alignment before release.".to_string(),
    ]
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiStyleTemplateTokens {
    pub(super) fonts: Vec<String>,
    pub(super) sprites: Vec<String>,
    pub(super) button_sprites: Vec<String>,
    pub(super) close_sprites: Vec<String>,
    pub(super) panel_sprites: Vec<String>,
    pub(super) tab_sprites: Vec<String>,
    pub(super) map_sprites: Vec<String>,
    pub(super) parent_window_tokens: Vec<String>,
    pub(super) visible_flags: Vec<String>,
    pub(super) click_handlers: Vec<String>,
    pub(super) scripted_effect_bridges: Vec<String>,
    pub(super) window_names: Vec<String>,
    pub(super) structure_signatures: Vec<String>,
    pub(super) component_templates: Vec<String>,
    pub(super) style_token_evidence: Vec<String>,
    pub(super) control_type_evidence: Vec<String>,
}

pub(super) fn collect_gui_style_template_tokens(
    reports: &[LargeModGuiPatternProfile],
) -> Result<GuiStyleTemplateTokens, String> {
    let mut tokens = GuiStyleTemplateTokens::default();
    for report in reports {
        for entry in &report.scripted_guis {
            if let Some(parent) = entry.parent_window_token.as_deref() {
                push_capped_unique(&mut tokens.parent_window_tokens, parent.to_string(), 40);
                push_gui_style_token_evidence(
                    &mut tokens,
                    "parent_window_token",
                    parent,
                    report,
                    &entry.path,
                    entry.line,
                );
            }
            if let Some(window) = entry.window_name.as_deref() {
                push_capped_unique(&mut tokens.window_names, window.to_string(), 80);
                push_gui_style_token_evidence(
                    &mut tokens,
                    "window_name",
                    window,
                    report,
                    &entry.path,
                    entry.line,
                );
            }
            for flag in &entry.visible_flag_tokens {
                push_capped_unique(&mut tokens.visible_flags, flag.clone(), 80);
                push_gui_style_token_evidence(
                    &mut tokens,
                    "visible_flag",
                    flag,
                    report,
                    &entry.path,
                    entry.line,
                );
            }
            for effect in &entry.effect_tokens {
                push_capped_unique(&mut tokens.click_handlers, effect.clone(), 80);
                push_gui_style_token_evidence(
                    &mut tokens,
                    "click_handler",
                    effect,
                    report,
                    &entry.path,
                    entry.line,
                );
            }
        }
        for bridge in gui_intent_scripted_effect_context(std::slice::from_ref(report)) {
            push_capped_unique(&mut tokens.scripted_effect_bridges, bridge, 80);
        }
        for relative in &report.interface_gui_files {
            let text = read_utf8_lossy(&report.mod_root.join(slash_path_to_native(relative)))?;
            collect_gui_style_structure_signatures(&text, report, relative, &mut tokens);
            collect_gui_style_component_templates(&text, report, relative, &mut tokens);
            collect_gui_style_control_type_evidence(&text, report, relative, &mut tokens);
            collect_gui_style_assignment_tokens(
                &text,
                "font",
                "font",
                report,
                relative,
                &mut tokens,
            );
            collect_gui_style_assignment_tokens(
                &text,
                "buttonFont",
                "button_font",
                report,
                relative,
                &mut tokens,
            );
            collect_gui_style_sprite_tokens(&text, "spriteType", report, relative, &mut tokens);
            collect_gui_style_sprite_tokens(
                &text,
                "quadTextureSprite",
                report,
                relative,
                &mut tokens,
            );
        }
    }
    Ok(tokens)
}

pub(super) fn collect_gui_style_structure_signatures(
    text: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    tokens: &mut GuiStyleTemplateTokens,
) {
    for signature in gui_style_structure_signatures_from_text(text) {
        push_capped_unique(&mut tokens.structure_signatures, signature.clone(), 120);
        push_capped_unique(
            &mut tokens.style_token_evidence,
            format!(
                "structure:{}:{}:{}",
                signature,
                report.mod_root.display(),
                relative
            ),
            240,
        );
    }
}

pub(super) fn collect_gui_style_component_templates(
    text: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    tokens: &mut GuiStyleTemplateTokens,
) {
    for component in gui_style_component_templates_from_text(text) {
        push_capped_unique(&mut tokens.component_templates, component.clone(), 120);
        push_capped_unique(
            &mut tokens.style_token_evidence,
            format!(
                "component_template:{}:{}:{}",
                component,
                report.mod_root.display(),
                relative
            ),
            240,
        );
    }
}

pub(super) fn collect_gui_style_control_type_evidence(
    text: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    tokens: &mut GuiStyleTemplateTokens,
) {
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        for (control_type, clausewitz_nodes) in gui_control_type_clausewitz_nodes() {
            if clausewitz_nodes
                .iter()
                .any(|node| lower.contains(&node.to_ascii_lowercase()))
            {
                push_capped_unique(
                    &mut tokens.control_type_evidence,
                    format!(
                        "control_type:{}:{}:{}:line{}",
                        control_type,
                        report.mod_root.display(),
                        relative,
                        idx + 1
                    ),
                    240,
                );
            }
        }
    }
}

pub(super) fn gui_style_structure_signatures_from_text(text: &str) -> Vec<String> {
    let controls = parse_gui_control_type_refs(text)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let sprites = parse_gui_sprite_refs(text);
    let fonts = parse_gui_font_refs(text);
    let lower = text.to_ascii_lowercase();
    let mut signatures = Vec::new();
    if controls.contains("containerWindowType") {
        push_capped_unique(
            &mut signatures,
            "structure:has_container_window".to_string(),
            80,
        );
    }
    if controls.contains("instantTextBoxType") {
        push_capped_unique(&mut signatures, "structure:has_text_area".to_string(), 80);
    }
    if controls.contains("buttonType") {
        push_capped_unique(&mut signatures, "structure:has_button".to_string(), 80);
    }
    if lower.contains("close")
        || sprites
            .iter()
            .any(|sprite| sprite.to_ascii_lowercase().contains("close"))
    {
        push_capped_unique(
            &mut signatures,
            "structure:has_close_button".to_string(),
            80,
        );
    }
    if lower.contains("action_button")
        || lower.contains("refresh_button")
        || sprites.iter().any(|sprite| {
            let lower = sprite.to_ascii_lowercase();
            (lower.contains("button") || lower.contains("btn")) && !lower.contains("close")
        })
    {
        push_capped_unique(
            &mut signatures,
            "structure:has_action_button".to_string(),
            80,
        );
    }
    if sprites.iter().any(|sprite| {
        let lower = sprite.to_ascii_lowercase();
        ["panel", "bg", "background", "window", "frame", "border"]
            .iter()
            .any(|needle| lower.contains(needle))
    }) {
        push_capped_unique(
            &mut signatures,
            "structure:has_panel_sprite".to_string(),
            80,
        );
    }
    if !fonts.is_empty() && controls.contains("buttonType") {
        push_capped_unique(
            &mut signatures,
            "structure:fonted_button_family".to_string(),
            80,
        );
    }
    if controls.contains("buttonType") && controls.contains("instantTextBoxType") {
        push_capped_unique(
            &mut signatures,
            "structure:text_and_button_family".to_string(),
            80,
        );
    }
    if !controls.is_empty() {
        let family = controls.iter().cloned().collect::<Vec<_>>().join("+");
        push_capped_unique(
            &mut signatures,
            format!("structure:control_family:{family}"),
            80,
        );
    }
    signatures.sort();
    signatures.dedup();
    signatures
}

pub(super) fn gui_style_component_templates_from_text(text: &str) -> Vec<String> {
    let controls = parse_gui_control_type_refs(text)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let lower = text.to_ascii_lowercase();
    let mut components = Vec::new();
    let has_button = controls.contains("buttonType");
    let has_text = controls.contains("instantTextBoxType");
    let has_list = controls.contains("listboxType") || controls.contains("listBoxType");
    let has_scroll = controls.contains("scrollbarType") || controls.contains("scrollBarType");
    let has_edit = controls.contains("editBoxType");
    let has_dropdown = controls.contains("dropDownBoxType")
        || controls.contains("dropdownType")
        || controls.contains("comboBoxType");
    let has_grid = controls.contains("gridBoxType");
    let has_progress = controls.contains("progressbarType") || controls.contains("progressBarType");
    let has_close = lower.contains("close") || lower.contains("collapse");
    let has_detail = lower.contains("detail")
        || lower.contains("desc")
        || lower.contains("description")
        || lower.contains("right");
    let has_prev_next = (lower.contains("prev") || lower.contains("previous"))
        && lower.contains("next")
        || lower.contains("page");
    if has_text && has_close {
        push_capped_unique(&mut components, "component:titlebar_close".to_string(), 80);
    }
    if has_list && has_scroll {
        push_capped_unique(&mut components, "component:list_scroll".to_string(), 80);
    }
    if has_list && has_text && (has_detail || has_scroll) {
        push_capped_unique(&mut components, "component:list_detail".to_string(), 80);
    }
    if has_list && has_scroll && has_text {
        push_capped_unique(
            &mut components,
            "component:list_detail_scroll".to_string(),
            80,
        );
    }
    if has_prev_next && has_button {
        push_capped_unique(
            &mut components,
            "component:pagination_buttons".to_string(),
            80,
        );
    }
    if has_edit && has_list {
        push_capped_unique(&mut components, "component:filter_list".to_string(), 80);
    }
    if has_dropdown && (has_list || has_grid) {
        push_capped_unique(&mut components, "component:selector_list".to_string(), 80);
    }
    if has_grid && has_scroll {
        push_capped_unique(&mut components, "component:grid_scroll".to_string(), 80);
    }
    if has_progress && has_button {
        push_capped_unique(&mut components, "component:progress_action".to_string(), 80);
    }
    components
}

pub(super) fn gui_style_control_type_evidence(
    tokens: &GuiStyleTemplateTokens,
    control_type: &str,
) -> Vec<String> {
    let prefix = format!("control_type:{control_type}:");
    tokens
        .control_type_evidence
        .iter()
        .filter(|evidence| evidence.starts_with(&prefix))
        .take(12)
        .cloned()
        .collect()
}

pub(super) fn gui_control_type_clausewitz_nodes() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("button", vec!["buttonType"]),
        ("text", vec!["instantTextBoxType"]),
        ("icon", vec!["iconType"]),
        ("progressbar", vec!["progressbarType", "progressBarType"]),
        ("checkbox", vec!["checkboxType", "checkBoxType"]),
        (
            "dropdown",
            vec!["dropdownType", "dropDownBoxType", "comboBoxType"],
        ),
        ("slider", vec!["sliderType"]),
        ("listbox", vec!["listboxType", "listBoxType"]),
        ("scrollbar", vec!["scrollbarType", "scrollBarType"]),
        ("editbox", vec!["editBoxType"]),
        ("gridbox", vec!["gridBoxType"]),
        ("overlapping", vec!["overlappingElementsBoxType"]),
    ]
}

pub(super) fn collect_gui_style_assignment_tokens(
    text: &str,
    key: &str,
    kind: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    tokens: &mut GuiStyleTemplateTokens,
) {
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        for value in assignment_values(line, key) {
            push_capped_unique(&mut tokens.fonts, value.clone(), 80);
            push_gui_style_token_evidence(tokens, kind, &value, report, relative, idx + 1);
        }
    }
}

pub(super) fn collect_gui_style_sprite_tokens(
    text: &str,
    key: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    tokens: &mut GuiStyleTemplateTokens,
) {
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        for value in assignment_values(line, key) {
            if gui_style_sprite_token_relevant(&value) {
                push_capped_unique(&mut tokens.sprites, value.clone(), 80);
                push_gui_style_token_evidence(tokens, "sprite", &value, report, relative, idx + 1);
                collect_gui_style_component_sprite_token(&value, tokens, report, relative, idx + 1);
            }
        }
    }
}

pub(super) fn collect_gui_style_component_sprite_token(
    value: &str,
    tokens: &mut GuiStyleTemplateTokens,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    line: usize,
) {
    let lower = value.to_ascii_lowercase();
    let is_close = lower.contains("close") || lower.contains("collapse");
    if is_close {
        push_capped_unique(&mut tokens.close_sprites, value.to_string(), 40);
        push_gui_style_token_evidence(tokens, "close_sprite", value, report, relative, line);
    }
    if !is_close && (lower.contains("button") || lower.contains("btn")) {
        push_capped_unique(&mut tokens.button_sprites, value.to_string(), 60);
        push_gui_style_token_evidence(tokens, "button_sprite", value, report, relative, line);
    }
    if [
        "bg",
        "background",
        "window",
        "panel",
        "frame",
        "border",
        "floater",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
    {
        push_capped_unique(&mut tokens.panel_sprites, value.to_string(), 60);
        push_gui_style_token_evidence(tokens, "panel_sprite", value, report, relative, line);
    }
    if lower.contains("tab") {
        push_capped_unique(&mut tokens.tab_sprites, value.to_string(), 40);
        push_gui_style_token_evidence(tokens, "tab_sprite", value, report, relative, line);
    }
    if lower.contains("map") || lower.contains("tdr") {
        push_capped_unique(&mut tokens.map_sprites, value.to_string(), 40);
        push_gui_style_token_evidence(tokens, "map_sprite", value, report, relative, line);
    }
}

pub(super) fn push_gui_style_token_evidence(
    tokens: &mut GuiStyleTemplateTokens,
    kind: &str,
    value: &str,
    report: &LargeModGuiPatternProfile,
    relative: &str,
    line: usize,
) {
    push_capped_unique(
        &mut tokens.style_token_evidence,
        format!(
            "{}:{}:{}:{}:line{}",
            kind,
            value,
            report.mod_root.display(),
            relative,
            line
        ),
        240,
    );
}

pub(super) fn gui_style_sprite_token_relevant(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    !lower.starts_with("gfx_idea_")
        && [
            "gui",
            "button",
            "bg",
            "background",
            "window",
            "close",
            "map",
            "tab",
            "tooltip",
            "entry",
            "border",
            "floater",
            "countryinfo",
            "generic",
        ]
        .iter()
        .any(|needle| lower.contains(needle))
}

pub(super) fn gui_style_template_ready_for_kind(
    aggregate: &LargeModGuiPatternAggregate,
    gui_kind: &str,
) -> bool {
    match gui_kind {
        "all" | "auto" => aggregate.has_decision_attached_gui || aggregate.has_standalone_gui,
        "decision_attached" => aggregate.has_decision_attached_gui,
        "standalone" => aggregate.has_standalone_gui,
        "topbar_mount" => aggregate.has_mount_points && aggregate.has_standalone_gui,
        "map_window" => aggregate.has_tdr_map_gui || aggregate.has_standalone_gui,
        _ => false,
    }
}

pub(super) fn gui_style_template_markdown(
    reports: &[LargeModGuiPatternProfile],
    aggregate: &LargeModGuiPatternAggregate,
    tokens: &GuiStyleTemplateTokens,
    gui_kind: &str,
) -> String {
    let mut out = String::new();
    out.push_str("# hoi4skill.gui_style_template.v1\n\n");
    out.push_str("## Parent Mods\n\n");
    for report in reports {
        out.push_str(&format!("- `{}`\n", report.mod_root.display()));
    }
    out.push_str("\n## Learned GUI Families\n\n");
    out.push_str(&format!(
        "- decision_attached_gui: `{}`\n",
        aggregate.has_decision_attached_gui
    ));
    out.push_str(&format!(
        "- standalone_gui: `{}`\n",
        aggregate.has_standalone_gui
    ));
    out.push_str(&format!(
        "- mount_points: `{}`\n",
        aggregate.has_mount_points
    ));
    out.push_str(&format!(
        "- scripted_effects: `{}`\n",
        aggregate.has_scripted_effects
    ));
    out.push_str(&format!("- tdr_map_gui: `{}`\n", aggregate.has_tdr_map_gui));
    out.push_str("\n## Style Tokens\n\n");
    out.push_str(&format!(
        "- fonts: `{}`\n",
        tokens
            .fonts
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- sprites: `{}`\n",
        tokens
            .sprites
            .iter()
            .take(16)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- button_sprites: `{}`\n",
        tokens
            .button_sprites
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- close_sprites: `{}`\n",
        tokens
            .close_sprites
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- panel_sprites: `{}`\n",
        tokens
            .panel_sprites
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- parent_window_token: `{}`\n",
        tokens
            .parent_window_tokens
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- visible/open flags: `{}`\n",
        tokens
            .visible_flags
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- click handlers: `{}`\n",
        tokens
            .click_handlers
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str(&format!(
        "- component_templates: `{}`\n",
        tokens
            .component_templates
            .iter()
            .take(16)
            .cloned()
            .collect::<Vec<_>>()
            .join("`, `")
    ));
    out.push_str("\n## Intent Template\n\n");
    out.push_str(
        "Use this as the AI-facing template. Keep it as intent; do not paste final GUI code.\n\n",
    );
    out.push_str("```yaml\n");
    out.push_str("schema: hoi4skill.gui_intent.v1\n");
    out.push_str(&format!(
        "gui_kind: {}\n",
        if gui_kind == "all" {
            "standalone"
        } else {
            gui_kind
        }
    ));
    out.push_str("id_prefix: <prefix_matching_parent_style>\n");
    out.push_str("scripted_gui_id: <prefix>_gui\n");
    out.push_str("window_name: <prefix>_window\n");
    out.push_str("title: <visible title>\n");
    out.push_str("description: <visible description>\n");
    out.push_str("mount:\n");
    out.push_str("  decision_category: <for decision_attached only>\n");
    out.push_str("  parent_window_token: <use learned token when topbar/politics_tab mounted>\n");
    out.push_str("  map_window: <for map_window only>\n");
    out.push_str("state_protocol:\n");
    out.push_str("  open_flag: open_<prefix>\n");
    out.push_str("  close_button: close_<prefix>_click\n");
    out.push_str("scripted_effects:\n");
    out.push_str("  open_effect: open_<prefix>_gui\n");
    out.push_str("  close_effect: close_<prefix>_gui\n");
    out.push_str("  update_effects: []\n");
    out.push_str("widgets:\n");
    out.push_str("  - id: <parent_style_button_id>\n");
    out.push_str("    type: button\n");
    out.push_str("    localisation: <visible text>\n");
    out.push_str("    click_effect: <scripted_effect_id>\n");
    out.push_str("localisation_placeholders: []\n");
    out.push_str("questions_for_user: []\n");
    out.push_str("```\n\n");
    out.push_str("## Representative Examples\n\n");
    for kind in [
        "decision_attached",
        "standalone",
        "topbar_mount",
        "map_window",
    ] {
        out.push_str(&format!("### {kind}\n\n"));
        let examples = gui_style_entries_for_kind(reports, kind);
        if examples.is_empty() {
            out.push_str("- No direct parent-mod example found.\n\n");
        } else {
            for entry in examples.iter().take(5) {
                out.push_str(&format!(
                    "- `{}` in `{}` line {}: context=`{}`, window=`{}`, parent=`{}`\n",
                    entry.id,
                    entry.path,
                    entry.line,
                    entry.context_type.as_deref().unwrap_or(""),
                    entry.window_name.as_deref().unwrap_or(""),
                    entry.parent_window_token.as_deref().unwrap_or("")
                ));
            }
            out.push('\n');
        }
    }
    out.push_str("## Guardrails\n\n");
    for condition in large_mod_gui_authoring_stop_conditions() {
        out.push_str(&format!("- {condition}\n"));
    }
    out
}

pub(super) fn gui_style_entries_for_kind<'a>(
    reports: &'a [LargeModGuiPatternProfile],
    gui_kind: &str,
) -> Vec<&'a ScriptedGuiEntry> {
    reports
        .iter()
        .flat_map(|report| report.scripted_guis.iter())
        .filter(|entry| match gui_kind {
            "decision_attached" => entry.context_type.as_deref() == Some("decision_category"),
            "standalone" => entry.context_type.as_deref() == Some("player_context"),
            "topbar_mount" => {
                entry.context_type.as_deref() == Some("player_context")
                    && entry.parent_window_token.is_some()
            }
            "map_window" => {
                let id = entry.id.to_ascii_lowercase();
                let window = entry
                    .window_name
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                id.contains("map") || window.contains("map")
            }
            _ => true,
        })
        .collect()
}

pub(super) fn gui_style_template_json(
    roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
    aggregate: &LargeModGuiPatternAggregate,
    tokens: &GuiStyleTemplateTokens,
    gui_kind: &str,
    ok: bool,
    markdown_output: Option<&Path>,
    artifacts: &[String],
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_style_template.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"gui_kind\": {},\n  \"parent_mods\": {},\n  \"markdown_output\": {},\n  \"patterns\": {{\"decision_attached_gui\": {}, \"standalone_gui\": {}, \"mount_points\": {}, \"scripted_effects\": {}, \"tdr_map_gui\": {}}},\n  \"style_tokens\": {},\n  \"examples\": {},\n  \"artifacts\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "learned" } else { "insufficient_parent_gui_style" }),
        json_bool(ok),
        json_str(gui_kind),
        json_array(&roots),
        json_optional_str(markdown_output.map(|path| path.display().to_string()).as_deref()),
        json_bool(aggregate.has_decision_attached_gui),
        json_bool(aggregate.has_standalone_gui),
        json_bool(aggregate.has_mount_points),
        json_bool(aggregate.has_scripted_effects),
        json_bool(aggregate.has_tdr_map_gui),
        gui_style_tokens_json(tokens),
        gui_style_examples_json(reports),
        json_array(artifacts),
        json_array(&large_mod_gui_authoring_stop_conditions()),
    )
}

pub(super) fn gui_style_template_package_style_tokens_json(
    roots: &[PathBuf],
    tokens: &GuiStyleTemplateTokens,
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"parent_mods\": {},\n  \"style_tokens\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        gui_style_tokens_json(tokens),
        json_array(&[
            "Every token must be backed by style_token_evidence before a writer treats it as learned style.".to_string(),
            "Do not copy complete parent-mod GUI implementations; reuse only tokenized style evidence.".to_string(),
        ]),
    )
}

pub(super) fn gui_style_template_package_control_examples_json(
    roots: &[PathBuf],
    tokens: &GuiStyleTemplateTokens,
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    let control_items = gui_control_type_clausewitz_nodes()
        .into_iter()
        .map(|(control_type, clausewitz_nodes)| {
            let evidence = gui_style_control_type_evidence(tokens, control_type);
            format!(
                "    {{\"control_type\": {}, \"clausewitz_nodes\": {}, \"evidence_count\": {}, \"evidence\": {}, \"usable_by_writer\": {}}}",
                json_str(control_type),
                json_array(&clausewitz_nodes.iter().map(|value| value.to_string()).collect::<Vec<_>>()),
                evidence.len(),
                json_array(&evidence),
                json_bool(!evidence.is_empty()),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"parent_mods\": {},\n  \"controls\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        control_items,
        json_array(&[
            "A control type with evidence_count=0 must not be emitted by the GUI writer.".to_string(),
            "Unsupported or unevidenced controls must block and ask for parent-mod examples.".to_string(),
        ]),
    )
}

pub(super) fn gui_style_template_package_mount_examples_json(
    roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"parent_mods\": {},\n  \"examples\": {},\n  \"mount_contracts\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        gui_style_examples_json(reports),
        gui_mount_contracts_json(),
        json_array(&[
            "A gui_kind without mount examples must block or ask for an indexed parent-mod mount.".to_string(),
            "decision_attached requires an indexed decision category and context_type=decision_category.".to_string(),
        ]),
    )
}

pub(super) fn gui_mount_contracts_json() -> String {
    let items = [
        (
            "standalone",
            vec![
                "context_type=player_context",
                "window_name must resolve to interface/*.gui",
                "visible/open flag protocol required",
            ],
        ),
        (
            "topbar_mount",
            vec![
                "context_type=player_context",
                "parent_window_token must come from parent-mod style evidence",
                "window_name must resolve to interface/*.gui",
            ],
        ),
        (
            "decision_attached",
            vec![
                "context_type=decision_category",
                "decision category must mount scripted_gui",
                "decision category id must resolve through strict-code-index",
            ],
        ),
        (
            "map_window",
            vec![
                "map window must come from target/style interface evidence",
                "window_name must resolve to interface/*.gui",
                "TDR_map_GUI.gui style evidence is preferred when available",
            ],
        ),
    ]
    .into_iter()
    .map(|(kind, requirements)| {
        format!(
            "\"{}\": {{\"requirements\": {}}}",
            kind,
            json_array(
                &requirements
                    .into_iter()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            )
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    format!("{{{items}}}")
}

pub(super) fn gui_style_template_package_resource_index_json(
    roots: &[PathBuf],
    tokens: &GuiStyleTemplateTokens,
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"parent_mods\": {},\n  \"sprites\": {},\n  \"button_sprites\": {},\n  \"close_sprites\": {},\n  \"panel_sprites\": {},\n  \"tab_sprites\": {},\n  \"map_sprites\": {},\n  \"fonts\": {},\n  \"evidence\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        json_array(&tokens.sprites),
        json_array(&tokens.button_sprites),
        json_array(&tokens.close_sprites),
        json_array(&tokens.panel_sprites),
        json_array(&tokens.tab_sprites),
        json_array(&tokens.map_sprites),
        json_array(&tokens.fonts),
        json_array(&tokens.style_token_evidence),
        json_array(&[
            "A generated GUI sprite must resolve through this package, target mod, dependency mod, or game index before final write.".to_string(),
            "Missing sprites require asset_questions and register-gui-asset before apply-gui-intent final-check.".to_string(),
        ]),
    )
}

pub(super) fn gui_style_template_package_visual_template_examples_json(
    roots: &[PathBuf],
    tokens: &GuiStyleTemplateTokens,
) -> String {
    let roots = roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    let templates = gui_visual_template_examples(tokens);
    let visual_roles = templates
        .iter()
        .map(|template| template.role.clone())
        .collect::<Vec<_>>();
    let template_items = templates
        .iter()
        .map(|template| {
            format!(
                "    {{\"visual_role\": {}, \"visual_roles\": {}, \"style_tokens\": {}, \"evidence_count\": {}, \"evidence\": {}, \"usable_by_matcher\": {}}}",
                json_str(&template.role),
                json_array(std::slice::from_ref(&template.role)),
                json_array(&template.tokens),
                template.evidence.len(),
                json_array(&template.evidence),
                json_bool(!template.evidence.is_empty()),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"parent_mods\": {},\n  \"visual_roles\": {},\n  \"template_count\": {},\n  \"templates\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        json_array(&visual_roles),
        templates.len(),
        template_items,
        json_array(&[
            "Visual template examples are evidence summaries, not permission to copy parent GUI code.".to_string(),
            "Runtime style matching must still prove target GUI components, sprites, fonts, and structure overlap these parent examples.".to_string(),
        ]),
    )
}

#[derive(Clone, Debug)]
pub(super) struct GuiVisualTemplateExample {
    pub(super) role: String,
    pub(super) tokens: Vec<String>,
    pub(super) evidence: Vec<String>,
}

pub(super) fn gui_visual_template_examples(
    tokens: &GuiStyleTemplateTokens,
) -> Vec<GuiVisualTemplateExample> {
    let specs: [(&str, Vec<String>, &[&str]); 8] = [
        (
            "panel_background",
            tokens.panel_sprites.clone(),
            &["panel_sprite:", "structure:structure:has_panel_sprite"],
        ),
        (
            "close_button",
            tokens.close_sprites.clone(),
            &[
                "close_sprite:",
                "component_template:component:titlebar_close",
                "structure:structure:has_close_button",
            ],
        ),
        (
            "action_button",
            tokens.button_sprites.clone(),
            &[
                "button_sprite:",
                "structure:structure:has_action_button",
                "structure:structure:fonted_button_family",
            ],
        ),
        (
            "titlebar_close",
            vec!["component:titlebar_close".to_string()],
            &["component_template:component:titlebar_close"],
        ),
        (
            "list_detail_scroll",
            vec!["component:list_detail_scroll".to_string()],
            &["component_template:component:list_detail_scroll"],
        ),
        (
            "pagination_buttons",
            vec!["component:pagination_buttons".to_string()],
            &["component_template:component:pagination_buttons"],
        ),
        (
            "filter_list",
            vec!["component:filter_list".to_string()],
            &["component_template:component:filter_list"],
        ),
        (
            "fonted_text",
            tokens.fonts.clone(),
            &[
                "font:",
                "button_font:",
                "structure:structure:has_text_area",
                "structure:structure:text_and_button_family",
            ],
        ),
    ];
    specs
        .into_iter()
        .filter_map(|(role, raw_tokens, evidence_prefixes)| {
            let mut role_tokens = raw_tokens
                .into_iter()
                .filter(|token| {
                    !token.trim().is_empty()
                        && (token.starts_with("component:")
                            || tokens.sprites.contains(token)
                            || tokens.fonts.contains(token))
                })
                .collect::<Vec<_>>();
            role_tokens.sort();
            role_tokens.dedup();
            let evidence = gui_style_evidence_with_prefixes(
                &tokens.style_token_evidence,
                evidence_prefixes,
                32,
            );
            if role_tokens.is_empty() && evidence.is_empty() {
                None
            } else {
                Some(GuiVisualTemplateExample {
                    role: role.to_string(),
                    tokens: role_tokens,
                    evidence,
                })
            }
        })
        .collect()
}

pub(super) fn gui_style_evidence_with_prefixes(
    evidence: &[String],
    prefixes: &[&str],
    limit: usize,
) -> Vec<String> {
    let mut out = Vec::new();
    for item in evidence {
        if prefixes.iter().any(|prefix| item.starts_with(prefix)) {
            push_capped_unique(&mut out, item.clone(), limit);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub(super) fn gui_style_tokens_json(tokens: &GuiStyleTemplateTokens) -> String {
    format!(
        "{{\"fonts\": {}, \"sprites\": {}, \"button_sprites\": {}, \"close_sprites\": {}, \"panel_sprites\": {}, \"tab_sprites\": {}, \"map_sprites\": {}, \"parent_window_tokens\": {}, \"visible_flags\": {}, \"click_handlers\": {}, \"scripted_effect_bridges\": {}, \"window_names\": {}, \"structure_signatures\": {}, \"component_templates\": {}, \"style_token_evidence\": {}, \"control_type_evidence\": {}}}",
        json_array(&tokens.fonts),
        json_array(&tokens.sprites),
        json_array(&tokens.button_sprites),
        json_array(&tokens.close_sprites),
        json_array(&tokens.panel_sprites),
        json_array(&tokens.tab_sprites),
        json_array(&tokens.map_sprites),
        json_array(&tokens.parent_window_tokens),
        json_array(&tokens.visible_flags),
        json_array(&tokens.click_handlers),
        json_array(&tokens.scripted_effect_bridges),
        json_array(&tokens.window_names),
        json_array(&tokens.structure_signatures),
        json_array(&tokens.component_templates),
        json_array(&tokens.style_token_evidence),
        json_array(&tokens.control_type_evidence),
    )
}

pub(super) fn gui_style_examples_json(reports: &[LargeModGuiPatternProfile]) -> String {
    let mut groups = Vec::new();
    for kind in [
        "decision_attached",
        "standalone",
        "topbar_mount",
        "map_window",
    ] {
        let examples = gui_style_entries_for_kind(reports, kind)
            .into_iter()
            .take(8)
            .map(scripted_gui_entry_json)
            .collect::<Vec<_>>()
            .join(",\n");
        groups.push(format!("\"{kind}\": [{examples}]"));
    }
    format!("{{{}}}", groups.join(", "))
}

#[derive(Clone, Debug)]
pub(super) struct LargeModGuiPatternProfile {
    pub(super) mod_root: PathBuf,
    pub(super) scripted_gui_files: Vec<String>,
    pub(super) interface_gui_files: Vec<String>,
    pub(super) scripted_effect_files: Vec<String>,
    pub(super) decision_mounts: Vec<GuiDecisionMount>,
    pub(super) scripted_guis: Vec<ScriptedGuiEntry>,
    pub(super) interface_windows: Vec<String>,
    pub(super) scripted_effect_gui_entries: Vec<String>,
    pub(super) tdr_map_gui_files: Vec<String>,
    pub(super) missing_window_bindings: Vec<String>,
}

impl LargeModGuiPatternProfile {
    pub(super) fn has_decision_attached_gui(&self) -> bool {
        self.scripted_guis
            .iter()
            .any(|entry| entry.context_type.as_deref() == Some("decision_category"))
            || self.decision_mounts.iter().any(|mount| {
                self.scripted_guis
                    .iter()
                    .any(|entry| entry.id == mount.scripted_gui)
            })
    }

    pub(super) fn has_standalone_gui(&self) -> bool {
        self.scripted_guis
            .iter()
            .any(|entry| entry.context_type.as_deref() == Some("player_context"))
    }

    pub(super) fn has_mount_points(&self) -> bool {
        !self.decision_mounts.is_empty()
            || self
                .scripted_guis
                .iter()
                .any(|entry| entry.parent_window_token.is_some())
    }

    pub(super) fn has_scripted_effects(&self) -> bool {
        !self.scripted_effect_gui_entries.is_empty()
    }

    pub(super) fn has_tdr_map_gui(&self) -> bool {
        !self.tdr_map_gui_files.is_empty()
    }
}

#[derive(Clone, Debug)]
pub(super) struct GuiDecisionMount {
    pub(super) scripted_gui: String,
    pub(super) path: String,
    pub(super) line: usize,
}

#[derive(Clone, Debug)]
pub(super) struct GuiMountAudit {
    pub(super) ok: bool,
    pub(super) mod_root: PathBuf,
    pub(super) style_roots: Vec<PathBuf>,
    pub(super) gui_kind: String,
    pub(super) strict_code_index: bool,
    pub(super) target_profile: LargeModGuiPatternProfile,
    pub(super) style_profiles: Vec<LargeModGuiPatternProfile>,
    pub(super) style_tokens: GuiStyleTemplateTokens,
    pub(super) decision_category: Option<String>,
    pub(super) map_window: Option<String>,
    pub(super) blockers: Vec<String>,
    pub(super) questions: Vec<String>,
    pub(super) recommended_game_code: Vec<GuiRequestGameCodeCandidate>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiMountAuditScope {
    pub(super) scripted_gui_ids: BTreeSet<String>,
    pub(super) window_names: BTreeSet<String>,
}

pub(super) fn gui_mount_audit_scope_from_args(map: &ArgMap) -> Result<GuiMountAuditScope, String> {
    let mut scope = GuiMountAuditScope::default();
    for id in repeated_values(map, "scripted-gui-id")
        .into_iter()
        .chain(repeated_values(map, "scripted-gui"))
    {
        scope.scripted_gui_ids.insert(id.to_string());
    }
    for window in repeated_values(map, "window-name") {
        scope.window_names.insert(window.to_string());
    }
    if let Some(apply_report) = value(map, "apply-report") {
        let apply_report = normalize_path(apply_report)?;
        let text = read_utf8_lossy(&apply_report)?;
        if let Some(id) = top_level_json_string_field(&text, "scripted_gui_id") {
            if !id.trim().is_empty() {
                scope.scripted_gui_ids.insert(id);
            }
        }
        if let Some(window) = top_level_json_string_field(&text, "window_name") {
            if !window.trim().is_empty() {
                scope.window_names.insert(window);
            }
        }
    }
    Ok(scope)
}

pub(super) fn gui_mount_audit_report(
    mod_root: &Path,
    style_roots: &[PathBuf],
    gui_kind: &str,
    decision_category: Option<&str>,
    map_window: Option<&str>,
    strict_index: Option<&GameIndex>,
    scope: &GuiMountAuditScope,
) -> Result<GuiMountAudit, String> {
    let target_profile = large_mod_gui_pattern_profile(mod_root)?;
    let style_profiles = style_roots
        .iter()
        .map(|root| large_mod_gui_pattern_profile(root))
        .collect::<Result<Vec<_>, _>>()?;
    let token_reports = if style_profiles.is_empty() {
        vec![target_profile.clone()]
    } else {
        style_profiles.clone()
    };
    let style_tokens = collect_gui_style_template_tokens(&token_reports)?;
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    let target_windows = target_profile
        .interface_windows
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let target_scripted_gui_ids = target_profile
        .scripted_guis
        .iter()
        .map(|entry| entry.id.clone())
        .collect::<BTreeSet<_>>();
    let target_decision_mount_ids = target_profile
        .decision_mounts
        .iter()
        .map(|mount| mount.scripted_gui.clone())
        .collect::<BTreeSet<_>>();
    let scoped_scripted_guis = if scope.scripted_gui_ids.is_empty() && scope.window_names.is_empty()
    {
        target_profile.scripted_guis.clone()
    } else {
        target_profile
            .scripted_guis
            .iter()
            .filter(|entry| {
                scope.scripted_gui_ids.contains(&entry.id)
                    || entry
                        .window_name
                        .as_ref()
                        .is_some_and(|window| scope.window_names.contains(window))
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    let scoped_ids = scoped_scripted_guis
        .iter()
        .map(|entry| entry.id.clone())
        .collect::<BTreeSet<_>>();
    for mount in &target_profile.decision_mounts {
        if !scoped_ids.is_empty() && !scoped_ids.contains(&mount.scripted_gui) {
            continue;
        }
        if !target_scripted_gui_ids.contains(&mount.scripted_gui) {
            blockers.push(format!(
                "decision_mount_unknown_scripted_gui:{}:{}",
                mount.path, mount.scripted_gui
            ));
            questions.push(format!(
                "Decision mount `{}` in `{}` line {} does not point to a scripted_gui in the target mod; choose one of the audited scripted_gui ids.",
                mount.scripted_gui, mount.path, mount.line
            ));
        }
    }
    if !scope.scripted_gui_ids.is_empty()
        && scoped_scripted_guis.len() < scope.scripted_gui_ids.len()
    {
        for id in &scope.scripted_gui_ids {
            if !scoped_ids.contains(id) {
                blockers.push(format!("scoped_scripted_gui_missing:{id}"));
                questions.push(format!(
                    "The current apply report names scripted_gui `{id}`, but gui-mount-audit could not find it in the target profile."
                ));
            }
        }
    }
    for entry in &scoped_scripted_guis {
        match entry.window_name.as_deref() {
            Some(window) if target_windows.contains(window) => {}
            Some(window) => {
                blockers.push(format!(
                    "scripted_gui_window_missing_interface:{}:{}",
                    entry.id, window
                ));
                questions.push(format!(
                    "scripted_gui `{}` uses window `{window}`, but the target mod has no matching interface .gui window name. Create the window through the GUI writer or choose an indexed existing window.",
                    entry.id
                ));
            }
            None => {
                blockers.push(format!("scripted_gui_missing_window_name:{}", entry.id));
                questions.push(format!(
                    "scripted_gui `{}` must declare window_name before final GUI output is accepted.",
                    entry.id
                ));
            }
        }
        match entry.context_type.as_deref() {
            Some("player_context") | Some("decision_category") => {}
            Some(context) => {
                blockers.push(format!(
                    "scripted_gui_unknown_context_type:{}:{}",
                    entry.id, context
                ));
                questions.push(format!(
                    "scripted_gui `{}` has unsupported context_type `{context}`. Use indexed parent examples for player_context or decision_category before accepting it.",
                    entry.id
                ));
            }
            None => {
                blockers.push(format!("scripted_gui_missing_context_type:{}", entry.id));
                questions.push(format!(
                    "scripted_gui `{}` must declare context_type so the CLI can validate its mount contract.",
                    entry.id
                ));
            }
        }
        if entry.context_type.as_deref() == Some("decision_category")
            && !target_decision_mount_ids.contains(&entry.id)
        {
            blockers.push(format!(
                "decision_attached_scripted_gui_unmounted:{}",
                entry.id
            ));
            questions.push(format!(
                "scripted_gui `{}` is context_type=decision_category but no target decision category mounts it with scripted_gui = {}.",
                entry.id, entry.id
            ));
        }
        if let Some(parent) = entry.parent_window_token.as_deref() {
            if !style_tokens
                .parent_window_tokens
                .iter()
                .any(|candidate| candidate == parent)
            {
                blockers.push(format!("unknown_parent_window_token_mount:{parent}"));
                let candidates = nearest_or_first_string_candidates(
                    parent,
                    style_tokens.parent_window_tokens.iter().map(String::as_str),
                    12,
                );
                questions.push(format!(
                    "parent_window_token `{parent}` has no parent-mod style evidence. Choose one of the candidate tokens or provide a parent GUI sample: {}",
                    if candidates.is_empty() {
                        "no candidates found".to_string()
                    } else {
                        candidates.join(", ")
                    }
                ));
            }
        }
    }
    if gui_kind == "topbar_mount"
        && !scoped_scripted_guis
            .iter()
            .any(|entry| entry.parent_window_token.is_some())
    {
        blockers.push("topbar_mount_missing_parent_window_token".to_string());
        questions.push(
            "topbar_mount GUI must bind through an evidenced parent_window_token from the parent mod."
                .to_string(),
        );
    }
    if gui_kind == "decision_attached" {
        if !scoped_scripted_guis
            .iter()
            .any(|entry| entry.context_type.as_deref() == Some("decision_category"))
        {
            blockers.push("decision_attached_missing_scripted_gui_context".to_string());
        }
        if target_profile.decision_mounts.is_empty() {
            blockers.push("decision_attached_missing_decision_mount".to_string());
        }
    }
    if let Some(category) = decision_category {
        match strict_index {
            Some(index) if index.decision_categories.contains(category) => {}
            Some(index) => {
                blockers.push(format!("unknown_decision_category_mount:{category}"));
                let candidates = nearest_or_first_string_candidates(
                    category,
                    index.decision_categories.iter().map(String::as_str),
                    12,
                );
                questions.push(format!(
                    "Decision category `{category}` is absent from strict-code-index. Choose an indexed category before writing the GUI mount: {}",
                    if candidates.is_empty() {
                        "no candidates found".to_string()
                    } else {
                        candidates.join(", ")
                    }
                ));
            }
            None => {
                blockers.push(format!(
                    "decision_category_mount_requires_strict_code_index:{category}"
                ));
                questions.push(
                    "Rerun gui-mount-audit with --game-root <HOI4 root> --strict-code-index so the decision category mount can be proven instead of guessed."
                        .to_string(),
                );
            }
        }
    }
    let mut known_map_windows = style_tokens.window_names.clone();
    for window in &target_profile.interface_windows {
        push_capped_unique(&mut known_map_windows, window.clone(), 500);
    }
    if let Some(window) = map_window {
        if !known_map_windows.iter().any(|known| known == window) {
            blockers.push(format!("unknown_map_window_mount:{window}"));
            let candidates = nearest_or_first_string_candidates(
                window,
                known_map_windows.iter().map(String::as_str),
                12,
            );
            questions.push(format!(
                "Map window `{window}` is not evidenced by target/style interface windows. Choose a candidate or provide a parent GUI sample: {}",
                if candidates.is_empty() {
                    "no candidates found".to_string()
                } else {
                    candidates.join(", ")
                }
            ));
        }
    } else if gui_kind == "map_window"
        && !target_profile.has_tdr_map_gui()
        && !style_profiles
            .iter()
            .any(LargeModGuiPatternProfile::has_tdr_map_gui)
    {
        blockers.push("map_window_mount_missing_window_evidence".to_string());
        questions.push(
            "map_window GUI needs an explicit --map-window value or a parent-mod map GUI example."
                .to_string(),
        );
    }
    blockers.sort();
    blockers.dedup();
    questions.sort();
    questions.dedup();
    let recommended_game_code = gui_output_audit_recommended_game_code(&blockers);
    Ok(GuiMountAudit {
        ok: blockers.is_empty(),
        mod_root: mod_root.to_path_buf(),
        style_roots: style_roots.to_vec(),
        gui_kind: gui_kind.to_string(),
        strict_code_index: strict_index.is_some(),
        target_profile,
        style_profiles,
        style_tokens,
        decision_category: decision_category.map(str::to_string),
        map_window: map_window.map(str::to_string),
        blockers,
        questions,
        recommended_game_code,
    })
}

pub(super) fn gui_mount_audit_report_json(report: &GuiMountAudit) -> String {
    let style_roots = report
        .style_roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    let style_profiles = report
        .style_profiles
        .iter()
        .map(large_mod_gui_pattern_profile_json)
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_mount_audit.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"style_roots\": {},\n  \"gui_kind\": {},\n  \"strict_code_index\": {},\n  \"decision_category\": {},\n  \"map_window\": {},\n  \"target_profile\": {},\n  \"style_profiles\": [\n{}\n  ],\n  \"style_mount_tokens\": {{\"parent_window_tokens\": {}, \"window_names\": {}, \"style_token_evidence\": {}}},\n  \"blockers\": {},\n  \"questions\": {},\n  \"recommended_game_code\": [\n{}\n  ],\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if report.ok { "passed" } else { "blocked" }),
        json_bool(report.ok),
        json_str(&report.mod_root.display().to_string()),
        json_array(&style_roots),
        json_str(&report.gui_kind),
        json_bool(report.strict_code_index),
        json_optional_str(report.decision_category.as_deref()),
        json_optional_str(report.map_window.as_deref()),
        large_mod_gui_pattern_profile_json(&report.target_profile),
        style_profiles,
        json_array(&report.style_tokens.parent_window_tokens),
        json_array(&report.style_tokens.window_names),
        json_array(&report.style_tokens.style_token_evidence),
        json_array(&report.blockers),
        json_array(&report.questions),
        report
            .recommended_game_code
            .iter()
            .map(gui_request_game_code_candidate_json)
            .collect::<Vec<_>>()
            .join(",\n"),
        [gui_request_acceptance_item_json(
                "scripted_gui_window_bindings",
                "Every scripted_gui window_name resolves to a target interface .gui window.",
                report
                    .blockers
                    .iter()
                    .all(|blocker| !blocker.starts_with("scripted_gui_window_missing_interface")
                        && !blocker.starts_with("scripted_gui_missing_window_name")),
                "common/scripted_guis + interface/*.gui",
            ),
            gui_request_acceptance_item_json(
                "mount_points",
                "Decision, parent-window, and map-window mounts are evidenced before final GUI write.",
                report.blockers.iter().all(|blocker| {
                    !blocker.contains("_mount")
                        && !blocker.starts_with("decision_attached_")
                        && !blocker.starts_with("topbar_mount_")
                        && !blocker.starts_with("map_window_")
                }),
                "scripted_guis/decisions/style profile/strict-code-index",
            ),
            gui_request_acceptance_item_json(
                "strict_decision_category",
                "Requested decision category mount is proven by strict-code-index when supplied.",
                report.decision_category.is_none()
                    || (report.strict_code_index
                        && report
                            .blockers
                            .iter()
                            .all(|blocker| !blocker.contains("decision_category"))),
                "game-root + strict-code-index",
            )]
        .join(",\n"),
        json_array(&[
            "Do not save generated GUI files when gui_mount_audit.ok=false.".to_string(),
            "Unknown parent_window_token, decision category, or map window must ask the user or use the listed indexed candidates.".to_string(),
            "scripted_gui window_name must resolve to a concrete interface window before runtime GUI evidence is trusted.".to_string(),
        ]),
    )
}

#[derive(Clone, Debug)]
pub(super) struct ScriptedGuiEntry {
    pub(super) id: String,
    pub(super) path: String,
    pub(super) line: usize,
    pub(super) context_type: Option<String>,
    pub(super) parent_window_token: Option<String>,
    pub(super) window_name: Option<String>,
    pub(super) visible_flag_tokens: Vec<String>,
    pub(super) effect_tokens: Vec<String>,
    pub(super) action_effect_calls: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct LargeModGuiPatternAggregate {
    pub(super) mod_count: usize,
    pub(super) has_decision_attached_gui: bool,
    pub(super) has_standalone_gui: bool,
    pub(super) has_mount_points: bool,
    pub(super) has_scripted_effects: bool,
    pub(super) has_tdr_map_gui: bool,
}

impl LargeModGuiPatternAggregate {
    pub(super) fn from_reports(reports: &[LargeModGuiPatternProfile]) -> Self {
        Self {
            mod_count: reports.len(),
            has_decision_attached_gui: reports
                .iter()
                .any(LargeModGuiPatternProfile::has_decision_attached_gui),
            has_standalone_gui: reports
                .iter()
                .any(LargeModGuiPatternProfile::has_standalone_gui),
            has_mount_points: reports
                .iter()
                .any(LargeModGuiPatternProfile::has_mount_points),
            has_scripted_effects: reports
                .iter()
                .any(LargeModGuiPatternProfile::has_scripted_effects),
            has_tdr_map_gui: reports
                .iter()
                .any(LargeModGuiPatternProfile::has_tdr_map_gui),
        }
    }

    pub(super) fn required_patterns_ready(&self) -> bool {
        self.has_decision_attached_gui
            && self.has_standalone_gui
            && self.has_mount_points
            && self.has_scripted_effects
    }
}

pub(super) fn large_mod_gui_pattern_profile(
    mod_root: &Path,
) -> Result<LargeModGuiPatternProfile, String> {
    if !mod_root.is_dir() {
        return Err(format!("mod root does not exist: {}", mod_root.display()));
    }
    let scripted_gui_files = collect_profile_files_relative(
        mod_root,
        &mod_root.join("common").join("scripted_guis"),
        &["txt"],
        200,
    )?;
    let interface_gui_files =
        collect_profile_files_relative(mod_root, &mod_root.join("interface"), &["gui"], 500)?;
    let scripted_effect_files = collect_profile_files_relative(
        mod_root,
        &mod_root.join("common").join("scripted_effects"),
        &["txt"],
        500,
    )?;
    let mut scripted_guis = Vec::new();
    for path in &scripted_gui_files {
        let full = mod_root.join(path);
        scripted_guis.extend(parse_scripted_gui_entries(mod_root, &full)?);
    }
    let mut decision_mounts = Vec::new();
    for path in collect_profile_files_relative(
        mod_root,
        &mod_root.join("common").join("decisions"),
        &["txt"],
        500,
    )? {
        decision_mounts.extend(parse_decision_scripted_gui_mounts(
            mod_root,
            &mod_root.join(path),
        )?);
    }
    let mut interface_windows = Vec::new();
    for path in &interface_gui_files {
        interface_windows.extend(parse_gui_window_names(&mod_root.join(path))?);
    }
    interface_windows.sort();
    interface_windows.dedup();
    let scripted_effect_gui_entries =
        collect_scripted_effect_gui_entries(mod_root, &scripted_effect_files)?;
    let tdr_map_gui_files = interface_gui_files
        .iter()
        .filter(|path| {
            path.replace('\\', "/")
                .to_ascii_lowercase()
                .ends_with("tdr_map_gui.gui")
        })
        .cloned()
        .collect::<Vec<_>>();
    let missing_window_bindings = scripted_guis
        .iter()
        .filter_map(|entry| {
            let window = entry.window_name.as_ref()?;
            (!interface_windows
                .iter()
                .any(|candidate| candidate == window))
            .then(|| format!("{} -> {}", entry.id, window))
        })
        .take(40)
        .collect::<Vec<_>>();
    Ok(LargeModGuiPatternProfile {
        mod_root: mod_root.to_path_buf(),
        scripted_gui_files,
        interface_gui_files,
        scripted_effect_files,
        decision_mounts,
        scripted_guis,
        interface_windows,
        scripted_effect_gui_entries,
        tdr_map_gui_files,
        missing_window_bindings,
    })
}

pub(super) fn collect_profile_files_relative(
    root: &Path,
    dir: &Path,
    extensions: &[&str],
    cap: usize,
) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = collect_files(dir)?
        .into_iter()
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|value| {
                        extensions.iter().any(|ext| value.eq_ignore_ascii_case(ext))
                    })
        })
        .map(|path| relative_slash_path(root, &path))
        .collect::<Vec<_>>();
    files.sort();
    files.truncate(cap);
    Ok(files)
}

pub(super) fn parse_scripted_gui_entries(
    root: &Path,
    path: &Path,
) -> Result<Vec<ScriptedGuiEntry>, String> {
    let text = read_utf8_lossy(path)?;
    let rel = relative_slash_path(root, path);
    let mut entries = Vec::new();
    let mut in_root = false;
    let mut depth = 0i32;
    let mut current: Option<usize> = None;
    for (idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let before_depth = depth;
        if !in_root && line.starts_with("scripted_gui") && line.contains('{') {
            in_root = true;
            depth += brace_delta(line);
            continue;
        }
        if in_root && before_depth == 1 {
            if let Some(id) = block_header_name(line) {
                entries.push(ScriptedGuiEntry {
                    id,
                    path: rel.clone(),
                    line: idx + 1,
                    context_type: None,
                    parent_window_token: None,
                    window_name: None,
                    visible_flag_tokens: Vec::new(),
                    effect_tokens: Vec::new(),
                    action_effect_calls: Vec::new(),
                });
                current = Some(entries.len() - 1);
            }
        }
        if let Some(entry_idx) = current {
            if let Some(value) = large_mod_assignment_value(line, "context_type") {
                entries[entry_idx].context_type = Some(value);
            }
            if let Some(value) = large_mod_assignment_value(line, "parent_window_token") {
                entries[entry_idx].parent_window_token = Some(value);
            }
            if let Some(value) = large_mod_assignment_value(line, "window_name") {
                entries[entry_idx].window_name = Some(value);
            }
            for key in ["has_country_flag", "set_country_flag", "clr_country_flag"] {
                if let Some(value) = large_mod_assignment_value(line, key) {
                    push_capped_unique(&mut entries[entry_idx].visible_flag_tokens, value, 12);
                }
            }
            if line.ends_with("_click = {") || line.contains("_click = {") {
                if let Some(id) = block_header_name(line) {
                    push_capped_unique(&mut entries[entry_idx].effect_tokens, id, 12);
                }
            }
            for call in parse_scripted_gui_action_helper_calls(line) {
                push_capped_unique(&mut entries[entry_idx].action_effect_calls, call, 32);
            }
        }
        depth += brace_delta(line);
        if current.is_some() && depth <= 1 {
            current = None;
        }
        if in_root && depth <= 0 {
            in_root = false;
            depth = 0;
        }
    }
    Ok(entries)
}

pub(super) fn parse_scripted_gui_action_helper_calls(line: &str) -> Vec<String> {
    let mut calls = Vec::new();
    let line = line.split('#').next().unwrap_or("");
    let mut search_end = line.len();
    while let Some(eq_idx) = line[..search_end].rfind('=') {
        let tail = line[eq_idx + 1..].trim_start();
        if tail.starts_with("yes")
            && tail.get(3..).is_none_or(|rest| {
                rest.chars()
                    .next()
                    .is_none_or(|ch| !ch.is_ascii_alphanumeric() && ch != '_')
            })
        {
            let before = &line[..eq_idx];
            let token = before
                .trim_end()
                .rsplit(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                .next()
                .unwrap_or("")
                .trim();
            if gui_scripted_gui_action_helper_call_token(token) {
                push_capped_unique(&mut calls, token.to_string(), 32);
            }
        }
        search_end = eq_idx;
    }
    calls
}

pub(super) fn gui_scripted_gui_action_helper_call_token(token: &str) -> bool {
    if token.is_empty() || !token.contains('_') || token.ends_with("_click") {
        return false;
    }
    !matches!(
        token,
        "always"
            | "has_country_flag"
            | "set_country_flag"
            | "clr_country_flag"
            | "hidden_effect"
            | "visible"
    )
}

pub(super) fn parse_decision_scripted_gui_mounts(
    root: &Path,
    path: &Path,
) -> Result<Vec<GuiDecisionMount>, String> {
    let text = read_utf8_lossy(path)?;
    let rel = relative_slash_path(root, path);
    let mut mounts = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        for value in assignment_values(line.split('#').next().unwrap_or(""), "scripted_gui") {
            mounts.push(GuiDecisionMount {
                scripted_gui: value,
                path: rel.clone(),
                line: idx + 1,
            });
        }
    }
    Ok(mounts)
}

pub(super) fn parse_gui_window_names(path: &Path) -> Result<Vec<String>, String> {
    let text = read_utf8_lossy(path)?;
    let mut names = Vec::new();
    for line in text.lines() {
        for value in assignment_values(line.split('#').next().unwrap_or(""), "name") {
            push_capped_unique(&mut names, value, 2000);
        }
    }
    Ok(names)
}

pub(super) fn collect_scripted_effect_gui_entries(
    mod_root: &Path,
    files: &[String],
) -> Result<Vec<String>, String> {
    let mut entries = Vec::new();
    for relative in files {
        let text = read_utf8_lossy(&mod_root.join(relative))?;
        let mut current_effect: Option<String> = None;
        let mut depth = 0i32;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let before_depth = depth;
            if before_depth == 0 {
                current_effect = block_header_name(line);
            }
            let gui_related = line.contains("set_temp_variable")
                || line.contains("custom_effect_tooltip")
                || line.contains("set_country_flag")
                || line.contains("clr_country_flag")
                || line.contains("_gui")
                || line.contains("open_")
                || line.contains("close_");
            if gui_related {
                let label = current_effect
                    .as_deref()
                    .map(|effect| format!("{relative}:{effect}"))
                    .unwrap_or_else(|| relative.to_string());
                push_capped_unique(&mut entries, label, 80);
            }
            depth += brace_delta(line);
            if depth <= 0 {
                depth = 0;
                current_effect = None;
            }
        }
    }
    Ok(entries)
}

pub(super) fn block_header_name(line: &str) -> Option<String> {
    let (raw, rest) = line.split_once('=')?;
    if !rest.trim_start().starts_with('{') {
        return None;
    }
    let name = raw.trim();
    if name.is_empty()
        || matches!(
            name,
            "scripted_gui"
                | "effects"
                | "triggers"
                | "properties"
                | "visible"
                | "if"
                | "else_if"
                | "limit"
                | "OR"
                | "AND"
                | "NOT"
        )
    {
        None
    } else {
        Some(name.trim_matches('"').to_string())
    }
}

pub(super) fn large_mod_assignment_value(line: &str, key: &str) -> Option<String> {
    assignment_values(line, key).into_iter().next()
}

pub(super) fn assignment_values(line: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut offset = 0usize;
    while let Some(idx) = line[offset..].find(key) {
        let start = offset + idx;
        let before_ok = line[..start]
            .chars()
            .next_back()
            .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
        let Some(after) = line.get(start + key.len()..) else {
            break;
        };
        let after_trimmed = after.trim_start();
        if before_ok && after_trimmed.starts_with('=') {
            if let Some(value) = assignment_value_token(after_trimmed[1..].trim_start()) {
                push_capped_unique(&mut values, value, 2000);
            }
        }
        offset = start + key.len();
    }
    values
}

pub(super) fn assignment_value_token(raw_value: &str) -> Option<String> {
    let value = raw_value.trim();
    if value.is_empty() {
        return None;
    }
    if let Some(rest) = value.strip_prefix('"') {
        let token = rest.split('"').next().unwrap_or("").trim();
        return (!token.is_empty()).then(|| token.to_string());
    }
    let value = value.trim_start_matches('{').trim_start();
    let token = value
        .split(|ch: char| ch.is_whitespace() || matches!(ch, '{' | '}'))
        .next()
        .unwrap_or("")
        .trim_matches('"')
        .trim();
    (!token.is_empty()).then(|| token.to_string())
}

pub(super) fn brace_delta(line: &str) -> i32 {
    line.chars().filter(|ch| *ch == '{').count() as i32
        - line.chars().filter(|ch| *ch == '}').count() as i32
}

pub(super) fn push_capped_unique(values: &mut Vec<String>, value: String, cap: usize) {
    if values.len() < cap && !values.iter().any(|existing| existing == &value) {
        values.push(value);
    }
}

pub(super) fn large_mod_gui_pattern_audit_json(
    reports: &[LargeModGuiPatternProfile],
    aggregate: &LargeModGuiPatternAggregate,
    ok: bool,
) -> String {
    let report_json = reports
        .iter()
        .map(large_mod_gui_pattern_profile_json)
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_gui_pattern_audit.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_count\": {},\n  \"patterns\": {{\"decision_attached_gui\": {}, \"standalone_gui\": {}, \"mount_points\": {}, \"scripted_effects\": {}, \"tdr_map_gui\": {}}},\n  \"reports\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "passed" } else { "failed" }),
        json_bool(ok),
        aggregate.mod_count,
        json_bool(aggregate.has_decision_attached_gui),
        json_bool(aggregate.has_standalone_gui),
        json_bool(aggregate.has_mount_points),
        json_bool(aggregate.has_scripted_effects),
        json_bool(aggregate.has_tdr_map_gui),
        report_json,
        json_array(&[
            "Do not write GUI code until scripted_gui window_name has a matching interface window name.".to_string(),
            "Decision-attached GUI needs both common/scripted_guis context_type=decision_category and a decision category scripted_gui mount.".to_string(),
            "Standalone GUI needs a player_context scripted_gui, a visible/open flag protocol, and an interface .gui window.".to_string(),
            "Scripted effects should own reusable state/variable updates; GUI click handlers should call those helpers where possible.".to_string(),
        ])
    )
}

pub(super) fn large_mod_gui_pattern_profile_json(report: &LargeModGuiPatternProfile) -> String {
    let scripted_guis = report
        .scripted_guis
        .iter()
        .take(80)
        .map(scripted_gui_entry_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let decision_mounts = report
        .decision_mounts
        .iter()
        .take(80)
        .map(|mount| {
            format!(
                "      {{\"scripted_gui\": {}, \"path\": {}, \"line\": {}}}",
                json_str(&mount.scripted_gui),
                json_str(&mount.path),
                mount.line
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "    {{\n      \"mod_root\": {},\n      \"has_decision_attached_gui\": {},\n      \"has_standalone_gui\": {},\n      \"has_mount_points\": {},\n      \"has_scripted_effects\": {},\n      \"has_tdr_map_gui\": {},\n      \"scripted_gui_file_count\": {},\n      \"interface_gui_file_count\": {},\n      \"scripted_effect_file_count\": {},\n      \"scripted_gui_count\": {},\n      \"decision_mount_count\": {},\n      \"interface_window_count\": {},\n      \"scripted_effect_gui_entry_count\": {},\n      \"scripted_gui_files\": {},\n      \"interface_gui_files\": {},\n      \"tdr_map_gui_files\": {},\n      \"missing_window_bindings\": {},\n      \"decision_mounts\": [\n{}\n      ],\n      \"scripted_guis\": [\n{}\n      ],\n      \"scripted_effect_gui_entries\": {}\n    }}",
        json_str(&report.mod_root.display().to_string()),
        json_bool(report.has_decision_attached_gui()),
        json_bool(report.has_standalone_gui()),
        json_bool(report.has_mount_points()),
        json_bool(report.has_scripted_effects()),
        json_bool(report.has_tdr_map_gui()),
        report.scripted_gui_files.len(),
        report.interface_gui_files.len(),
        report.scripted_effect_files.len(),
        report.scripted_guis.len(),
        report.decision_mounts.len(),
        report.interface_windows.len(),
        report.scripted_effect_gui_entries.len(),
        json_array(&report.scripted_gui_files),
        json_array(&report.interface_gui_files),
        json_array(&report.tdr_map_gui_files),
        json_array(&report.missing_window_bindings),
        decision_mounts,
        scripted_guis,
        json_array(&report.scripted_effect_gui_entries),
    )
}

pub(super) fn scripted_gui_entry_json(entry: &ScriptedGuiEntry) -> String {
    format!(
        "      {{\"id\": {}, \"path\": {}, \"line\": {}, \"context_type\": {}, \"parent_window_token\": {}, \"window_name\": {}, \"visible_flag_tokens\": {}, \"effect_tokens\": {}}}",
        json_str(&entry.id),
        json_str(&entry.path),
        entry.line,
        json_optional_str(entry.context_type.as_deref()),
        json_optional_str(entry.parent_window_token.as_deref()),
        json_optional_str(entry.window_name.as_deref()),
        json_array(&entry.visible_flag_tokens),
        json_array(&entry.effect_tokens),
    )
}

pub(super) fn gui_decision_mount_json(mount: &GuiDecisionMount) -> String {
    format!(
        "      {{\"scripted_gui\": {}, \"path\": {}, \"line\": {}}}",
        json_str(&mount.scripted_gui),
        json_str(&mount.path),
        mount.line
    )
}

pub(super) fn init_large_mod_user_request_smoke_mod(mod_root: &Path) -> Result<(), String> {
    fs::create_dir_all(mod_root).map_err(|e| format!("create {}: {e}", mod_root.display()))?;
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"HOI4Skill User Request Smoke\"\nsupported_version=\"1.16.*\"\n",
    )
    .map_err(|e| format!("write descriptor.mod: {e}"))
}

pub(super) fn write_large_mod_user_request_smoke_inputs(
    request_input: &Path,
    focus_input: &Path,
    event_input: &Path,
    feature_input: &Path,
    dynamic_input: &Path,
    request_text: &str,
    tag: &str,
    prefix: &str,
) -> Result<(), String> {
    fs::write(request_input, request_text)
        .map_err(|e| format!("write {}: {e}", request_input.display()))?;
    fs::write(focus_input, "没收资本家\n革命工业委员会\n人民经济动员\n")
        .map_err(|e| format!("write {}: {e}", focus_input.display()))?;
    fs::write(
        event_input,
        format!("事件：建国宣言\n类型：国家事件\n目标：{tag}\n命名空间：{prefix}\n标题：建国宣言\n描述：【红色：人民站起来了】。新的政府宣布旧秩序已经结束。\n选项A：继续\n效果A：政治点+25"),
    )
    .map_err(|e| format!("write {}: {e}", event_input.display()))?;
    fs::write(
        feature_input,
        format!("决议：镇压资本家\n目标：{tag}\n分类：革命经济\n花费：25政治点\n效果：稳定度+5%\n描述：清查投机商与破坏生产的资本势力。\n\n民族精神：资本家的反抗\n目标：{tag}\n效果：稳定度-10%，政治点获取-5%\n描述：旧有资本势力正在组织抵抗。"),
    )
    .map_err(|e| format!("write {}: {e}", feature_input.display()))?;
    fs::write(
        dynamic_input,
        "动态修正：中国制造\n效果：建造速度+10%，生产效率上限+0.05",
    )
    .map_err(|e| format!("write {}: {e}", dynamic_input.display()))
}

pub(super) fn large_mod_user_request_smoke_report_json(
    output_dir: &Path,
    mod_root: &Path,
    target_mod_root: &Path,
    game_root: &Path,
    game_root_detected: bool,
    tag: &str,
    prefix: &str,
    request_input: &Path,
    focus_report: &Path,
    event_report: &Path,
    feature_report: &Path,
    dynamic_report: &Path,
    text_alignment_report: &Path,
    validation_report: &Path,
    target_profile: &LargeModCapabilitySmokeTargetProfile,
    generated_profile: &LargeModCapabilitySmokeTargetProfile,
    text_alignment_ok: bool,
    final_validation_ok: bool,
    steps: &[String],
) -> String {
    let ok = target_profile.ready()
        && generated_profile.ready()
        && text_alignment_ok
        && final_validation_ok
        && steps.iter().all(|step| step.contains("\"ok\": true"));
    let objective = [
        (
            "focus_writer",
            "User request produces national focus files through Rust writer final-check.",
            generated_profile.has_focus_content(),
            "common/national_focus",
        ),
        (
            "event_writer",
            "User request produces event files through Rust writer final-check.",
            generated_profile.has_event_content(),
            "events",
        ),
        (
            "decision_writer",
            "User request produces decision files through Rust writer final-check.",
            generated_profile.has_decision_content(),
            "common/decisions",
        ),
        (
            "national_spirit_writer",
            "User request produces national spirit files through Rust writer final-check.",
            generated_profile.has_national_spirit_content(),
            "common/ideas",
        ),
        (
            "dynamic_modifier_writer",
            "User request produces dynamic modifier protocol files, not national-spirit fallback.",
            generated_profile.has_dynamic_modifier_content(),
            "common/dynamic_modifiers + common/scripted_effects",
        ),
        (
            "localisation_writer",
            "User request produces localisation and preserves expected player-visible text.",
            generated_profile.has_localisation_content() && text_alignment_ok,
            "localisation + text_alignment",
        ),
        (
            "real_game_strict_validation",
            "Generated files pass validate --strict-code-index against a real HOI4 game root.",
            final_validation_ok,
            "validation_strict_code_index",
        ),
    ]
    .into_iter()
    .map(|(id, requirement, passed, evidence)| {
        format!(
            "    {{\"id\": {}, \"requirement\": {}, \"ok\": {}, \"evidence\": {}}}",
            json_str(id),
            json_str(requirement),
            json_bool(passed),
            json_str(evidence)
        )
    })
    .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_user_request_smoke.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"output_dir\": {},\n  \"mod_root\": {},\n  \"target_mod_root\": {},\n  \"target_profile_ready\": {},\n  \"generated_profile_ready\": {},\n  \"generated_profile_missing\": {},\n  \"game_root\": {},\n  \"game_root_detected\": {},\n  \"tag\": {},\n  \"prefix\": {},\n  \"request_input\": {},\n  \"focus_report\": {},\n  \"event_report\": {},\n  \"feature_report\": {},\n  \"dynamic_report\": {},\n  \"text_alignment_report\": {},\n  \"validation_report\": {},\n  \"text_alignment_ok\": {},\n  \"final_validation_ok\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"steps\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "passed" } else { "failed" }),
        json_bool(ok),
        json_str(&output_dir.display().to_string()),
        json_str(&mod_root.display().to_string()),
        json_str(&target_mod_root.display().to_string()),
        json_bool(target_profile.ready()),
        json_bool(generated_profile.ready()),
        json_array(&generated_profile.missing),
        json_str(&game_root.display().to_string()),
        json_bool(game_root_detected),
        json_str(tag),
        json_str(prefix),
        json_str(&request_input.display().to_string()),
        json_str(&focus_report.display().to_string()),
        json_str(&event_report.display().to_string()),
        json_str(&feature_report.display().to_string()),
        json_str(&dynamic_report.display().to_string()),
        json_str(&text_alignment_report.display().to_string()),
        json_str(&validation_report.display().to_string()),
        json_bool(text_alignment_ok),
        json_bool(final_validation_ok),
        objective.join(",\n"),
        steps.join(",\n"),
        json_array(&[
            "This smoke writes only to its temporary output mod, never to the target KXC/MDARD mod root.".to_string(),
            "Dynamic modifiers must stay in common/dynamic_modifiers plus scripted_effects; do not rewrite them as national spirits.".to_string(),
            "After real user edits, rerun validate --strict-code-index and check-text-alignment on the actual changed files.".to_string(),
        ])
    )
}

pub(super) fn large_mod_real_readiness_smoke_report_json(
    output_dir: &Path,
    target_mod_root: &Path,
    game_root: &Path,
    game_root_detected: bool,
    capability_report: &Path,
    validation_report: &Path,
    generated_mod_root: &Path,
    capability_smoke_passed: bool,
    target_profile_ready: bool,
    final_validation_ok: bool,
    capability_error: Option<&str>,
    validation_error: Option<&str>,
) -> String {
    let ok = capability_smoke_passed && target_profile_ready && final_validation_ok;
    let objective = [
        (
            "word_excel_text_semiauto_inputs",
            "Word, Excel, and plain text requests are accepted by the semiauto large-mod workflow.",
            capability_smoke_passed,
            "capability_smoke.smoke_passed",
        ),
        (
            "kxc_mdard_target_profile",
            "Target mod root is a real large-mod-shaped directory with all required content families.",
            target_profile_ready,
            "capability_smoke.target_profile_ready",
        ),
        (
            "real_game_strict_validation",
            "Generated smoke mod passes validate --strict-code-index against a real HOI4 game root.",
            final_validation_ok,
            "validation_strict_code_index.ok + strict_code_index",
        ),
    ]
    .into_iter()
    .map(|(id, requirement, passed, evidence)| {
        format!(
            "    {{\"id\": {}, \"requirement\": {}, \"ok\": {}, \"evidence\": {}}}",
            json_str(id),
            json_str(requirement),
            json_bool(passed),
            json_str(evidence)
        )
    })
    .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_real_readiness_smoke.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"output_dir\": {},\n  \"target_mod_root\": {},\n  \"game_root\": {},\n  \"game_root_detected\": {},\n  \"generated_mod_root\": {},\n  \"capability_report\": {},\n  \"validation_report\": {},\n  \"capability_smoke_passed\": {},\n  \"target_profile_ready\": {},\n  \"final_validation_ok\": {},\n  \"capability_error\": {},\n  \"validation_error\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "passed" } else { "failed" }),
        json_bool(ok),
        json_str(&output_dir.display().to_string()),
        json_str(&target_mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_bool(game_root_detected),
        json_str(&generated_mod_root.display().to_string()),
        json_str(&capability_report.display().to_string()),
        json_str(&validation_report.display().to_string()),
        json_bool(capability_smoke_passed),
        json_bool(target_profile_ready),
        json_bool(final_validation_ok),
        json_optional_str(capability_error),
        json_optional_str(validation_error),
        objective.join(",\n"),
        json_array(&[
            "This command writes only temporary smoke output; it does not edit the target KXC/MDARD mod root.".to_string(),
            "Passing this smoke does not replace validating the final user-requested edit after real writers apply it.".to_string(),
            "If final_validation_ok is false, feed validation_report into validate-repair-context before any claim of readiness.".to_string(),
        ])
    )
}

pub(super) fn large_mod_real_readiness_smoke_report_markdown(
    target_mod_root: &Path,
    game_root: &Path,
    capability_report: &Path,
    validation_report: &Path,
    capability_smoke_passed: bool,
    target_profile_ready: bool,
    final_validation_ok: bool,
    capability_error: Option<&str>,
    validation_error: Option<&str>,
) -> String {
    let ok = capability_smoke_passed && target_profile_ready && final_validation_ok;
    let mut out = String::new();
    out.push_str("# Real Mod Smoke\n\n");
    out.push_str(&format!(
        "- status: `{}`\n",
        if ok { "passed" } else { "failed" }
    ));
    out.push_str(&format!("- ok: `{}`\n", ok));
    out.push_str(&format!(
        "- target_mod_root: `{}`\n",
        target_mod_root.display()
    ));
    out.push_str(&format!("- game_root: `{}`\n", game_root.display()));
    out.push_str(&format!(
        "- capability_report: `{}`\n",
        capability_report.display()
    ));
    out.push_str(&format!(
        "- validation_report: `{}`\n",
        validation_report.display()
    ));
    out.push_str("\n## Checks\n\n");
    out.push_str(&format!(
        "- capability_smoke_passed: `{}`\n",
        capability_smoke_passed
    ));
    out.push_str(&format!(
        "- target_profile_ready: `{}`\n",
        target_profile_ready
    ));
    out.push_str(&format!(
        "- final_validation_ok: `{}`\n",
        final_validation_ok
    ));
    if let Some(error) = capability_error {
        out.push_str(&format!("- capability_error: `{}`\n", error));
    }
    if let Some(error) = validation_error {
        out.push_str(&format!("- validation_error: `{}`\n", error));
    }
    out.push_str("\n## Stop Conditions\n\n");
    out.push_str(
        "- This smoke writes only temporary output and does not edit the target mod root.\n",
    );
    out.push_str(
        "- Passing this smoke does not replace validating the final user-requested edit.\n",
    );
    out
}

pub(super) fn write_large_mod_capability_smoke_inputs(
    docx: &Path,
    xlsx: &Path,
    text: &Path,
) -> Result<(), String> {
    write_large_mod_smoke_docx(
        docx,
        &[
            "国策：没收资本家",
            "效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件：建国宣言",
        ],
    )?;
    write_large_mod_smoke_xlsx(
        xlsx,
        &[
            "事件：建国宣言 标题：中华人民共和国成立 描述：【红色：人民站起来了】 选项：万岁",
            "决议：镇压资本家 花费25政治点数 效果：add_stability = 0.05",
            "本地化：【中共旗子】中华人民共和国成立。",
        ],
    )?;
    fs::write(
        text,
        "动态修正：中国制造 建造速度+10%\n生产效率上限+0.05\n本地化：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国今天成立了\n",
    )
    .map_err(|e| format!("write {}: {e}", text.display()))
}

pub(super) fn write_large_mod_capability_smoke_gate_reports(
    mod_root: &Path,
    repair_report: &Path,
    production_report: &Path,
    validation_report: &Path,
    text_alignment_report: &Path,
) -> Result<(), String> {
    if let Some(parent) = repair_report.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(
        repair_report,
        "{\n  \"schema\": \"hoi4skill.large_mod_repair_workflow.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .map_err(|e| format!("write {}: {e}", repair_report.display()))?;
    fs::write(
        production_report,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": \"ok\", \"semiauto_ready\": true, \"release_ready\": false\n}\n",
    )
    .map_err(|e| format!("write {}: {e}", production_report.display()))?;
    fs::write(
        validation_report,
        format!(
            "{{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": true,\n  \"status\": \"ok\",\n  \"mod_root\": {},\n  \"game_root\": \"<smoke>\",\n  \"strict_code_index\": true,\n  \"effective_errors\": 0,\n  \"error_count\": 0,\n  \"new_error_count\": 0\n}}\n",
            json_str(&mod_root.display().to_string())
        ),
    )
    .map_err(|e| format!("write {}: {e}", validation_report.display()))?;
    fs::write(
        text_alignment_report,
        format!(
            "{{\n  \"schema\": \"hoi4skill.text_alignment.v1\",\n  \"mod_root\": {},\n  \"ok\": true,\n  \"missing_count\": 0,\n  \"mismatch_count\": 0,\n  \"missing_translation_count\": 0,\n  \"extra_translation_count\": 0\n}}\n",
            json_str(&mod_root.display().to_string())
        ),
    )
    .map_err(|e| format!("write {}: {e}", text_alignment_report.display()))
}

pub(super) fn large_mod_capability_smoke_step_json(
    id: &str,
    path: &Path,
    result: Result<(), String>,
) -> String {
    match result {
        Ok(()) => format!(
            "    {{\"id\": {}, \"ok\": true, \"path\": {}, \"exists\": {}, \"error\": null}}",
            json_str(id),
            json_str(&path.display().to_string()),
            json_bool(path.exists())
        ),
        Err(err) => format!(
            "    {{\"id\": {}, \"ok\": false, \"path\": {}, \"exists\": {}, \"error\": {}}}",
            json_str(id),
            json_str(&path.display().to_string()),
            json_bool(path.exists()),
            json_str(&err)
        ),
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct LargeModCapabilitySmokeTargetProfile {
    pub(super) exists: bool,
    pub(super) descriptor: bool,
    pub(super) focus_file_count: usize,
    pub(super) event_file_count: usize,
    pub(super) decision_file_count: usize,
    pub(super) idea_file_count: usize,
    pub(super) dynamic_modifier_file_count: usize,
    pub(super) scripted_effect_protocol_file_count: usize,
    pub(super) localisation_file_count: usize,
    pub(super) missing: Vec<String>,
}

impl LargeModCapabilitySmokeTargetProfile {
    pub(super) fn ready(&self) -> bool {
        self.exists
            && self.descriptor
            && self.focus_file_count > 0
            && self.event_file_count > 0
            && self.decision_file_count > 0
            && self.idea_file_count > 0
            && (self.dynamic_modifier_file_count > 0
                || self.scripted_effect_protocol_file_count > 0)
            && self.localisation_file_count > 0
    }

    pub(super) fn has_focus_content(&self) -> bool {
        self.focus_file_count > 0
    }

    pub(super) fn has_event_content(&self) -> bool {
        self.event_file_count > 0
    }

    pub(super) fn has_decision_content(&self) -> bool {
        self.decision_file_count > 0
    }

    pub(super) fn has_national_spirit_content(&self) -> bool {
        self.idea_file_count > 0
    }

    pub(super) fn has_dynamic_modifier_content(&self) -> bool {
        self.dynamic_modifier_file_count > 0 || self.scripted_effect_protocol_file_count > 0
    }

    pub(super) fn has_localisation_content(&self) -> bool {
        self.localisation_file_count > 0
    }
}

pub(super) fn large_mod_capability_smoke_target_profile(
    target_mod_root: Option<&Path>,
) -> LargeModCapabilitySmokeTargetProfile {
    let Some(root) = target_mod_root else {
        return LargeModCapabilitySmokeTargetProfile::default();
    };
    let exists = root.is_dir();
    let descriptor = root.join("descriptor.mod").is_file();
    let focus_file_count =
        count_profile_files_capped(&root.join("common").join("national_focus"), &["txt"], 50);
    let event_file_count = count_profile_files_capped(&root.join("events"), &["txt"], 50);
    let decision_file_count =
        count_profile_files_capped(&root.join("common").join("decisions"), &["txt"], 50)
            + count_profile_files_capped(
                &root.join("common").join("decisions").join("categories"),
                &["txt"],
                50,
            );
    let idea_file_count =
        count_profile_files_capped(&root.join("common").join("ideas"), &["txt"], 50);
    let dynamic_modifier_file_count =
        count_profile_files_capped(&root.join("common").join("dynamic_modifiers"), &["txt"], 50);
    let scripted_effect_protocol_file_count = count_scripted_effect_protocol_files_capped(
        &root.join("common").join("scripted_effects"),
        50,
    );
    let localisation_file_count =
        count_profile_files_capped(&root.join("localisation"), &["yml", "yaml"], 50);

    let mut profile = LargeModCapabilitySmokeTargetProfile {
        exists,
        descriptor,
        focus_file_count,
        event_file_count,
        decision_file_count,
        idea_file_count,
        dynamic_modifier_file_count,
        scripted_effect_protocol_file_count,
        localisation_file_count,
        missing: Vec::new(),
    };
    if !profile.exists {
        profile.missing.push("target_mod_root".to_string());
    }
    if !profile.descriptor {
        profile.missing.push("descriptor.mod".to_string());
    }
    if !profile.has_focus_content() {
        profile.missing.push("common/national_focus".to_string());
    }
    if !profile.has_event_content() {
        profile.missing.push("events".to_string());
    }
    if !profile.has_decision_content() {
        profile.missing.push("common/decisions".to_string());
    }
    if !profile.has_national_spirit_content() {
        profile.missing.push("common/ideas".to_string());
    }
    if !profile.has_dynamic_modifier_content() {
        profile
            .missing
            .push("common/dynamic_modifiers or scripted_effect dynamic protocol".to_string());
    }
    if !profile.has_localisation_content() {
        profile.missing.push("localisation".to_string());
    }
    profile
}

pub(super) fn count_profile_files_capped(dir: &Path, extensions: &[&str], cap: usize) -> usize {
    if cap == 0 || !dir.is_dir() {
        return 0;
    }
    let mut count = 0usize;
    count_profile_files_capped_inner(dir, extensions, cap, &mut count);
    count
}

pub(super) fn count_profile_files_capped_inner(
    dir: &Path,
    extensions: &[&str],
    cap: usize,
    count: &mut usize,
) {
    if *count >= cap {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if *count >= cap {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            count_profile_files_capped_inner(&path, extensions, cap, count);
        } else if path.is_file()
            && path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| extensions.iter().any(|ext| value.eq_ignore_ascii_case(ext)))
        {
            *count += 1;
        }
    }
}

pub(super) fn count_scripted_effect_protocol_files_capped(dir: &Path, cap: usize) -> usize {
    if cap == 0 || !dir.is_dir() {
        return 0;
    }
    let mut count = 0usize;
    count_scripted_effect_protocol_files_capped_inner(dir, cap, &mut count);
    count
}

pub(super) fn count_scripted_effect_protocol_files_capped_inner(
    dir: &Path,
    cap: usize,
    count: &mut usize,
) {
    if *count >= cap {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if *count >= cap {
            return;
        }
        let path = entry.path();
        if path.is_dir() {
            count_scripted_effect_protocol_files_capped_inner(&path, cap, count);
        } else if path.is_file()
            && path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("txt"))
            && read_utf8_lossy(&path)
                .is_ok_and(|text| scripted_effect_has_dynamic_modifier_protocol(&text))
        {
            *count += 1;
        }
    }
}

pub(super) fn scripted_effect_has_dynamic_modifier_protocol(text: &str) -> bool {
    text.contains("custom_effect_tooltip")
        && (text.contains("set_temp_variable")
            || text.contains("add_to_temp_variable")
            || text.contains("add_dynamic_modifier")
            || text.contains("remove_dynamic_modifier"))
}

pub(super) fn large_mod_capability_smoke_report_json(
    target_mod_root: Option<&Path>,
    target_mod_exists: bool,
    target_descriptor_exists: bool,
    target_profile: &LargeModCapabilitySmokeTargetProfile,
    target_profile_required: bool,
    output_dir: &Path,
    mod_root: &Path,
    input_dir: &Path,
    author_report: &Path,
    sources_report: &Path,
    acceptance_report: &Path,
    steps: &[String],
    smoke_passed: bool,
    acceptance_ok: bool,
    has_word_input: bool,
    has_excel_input: bool,
    has_plain_text_input: bool,
    six_lane_source_coverage: bool,
    target_requirement_ok: bool,
    target_root_requirement_ok: bool,
) -> String {
    let completed_steps = steps
        .iter()
        .filter(|step| step.contains("\"ok\": true"))
        .count();
    let progress_percent = percentage(completed_steps, steps.len());
    let matrix = large_mod_capability_smoke_objective_matrix_json(
        acceptance_ok,
        has_word_input,
        has_excel_input,
        has_plain_text_input,
        six_lane_source_coverage,
        target_root_requirement_ok,
        target_profile_required,
        target_profile.ready(),
    );
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_capability_smoke.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"smoke_passed\": {},\n  \"progress_percent\": {},\n  \"target_mod_root\": {},\n  \"target_mod_exists\": {},\n  \"target_descriptor_exists\": {},\n  \"target_requirement_ok\": {},\n  \"target_profile_required\": {},\n  \"target_profile_ready\": {},\n  \"target_profile_missing\": {},\n  \"target_has_focus_content\": {},\n  \"target_has_event_content\": {},\n  \"target_has_decision_content\": {},\n  \"target_has_national_spirit_content\": {},\n  \"target_has_dynamic_modifier_content\": {},\n  \"target_has_localisation_content\": {},\n  \"target_focus_file_count\": {},\n  \"target_event_file_count\": {},\n  \"target_decision_file_count\": {},\n  \"target_idea_file_count\": {},\n  \"target_dynamic_modifier_file_count\": {},\n  \"target_scripted_effect_protocol_file_count\": {},\n  \"target_localisation_file_count\": {},\n  \"output_dir\": {},\n  \"mod_root\": {},\n  \"input_dir\": {},\n  \"author_report\": {},\n  \"request_sources_report\": {},\n  \"acceptance_report\": {},\n  \"acceptance_ok\": {},\n  \"has_word_input\": {},\n  \"has_excel_input\": {},\n  \"has_plain_text_input\": {},\n  \"six_lane_source_coverage\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"steps\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if smoke_passed { "passed" } else { "failed" }),
        json_bool(smoke_passed),
        json_bool(smoke_passed),
        progress_percent,
        json_optional_str(target_mod_root.map(|path| path.display().to_string()).as_deref()),
        json_bool(target_mod_exists),
        json_bool(target_descriptor_exists),
        json_bool(target_requirement_ok),
        json_bool(target_profile_required),
        json_bool(target_profile.ready()),
        json_array(&target_profile.missing),
        json_bool(target_profile.has_focus_content()),
        json_bool(target_profile.has_event_content()),
        json_bool(target_profile.has_decision_content()),
        json_bool(target_profile.has_national_spirit_content()),
        json_bool(target_profile.has_dynamic_modifier_content()),
        json_bool(target_profile.has_localisation_content()),
        target_profile.focus_file_count,
        target_profile.event_file_count,
        target_profile.decision_file_count,
        target_profile.idea_file_count,
        target_profile.dynamic_modifier_file_count,
        target_profile.scripted_effect_protocol_file_count,
        target_profile.localisation_file_count,
        json_str(&output_dir.display().to_string()),
        json_str(&mod_root.display().to_string()),
        json_str(&input_dir.display().to_string()),
        json_str(&author_report.display().to_string()),
        json_str(&sources_report.display().to_string()),
        json_str(&acceptance_report.display().to_string()),
        json_bool(acceptance_ok),
        json_bool(has_word_input),
        json_bool(has_excel_input),
        json_bool(has_plain_text_input),
        json_bool(six_lane_source_coverage),
        matrix.join(",\n"),
        steps.join(",\n"),
        json_array(&[
            "Smoke proves the semiauto source-ingestion and build-acceptance contract; it is not a real mod release.".to_string(),
            "Do not treat smoke validation fixtures as a replacement for validate --strict-code-index against a real HOI4 game root.".to_string(),
            "For a real KXC/MDARD-scale mod, rerun build workflow with real --game-root, dependency mods, and final validation.".to_string(),
        ])
    )
}

pub(super) fn large_mod_capability_smoke_objective_matrix_json(
    acceptance_ok: bool,
    has_word_input: bool,
    has_excel_input: bool,
    has_plain_text_input: bool,
    six_lane_source_coverage: bool,
    target_requirement_ok: bool,
    target_profile_required: bool,
    target_profile_ready: bool,
) -> Vec<String> {
    [
        (
            "word_input",
            "User can provide Word/docx source input.",
            has_word_input,
            "request_sources_report.has_word_input",
        ),
        (
            "excel_input",
            "User can provide Excel/xlsx source input.",
            has_excel_input,
            "request_sources_report.has_excel_input",
        ),
        (
            "plain_text_input",
            "User can provide plain text source input.",
            has_plain_text_input,
            "request_sources_report.has_plain_text_input",
        ),
        (
            "six_content_lanes",
            "Request covers focus, event, decision, national spirit, dynamic modifier, and localisation lanes.",
            six_lane_source_coverage,
            "request_sources_report.six_lane_source_coverage",
        ),
        (
            "build_acceptance",
            "Build acceptance enforces input modes, six lanes, ready state, and final validation gates.",
            acceptance_ok,
            "large_mod_build_acceptance.ok",
        ),
        (
            "kxc_mdard_target_ready",
            "Target mod root exists and has descriptor.mod when required.",
            target_requirement_ok,
            "target_mod_root + descriptor.mod",
        ),
        (
            "target_large_mod_profile",
            "When required, target mod root has focus, event, decision, national spirit, dynamic modifier, and localisation content.",
            !target_profile_required || target_profile_ready,
            "target_profile_ready + target_profile_missing",
        ),
    ]
    .into_iter()
    .map(|(id, requirement, ok, evidence)| {
        format!(
            "    {{\"id\": {}, \"requirement\": {}, \"ok\": {}, \"evidence\": {}}}",
            json_str(id),
            json_str(requirement),
            json_bool(ok),
            json_str(evidence)
        )
    })
    .collect()
}

pub(super) fn write_large_mod_smoke_docx(path: &Path, paragraphs: &[&str]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let file = fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    let body = paragraphs
        .iter()
        .map(|paragraph| {
            format!(
                r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                large_mod_smoke_xml_escape(paragraph)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "word/document.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
        ),
    )?;
    zip.finish()
        .map(|_| ())
        .map_err(|e| format!("finish {}: {e}", path.display()))
}

pub(super) fn write_large_mod_smoke_xlsx(path: &Path, rows: &[&str]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let file = fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Requests" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    )?;
    let sheet_rows = rows
        .iter()
        .enumerate()
        .map(|(idx, value)| {
            let row = idx + 1;
            format!(
                r#"<row r="{row}"><c r="A{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                large_mod_smoke_xml_escape(value)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
{sheet_rows}
  </sheetData>
</worksheet>"#
        ),
    )?;
    zip.finish()
        .map(|_| ())
        .map_err(|e| format!("finish {}: {e}", path.display()))
}

pub(super) fn write_large_mod_smoke_zip_xml(
    zip: &mut zip::ZipWriter<fs::File>,
    options: zip::write::SimpleFileOptions,
    path: &str,
    xml: &str,
) -> Result<(), String> {
    use std::io::Write;

    zip.start_file(path, options)
        .map_err(|e| format!("start zip file {path}: {e}"))?;
    zip.write_all(xml.as_bytes())
        .map_err(|e| format!("write zip file {path}: {e}"))
}

pub(super) fn large_mod_smoke_xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(super) fn large_mod_source_text(map: &ArgMap) -> Result<String, String> {
    if let Some(text) = value(map, "text") {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        let path = normalize_path(input)?;
        return read_utf8_lossy(&path);
    }
    Err("missing --text or --input".to_string())
}

pub(super) fn large_mod_blueprint_path_from_args(
    map: &ArgMap,
    mod_root: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(blueprint) = value(map, "blueprint") {
        return normalize_path(blueprint);
    }
    if let Some(root) = mod_root {
        return Ok(root.join(".hoi4skill").join("large_mod_blueprint.yml"));
    }
    Err("missing --blueprint or --mod-root".to_string())
}

pub(crate) fn plan_large_mod_blueprint(
    source: &str,
    name: &str,
    acronym: &str,
    default_language: &str,
) -> LargeModBlueprint {
    let countries = infer_blueprint_items(
        source,
        &["countries", "country", "tags", "nations"],
        "country",
    );
    let regions = infer_blueprint_items(source, &["regions", "region", "areas"], "region");
    let systems = infer_blueprint_items(
        source,
        &["systems", "system", "mechanics", "features"],
        "system",
    );
    let milestones = vec![
        "prototype_playable_country".to_string(),
        "regional_content_pass".to_string(),
        "cross_system_integration".to_string(),
        "localisation_and_asset_pass".to_string(),
        "playtest_regression".to_string(),
    ];
    let asset_needs = vec![
        "focus_icons".to_string(),
        "event_pictures".to_string(),
        "idea_icons".to_string(),
        "portraits".to_string(),
    ];
    let mut localisation_languages = vec![default_language.to_string()];
    if default_language != "english" {
        localisation_languages.push("english".to_string());
    }
    LargeModBlueprint {
        name: name.to_string(),
        acronym: acronym.to_string(),
        default_language: default_language.to_string(),
        summary: compact_summary(source),
        countries: if countries.is_empty() {
            vec![BlueprintItem::new("core_country", "Core Country", "major")]
        } else {
            countries
        },
        regions: if regions.is_empty() {
            vec![BlueprintItem::new("core_region", "Core Region", "major")]
        } else {
            regions
        },
        systems: if systems.is_empty() {
            vec![
                BlueprintItem::new("political_paths", "Political Paths", "major"),
                BlueprintItem::new("economic_system", "Economic System", "major"),
                BlueprintItem::new("regional_crisis", "Regional Crisis", "supporting"),
            ]
        } else {
            systems
        },
        milestones,
        asset_needs,
        localisation_languages,
    }
}

impl BlueprintItem {
    pub(super) fn new(id: &str, name: &str, priority: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            priority: priority.to_string(),
        }
    }
}

impl LargeModBlueprint {
    pub(crate) fn to_yaml(&self) -> String {
        let mut out = String::new();
        out.push_str("schema: \"hoi4skill.large_mod_blueprint.v1\"\n");
        out.push_str(&format!("name: {}\n", json_str(&self.name)));
        out.push_str(&format!("acronym: {}\n", json_str(&self.acronym)));
        out.push_str(&format!(
            "default_language: {}\n",
            json_str(&self.default_language)
        ));
        out.push_str("summary: |-\n");
        for line in self.summary.lines() {
            out.push_str("  ");
            out.push_str(line);
            out.push('\n');
        }
        push_item_list(&mut out, "countries", &self.countries);
        push_item_list(&mut out, "regions", &self.regions);
        push_item_list(&mut out, "systems", &self.systems);
        push_string_list(&mut out, "milestones", &self.milestones);
        push_string_list(&mut out, "asset_needs", &self.asset_needs);
        push_string_list(
            &mut out,
            "localisation_languages",
            &self.localisation_languages,
        );
        out
    }
}

#[derive(Clone, Debug)]
pub(crate) struct WorkPackage {
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) title: String,
    pub(crate) allowed_paths: Vec<String>,
    pub(crate) deliverables: Vec<String>,
    pub(crate) validation_steps: Vec<String>,
}

impl WorkPackage {
    pub(super) fn to_markdown(&self, blueprint: &LargeModBlueprint) -> String {
        let mut out = String::new();
        out.push_str(&format!("# Work Package: {}\n\n", self.title));
        out.push_str(&format!("- id: `{}`\n", self.id));
        out.push_str(&format!("- kind: `{}`\n", self.kind));
        out.push_str(&format!("- mod: `{}`\n", blueprint.name));
        out.push_str(&format!("- blueprint: `{}`\n\n", blueprint.acronym));
        out.push_str("## Allowed Edit Surface\n\n");
        for path in &self.allowed_paths {
            out.push_str(&format!("- `{path}`\n"));
        }
        out.push_str("\n## Deliverables\n\n");
        for item in &self.deliverables {
            out.push_str(&format!("- {item}\n"));
        }
        out.push_str("\n## Validation\n\n");
        for step in &self.validation_steps {
            out.push_str(&format!("- `{step}`\n"));
        }
        out.push_str("\n## Stop Conditions\n\n");
        out.push_str("- Do not create new country tags, state history, map data, GUI, or technologies unless the blueprint and user request explicitly authorize them.\n");
        out.push_str("- Before writing gameplay script, build local game/dependency evidence and run final validation.\n");
        out
    }
}

pub(super) fn split_large_mod_work_packages(blueprint: &LargeModBlueprint) -> Vec<WorkPackage> {
    let mut packages = Vec::new();
    for country in &blueprint.countries {
        packages.push(WorkPackage {
            id: format!("country_{}", country.id),
            kind: "country".to_string(),
            title: format!("{} Country Content", country.name),
            allowed_paths: vec![
                "common/national_focus".to_string(),
                "common/ideas".to_string(),
                "common/decisions".to_string(),
                "events".to_string(),
                format!("localisation/{}", blueprint.default_language),
                "interface".to_string(),
                "gfx/interface".to_string(),
            ],
            deliverables: vec![
                "focus tree plan".to_string(),
                "event chain cards".to_string(),
                "decision and national spirit cards".to_string(),
                "localisation keys".to_string(),
                "asset requirement list".to_string(),
            ],
            validation_steps: vec![
                "hoi4skill feature-context --tag <TAG>".to_string(),
                "hoi4skill reserve-id --kind event --namespace <namespace>".to_string(),
                "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
            ],
        });
    }
    for region in &blueprint.regions {
        packages.push(WorkPackage {
            id: format!("region_{}", region.id),
            kind: "region".to_string(),
            title: format!("{} Regional Integration", region.name),
            allowed_paths: vec![
                "events".to_string(),
                "common/decisions".to_string(),
                "common/scripted_effects".to_string(),
                "common/scripted_triggers".to_string(),
                format!("localisation/{}", blueprint.default_language),
            ],
            deliverables: vec![
                "regional crisis/event flow".to_string(),
                "cross-country trigger/effect contracts".to_string(),
                "shared localisation keys".to_string(),
            ],
            validation_steps: vec![
                "hoi4skill impact --git-diff".to_string(),
                "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
            ],
        });
    }
    for system in &blueprint.systems {
        packages.push(WorkPackage {
            id: format!("system_{}", system.id),
            kind: "system".to_string(),
            title: format!("{} System", system.name),
            allowed_paths: vec![
                "common/scripted_effects".to_string(),
                "common/scripted_triggers".to_string(),
                "common/on_actions".to_string(),
                "common/decisions".to_string(),
                format!("localisation/{}", blueprint.default_language),
            ],
            deliverables: vec![
                "system contract".to_string(),
                "scripted helper cards".to_string(),
                "integration test scenario".to_string(),
            ],
            validation_steps: vec![
                "hoi4skill query-symbol --symbol <system helper>".to_string(),
                "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
            ],
        });
    }
    packages
}

pub(super) fn read_large_mod_blueprint(path: &Path) -> Result<LargeModBlueprint, String> {
    parse_large_mod_blueprint(&read_utf8_lossy(path)?)
}

pub(crate) fn parse_large_mod_blueprint(text: &str) -> Result<LargeModBlueprint, String> {
    let name = parse_scalar(text, "name").unwrap_or_else(|| "Large HOI4 Mod".to_string());
    let acronym = parse_scalar(text, "acronym").unwrap_or_else(|| infer_acronym(&name));
    let default_language =
        parse_scalar(text, "default_language").unwrap_or_else(|| "simp_chinese".to_string());
    let summary = parse_block_scalar(text, "summary").unwrap_or_else(|| name.clone());
    let countries = parse_item_list(text, "countries");
    let regions = parse_item_list(text, "regions");
    let systems = parse_item_list(text, "systems");
    Ok(LargeModBlueprint {
        name,
        acronym,
        default_language,
        summary,
        countries,
        regions,
        systems,
        milestones: parse_string_list(text, "milestones"),
        asset_needs: parse_string_list(text, "asset_needs"),
        localisation_languages: parse_string_list(text, "localisation_languages"),
    })
}

pub(super) fn parse_scalar(text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    text.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix(&prefix)
            .map(|value| unquote_yaml(value.trim()))
            .filter(|value| !value.is_empty())
    })
}

pub(super) fn parse_block_scalar(text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    let mut in_block = false;
    let mut out = String::new();
    for line in text.lines() {
        if !in_block {
            let trimmed = line.trim();
            if trimmed.starts_with(&prefix) && trimmed.contains('|') {
                in_block = true;
            }
            continue;
        }
        if line.starts_with("  ") {
            out.push_str(line.trim_start());
            out.push('\n');
        } else {
            break;
        }
    }
    let out = out.trim().to_string();
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub(super) fn parse_item_list(text: &str, key: &str) -> Vec<BlueprintItem> {
    let mut items = Vec::new();
    let mut in_list = false;
    let mut current: Option<BlueprintItem> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_list {
            if trimmed == format!("{key}:") {
                in_list = true;
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if !line.starts_with("  ") {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("- id:") {
            if let Some(item) = current.take() {
                items.push(item);
            }
            let id = unquote_yaml(value.trim());
            current = Some(BlueprintItem::new(&id, &id, "supporting"));
        } else if let Some(value) = trimmed.strip_prefix("name:") {
            if let Some(item) = &mut current {
                item.name = unquote_yaml(value.trim());
            }
        } else if let Some(value) = trimmed.strip_prefix("priority:") {
            if let Some(item) = &mut current {
                item.priority = unquote_yaml(value.trim());
            }
        }
    }
    if let Some(item) = current {
        items.push(item);
    }
    items
}

pub(super) fn parse_string_list(text: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut in_list = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if !in_list {
            if trimmed == format!("{key}:") {
                in_list = true;
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if !line.starts_with("  ") {
            break;
        }
        if let Some(value) = trimmed.strip_prefix("- ") {
            values.push(unquote_yaml(value.trim()));
        }
    }
    values
}

pub(super) fn unquote_yaml(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\\\", "\\")
    } else {
        value.to_string()
    }
}

pub(super) fn push_item_list(out: &mut String, key: &str, items: &[BlueprintItem]) {
    out.push_str(&format!("{key}:\n"));
    for item in items {
        out.push_str(&format!("  - id: {}\n", json_str(&item.id)));
        out.push_str(&format!("    name: {}\n", json_str(&item.name)));
        out.push_str(&format!("    priority: {}\n", json_str(&item.priority)));
    }
}

pub(super) fn push_string_list(out: &mut String, key: &str, values: &[String]) {
    out.push_str(&format!("{key}:\n"));
    for value in values {
        out.push_str(&format!("  - {}\n", json_str(value)));
    }
}

pub(super) fn infer_mod_name(source: &str) -> String {
    for line in source.lines() {
        let trimmed = line.trim();
        for prefix in ["name:", "mod:", "title:"] {
            if let Some(value) = trimmed.strip_prefix(prefix) {
                let value = value.trim();
                if !value.is_empty() {
                    return value.to_string();
                }
            }
        }
    }
    "Large HOI4 Mod".to_string()
}

pub(super) fn infer_acronym(name: &str) -> String {
    let letters: String = name
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.chars().next())
        .map(|ch| ch.to_ascii_uppercase())
        .collect();
    if letters.is_empty() {
        "LMD".to_string()
    } else {
        letters.chars().take(8).collect()
    }
}

pub(super) fn compact_summary(source: &str) -> String {
    let mut lines = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(12)
        .collect::<Vec<_>>();
    if lines.is_empty() {
        lines.push("Large HOI4 mod production blueprint.");
    }
    lines.join("\n")
}

pub(super) fn infer_blueprint_items(
    source: &str,
    keys: &[&str],
    fallback_prefix: &str,
) -> Vec<BlueprintItem> {
    let mut out = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        let mut matched = None;
        for key in keys {
            if let Some((_, value)) = lower.split_once(&format!("{key}:")) {
                let start = lower.len() - value.len();
                matched = Some(&trimmed[start..]);
                break;
            }
            if let Some((_, value)) = trimmed.split_once(&format!("{key}：")) {
                matched = Some(value);
                break;
            }
        }
        if let Some(values) = matched {
            for (idx, raw) in split_listish(values).into_iter().enumerate() {
                let id = slugify(&raw, &format!("{fallback_prefix}_{}", idx + 1));
                out.push(BlueprintItem::new(
                    &id,
                    &raw,
                    if idx == 0 { "major" } else { "supporting" },
                ));
            }
        }
    }
    dedupe_items(out)
}

pub(super) fn split_listish(value: &str) -> Vec<String> {
    value
        .split([',', ';', '，', '；', '、', '|'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

pub(super) fn dedupe_items(items: Vec<BlueprintItem>) -> Vec<BlueprintItem> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in items {
        if seen.insert(item.id.clone()) {
            out.push(item);
        }
    }
    out
}

pub(super) fn large_mod_project_dirs(blueprint: &LargeModBlueprint) -> Vec<PathBuf> {
    let mut dirs = vec![
        ".hoi4skill".into(),
        ".hoi4skill/work_packages".into(),
        "common/national_focus".into(),
        "common/ideas".into(),
        "common/decisions".into(),
        "common/scripted_effects".into(),
        "common/scripted_triggers".into(),
        "common/on_actions".into(),
        "events".into(),
        "interface".into(),
        "gfx/interface/goals".into(),
        "gfx/event_pictures".into(),
    ];
    for language in &blueprint.localisation_languages {
        dirs.push(PathBuf::from("localisation").join(language));
    }
    dirs
}

pub(super) fn large_mod_project_json(
    blueprint: &LargeModBlueprint,
    game_root: Option<&str>,
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_project.v1\",\n  \"name\": {},\n  \"acronym\": {},\n  \"default_language\": {},\n  \"game_root\": {},\n  \"countries\": {},\n  \"regions\": {},\n  \"systems\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&blueprint.default_language),
        json_optional_str(game_root),
        json_array(&blueprint.countries.iter().map(|item| item.id.clone()).collect::<Vec<_>>()),
        json_array(&blueprint.regions.iter().map(|item| item.id.clone()).collect::<Vec<_>>()),
        json_array(&blueprint.systems.iter().map(|item| item.id.clone()).collect::<Vec<_>>()),
    )
}

pub(super) fn large_mod_readme(blueprint: &LargeModBlueprint) -> String {
    format!(
        "# {}\n\nThis project was initialized from a `hoi4skill` large-mod blueprint.\n\n- Acronym: `{}`\n- Default language: `{}`\n- Countries: {}\n- Regions: {}\n- Systems: {}\n\nUse `.hoi4skill/large_mod_blueprint.yml` as the source of truth before generating gameplay content.\n",
        blueprint.name,
        blueprint.acronym,
        blueprint.default_language,
        blueprint.countries.len(),
        blueprint.regions.len(),
        blueprint.systems.len()
    )
}

pub(super) fn work_package_manifest_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
) -> String {
    let package_json = packages
        .iter()
        .map(|package| {
            format!(
                "{{\"id\": {}, \"kind\": {}, \"title\": {}}}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_work_packages.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"package_count\": {},\n  \"packages\": [{}]\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        packages.len(),
        package_json
    )
}

pub(super) fn work_package_plan_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let package_token = package_token(package);
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let preflight_commands =
        work_package_preflight_commands(package, &root, tag.as_deref(), &namespace);
    let recommended_generators = work_package_recommended_generators(package, tag.as_deref());
    let planned_files = work_package_planned_files(package, &root, tag.as_deref(), &package_token);
    let code_authoring_contract = work_package_code_authoring_contract_json();
    let stop_conditions = vec![
        "Do not create country tags, country history, state history, initial units, characters, English localisation, GUI, technologies, or map data unless the literal user request authorizes them.".to_string(),
        "Before writing gameplay script, gather local game/dependency evidence and keep final validation strict-code-index clean.".to_string(),
        "Missing user-provided player-visible text is unfinished work, not an acceptable partial result.".to_string(),
        "Use Rust writers such as apply-focus-layout, apply-feature-cards, and apply-event-cards for final script emission.".to_string(),
    ];

    format!(
        "{{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true,\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {},\n    \"token\": {},\n    \"tag\": {},\n    \"namespace\": {}\n  }},\n  \"allowed_paths\": {},\n  \"deliverables\": {},\n  \"code_authoring_contract\": {},\n  \"preflight_commands\": {},\n  \"recommended_generators\": {},\n  \"planned_files\": {},\n  \"validation_steps\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&package_token),
        json_optional_str(tag.as_deref()),
        json_str(&namespace),
        json_array(&package.allowed_paths),
        json_array(&package.deliverables),
        code_authoring_contract,
        json_array(&preflight_commands),
        json_array(&recommended_generators),
        json_array(&planned_files),
        json_array(&package.validation_steps),
        json_array(&stop_conditions),
    )
}

pub(super) fn work_package_code_authoring_contract_json() -> String {
    let allowed_model_outputs = vec![
        "intent text".to_string(),
        "structured focus layout".to_string(),
        "feature cards".to_string(),
        "event cards".to_string(),
        "player-visible localisation text".to_string(),
    ];
    let forbidden_model_outputs = vec![
        "raw Clausewitz blocks not produced by Rust writers".to_string(),
        "unindexed effects, triggers, modifiers, buildings, resources, technologies, sprites, or tags".to_string(),
        "placeholder ids such as <idea id>, <event id>, <number>, or TODO code".to_string(),
        "new country tags, history files, units, characters, GUI, technologies, or English localisation without literal authorization".to_string(),
    ];
    let required_commands = vec![
        "hoi4skill code-catalog --game-root <HOI4 root> [--mod-path <dependency>] --output .hoi4skill/code_catalog.json".to_string(),
        "hoi4skill compile-intent --text <intent> --kind auto --game-root <HOI4 root> [--mod-path <dependency>] --strict-code-index".to_string(),
        "hoi4skill apply-focus-layout|apply-feature-cards|apply-event-cards ... --game-root <HOI4 root> [--mod-path <dependency>] --final-check".to_string(),
        "hoi4skill validate <mod-root> --game-root <HOI4 root> [--mod-path <dependency>] --strict-code-index --changed-only".to_string(),
    ];
    let blocking_conditions = vec![
        "safety.final_code_allowed is false".to_string(),
        "safety.blockers is non-empty".to_string(),
        "code index category for a required effect, trigger, modifier, resource, building, technology, sprite, or tag is empty".to_string(),
        "check-code-symbol reports ok=false for any generated symbol".to_string(),
        "text alignment misses user-provided player-visible titles or descriptions".to_string(),
    ];
    format!(
        "{{\"schema\": {}, \"final_code_allowed\": false, \"model_role\": {}, \"writer_role\": {}, \"allowed_model_outputs\": {}, \"forbidden_model_outputs\": {}, \"required_commands\": {}, \"blocking_conditions\": {}}}",
        json_str("hoi4skill.code_authoring_contract.v1"),
        json_str("Produce intent, structure, and player-facing text only."),
        json_str("Rust hoi4skill writers assemble Clausewitz code after local code-catalog and strict final checks."),
        json_array(&allowed_model_outputs),
        json_array(&forbidden_model_outputs),
        json_array(&required_commands),
        json_array(&blocking_conditions),
    )
}

pub(super) fn write_run_work_packages_manifest(
    map: &ArgMap,
    mod_root: &Path,
    json: &str,
) -> Result<(), String> {
    let output = value(map, "output").map(str::to_string).unwrap_or_else(|| {
        mod_root
            .join(".hoi4skill")
            .join("run_queue.json")
            .display()
            .to_string()
    });
    write_or_print(json, Some(&output))
}

pub(super) fn run_work_packages_manifest_json(
    blueprint: &LargeModBlueprint,
    blueprint_path: &Path,
    mod_root: &Path,
    execute: bool,
    selected_count: usize,
    executed_count: usize,
    blocked_count: usize,
    failed_count: usize,
    skipped_count: usize,
    entries: &[String],
) -> String {
    let status = if failed_count > 0 {
        "needs_review"
    } else if execute && executed_count == 0 {
        "blocked"
    } else {
        "ok"
    };
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-execution-queue --mod-root {} --output .hoi4skill/execution_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --max-packages 4 --output .hoi4skill/run_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --execute --game-root <HOI4 root> --max-packages 1",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-capability-audit --mod-root {} --output .hoi4skill/capability_audit.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-release-gate --mod-root {} --output .hoi4skill/release_gate.json",
            mod_root.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.run_work_packages.v1\",\n  \"status\": {},\n  \"execute\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"selected_count\": {},\n  \"executed_count\": {},\n  \"blocked_count\": {},\n  \"failed_count\": {},\n  \"skipped_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(execute),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        selected_count,
        executed_count,
        blocked_count,
        failed_count,
        skipped_count,
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&run_work_packages_stop_conditions()),
    )
}
