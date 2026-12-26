use super::*;

pub fn gui_text_alignment_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: &Path,
) -> EngineResult<(String, bool)> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let final_code_safety_status =
        top_level_json_string_field(&workflow_text, "final_code_safety_status")
            .unwrap_or_else(|| "unknown".to_string());
    let workflow_blocked_safe = !workflow_ok
        && matches!(
            workflow_status.as_str(),
            "intent_blocked" | "apply_blocked" | "mount_blocked"
        )
        && final_code_safety_status == "blocked_no_clausewitz_candidate";
    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir,
        "apply_gui_intent.json",
    );
    let (report, ok) = gui_text_alignment_gate_report_for_apply(
        &apply_report,
        Some(workflow_report),
        &workflow_status,
        workflow_blocked_safe,
    )?;
    let workflow_shape_ok = workflow_json_valid && workflow_schema_ok;
    if workflow_shape_ok {
        Ok((report, ok))
    } else {
        let failed = report.replace(
            "\"workflow_shape_ok\": true",
            "\"workflow_shape_ok\": false",
        );
        Ok((failed, false))
    }
}

pub fn gui_text_alignment_gate_report_for_apply(
    apply_report: &Path,
    workflow_report: Option<&Path>,
    workflow_status: &str,
    workflow_blocked_safe: bool,
) -> EngineResult<(String, bool)> {
    let apply_text = try_read_utf8_lossy(apply_report).unwrap_or_default();
    let apply_report_exists = !apply_text.is_empty();
    let apply_schema_ok = status_json_string_field(&apply_text, "schema").as_deref()
        == Some("hoi4skill.apply_gui_intent.v1");
    let apply_ok = status_json_top_level_bool_field_has_value(&apply_text, "ok", true);
    let apply_status =
        top_level_json_string_field(&apply_text, "status").unwrap_or_else(|| "missing".to_string());
    let final_code_safety_status =
        top_level_json_string_field(&apply_text, "final_code_safety_status")
            .unwrap_or_else(|| "missing".to_string());
    let changed_files = if apply_text.is_empty() {
        Vec::new()
    } else {
        parse_json_string_array_field(&apply_text, "changed_files")
            .into_iter()
            .collect::<Vec<_>>()
    };
    let text_alignment_ok =
        status_json_bool_field_has_value(&apply_text, "text_alignment_ok", true);
    let final_check_ok = status_json_bool_field_has_value(&apply_text, "final_check_ok", true);
    let expected_visible_text_count =
        status_json_i64_field(&apply_text, "expected_visible_text_count").unwrap_or(-1);
    let missing_count =
        status_json_i64_field(&apply_text, "text_alignment_missing_count").unwrap_or(-1);
    let text_source_present = status_json_string_field(&apply_text, "text_source")
        .is_some_and(|value| !value.trim().is_empty());
    let generated_apply = apply_ok
        && apply_status == "applied"
        && final_code_safety_status == "written_after_final_check";
    let blocked_apply = !apply_ok
        && matches!(
            final_code_safety_status.as_str(),
            "blocked_no_clausewitz_candidate"
                | "candidate_only_requires_final_check"
                | "candidate_verified_before_rollback"
                | "missing"
        );
    let generated_text_aligned = generated_apply
        && final_check_ok
        && text_alignment_ok
        && expected_visible_text_count >= 0
        && missing_count == 0
        && text_source_present;
    let text_alignment_evidence_present = text_alignment_ok
        || expected_visible_text_count >= 0
        || missing_count >= 0
        || text_source_present;
    let blocked_text_safe = changed_files.is_empty()
        && (workflow_blocked_safe && !apply_report_exists
            || blocked_apply && !text_alignment_evidence_present);
    let no_text_check_required = blocked_text_safe;
    let ok = if workflow_blocked_safe && !apply_report_exists {
        true
    } else {
        apply_report_exists && apply_schema_ok && (generated_text_aligned || blocked_text_safe)
    };
    let status = if generated_text_aligned {
        "text_aligned"
    } else if blocked_text_safe {
        "text_alignment_not_required_blocked"
    } else {
        "text_alignment_incomplete"
    };
    let blockers = gui_text_alignment_gate_blockers(
        apply_report_exists || workflow_blocked_safe,
        apply_schema_ok || workflow_blocked_safe,
        generated_apply || blocked_apply || workflow_blocked_safe,
        final_check_ok || no_text_check_required,
        text_alignment_ok || no_text_check_required,
        expected_visible_text_count >= 0 || no_text_check_required,
        missing_count == 0 || no_text_check_required,
        text_source_present || no_text_check_required,
        !(blocked_apply || workflow_blocked_safe) || changed_files.is_empty(),
    );
    let objective = [gui_request_acceptance_item_json(
            "apply_report",
            "GUI apply report exists and uses the expected schema.",
            apply_report_exists && apply_schema_ok,
            "apply_gui_intent.json",
        ),
        gui_request_acceptance_item_json(
            "generated_text_alignment",
            "Generated GUI preserved user-visible title, description, and widget labels through final-check text alignment.",
            generated_text_aligned || no_text_check_required,
            "final_check.text_alignment_ok + expected_visible_texts",
        ),
        gui_request_acceptance_item_json(
            "missing_text_zero",
            "No expected user-visible GUI text is missing after generation.",
            missing_count == 0 || no_text_check_required,
            "text_alignment_missing_count",
        ),
        gui_request_acceptance_item_json(
            "text_source_present",
            "Text alignment is tied to the original user GUI request text source.",
            text_source_present || no_text_check_required,
            "final_check.text_source",
        ),
        gui_request_acceptance_item_json(
            "blocked_no_write",
            "If text alignment is not run because generation is blocked, no GUI files were saved.",
            !(blocked_apply || workflow_blocked_safe) || changed_files.is_empty(),
            "apply_report.changed_files",
        )];
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_text_alignment_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"workflow_report\": {},\n  \"workflow_status\": {},\n  \"workflow_shape_ok\": true,\n  \"apply_report\": {},\n  \"apply_status\": {},\n  \"apply_ok\": {},\n  \"final_code_safety_status\": {},\n  \"expected_visible_text_count\": {},\n  \"text_alignment_missing_count\": {},\n  \"text_source_present\": {},\n  \"generated_text_aligned\": {},\n  \"blocked_text_safe\": {},\n  \"checks\": {{\"apply_report_exists\": {}, \"apply_schema_ok\": {}, \"known_apply_state\": {}, \"final_check_ok\": {}, \"text_alignment_ok\": {}, \"expected_visible_text_count_present\": {}, \"missing_count_zero\": {}, \"text_source_present\": {}, \"blocked_has_no_changed_files\": {}}},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_str(workflow_status),
        json_str(&apply_report.display().to_string()),
        json_str(&apply_status),
        json_bool(apply_ok),
        json_str(&final_code_safety_status),
        expected_visible_text_count,
        missing_count,
        json_bool(text_source_present),
        json_bool(generated_text_aligned),
        json_bool(blocked_text_safe),
        json_bool(apply_report_exists),
        json_bool(apply_schema_ok),
        json_bool(generated_apply || blocked_apply),
        json_bool(final_check_ok),
        json_bool(text_alignment_ok),
        json_bool(expected_visible_text_count >= 0),
        json_bool(missing_count == 0),
        json_bool(text_source_present),
        json_bool(changed_files.is_empty()),
        json_array(&changed_files),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim GUI text acceptance while gui_text_alignment_gate.ok=false.".to_string(),
            "Generated GUI must keep user-visible title, description, and widget labels tied to the original request text source.".to_string(),
            "If generation blocks before apply, text alignment may pass only as text_alignment_not_required_blocked with empty changed_files.".to_string(),
        ]),
    );
    Ok((report, ok))
}

pub(super) fn gui_text_alignment_gate_blockers(
    apply_report_exists: bool,
    apply_schema_ok: bool,
    known_apply_state: bool,
    final_check_ok: bool,
    text_alignment_ok: bool,
    expected_visible_text_count_present: bool,
    missing_count_zero: bool,
    text_source_present: bool,
    blocked_has_no_changed_files: bool,
) -> Vec<String> {
    [
        (apply_report_exists, "apply_report_exists"),
        (apply_schema_ok, "apply_schema_ok"),
        (known_apply_state, "known_apply_state"),
        (final_check_ok, "final_check_ok"),
        (text_alignment_ok, "text_alignment_ok"),
        (
            expected_visible_text_count_present,
            "expected_visible_text_count_present",
        ),
        (missing_count_zero, "missing_count_zero"),
        (text_source_present, "text_source_present"),
        (blocked_has_no_changed_files, "blocked_has_no_changed_files"),
    ]
    .into_iter()
    .filter_map(|(ok, name)| if ok { None } else { Some(name.to_string()) })
    .collect()
}

pub fn gui_syntax_safety_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: Option<&Path>,
) -> EngineResult<(String, bool)> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let request = top_level_json_string_field(&workflow_text, "request").unwrap_or_default();
    let raw_syntax_detected = gui_request_contains_raw_gui_code(&request)
        || workflow_text.contains("raw_gui_code_in_natural_language_request")
        || workflow_text.contains("raw_clausewitz_gui_code_detected_use_intent_fields_only");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir.unwrap_or_else(|| workflow_report.parent().unwrap_or_else(|| Path::new("."))),
        "apply_gui_intent.json",
    );
    let apply_text = try_read_utf8_lossy(&apply_report).unwrap_or_default();
    let changed_files = if apply_text.is_empty() {
        Vec::new()
    } else {
        parse_json_string_array_field(&apply_text, "changed_files")
            .into_iter()
            .collect::<Vec<_>>()
    };
    let raw_syntax_blocked = raw_syntax_detected
        && !workflow_ok
        && matches!(
            workflow_status.as_str(),
            "intent_blocked" | "apply_blocked" | "mount_blocked"
        )
        && workflow_text.contains("blocked_no_clausewitz_candidate")
        && changed_files.is_empty();
    let syntax_safe = !raw_syntax_detected && workflow_json_valid && workflow_schema_ok;
    let ok = workflow_json_valid && workflow_schema_ok && (syntax_safe || raw_syntax_blocked);
    let status = if syntax_safe {
        "syntax_safe"
    } else if raw_syntax_blocked {
        "raw_syntax_blocked"
    } else {
        "raw_syntax_not_blocked"
    };
    let blockers = gui_syntax_safety_blockers(
        workflow_json_valid,
        workflow_schema_ok,
        raw_syntax_detected,
        raw_syntax_blocked,
        changed_files.is_empty(),
    );
    let report = gui_syntax_safety_gate_json(
        status,
        ok,
        Some(workflow_report),
        Some(&apply_report),
        raw_syntax_detected,
        raw_syntax_blocked,
        workflow_ok,
        &workflow_status,
        &changed_files,
        &blockers,
    );
    Ok((report, ok))
}

pub fn gui_syntax_safety_gate_report_for_request(
    request: &str,
    workflow_report: Option<&Path>,
) -> (String, bool) {
    let raw_syntax_detected = gui_request_contains_raw_gui_code(request);
    let ok = !raw_syntax_detected;
    let status = if ok {
        "syntax_safe"
    } else {
        "raw_syntax_requires_workflow_block"
    };
    let blockers = if raw_syntax_detected {
        vec!["raw_gui_code_in_request_requires_gui_request_workflow_blocking".to_string()]
    } else {
        Vec::new()
    };
    (
        gui_syntax_safety_gate_json(
            status,
            ok,
            workflow_report,
            None,
            raw_syntax_detected,
            false,
            false,
            "request_only",
            &[],
            &blockers,
        ),
        ok,
    )
}

pub(super) fn gui_syntax_safety_blockers(
    workflow_json_valid: bool,
    workflow_schema_ok: bool,
    raw_syntax_detected: bool,
    raw_syntax_blocked: bool,
    no_changed_files: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if !workflow_json_valid {
        blockers.push("workflow_json_valid".to_string());
    }
    if !workflow_schema_ok {
        blockers.push("workflow_schema_ok".to_string());
    }
    if raw_syntax_detected && !raw_syntax_blocked {
        blockers.push("raw_syntax_detected_but_not_blocked".to_string());
    }
    if raw_syntax_detected && !no_changed_files {
        blockers.push("raw_syntax_saved_changed_files".to_string());
    }
    blockers
}

pub(super) fn gui_syntax_safety_gate_json(
    status: &str,
    ok: bool,
    workflow_report: Option<&Path>,
    apply_report: Option<&Path>,
    raw_syntax_detected: bool,
    raw_syntax_blocked: bool,
    workflow_ok: bool,
    workflow_status: &str,
    changed_files: &[String],
    blockers: &[String],
) -> String {
    let objective = [gui_request_acceptance_item_json(
            "raw_syntax_detection",
            "Raw Clausewitz/scripted_gui/interface GUI syntax in user input is detected before final writes.",
            !raw_syntax_detected || raw_syntax_blocked,
            "gui_request_contains_raw_gui_code + workflow blockers",
        ),
        gui_request_acceptance_item_json(
            "raw_syntax_blocking",
            "If raw GUI syntax appears, workflow must block instead of converting it into final code.",
            !raw_syntax_detected || raw_syntax_blocked,
            "raw_syntax_blocked",
        ),
        gui_request_acceptance_item_json(
            "no_raw_syntax_changed_files",
            "Raw syntax requests must not save changed GUI files.",
            !raw_syntax_detected || changed_files.is_empty(),
            "apply_report.changed_files",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_syntax_safety_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"raw_syntax_detected\": {},\n  \"raw_syntax_blocked\": {},\n  \"workflow_ok\": {},\n  \"workflow_status\": {},\n  \"workflow_report\": {},\n  \"apply_report\": {},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(raw_syntax_detected),
        json_bool(raw_syntax_blocked),
        json_bool(workflow_ok),
        json_str(workflow_status),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_array(changed_files),
        json_array(blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not accept user-supplied raw .gui/scripted_gui/Clausewitz as final code.".to_string(),
            "Convert raw syntax into structured hoi4skill.gui_intent.v1 fields only after explicit workflow validation.".to_string(),
            "If raw syntax is detected in a workflow, ok=true requires blocked_no_clausewitz_candidate and empty changed_files.".to_string(),
        ]),
    )
}

pub fn gui_resource_resolution_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: &Path,
) -> EngineResult<(String, bool)> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let final_code_safety_status =
        top_level_json_string_field(&workflow_text, "final_code_safety_status")
            .unwrap_or_else(|| "unknown".to_string());
    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir,
        "apply_gui_intent.json",
    );
    let apply_text = try_read_utf8_lossy(&apply_report).unwrap_or_default();
    let changed_files = if apply_text.is_empty() {
        Vec::new()
    } else {
        parse_json_string_array_field(&apply_text, "changed_files")
            .into_iter()
            .collect::<Vec<_>>()
    };
    let resource_body =
        status_json_top_level_array_body(&workflow_text, "resource_resolution").unwrap_or_default();
    let resource_statuses = status_json_string_field_values(&resource_body, "status");
    let resource_items_present = !resource_statuses.is_empty();
    let resolved_count = resource_statuses
        .iter()
        .filter(|status| status.as_str() == "resolved")
        .count();
    let not_required_count = resource_statuses
        .iter()
        .filter(|status| status.as_str() == "not_required")
        .count();
    let blocking_count = resource_statuses
        .iter()
        .filter(|status| {
            matches!(
                status.as_str(),
                "blocking" | "unknown" | "unresolved" | "missing"
            )
        })
        .count();
    let question_count = status_json_string_field_values(&resource_body, "question")
        .into_iter()
        .filter(|question| !question.trim().is_empty())
        .count();
    let candidate_count = status_json_string_array_values(&resource_body, "evidence")
        .into_iter()
        .filter(|evidence| {
            evidence.starts_with("candidate_")
                || evidence.contains("evidence_required")
                || evidence.contains("missing_")
        })
        .count();
    let workflow_resource_object_ok =
        json_object_id_has_bool(&workflow_text, "resource_resolution", "ok", true);
    let generated_workflow = workflow_ok && workflow_status == "applied";
    let blocked_workflow = !workflow_ok
        && matches!(
            workflow_status.as_str(),
            "intent_blocked" | "apply_blocked" | "mount_blocked"
        );
    let resource_items_present_or_not_required =
        resource_items_present || generated_workflow && workflow_resource_object_ok;
    let generated_resources_ready =
        generated_workflow && workflow_resource_object_ok && blocking_count == 0;
    let blocked_resources_ready = blocked_workflow
        && final_code_safety_status == "blocked_no_clausewitz_candidate"
        && resource_items_present
        && blocking_count > 0
        && (question_count > 0 || candidate_count > 0)
        && changed_files.is_empty();
    let ok = workflow_json_valid
        && workflow_schema_ok
        && (generated_resources_ready || blocked_resources_ready);
    let status = if generated_resources_ready {
        "resources_resolved"
    } else if blocked_resources_ready {
        "resources_blocked_with_context"
    } else {
        "resource_resolution_incomplete"
    };
    let blockers = gui_resource_resolution_gate_blockers(
        workflow_json_valid,
        workflow_schema_ok,
        generated_workflow || blocked_workflow,
        resource_items_present_or_not_required,
        workflow_resource_object_ok || blocked_workflow,
        blocking_count == 0 || blocked_workflow,
        !blocked_workflow || blocking_count > 0,
        !blocked_workflow || question_count > 0 || candidate_count > 0,
        !blocked_workflow || changed_files.is_empty(),
    );
    let objective = [gui_request_acceptance_item_json(
            "workflow_shape",
            "Workflow report is parseable and uses the GUI workflow schema.",
            workflow_json_valid && workflow_schema_ok,
            "gui_request_workflow.json",
        ),
        gui_request_acceptance_item_json(
            "resource_items_present",
            "GUI workflow exposes resource_resolution items for requested sprites/tags/placeholders/mounts/controls/actions, or proves no resource resolution is required.",
            resource_items_present_or_not_required,
            "resource_resolution",
        ),
        gui_request_acceptance_item_json(
            "generated_resources_resolved",
            "Generated GUI has no blocking resource item and the workflow resource objective passed.",
            generated_resources_ready || blocked_workflow,
            "objective_acceptance.resource_resolution + resource_resolution.status",
        ),
        gui_request_acceptance_item_json(
            "blocked_resources_have_context",
            "Blocked GUI request has unresolved resources plus user questions or indexed candidates.",
            blocked_resources_ready || generated_workflow,
            "resource_resolution.question/evidence",
        ),
        gui_request_acceptance_item_json(
            "blocked_resources_no_write",
            "Resource-blocked workflow did not save changed GUI files.",
            !blocked_workflow || changed_files.is_empty(),
            "apply_report.changed_files",
        )];
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_resource_resolution_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"workflow_report\": {},\n  \"workflow_dir\": {},\n  \"workflow_status\": {},\n  \"workflow_ok\": {},\n  \"final_code_safety_status\": {},\n  \"apply_report\": {},\n  \"resource_item_count\": {},\n  \"resolved_count\": {},\n  \"not_required_count\": {},\n  \"blocking_count\": {},\n  \"question_count\": {},\n  \"candidate_count\": {},\n  \"generated_resources_ready\": {},\n  \"blocked_resources_ready\": {},\n  \"checks\": {{\"workflow_json_valid\": {}, \"workflow_schema_ok\": {}, \"known_workflow_status\": {}, \"resource_items_present\": {}, \"workflow_resource_object_ok\": {}, \"generated_has_no_blocking_resources\": {}, \"blocked_has_blocking_resources\": {}, \"blocked_has_questions_or_candidates\": {}, \"blocked_has_no_changed_files\": {}}},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&workflow_report.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&workflow_status),
        json_bool(workflow_ok),
        json_str(&final_code_safety_status),
        json_str(&apply_report.display().to_string()),
        resource_statuses.len(),
        resolved_count,
        not_required_count,
        blocking_count,
        question_count,
        candidate_count,
        json_bool(generated_resources_ready),
        json_bool(blocked_resources_ready),
        json_bool(workflow_json_valid),
        json_bool(workflow_schema_ok),
        json_bool(generated_workflow || blocked_workflow),
        json_bool(resource_items_present),
        json_bool(workflow_resource_object_ok),
        json_bool(blocking_count == 0),
        json_bool(blocking_count > 0),
        json_bool(question_count > 0 || candidate_count > 0),
        json_bool(changed_files.is_empty()),
        json_array(&changed_files),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not let AI write final GUI code when any resource_resolution item is blocking.".to_string(),
            "Unknown sprites, tags, placeholders, mounts, controls, or action helpers must produce a question or indexed candidate before rerun.".to_string(),
            "A resource-blocked workflow may be safe only when changed_files is empty and final_code_safety_status is blocked_no_clausewitz_candidate.".to_string(),
        ]),
    );
    Ok((report, ok))
}

pub(super) fn gui_resource_resolution_gate_blockers(
    workflow_json_valid: bool,
    workflow_schema_ok: bool,
    known_workflow_status: bool,
    resource_items_present: bool,
    workflow_resource_object_ok: bool,
    generated_has_no_blocking_resources: bool,
    blocked_has_blocking_resources: bool,
    blocked_has_questions_or_candidates: bool,
    blocked_has_no_changed_files: bool,
) -> Vec<String> {
    let checks = [
        (workflow_json_valid, "workflow_json_valid"),
        (workflow_schema_ok, "workflow_schema_ok"),
        (known_workflow_status, "known_workflow_status"),
        (resource_items_present, "resource_items_present"),
        (
            workflow_resource_object_ok,
            "workflow_resource_object_ok_or_blocked",
        ),
        (
            generated_has_no_blocking_resources,
            "generated_has_no_blocking_resources",
        ),
        (
            blocked_has_blocking_resources,
            "blocked_has_blocking_resources",
        ),
        (
            blocked_has_questions_or_candidates,
            "blocked_has_questions_or_candidates",
        ),
        (blocked_has_no_changed_files, "blocked_has_no_changed_files"),
    ];
    checks
        .into_iter()
        .filter_map(|(ok, name)| if ok { None } else { Some(name.to_string()) })
        .collect()
}

pub fn gui_blocked_context_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: &Path,
) -> EngineResult<(String, bool)> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let final_code_safety_status =
        top_level_json_string_field(&workflow_text, "final_code_safety_status")
            .unwrap_or_else(|| "unknown".to_string());
    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir,
        "apply_gui_intent.json",
    );
    let ai_context_contract = gui_goal_gate_path_field(
        &workflow_text,
        "ai_context_contract",
        workflow_dir,
        "gui_ai_context_contract.json",
    );
    let related_code_context = gui_goal_gate_path_field(
        &workflow_text,
        "related_code_context",
        workflow_dir,
        "gui_related_code_context.json",
    );
    let apply_text = try_read_utf8_lossy(&apply_report).unwrap_or_default();
    let ai_text = try_read_utf8_lossy(&ai_context_contract).unwrap_or_default();
    let related_text = try_read_utf8_lossy(&related_code_context).unwrap_or_default();
    let changed_files = if apply_text.is_empty() {
        Vec::new()
    } else {
        parse_json_string_array_field(&apply_text, "changed_files")
            .into_iter()
            .collect::<Vec<_>>()
    };
    let blocked_workflow = !workflow_ok
        && matches!(
            workflow_status.as_str(),
            "intent_blocked" | "apply_blocked" | "mount_blocked"
        );
    let generated_workflow = workflow_ok && workflow_status == "applied";
    let ai_contract_ready = !ai_text.is_empty()
        && status_json_string_field(&ai_text, "schema").as_deref()
            == Some("hoi4skill.gui_ai_context_contract.v1")
        && ai_text.contains("never direct Clausewitz")
        && ai_text.contains("gui_related_code_context.json");
    let related_context_ready = !related_text.is_empty()
        && status_json_string_field(&related_text, "schema").as_deref()
            == Some("hoi4skill.gui_related_code_context.v1");
    let related_candidates_ready = related_text.contains("\"candidate_evidence\"")
        || related_text.contains("\"retrieval_status\": \"source_snippets_ready\"")
        || related_text.contains("\"source\":")
        || related_text.contains("\"query\":");
    let blocking_items_ready = status_json_array_has_items(&workflow_text, "blockers")
        || status_json_array_has_items(&workflow_text, "questions")
        || status_json_array_has_items(&workflow_text, "asset_questions")
        || status_json_array_has_items(&workflow_text, "resource_resolution")
        || status_json_array_has_items(&ai_text, "blocked_until_verified");
    let questions_or_candidates_ready = status_json_array_has_items(&workflow_text, "questions")
        || status_json_array_has_items(&workflow_text, "asset_questions")
        || workflow_text.contains("candidate_")
        || workflow_text.contains("gui_evidence_required")
        || related_candidates_ready;
    let recommended_code_safe = workflow_text
        .contains("\"status\": \"blocked_no_clausewitz_candidate\"")
        && workflow_text.contains("\"written_to_mod\": false")
        && !workflow_text.contains("candidate_unverified_not_written");
    let no_guessed_code_saved =
        changed_files.is_empty() && !status_json_array_has_items(&apply_text, "changed_files");
    let blocked_context_ready = blocked_workflow
        && final_code_safety_status == "blocked_no_clausewitz_candidate"
        && ai_contract_ready
        && related_context_ready
        && blocking_items_ready
        && questions_or_candidates_ready
        && recommended_code_safe
        && no_guessed_code_saved;
    let ok = if generated_workflow {
        workflow_json_valid && workflow_schema_ok && ai_contract_ready && related_context_ready
    } else {
        workflow_json_valid && workflow_schema_ok && blocked_context_ready
    };
    let status = if generated_workflow && ok {
        "not_required_generated_workflow"
    } else if blocked_context_ready {
        "blocked_context_ready"
    } else {
        "blocked_context_incomplete"
    };
    let blockers = gui_blocked_context_gate_blockers(
        workflow_json_valid,
        workflow_schema_ok,
        blocked_workflow || generated_workflow,
        ai_contract_ready,
        related_context_ready,
        blocking_items_ready || generated_workflow,
        questions_or_candidates_ready || generated_workflow,
        recommended_code_safe || generated_workflow,
        no_guessed_code_saved || generated_workflow,
    );
    let objective = [gui_request_acceptance_item_json(
            "workflow_shape",
            "Workflow report is parseable and uses the GUI workflow schema.",
            workflow_json_valid && workflow_schema_ok,
            "gui_request_workflow.json",
        ),
        gui_request_acceptance_item_json(
            "blocked_state",
            "Blocked workflow uses a known blocking status and no final Clausewitz candidate status.",
            blocked_workflow || generated_workflow,
            "status + final_code_safety_status",
        ),
        gui_request_acceptance_item_json(
            "ai_contract_ready",
            "AI context contract forbids direct Clausewitz and points to related code context.",
            ai_contract_ready,
            "gui_ai_context_contract.json",
        ),
        gui_request_acceptance_item_json(
            "related_context_ready",
            "Related code context exists for semantic/resource evidence lookup.",
            related_context_ready,
            "gui_related_code_context.json",
        ),
        gui_request_acceptance_item_json(
            "blocking_items_ready",
            "Unknown symbols, syntax, assets, tags, or mounts are surfaced as blockers/questions/resource resolution.",
            blocking_items_ready || generated_workflow,
            "blockers/questions/resource_resolution",
        ),
        gui_request_acceptance_item_json(
            "questions_or_candidates_ready",
            "Blocked workflow gives either user questions, asset tasks, candidate code evidence, or related-code queries.",
            questions_or_candidates_ready || generated_workflow,
            "questions/asset_questions/recommended_game_code/related_context",
        ),
        gui_request_acceptance_item_json(
            "recommended_code_safe",
            "Recommended game code is evidence-required or candidate-only, never an unverified final Clausewitz write.",
            recommended_code_safe || generated_workflow,
            "recommended_game_code",
        ),
        gui_request_acceptance_item_json(
            "no_guessed_code_saved",
            "Blocked workflow did not save changed GUI files.",
            no_guessed_code_saved || generated_workflow,
            "apply_report.changed_files",
        )];
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_blocked_context_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"blocked_context_ready\": {},\n  \"workflow_report\": {},\n  \"workflow_dir\": {},\n  \"workflow_status\": {},\n  \"workflow_ok\": {},\n  \"final_code_safety_status\": {},\n  \"apply_report\": {},\n  \"ai_context_contract\": {},\n  \"related_code_context\": {},\n  \"checks\": {{\"workflow_json_valid\": {}, \"workflow_schema_ok\": {}, \"blocked_workflow\": {}, \"generated_workflow\": {}, \"ai_contract_ready\": {}, \"related_context_ready\": {}, \"related_candidates_ready\": {}, \"blocking_items_ready\": {}, \"questions_or_candidates_ready\": {}, \"recommended_code_safe\": {}, \"no_guessed_code_saved\": {}}},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(blocked_context_ready),
        json_str(&workflow_report.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&workflow_status),
        json_bool(workflow_ok),
        json_str(&final_code_safety_status),
        json_str(&apply_report.display().to_string()),
        json_str(&ai_context_contract.display().to_string()),
        json_str(&related_code_context.display().to_string()),
        json_bool(workflow_json_valid),
        json_bool(workflow_schema_ok),
        json_bool(blocked_workflow),
        json_bool(generated_workflow),
        json_bool(ai_contract_ready),
        json_bool(related_context_ready),
        json_bool(related_candidates_ready),
        json_bool(blocking_items_ready),
        json_bool(questions_or_candidates_ready),
        json_bool(recommended_code_safe),
        json_bool(no_guessed_code_saved),
        json_array(&changed_files),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not ask AI to repair GUI code unless gui_blocked_context_gate.ok=true or the workflow has generated_ready=true.".to_string(),
            "If blocked_context_ready=false, enrich gui_related_code_context.json or ask the user for the missing evidence before rerun.".to_string(),
        ]),
    );
    Ok((report, ok))
}

pub fn gui_unknown_blockers_gate_report_json(
    workflow_report: Option<&Path>,
    apply_report: Option<&Path>,
    mount_audit: Option<&Path>,
    output_audit: Option<&Path>,
) -> String {
    let workflow_text = workflow_report
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let apply_text = apply_report
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let mount_text = mount_audit
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let output_text = output_audit
        .and_then(|path| try_read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let sources = [
        ("workflow", workflow_text.as_str()),
        ("apply", apply_text.as_str()),
        ("mount_audit", mount_text.as_str()),
        ("output_audit", output_text.as_str()),
    ];

    let mut unknown_items = Vec::new();
    let mut questions = Vec::new();
    let mut asset_questions = Vec::new();
    let mut changed_files = Vec::new();
    let mut recommended_game_code_count = 0usize;
    let mut candidate_context_count = 0usize;
    for (source, text) in sources {
        if text.trim().is_empty() {
            continue;
        }
        for key in [
            "blockers",
            "missing_symbols",
            "unresolved_symbols",
            "unknown_symbols",
        ] {
            for value in status_json_string_array_values(text, key) {
                if gui_unknown_blocker_text(&value) {
                    unknown_items.push(format!("{source}:{value}"));
                }
            }
        }
        for value in status_json_string_field_values(text, "status") {
            if gui_unknown_blocker_status(&value) {
                unknown_items.push(format!("{source}:status={value}"));
            }
        }
        questions.extend(
            status_json_string_array_values(text, "questions")
                .into_iter()
                .filter(|value| !value.trim().is_empty())
                .map(|value| format!("{source}:{value}")),
        );
        asset_questions.extend(
            status_json_string_array_values(text, "asset_questions")
                .into_iter()
                .filter(|value| !value.trim().is_empty())
                .map(|value| format!("{source}:{value}")),
        );
        changed_files.extend(status_json_string_array_values(text, "changed_files"));
        if let Some(body) = status_json_top_level_array_body(text, "recommended_game_code") {
            recommended_game_code_count += status_json_string_field_values(&body, "role").len();
            if body.contains("candidate")
                || body.contains("evidence")
                || body.contains("\"written_to_mod\": false")
            {
                candidate_context_count += 1;
            }
        }
        if text.contains("candidate_")
            || text.contains("related_code_context")
            || text.contains("\"source\":")
            || text.contains("\"query\":")
            || text.contains("gui_evidence_required")
        {
            candidate_context_count += 1;
        }
    }
    if workflow_report.is_none()
        && apply_report.is_none()
        && mount_audit.is_none()
        && output_audit.is_none()
    {
        unknown_items.push("no_reports_supplied".to_string());
    }
    unknown_items.sort();
    unknown_items.dedup();
    questions.sort();
    questions.dedup();
    asset_questions.sort();
    asset_questions.dedup();
    changed_files.sort();
    changed_files.dedup();

    let unknown_count = unknown_items.len();
    let questions_ready = !questions.is_empty() || !asset_questions.is_empty();
    let candidate_code_ready = recommended_game_code_count > 0 || candidate_context_count > 0;
    let no_guessed_code_saved = unknown_count == 0 || changed_files.is_empty();
    let unknown_blockers_ready =
        unknown_count == 0 || ((questions_ready || candidate_code_ready) && no_guessed_code_saved);
    let status = if unknown_blockers_ready && unknown_count == 0 {
        "no_unknown_blockers"
    } else if unknown_blockers_ready {
        "unknown_blockers_have_safe_context"
    } else if !no_guessed_code_saved {
        "blocked_unknown_guess_code_saved"
    } else {
        "blocked_unknown_context_missing"
    };
    let blockers = [
        (
            unknown_count == 0 || questions_ready || candidate_code_ready,
            "unknown_has_questions_or_candidates",
        ),
        (no_guessed_code_saved, "no_guessed_code_saved"),
    ]
    .into_iter()
    .filter_map(|(ok, name)| if ok { None } else { Some(name.to_string()) })
    .collect::<Vec<_>>();
    let objective = [gui_request_acceptance_item_json(
            "unknown_detection",
            "Unknown or unresolved GUI symbols, mounts, resources, syntax, and output-audit findings are collected before acceptance.",
            workflow_report.is_some() || apply_report.is_some() || mount_audit.is_some() || output_audit.is_some(),
            "workflow/apply/mount/output reports",
        ),
        gui_request_acceptance_item_json(
            "questions_or_candidates",
            "When unknown items exist, the report includes user questions, asset questions, recommended game code, or related-code candidates.",
            unknown_count == 0 || questions_ready || candidate_code_ready,
            "questions/asset_questions/recommended_game_code/related code context",
        ),
        gui_request_acceptance_item_json(
            "no_guessed_code_saved",
            "Unknown-blocked workflows do not save guessed GUI files.",
            no_guessed_code_saved,
            "changed_files",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_unknown_blockers_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"unknown_blockers_ready\": {},\n  \"workflow_report\": {},\n  \"apply_report\": {},\n  \"mount_audit\": {},\n  \"output_audit\": {},\n  \"unknown_count\": {},\n  \"question_count\": {},\n  \"asset_question_count\": {},\n  \"recommended_game_code_count\": {},\n  \"candidate_context_count\": {},\n  \"questions_ready\": {},\n  \"candidate_code_ready\": {},\n  \"no_guessed_code_saved\": {},\n  \"unknown_items\": {},\n  \"questions\": {},\n  \"asset_questions\": {},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(unknown_blockers_ready),
        json_bool(unknown_blockers_ready),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(mount_audit.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(output_audit.map(|path| path.display().to_string()).as_deref()),
        unknown_count,
        questions.len(),
        asset_questions.len(),
        recommended_game_code_count,
        candidate_context_count,
        json_bool(questions_ready),
        json_bool(candidate_code_ready),
        json_bool(no_guessed_code_saved),
        json_array(&unknown_items),
        json_array(&questions),
        json_array(&asset_questions),
        json_array(&changed_files),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Unknown GUI syntax, sprite, tag, scripted_gui, mount, control, or output-audit evidence must block final writes.".to_string(),
            "Weak AI may enrich questions or semantic retrieval candidates, but must not save guessed Clausewitz/interface code while unknown_items is non-empty.".to_string(),
        ]),
    )
}

pub(super) fn gui_unknown_blocker_text(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("unknown")
        || lower.contains("unresolved")
        || lower.contains("missing")
        || lower.contains("invalid")
        || lower.contains("blocked")
        || lower.contains("not_found")
        || value.contains("未知")
        || value.contains("缺失")
        || value.contains("不存在")
}

pub(super) fn gui_unknown_blocker_status(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "unknown"
            | "unresolved"
            | "missing"
            | "invalid"
            | "blocked"
            | "blocking"
            | "not_found"
            | "blocked_unknown_guess_code_saved"
            | "blocked_unknown_context_missing"
            | "style_package_missing"
            | "resource_resolution_incomplete"
            | "blocked_missing_kind_template"
    ) || lower.starts_with("unknown_")
        || lower.starts_with("unresolved_")
        || lower.starts_with("missing_")
        || lower.starts_with("invalid_")
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_blocked_context_gate_blockers(
    workflow_json_valid: bool,
    workflow_schema_ok: bool,
    workflow_state_known: bool,
    ai_contract_ready: bool,
    related_context_ready: bool,
    blocking_items_ready: bool,
    questions_or_candidates_ready: bool,
    recommended_code_safe: bool,
    no_guessed_code_saved: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    for (ok, name) in [
        (workflow_json_valid, "workflow_json_valid"),
        (workflow_schema_ok, "workflow_schema_ok"),
        (workflow_state_known, "workflow_state_known"),
        (ai_contract_ready, "ai_contract_ready"),
        (related_context_ready, "related_context_ready"),
        (blocking_items_ready, "blocking_items_ready"),
        (
            questions_or_candidates_ready,
            "questions_or_candidates_ready",
        ),
        (recommended_code_safe, "recommended_code_safe"),
        (no_guessed_code_saved, "no_guessed_code_saved"),
    ] {
        if !ok {
            blockers.push(name.to_string());
        }
    }
    blockers
}

pub fn gui_goal_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: &Path,
    require_generated: bool,
) -> EngineResult<(String, bool)> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let final_code_safety_status =
        top_level_json_string_field(&workflow_text, "final_code_safety_status")
            .unwrap_or_else(|| "unknown".to_string());
    let mod_root = top_level_json_string_field(&workflow_text, "mod_root")
        .unwrap_or_else(|| "<unknown mod_root>".to_string());
    let game_root = top_level_json_string_field(&workflow_text, "game_root")
        .unwrap_or_else(|| "<unknown game_root>".to_string());
    let one_shot_inputs_present = !mod_root.trim().is_empty()
        && !game_root.trim().is_empty()
        && status_json_array_has_items(&workflow_text, "style_mods")
        && top_level_json_string_field(&workflow_text, "request").is_some();

    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir,
        "apply_gui_intent.json",
    );
    let mount_audit = gui_goal_gate_path_field(
        &workflow_text,
        "gui_mount_audit",
        workflow_dir,
        "gui_mount_audit.json",
    );
    let mount_catalog = gui_goal_gate_path_field(
        &workflow_text,
        "gui_mount_catalog",
        workflow_dir,
        "gui_mount_catalog.json",
    );
    let style_package = gui_goal_gate_path_field(
        &workflow_text,
        "style_template_package",
        workflow_dir,
        "gui_style_template_package/gui_style_template_package.json",
    );
    let style_reuse_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_style_reuse_gate",
        workflow_dir,
        "gui_style_reuse_gate.json",
    );
    let kind_template_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_kind_template_gate",
        workflow_dir,
        "gui_kind_template_gate.json",
    );
    let ai_context_contract = gui_goal_gate_path_field(
        &workflow_text,
        "ai_context_contract",
        workflow_dir,
        "gui_ai_context_contract.json",
    );
    let related_code_context = gui_goal_gate_path_field(
        &workflow_text,
        "related_code_context",
        workflow_dir,
        "gui_related_code_context.json",
    );
    let blocked_context_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_blocked_context_gate",
        workflow_dir,
        "gui_blocked_context_gate.json",
    );
    let unknown_blockers_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_unknown_blockers_gate",
        workflow_dir,
        "gui_unknown_blockers_gate.json",
    );
    let syntax_safety_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_syntax_safety_gate",
        workflow_dir,
        "gui_syntax_safety_gate.json",
    );
    let resource_resolution_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_resource_resolution_gate",
        workflow_dir,
        "gui_resource_resolution_gate.json",
    );
    let text_alignment_gate = gui_goal_gate_path_field(
        &workflow_text,
        "gui_text_alignment_gate",
        workflow_dir,
        "gui_text_alignment_gate.json",
    );
    let runtime_evidence_contract = gui_goal_gate_path_field(
        &workflow_text,
        "runtime_evidence_contract",
        workflow_dir,
        "gui_runtime_evidence_contract.json",
    );
    let runtime_open_plan = gui_goal_gate_path_field(
        &workflow_text,
        "runtime_open_plan",
        workflow_dir,
        "gui_runtime_open_plan.json",
    );

    let apply_text = try_read_utf8_lossy(&apply_report).unwrap_or_default();
    let style_reuse_text = try_read_utf8_lossy(&style_reuse_gate).unwrap_or_default();
    let kind_template_text = try_read_utf8_lossy(&kind_template_gate).unwrap_or_default();
    let ai_context_text = try_read_utf8_lossy(&ai_context_contract).unwrap_or_default();
    let related_context_text = try_read_utf8_lossy(&related_code_context).unwrap_or_default();
    let mount_text = try_read_utf8_lossy(&mount_audit).unwrap_or_default();
    let mount_catalog_text = try_read_utf8_lossy(&mount_catalog).unwrap_or_default();
    let syntax_safety_text = try_read_utf8_lossy(&syntax_safety_gate).unwrap_or_default();
    let resource_resolution_text =
        try_read_utf8_lossy(&resource_resolution_gate).unwrap_or_default();
    let text_alignment_text = try_read_utf8_lossy(&text_alignment_gate).unwrap_or_default();
    let blocked_context_text = try_read_utf8_lossy(&blocked_context_gate).unwrap_or_default();
    let unknown_blockers_text = try_read_utf8_lossy(&unknown_blockers_gate).unwrap_or_default();
    let runtime_contract_text = try_read_utf8_lossy(&runtime_evidence_contract).unwrap_or_default();
    let runtime_open_plan_text = try_read_utf8_lossy(&runtime_open_plan).unwrap_or_default();
    let apply_changed_files = if apply_text.is_empty() {
        Vec::new()
    } else {
        parse_json_string_array_field(&apply_text, "changed_files")
            .into_iter()
            .collect::<Vec<_>>()
    };
    let apply_final_check_ok = !apply_text.is_empty()
        && status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
        && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
        && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let apply_text_alignment_ok = !apply_text.is_empty()
        && status_json_bool_field_has_value(&apply_text, "text_alignment_ok", true);
    let apply_output_audit_ok = !apply_text.is_empty()
        && status_json_bool_field_has_value(&apply_text, "output_audit_ok", true);
    let apply_output_plan_audit_ready = !apply_text.is_empty()
        && status_json_bool_field_has_value(&apply_text, "output_plan_audit_ready", true);
    let apply_written_after_final_check = !apply_text.is_empty()
        && top_level_json_string_field(&apply_text, "final_code_safety_status").as_deref()
            == Some("written_after_final_check")
        && status_json_top_level_bool_field_has_value(&apply_text, "executed", true)
        && !apply_changed_files.is_empty();
    let mount_audit_ok = !mount_text.is_empty()
        && status_json_string_field(&mount_text, "schema").as_deref()
            == Some("hoi4skill.gui_mount_audit.v1")
        && status_json_top_level_bool_field_has_value(&mount_text, "ok", true);
    let mount_catalog_ready = !mount_catalog_text.is_empty()
        && status_json_string_field(&mount_catalog_text, "schema").as_deref()
            == Some("hoi4skill.gui_mount_catalog.v1");
    let style_package_valid =
        style_package.is_file() && read_gui_style_template_package(&style_package).is_ok();
    let style_reuse_ready = !style_reuse_text.is_empty()
        && status_json_string_field(&style_reuse_text, "schema").as_deref()
            == Some("hoi4skill.gui_style_reuse_gate.v1")
        && status_json_top_level_bool_field_has_value(&style_reuse_text, "ok", true);
    let kind_template_ready = !kind_template_text.is_empty()
        && status_json_string_field(&kind_template_text, "schema").as_deref()
            == Some("hoi4skill.gui_kind_template_gate.v1")
        && status_json_top_level_bool_field_has_value(&kind_template_text, "ok", true);
    let ai_sidecars_ready = gui_ai_context_contract_ready(&ai_context_text)
        && gui_related_code_context_ready(&related_context_text);
    let runtime_contract_written = !runtime_contract_text.is_empty()
        && status_json_string_field(&runtime_contract_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_evidence_contract.v1");
    let runtime_open_plan_written = !runtime_open_plan_text.is_empty()
        && status_json_string_field(&runtime_open_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_open_plan.v1");
    let blocked_context_ready = !blocked_context_text.is_empty()
        && status_json_string_field(&blocked_context_text, "schema").as_deref()
            == Some("hoi4skill.gui_blocked_context_gate.v1")
        && status_json_top_level_bool_field_has_value(&blocked_context_text, "ok", true);
    let unknown_blockers_ready = !unknown_blockers_text.is_empty()
        && status_json_string_field(&unknown_blockers_text, "schema").as_deref()
            == Some("hoi4skill.gui_unknown_blockers_gate.v1")
        && status_json_top_level_bool_field_has_value(&unknown_blockers_text, "ok", true);
    let syntax_safety_ready = !syntax_safety_text.is_empty()
        && status_json_string_field(&syntax_safety_text, "schema").as_deref()
            == Some("hoi4skill.gui_syntax_safety_gate.v1")
        && status_json_top_level_bool_field_has_value(&syntax_safety_text, "ok", true);
    let resource_resolution_ready = !resource_resolution_text.is_empty()
        && status_json_string_field(&resource_resolution_text, "schema").as_deref()
            == Some("hoi4skill.gui_resource_resolution_gate.v1")
        && status_json_top_level_bool_field_has_value(&resource_resolution_text, "ok", true);
    let text_alignment_ready = !text_alignment_text.is_empty()
        && status_json_string_field(&text_alignment_text, "schema").as_deref()
            == Some("hoi4skill.gui_text_alignment_gate.v1")
        && status_json_top_level_bool_field_has_value(&text_alignment_text, "ok", true);

    let generated_objectives_ready = [
        "structured_intent",
        "style_reuse",
        "style_template_package",
        "resource_resolution",
        "action_intent",
        "asset_pipeline",
        "text_alignment",
        "strict_code_index",
        "gui_output_audit",
        "gui_mount_audit",
        "final_write",
        "ai_context_contract",
        "gui_mount_catalog",
        "runtime_open_plan",
        "no_guessed_code_saved",
    ]
    .iter()
    .all(|id| json_object_id_has_bool(&workflow_text, id, "ok", true));
    let generated_ready = workflow_ok
        && workflow_status == "applied"
        && final_code_safety_status == "applied_after_final_check"
        && generated_objectives_ready
        && one_shot_inputs_present
        && style_package_valid
        && style_reuse_ready
        && kind_template_ready
        && apply_final_check_ok
        && apply_text_alignment_ok
        && apply_output_audit_ok
        && apply_output_plan_audit_ready
        && apply_written_after_final_check
        && mount_audit_ok
        && mount_catalog_ready
        && ai_sidecars_ready
        && syntax_safety_ready
        && resource_resolution_ready
        && text_alignment_ready
        && unknown_blockers_ready
        && runtime_open_plan_written
        && runtime_contract_written;

    let blocked_recommended_code_safe = workflow_text
        .contains("\"status\": \"blocked_no_clausewitz_candidate\"")
        && workflow_text.contains("\"written_to_mod\": false")
        && !workflow_text.contains("candidate_unverified_not_written");
    let blocked_no_guessed_code_saved = apply_changed_files.is_empty()
        && !status_json_array_has_items(&apply_text, "changed_files");
    let recommended_code_safe = generated_ready || blocked_recommended_code_safe;
    let no_guessed_code_saved_when_blocked = generated_ready || blocked_no_guessed_code_saved;
    let blocking_questions_ready = status_json_array_has_items(&workflow_text, "blockers")
        || status_json_array_has_items(&workflow_text, "questions")
        || status_json_array_has_items(&workflow_text, "asset_questions")
        || status_json_array_has_items(&workflow_text, "resource_resolution");
    let safe_blocked = !workflow_ok
        && matches!(
            workflow_status.as_str(),
            "intent_blocked" | "apply_blocked" | "mount_blocked"
        )
        && final_code_safety_status == "blocked_no_clausewitz_candidate"
        && one_shot_inputs_present
        && style_package_valid
        && style_reuse_ready
        && kind_template_ready
        && mount_catalog_ready
        && ai_sidecars_ready
        && syntax_safety_ready
        && resource_resolution_ready
        && text_alignment_ready
        && blocked_context_ready
        && unknown_blockers_ready
        && runtime_open_plan_written
        && runtime_contract_written
        && blocked_recommended_code_safe
        && blocked_no_guessed_code_saved
        && blocking_questions_ready;

    let ok = if require_generated {
        generated_ready
    } else {
        generated_ready || safe_blocked
    };
    let status = if generated_ready {
        "generated_ready"
    } else if safe_blocked && !require_generated {
        "safe_blocked"
    } else if safe_blocked {
        "blocked_but_generation_required"
    } else {
        "failed"
    };
    let blockers = gui_goal_gate_blockers(
        require_generated,
        generated_ready,
        safe_blocked,
        workflow_json_valid,
        workflow_schema_ok,
        one_shot_inputs_present,
        style_package_valid,
        style_reuse_ready,
        kind_template_ready,
        apply_final_check_ok,
        apply_text_alignment_ok,
        apply_output_audit_ok,
        apply_output_plan_audit_ready,
        apply_written_after_final_check,
        mount_audit_ok,
        mount_catalog_ready,
        ai_sidecars_ready,
        syntax_safety_ready,
        resource_resolution_ready,
        text_alignment_ready,
        unknown_blockers_ready,
        runtime_open_plan_written,
        runtime_contract_written,
        blocked_context_ready || generated_ready,
        recommended_code_safe,
        no_guessed_code_saved_when_blocked,
        blocking_questions_ready,
    );
    let objective = vec![
        gui_request_acceptance_item_json(
            "workflow_report",
            "GUI request workflow report is well-formed and uses the expected schema.",
            workflow_json_valid && workflow_schema_ok,
            "gui_request_workflow.json schema",
        ),
        gui_request_acceptance_item_json(
            "one_shot_inputs",
            "Workflow preserves user request, target mod, parent style source, and game root evidence.",
            one_shot_inputs_present,
            "mod_root + game_root + style_mods + request",
        ),
        gui_request_acceptance_item_json(
            "style_package_valid",
            "Parent-mod GUI style package is reusable and all package files exist.",
            style_package_valid,
            "gui_style_template_package.json",
        ),
        gui_request_acceptance_item_json(
            "style_reuse_gate",
            "Parent-mod GUI style evidence is non-empty and reusable before final GUI generation.",
            style_reuse_ready,
            "gui_style_reuse_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "kind_template_gate",
            "Requested GUI kind has a learned parent-style template or mount/window evidence before final generation.",
            kind_template_ready,
            "gui_kind_template_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "generated_ready",
            "Known-safe GUI request wrote files only after final-check, text alignment, strict-code-index, output audit, and mount audit passed.",
            generated_ready,
            "workflow objective_acceptance + apply_gui_intent + gui_mount_audit",
        ),
        gui_request_acceptance_item_json(
            "safe_blocked",
            "Unknown or unsafe GUI request saved no guessed final code and produced evidence-required AI context.",
            safe_blocked,
            "blocked_no_clausewitz_candidate + sidecars + empty changed_files",
        ),
        gui_request_acceptance_item_json(
            "ai_context_sidecars",
            "AI receives a bounded context contract and related code evidence instead of raw final code permission.",
            ai_sidecars_ready,
            "gui_ai_context_contract.json + gui_related_code_context.json",
        ),
        gui_request_acceptance_item_json(
            "gui_mount_catalog",
            "Workflow writes a mount catalog so unknown parent_window_token, decision_category, and map_window fields can be repaired from evidence.",
            mount_catalog_ready,
            "gui_mount_catalog.json",
        ),
        gui_request_acceptance_item_json(
            "syntax_safety",
            "Raw Clausewitz GUI syntax is either absent or safely blocked before final writes.",
            syntax_safety_ready,
            "gui_syntax_safety_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "resource_resolution_gate",
            "Sprites, tags, placeholders, mounts, controls, and action helpers are resolved before write or safely blocked with questions/candidates.",
            resource_resolution_ready,
            "gui_resource_resolution_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "text_alignment_gate",
            "User-visible GUI text is preserved through final-check text alignment or safely not written while blocked.",
            text_alignment_ready,
            "gui_text_alignment_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "unknown_blockers_gate",
            "Unknown GUI syntax, resources, tags, controls, and mounts either resolve or block with questions/candidates and no guessed writes.",
            unknown_blockers_ready,
            "gui_unknown_blockers_gate.ok",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "Workflow writes a runtime open-plan sidecar so playable claims must name a country/window/trigger path.",
            runtime_open_plan_written,
            "gui_runtime_open_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_contract_written",
            "Workflow writes a runtime evidence contract so code acceptance is not confused with playable acceptance.",
            runtime_contract_written,
            "gui_runtime_evidence_contract.json",
        ),
        gui_request_acceptance_item_json(
            "goal_gate_ok",
            "The workflow satisfies generated_ready, or satisfies safe_blocked when blocking is allowed.",
            ok,
            "generated_ready || safe_blocked",
        ),
    ];
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"require_generated\": {},\n  \"generated_ready\": {},\n  \"safe_blocked\": {},\n  \"workflow_report\": {},\n  \"workflow_dir\": {},\n  \"workflow_status\": {},\n  \"workflow_ok\": {},\n  \"final_code_safety_status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"apply_report\": {},\n  \"gui_mount_audit\": {},\n  \"gui_mount_catalog\": {},\n  \"style_template_package\": {},\n  \"gui_style_reuse_gate\": {},\n  \"gui_kind_template_gate\": {},\n  \"ai_context_contract\": {},\n  \"related_code_context\": {},\n  \"gui_syntax_safety_gate\": {},\n  \"gui_resource_resolution_gate\": {},\n  \"gui_text_alignment_gate\": {},\n  \"gui_blocked_context_gate\": {},\n  \"gui_unknown_blockers_gate\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_evidence_contract\": {},\n  \"checks\": {{\"workflow_json_valid\": {}, \"workflow_schema_ok\": {}, \"one_shot_inputs_present\": {}, \"style_package_valid\": {}, \"style_reuse_ready\": {}, \"kind_template_ready\": {}, \"apply_final_check_ok\": {}, \"apply_text_alignment_ok\": {}, \"text_alignment_ready\": {}, \"apply_output_audit_ok\": {}, \"apply_output_plan_audit_ready\": {}, \"apply_written_after_final_check\": {}, \"mount_audit_ok\": {}, \"mount_catalog_ready\": {}, \"ai_sidecars_ready\": {}, \"syntax_safety_ready\": {}, \"resource_resolution_ready\": {}, \"unknown_blockers_ready\": {}, \"blocked_context_ready\": {}, \"runtime_open_plan_written\": {}, \"runtime_contract_written\": {}, \"recommended_code_safe\": {}, \"no_guessed_code_saved_when_blocked\": {}, \"blocking_questions_ready\": {}}},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(require_generated),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_str(&workflow_report.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&workflow_status),
        json_bool(workflow_ok),
        json_str(&final_code_safety_status),
        json_str(&mod_root),
        json_str(&game_root),
        json_str(&apply_report.display().to_string()),
        json_str(&mount_audit.display().to_string()),
        json_str(&mount_catalog.display().to_string()),
        json_str(&style_package.display().to_string()),
        json_str(&style_reuse_gate.display().to_string()),
        json_str(&kind_template_gate.display().to_string()),
        json_str(&ai_context_contract.display().to_string()),
        json_str(&related_code_context.display().to_string()),
        json_str(&syntax_safety_gate.display().to_string()),
        json_str(&resource_resolution_gate.display().to_string()),
        json_str(&text_alignment_gate.display().to_string()),
        json_str(&blocked_context_gate.display().to_string()),
        json_str(&unknown_blockers_gate.display().to_string()),
        json_str(&runtime_open_plan.display().to_string()),
        json_str(&runtime_evidence_contract.display().to_string()),
        json_bool(workflow_json_valid),
        json_bool(workflow_schema_ok),
        json_bool(one_shot_inputs_present),
        json_bool(style_package_valid),
        json_bool(style_reuse_ready),
        json_bool(kind_template_ready),
        json_bool(apply_final_check_ok),
        json_bool(apply_text_alignment_ok),
        json_bool(text_alignment_ready),
        json_bool(apply_output_audit_ok),
        json_bool(apply_output_plan_audit_ready),
        json_bool(apply_written_after_final_check),
        json_bool(mount_audit_ok),
        json_bool(mount_catalog_ready),
        json_bool(ai_sidecars_ready),
        json_bool(syntax_safety_ready),
        json_bool(resource_resolution_ready),
        json_bool(unknown_blockers_ready),
        json_bool(blocked_context_ready),
        json_bool(runtime_open_plan_written),
        json_bool(runtime_contract_written),
        json_bool(recommended_code_safe),
        json_bool(no_guessed_code_saved_when_blocked),
        json_bool(blocking_questions_ready),
        json_array(&apply_changed_files),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&gui_goal_gate_next_commands(workflow_dir, require_generated)),
        json_array(&[
            "Do not treat safe_blocked as generated GUI code; it only proves the CLI blocked safely.".to_string(),
            "Use --require-generated when the user expects files written to the target mod.".to_string(),
            "A generated_ready report is code acceptance; playable acceptance still requires runtime evidence and gui-playability-gate.".to_string(),
        ]),
    );
    Ok((report, ok))
}

pub(super) fn gui_goal_gate_path_field(
    text: &str,
    key: &str,
    workflow_dir: &Path,
    default_relative: &str,
) -> PathBuf {
    top_level_json_string_field(text, key)
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                workflow_dir.join(path)
            }
        })
        .unwrap_or_else(|| workflow_dir.join(default_relative))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_goal_gate_blockers(
    require_generated: bool,
    generated_ready: bool,
    safe_blocked: bool,
    workflow_json_valid: bool,
    workflow_schema_ok: bool,
    one_shot_inputs_present: bool,
    style_package_valid: bool,
    style_reuse_ready: bool,
    kind_template_ready: bool,
    apply_final_check_ok: bool,
    apply_text_alignment_ok: bool,
    apply_output_audit_ok: bool,
    apply_output_plan_audit_ready: bool,
    apply_written_after_final_check: bool,
    mount_audit_ok: bool,
    mount_catalog_ready: bool,
    ai_sidecars_ready: bool,
    syntax_safety_ready: bool,
    resource_resolution_ready: bool,
    text_alignment_ready: bool,
    unknown_blockers_ready: bool,
    runtime_open_plan_written: bool,
    runtime_contract_written: bool,
    blocked_context_ready: bool,
    recommended_code_safe: bool,
    no_guessed_code_saved_when_blocked: bool,
    blocking_questions_ready: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if require_generated && !generated_ready {
        blockers.push("generated_ready_required".to_string());
    }
    if !require_generated && !generated_ready && !safe_blocked {
        blockers.push("neither_generated_ready_nor_safe_blocked".to_string());
    }
    for (ok, name) in [
        (workflow_json_valid, "workflow_json_valid"),
        (workflow_schema_ok, "workflow_schema_ok"),
        (one_shot_inputs_present, "one_shot_inputs_present"),
        (style_package_valid, "style_package_valid"),
        (style_reuse_ready, "style_reuse_ready"),
        (kind_template_ready, "kind_template_ready"),
        (mount_catalog_ready, "mount_catalog_ready"),
        (ai_sidecars_ready, "ai_sidecars_ready"),
        (syntax_safety_ready, "syntax_safety_ready"),
        (resource_resolution_ready, "resource_resolution_ready"),
        (text_alignment_ready, "text_alignment_ready"),
        (unknown_blockers_ready, "unknown_blockers_ready"),
        (blocked_context_ready, "blocked_context_ready"),
        (runtime_open_plan_written, "runtime_open_plan_written"),
        (runtime_contract_written, "runtime_contract_written"),
    ] {
        if !ok {
            blockers.push(name.to_string());
        }
    }
    if !generated_ready && !safe_blocked {
        for (ok, name) in [
            (apply_final_check_ok, "apply_final_check_ok"),
            (apply_text_alignment_ok, "apply_text_alignment_ok"),
            (apply_output_audit_ok, "apply_output_audit_ok"),
            (
                apply_output_plan_audit_ready,
                "apply_output_plan_audit_ready",
            ),
            (
                apply_written_after_final_check,
                "apply_written_after_final_check",
            ),
            (mount_audit_ok, "mount_audit_ok"),
            (recommended_code_safe, "recommended_code_safe"),
            (
                no_guessed_code_saved_when_blocked,
                "no_guessed_code_saved_when_blocked",
            ),
            (blocking_questions_ready, "blocking_questions_ready"),
        ] {
            if !ok {
                blockers.push(name.to_string());
            }
        }
    }
    blockers.sort();
    blockers.dedup();
    blockers
}

pub(super) fn gui_goal_gate_next_commands(
    workflow_dir: &Path,
    require_generated: bool,
) -> Vec<String> {
    let mut commands = vec![format!(
        "hoi4skill gui-goal-gate --workflow-dir {} --require-passed --output {}/gui_goal_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    )];
    commands.push(format!(
        "hoi4skill gui-style-reuse-gate --workflow-dir {} --require-passed --output {}/gui_style_reuse_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    commands.push(format!(
        "hoi4skill gui-kind-template-gate --workflow-dir {} --require-passed --output {}/gui_kind_template_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    commands.push(format!(
        "hoi4skill gui-resource-resolution-gate --workflow-dir {} --require-passed --output {}/gui_resource_resolution_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    commands.push(format!(
        "hoi4skill gui-text-alignment-gate --workflow-dir {} --require-passed --output {}/gui_text_alignment_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    commands.push(format!(
        "hoi4skill gui-unknown-blockers-gate --workflow-dir {} --require-passed --output {}/gui_unknown_blockers_gate.json",
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    if require_generated {
        commands.push(format!(
            "hoi4skill gui-request-workflow --mod-root <target mod> --style-mod <parent mod> --game-root <HOI4 root> --text <user GUI request> --require-passed --output-dir {}",
            workflow_dir.display(),
        ));
    }
    commands
}

pub fn gui_repair_loop_report_json(
    workflow_report: &Path,
    workflow_dir: &Path,
    goal_gate: Option<&Path>,
    runtime_one_shot: Option<&Path>,
    playability_gate: Option<&Path>,
) -> EngineResult<String> {
    let workflow_text = try_read_utf8_lossy(workflow_report)?;
    let ai_contract = workflow_dir.join("gui_ai_context_contract.json");
    let related_code_context = workflow_dir.join("gui_related_code_context.json");
    let blocked_context_gate = workflow_dir.join("gui_blocked_context_gate.json");
    let syntax_safety_gate = workflow_dir.join("gui_syntax_safety_gate.json");
    let resource_gate = workflow_dir.join("gui_resource_resolution_gate.json");
    let text_gate = workflow_dir.join("gui_text_alignment_gate.json");
    let unknown_blockers_gate = workflow_dir.join("gui_unknown_blockers_gate.json");
    let apply_report = gui_goal_gate_path_field(
        &workflow_text,
        "apply_report",
        workflow_dir,
        "apply_gui_intent.json",
    );
    let mount_audit = gui_goal_gate_path_field(
        &workflow_text,
        "gui_mount_audit",
        workflow_dir,
        "gui_mount_audit.json",
    );
    let report_paths = vec![
        ("workflow_report", workflow_report.to_path_buf(), true),
        ("apply_report", apply_report, false),
        ("gui_mount_audit", mount_audit, false),
        ("ai_context_contract", ai_contract.clone(), true),
        ("related_code_context", related_code_context.clone(), true),
        ("blocked_context_gate", blocked_context_gate, false),
        ("syntax_safety_gate", syntax_safety_gate, false),
        ("resource_resolution_gate", resource_gate, false),
        ("text_alignment_gate", text_gate, false),
        (
            "unknown_blockers_gate",
            unknown_blockers_gate.clone(),
            false,
        ),
    ];
    let mut source_reports = Vec::new();
    let mut repair_items = Vec::new();
    let mut repair_needed = false;
    for (id, path, required) in &report_paths {
        let (summary, needs_repair) = gui_repair_loop_source_report_json(id, path, *required);
        source_reports.push(summary);
        repair_needed |= needs_repair;
        gui_repair_loop_collect_repair_items(id, path, &mut repair_items);
    }
    if let Some(path) = goal_gate {
        let (summary, needs_repair) = gui_repair_loop_source_report_json("goal_gate", path, false);
        source_reports.push(summary);
        repair_needed |= needs_repair;
        gui_repair_loop_collect_repair_items("goal_gate", path, &mut repair_items);
    }
    if let Some(path) = runtime_one_shot {
        let (summary, needs_repair) =
            gui_repair_loop_source_report_json("runtime_one_shot_gate", path, false);
        source_reports.push(summary);
        repair_needed |= needs_repair;
        gui_repair_loop_collect_repair_items("runtime_one_shot_gate", path, &mut repair_items);
    }
    if let Some(path) = playability_gate {
        let (summary, needs_repair) =
            gui_repair_loop_source_report_json("playability_gate", path, false);
        source_reports.push(summary);
        repair_needed |= needs_repair;
        gui_repair_loop_collect_repair_items("playability_gate", path, &mut repair_items);
    }
    repair_items.sort();
    repair_items.dedup();

    let ai_contract_text = try_read_utf8_lossy(&ai_contract).unwrap_or_default();
    let related_context_text = try_read_utf8_lossy(&related_code_context).unwrap_or_default();
    let unknown_blockers_text = try_read_utf8_lossy(&unknown_blockers_gate).unwrap_or_default();
    let resource_gate_text =
        try_read_utf8_lossy(&workflow_dir.join("gui_resource_resolution_gate.json"))
            .unwrap_or_default();
    let ai_contract_ready = ai_contract.is_file()
        && status_json_string_field(&ai_contract_text, "schema").as_deref()
            == Some("hoi4skill.gui_ai_context_contract.v1");
    let related_context_ready = related_code_context.is_file()
        && status_json_string_field(&related_context_text, "schema").as_deref()
            == Some("hoi4skill.gui_related_code_context.v1");
    let final_clausewitz_write_allowed = false;
    let allowed_edit_surface = gui_repair_loop_allowed_edit_surface(&ai_contract_text);
    let ai_output_constrained =
        ai_contract_ready && related_context_ready && !allowed_edit_surface.is_empty();
    let no_final_code_candidates = repair_items
        .iter()
        .all(|item| !item.contains("candidate_unverified_not_written"))
        && !workflow_text.contains("\"status\": \"candidate_unverified_not_written\"");
    let repair_item_count = repair_items.len();
    let repair_context_ready = ai_contract_ready
        && related_context_ready
        && ai_output_constrained
        && !final_clausewitz_write_allowed
        && no_final_code_candidates
        && (repair_needed
            || repair_item_count > 0
            || status_json_top_level_bool_field_has_value(&workflow_text, "ok", true));
    let status = if repair_context_ready && repair_needed {
        "repair_context_ready"
    } else if repair_context_ready {
        "no_repair_needed"
    } else if !ai_contract_ready {
        "missing_ai_context_contract"
    } else if !related_context_ready {
        "missing_related_code_context"
    } else {
        "repair_context_incomplete"
    };
    let blockers = gui_repair_loop_blockers(
        ai_contract_ready,
        related_context_ready,
        ai_output_constrained,
        no_final_code_candidates,
        final_clausewitz_write_allowed,
        repair_needed,
        repair_item_count,
    );
    let allowed_ai_output = vec![
        "corrected hoi4skill.gui_intent.v1 markdown only".to_string(),
        "plain answers to listed user questions".to_string(),
        "evidence choices from gui_related_code_context.json candidates".to_string(),
    ];
    let forbidden_ai_output = vec![
        "raw scripted_gui/scripted_effect/interface .gui code".to_string(),
        "invented sprites, tags, cosmetic tags, decision categories, map windows, or parent_window_token values".to_string(),
        "writing target mod files outside Rust GUI writers".to_string(),
    ];
    let objective = [gui_request_acceptance_item_json(
            "ai_contract_loaded",
            "Repair loop loaded the workflow AI contract and then applies its own no-final-code repair boundary.",
            ai_contract_ready,
            "gui_ai_context_contract.json + gui_repair_loop.final_clausewitz_write_allowed=false",
        ),
        gui_request_acceptance_item_json(
            "related_code_context_loaded",
            "Repair loop has semantic related-code candidates or explicit no-candidate evidence.",
            related_context_ready,
            "gui_related_code_context.json",
        ),
        gui_request_acceptance_item_json(
            "ai_output_constrained",
            "AI may only patch GUI intent fields, answer questions, or choose indexed evidence.",
            ai_output_constrained,
            "allowed_ai_output + allowed_edit_surface",
        ),
        gui_request_acceptance_item_json(
            "no_final_code_candidates",
            "Repair context does not authorize unverified final GUI code.",
            no_final_code_candidates && !final_clausewitz_write_allowed,
            "forbidden_ai_output + final_clausewitz_write_allowed=false",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"repair_context_ready\": {},\n  \"repair_needed\": {},\n  \"workflow_report\": {},\n  \"workflow_dir\": {},\n  \"ai_context_contract\": {},\n  \"related_code_context\": {},\n  \"final_clausewitz_write_allowed\": {},\n  \"ai_output_constrained\": {},\n  \"no_final_code_candidates\": {},\n  \"allowed_ai_output\": {},\n  \"allowed_edit_surface\": {},\n  \"forbidden_ai_output\": {},\n  \"source_reports\": [\n{}\n  ],\n  \"repair_item_count\": {},\n  \"repair_items\": [\n{}\n  ],\n  \"evidence_request_summary\": {},\n  \"semantic_retrieval\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(repair_context_ready),
        json_bool(repair_context_ready),
        json_bool(repair_needed),
        json_str(&workflow_report.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&ai_contract.display().to_string()),
        json_str(&related_code_context.display().to_string()),
        json_bool(final_clausewitz_write_allowed),
        json_bool(ai_output_constrained),
        json_bool(no_final_code_candidates),
        json_array(&allowed_ai_output),
        json_array(&allowed_edit_surface),
        json_array(&forbidden_ai_output),
        source_reports.join(",\n"),
        repair_item_count,
        repair_items.join(",\n"),
        gui_repair_loop_evidence_request_summary_json(
            &workflow_text,
            &unknown_blockers_text,
            &resource_gate_text,
        ),
        gui_repair_loop_semantic_retrieval_json(&related_code_context, &related_context_text),
        objective.join(",\n"),
        json_array(&blockers),
        json_array(&gui_repair_loop_next_commands(workflow_dir)),
        json_array(&[
            "Do not feed failed final Clausewitz GUI code back to the AI as accepted output.".to_string(),
            "Use this repair context to patch gui_intent.md or answer questions, then rerun gui-request-workflow or gui-one-shot-gate.".to_string(),
            "A repair context is not playable acceptance; runtime evidence and gui-playability-gate still decide playability.".to_string(),
        ]),
    ))
}

pub(super) fn gui_repair_loop_source_report_json(
    id: &str,
    path: &Path,
    required: bool,
) -> (String, bool) {
    let exists = path.is_file();
    let text = try_read_utf8_lossy(path).unwrap_or_default();
    let schema = if exists {
        status_json_string_field(&text, "schema").unwrap_or_else(|| "unknown".to_string())
    } else {
        "missing".to_string()
    };
    let status = if exists {
        top_level_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
    } else if required {
        "missing_required".to_string()
    } else {
        "missing_optional".to_string()
    };
    let ok = exists
        && (status_json_top_level_bool_field_has_value(&text, "ok", true)
            || matches!(
                (id, schema.as_str()),
                (
                    "ai_context_contract",
                    "hoi4skill.gui_ai_context_contract.v1"
                ) | (
                    "related_code_context",
                    "hoi4skill.gui_related_code_context.v1"
                )
            )
            || status_json_top_level_bool_field_has_value(&text, "playable_ready", true)
            || status_json_top_level_bool_field_has_value(&text, "runtime_evidence_ready", true))
        && !status_json_top_level_bool_field_has_value(&text, "ok", false);
    let mut summary = Vec::new();
    let needs_repair = if exists {
        gui_repair_loop_report_needs_repair(&text, &status, ok, &mut summary)
    } else {
        required
    };
    if !exists && required {
        summary.push("required_report_missing".to_string());
    }
    let blocking_count = status_json_i64_field(&text, "blocking_count").unwrap_or(0);
    let question_count = status_json_i64_field(&text, "question_count")
        .or_else(|| status_json_i64_field(&text, "questions_count"))
        .unwrap_or_else(|| status_json_string_array_values(&text, "questions").len() as i64);
    (
        format!(
            "    {{\"id\": {}, \"path\": {}, \"exists\": {}, \"required\": {}, \"schema\": {}, \"status\": {}, \"ok\": {}, \"needs_repair\": {}, \"blocking_count\": {}, \"question_count\": {}, \"summary\": {}}}",
            json_str(id),
            json_str(&path.display().to_string()),
            json_bool(exists),
            json_bool(required),
            json_str(&schema),
            json_str(&status),
            json_bool(ok),
            json_bool(needs_repair),
            blocking_count,
            question_count,
            json_array(&summary),
        ),
        needs_repair,
    )
}

pub(super) fn gui_repair_loop_report_needs_repair(
    text: &str,
    status: &str,
    ok: bool,
    summary: &mut Vec<String>,
) -> bool {
    let mut needs_repair = false;
    if !ok
        && !matches!(
            status,
            "no_blocking_related_code_queries"
                | "related_code_candidates_ready"
                | "final_gui_written_after_checks"
                | "not_required_generated_workflow"
                | "generated_ready"
                | "applied"
        )
    {
        summary.push("top_level_ok_not_true".to_string());
        needs_repair = true;
    }
    if matches!(
        status,
        "intent_blocked"
            | "apply_blocked"
            | "mount_blocked"
            | "safe_blocked"
            | "failed"
            | "workflow_command_failed"
            | "blocked_but_generation_required"
            | "missing_runtime_evidence_contract"
            | "missing_playability_gate"
            | "runtime_evidence_incomplete"
            | "blocked_code"
            | "blocked_error_regression"
            | "blocked_visual_smoke"
            | "blocked_game_smoke"
    ) {
        summary.push(format!("status={status}"));
        needs_repair = true;
    }
    for key in [
        "blocking_count",
        "question_count",
        "questions_count",
        "asset_question_count",
        "missing_evidence_count",
    ] {
        if let Some(value) = status_json_i64_field(text, key) {
            summary.push(format!("{key}={value}"));
            if value > 0 {
                needs_repair = true;
            }
        }
    }
    for key in [
        "blockers",
        "questions",
        "asset_questions",
        "missing_evidence",
        "blocked_until_verified",
    ] {
        if status_json_top_level_array_body(text, key).is_some_and(|body| !body.trim().is_empty()) {
            summary.push(format!("{key}=nonempty"));
            needs_repair = true;
        }
    }
    needs_repair
}

pub(super) fn gui_repair_loop_collect_repair_items(id: &str, path: &Path, out: &mut Vec<String>) {
    let Ok(text) = try_read_utf8_lossy(path) else {
        out.push(gui_repair_loop_item_json(
            id,
            "missing_report",
            &format!("{} is missing", path.display()),
            "rerun the missing gate before asking AI to repair GUI output",
        ));
        return;
    };
    for (field, category, action) in [
        (
            "blockers",
            "blocker",
            "fix the gui_intent field or provide indexed evidence; do not write final GUI code",
        ),
        (
            "blocked_until_verified",
            "blocked_until_verified",
            "resolve this item through evidence or a user answer before rerunning final write",
        ),
        (
            "questions",
            "question",
            "ask the user or choose an indexed candidate from related code context",
        ),
        (
            "asset_questions",
            "asset_question",
            "ask for the missing image asset or register it through register-gui-asset",
        ),
        (
            "missing_evidence",
            "missing_evidence",
            "collect the missing runtime/static evidence before claiming completion",
        ),
    ] {
        for value in status_json_string_array_values(&text, field) {
            out.push(gui_repair_loop_item_json(id, category, &value, action));
        }
    }
    for value in gui_repair_loop_runtime_failed_checks(&text) {
        out.push(gui_repair_loop_item_json(
            id,
            "runtime_check_failed",
            &value,
            "collect this runtime/playability evidence with the listed probe command; do not claim playable until it passes",
        ));
    }
    if status_json_top_level_bool_field_has_value(&text, "ok", false) {
        out.push(gui_repair_loop_item_json(
            id,
            "failed_gate",
            "top-level ok=false",
            "inspect this report and patch gui_intent.md or gather evidence before rerunning",
        ));
    }
}

pub(super) fn gui_repair_loop_runtime_failed_checks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for key in [
        "runtime_evidence_ready",
        "playable_ready",
        "code_passed",
        "launch_plan_ready",
        "runner_ready",
        "log_probe_ready",
        "screenshot_ready",
        "layout_probe_ready",
        "click_plan_ready",
        "visual_probe_ready",
        "pixel_probe_ready",
        "click_probe_ready",
        "state_probe_ready",
        "error_regression_passed",
        "visual_passed",
        "game_smoke_passed",
        "game_smoke_launch_plan_passed",
    ] {
        if status_json_bool_field_has_value(text, key, false)
            && !status_json_bool_field_has_value(text, key, true)
        {
            out.push(format!("{key}=false"));
        }
    }
    out.sort();
    out.dedup();
    out
}

pub(super) fn gui_repair_loop_item_json(
    source: &str,
    category: &str,
    message: &str,
    action: &str,
) -> String {
    format!(
        "    {{\"source\": {}, \"category\": {}, \"message\": {}, \"required_action\": {}}}",
        json_str(source),
        json_str(category),
        json_str(message),
        json_str(action),
    )
}

pub(super) fn gui_repair_loop_allowed_edit_surface(ai_contract_text: &str) -> Vec<String> {
    let mut values = status_json_string_array_values(ai_contract_text, "allowed_edit_surface");
    if values.is_empty() {
        values = vec![
            "gui_intent.md fields only".to_string(),
            "answers to questions in gui_request_workflow.json".to_string(),
        ];
    }
    values.sort();
    values.dedup();
    values
}

pub(super) fn gui_repair_loop_blockers(
    ai_contract_ready: bool,
    related_context_ready: bool,
    ai_output_constrained: bool,
    no_final_code_candidates: bool,
    final_clausewitz_write_allowed: bool,
    repair_needed: bool,
    repair_item_count: usize,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if !ai_contract_ready {
        blockers.push("ai_context_contract_missing_or_allows_final_code".to_string());
    }
    if !related_context_ready {
        blockers.push("related_code_context_missing".to_string());
    }
    if !ai_output_constrained {
        blockers.push("ai_output_not_constrained_to_intent".to_string());
    }
    if !no_final_code_candidates || final_clausewitz_write_allowed {
        blockers.push("unverified_final_code_candidate_present".to_string());
    }
    if repair_needed && repair_item_count == 0 {
        blockers.push("repair_needed_but_no_repair_items".to_string());
    }
    blockers
}

pub(super) fn gui_repair_loop_evidence_request_summary_json(
    workflow_text: &str,
    unknown_blockers_text: &str,
    resource_gate_text: &str,
) -> String {
    let resource_body =
        status_json_top_level_array_body(workflow_text, "resource_resolution").unwrap_or_default();
    let resource_statuses = status_json_string_field_values(&resource_body, "status");
    let resource_questions = status_json_string_field_values(&resource_body, "question")
        .into_iter()
        .filter(|question| !question.trim().is_empty())
        .collect::<Vec<_>>();
    let resource_blocking_count = status_json_i64_field(resource_gate_text, "blocking_count")
        .unwrap_or_else(|| {
            resource_statuses
                .iter()
                .filter(|status| {
                    matches!(
                        status.as_str(),
                        "blocking" | "unknown" | "unresolved" | "missing"
                    )
                })
                .count() as i64
        });
    let resource_candidate_count = status_json_i64_field(resource_gate_text, "candidate_count")
        .unwrap_or_else(|| {
            status_json_string_array_values(&resource_body, "evidence")
                .into_iter()
                .filter(|value| {
                    value.starts_with("candidate_")
                        || value.contains("evidence_required")
                        || value.contains("missing_")
                })
                .count() as i64
        });
    let resource_ready = resource_blocking_count == 0
        || status_json_top_level_bool_field_has_value(resource_gate_text, "ok", true);
    let recommended_body = status_json_top_level_array_body(workflow_text, "recommended_game_code")
        .unwrap_or_default();
    let recommended_roles = status_json_string_field_values(&recommended_body, "role");
    let recommended_statuses = status_json_string_field_values(&recommended_body, "status");
    let recommended_written_flags =
        status_json_bool_field_values(&recommended_body, "written_to_mod");
    let recommended_not_written_count = recommended_written_flags
        .iter()
        .filter(|written| !**written)
        .count();
    let unknown_ready =
        status_json_top_level_bool_field_has_value(unknown_blockers_text, "ok", true);
    let unknown_questions = status_json_string_array_values(unknown_blockers_text, "questions");
    let unknown_asset_questions =
        status_json_string_array_values(unknown_blockers_text, "asset_questions");
    format!(
        "{{\"requested_control_support\": {}, \"resource_resolution\": {{\"ready\": {}, \"item_count\": {}, \"blocking_count\": {}, \"question_count\": {}, \"candidate_count\": {}, \"statuses\": {}, \"questions\": {}}}, \"unknown_blockers\": {{\"ready\": {}, \"unknown_count\": {}, \"question_count\": {}, \"asset_question_count\": {}, \"recommended_game_code_count\": {}, \"no_guessed_code_saved\": {}, \"questions\": {}, \"asset_questions\": {}}}, \"recommended_game_code\": {{\"count\": {}, \"not_written_count\": {}, \"roles\": {}, \"statuses\": {}}}}}",
        gui_requested_control_support_summary_json(workflow_text),
        json_bool(resource_ready),
        resource_statuses.len(),
        resource_blocking_count,
        resource_questions.len(),
        resource_candidate_count,
        json_array(&resource_statuses),
        json_array(&resource_questions),
        json_bool(unknown_ready),
        status_json_i64_field(unknown_blockers_text, "unknown_count").unwrap_or(0),
        status_json_i64_field(unknown_blockers_text, "question_count")
            .unwrap_or(unknown_questions.len() as i64),
        status_json_i64_field(unknown_blockers_text, "asset_question_count")
            .unwrap_or(unknown_asset_questions.len() as i64),
        status_json_i64_field(unknown_blockers_text, "recommended_game_code_count")
            .unwrap_or(recommended_roles.len() as i64),
        json_bool(status_json_bool_field_has_value(
            unknown_blockers_text,
            "no_guessed_code_saved",
            true,
        )),
        json_array(&unknown_questions),
        json_array(&unknown_asset_questions),
        recommended_roles.len(),
        recommended_not_written_count,
        json_array(&recommended_roles),
        json_array(&recommended_statuses),
    )
}

pub(super) fn gui_repair_loop_semantic_retrieval_json(path: &Path, text: &str) -> String {
    let query_count = status_json_i64_field(text, "query_count").unwrap_or(0);
    let related_code_ready = path.is_file()
        && status_json_string_field(text, "schema").as_deref()
            == Some("hoi4skill.gui_related_code_context.v1");
    let retrieval_status = if !related_code_ready {
        "missing_related_code_context"
    } else if query_count > 0 {
        "queries_ready"
    } else {
        "no_queries_needed"
    };
    format!(
        "{{\"path\": {}, \"ready\": {}, \"query_count\": {}, \"status\": {}, \"rule\": {}}}",
        json_str(&path.display().to_string()),
        json_bool(related_code_ready),
        query_count,
        json_str(retrieval_status),
        json_str("Use indexed candidates from gui_related_code_context.json; if a required candidate is absent, ask the user instead of inventing code."),
    )
}

pub(super) fn gui_repair_loop_next_commands(workflow_dir: &Path) -> Vec<String> {
    vec![
        format!(
            "hoi4skill gui-repair-loop --workflow-dir {} --require-passed --output {}/gui_repair_context.json --markdown-output {}/gui_repair_context.md",
            workflow_dir.display(),
            workflow_dir.display(),
            workflow_dir.display(),
        ),
        format!(
            "hoi4skill gui-request-workflow --mod-root <target mod> --style-mod <parent mod> --game-root <HOI4 root> --text <repaired request or gui_intent fields> --require-passed --output-dir {}",
            workflow_dir.display(),
        ),
        format!(
            "hoi4skill gui-one-shot-gate --mod-root <target mod> --parent-mod <parent mod> --game-root <HOI4 root> --text <user GUI request> --require-generated --require-passed --output-dir {}",
            workflow_dir.display(),
        ),
    ]
}

pub fn gui_repair_loop_markdown(report: &str) -> String {
    let status =
        top_level_json_string_field(report, "status").unwrap_or_else(|| "unknown".to_string());
    let ready = status_json_top_level_bool_field_has_value(report, "repair_context_ready", true);
    let repair_needed = status_json_top_level_bool_field_has_value(report, "repair_needed", true);
    let items = status_json_string_array_values(report, "blockers");
    let repair_item_body =
        status_json_top_level_array_body(report, "repair_items").unwrap_or_default();
    let repair_categories = status_json_string_field_values(&repair_item_body, "category");
    let repair_messages = status_json_string_field_values(&repair_item_body, "message");
    let evidence_summary =
        status_json_top_level_object_body(report, "evidence_request_summary").unwrap_or_default();
    let requested_control_blocking_count =
        status_json_i64_field(&evidence_summary, "blocking_count").unwrap_or(0);
    let recommended_game_code_count =
        status_json_i64_field(&evidence_summary, "recommended_game_code_count").unwrap_or(0);
    let mut out = String::new();
    out.push_str("# hoi4skill.gui_repair_loop.v1\n\n");
    out.push_str(&format!("- status: `{status}`\n"));
    out.push_str(&format!("- repair_context_ready: `{ready}`\n"));
    out.push_str(&format!("- repair_needed: `{repair_needed}`\n"));
    out.push_str(&format!(
        "- evidence_request_summary.present: `{}`\n",
        !evidence_summary.is_empty()
    ));
    out.push_str(&format!(
        "- requested_control_blocking_count: `{requested_control_blocking_count}`\n"
    ));
    out.push_str(&format!(
        "- recommended_game_code_count: `{recommended_game_code_count}`\n"
    ));
    out.push_str("- AI output allowed: corrected `hoi4skill.gui_intent.v1` fields, user-question answers, or indexed evidence choices only.\n");
    out.push_str("- AI output forbidden: raw `scripted_gui`, `scripted_effects`, `interface .gui`, invented sprites/tags/mounts, or direct target-mod writes.\n\n");
    out.push_str("## Blockers\n\n");
    if items.is_empty() {
        out.push_str("- none\n");
    } else {
        for item in items {
            out.push_str(&format!("- {item}\n"));
        }
    }
    out.push_str("\n## Repair Items\n\n");
    if repair_messages.is_empty() {
        out.push_str("- none\n");
    } else {
        for (idx, message) in repair_messages.iter().take(24).enumerate() {
            let category = repair_categories
                .get(idx)
                .map(String::as_str)
                .unwrap_or("repair");
            out.push_str(&format!("- `{category}`: {message}\n"));
        }
    }
    out.push_str("\n## Repair Rule\n\nPatch `gui_intent.md` or answer the listed questions, then rerun the GUI workflow and gates. Do not paste final Clausewitz GUI code as the AI answer.\n");
    out
}

#[derive(Clone, Debug)]
pub struct GuiRequestCompiledIntent {
    pub ok: bool,
    pub intent_markdown: String,
    pub blockers: Vec<String>,
    pub questions: Vec<String>,
    pub asset_questions: Vec<String>,
    pub asset_todo: Vec<GuiRequestAssetTodo>,
    pub action_intent: GuiRequestActionIntent,
    pub asset_pipeline: GuiRequestAssetPipeline,
    pub component_template_plan: GuiRequestComponentTemplatePlan,
    pub resource_resolution: Vec<GuiRequestResourceResolution>,
    pub requested_control_support: Vec<GuiRequestControlSupport>,
    pub recommended_game_code: Vec<GuiRequestGameCodeCandidate>,
}

#[derive(Clone, Debug, Default)]
pub struct GuiRequestComponentTemplatePlan {
    pub selected: Vec<String>,
    pub available: Vec<String>,
    pub requested: Vec<String>,
    pub missing: Vec<String>,
    pub status: String,
}

#[derive(Clone, Debug)]
pub struct GuiRequestControlSupport {
    pub intent_type: String,
    pub clausewitz_type: String,
    pub requested_evidence: String,
    pub writer_supported: bool,
    pub requires_style_control_evidence: bool,
    pub style_evidence: Vec<String>,
    pub status: String,
    pub blocker: Option<String>,
    pub repair_rule: String,
}

#[derive(Clone, Debug)]
pub struct GuiRequestActionIntent {
    pub requested: bool,
    pub status: String,
    pub verified_scripted_effect: Option<String>,
    pub generated_click_effect: String,
    pub blocker_count: usize,
    pub blockers: Vec<String>,
    pub evidence: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct GuiRequestAssetPipeline {
    pub status: String,
    pub missing_sprite_count: usize,
    pub question_count: usize,
    pub todo_count: usize,
    pub blocking: bool,
}

#[derive(Clone, Debug)]
pub struct GuiRequestAssetTodo {
    pub sprite: String,
    pub suggested_texturefile: String,
    pub suggested_gfx_file: String,
    pub dimensions: String,
    pub transparent_background: bool,
    pub required_action: String,
}

#[derive(Clone, Debug)]
pub struct GuiRequestResourceResolution {
    pub kind: String,
    pub query: String,
    pub status: String,
    pub evidence: Vec<String>,
    pub question: Option<String>,
}

#[derive(Clone, Debug)]
pub struct GuiRequestGameCodeCandidate {
    pub role: String,
    pub relative_path: String,
    pub status: String,
    pub reason: String,
    pub code: String,
}

pub fn gui_request_action_intent_summary(
    explicit_action_requests: &[String],
    verified_action_call: Option<&str>,
    generated_click_effect: &str,
    resource_resolution: &[GuiRequestResourceResolution],
    blockers: &[String],
) -> GuiRequestActionIntent {
    let requested = !explicit_action_requests.is_empty();
    let action_blockers = blockers
        .iter()
        .filter(|blocker| {
            blocker.starts_with("unsupported_gui_action_request")
                || blocker.starts_with("unknown_gui_action_scripted_effect")
                || blocker.as_str() == "multiple_gui_action_scripted_effect_calls"
        })
        .cloned()
        .collect::<Vec<_>>();
    let evidence = resource_resolution
        .iter()
        .filter(|item| item.kind.starts_with("gui_action"))
        .flat_map(|item| item.evidence.iter().cloned())
        .collect::<Vec<_>>();
    let status = if !requested {
        "safe_shell_only"
    } else if verified_action_call.is_some() && action_blockers.is_empty() {
        "verified_scripted_effect"
    } else {
        "blocking_requires_scripted_effect_evidence"
    };
    let generated_click_effect = if status == "blocking_requires_scripted_effect_evidence" {
        "blocked_until_action_evidence"
    } else {
        generated_click_effect
    };
    GuiRequestActionIntent {
        requested,
        status: status.to_string(),
        verified_scripted_effect: verified_action_call.map(str::to_string),
        generated_click_effect: generated_click_effect.to_string(),
        blocker_count: action_blockers.len(),
        blockers: action_blockers,
        evidence,
    }
}

pub fn gui_request_asset_pipeline_summary(
    asset_questions: &[String],
    asset_todo: &[GuiRequestAssetTodo],
) -> GuiRequestAssetPipeline {
    let missing_sprite_count = asset_todo.len();
    let question_count = asset_questions.len();
    let status = if missing_sprite_count == 0 && question_count == 0 {
        "no_missing_assets"
    } else if missing_sprite_count == question_count {
        "questions_and_todo_ready"
    } else {
        "incomplete_asset_questions"
    };
    GuiRequestAssetPipeline {
        status: status.to_string(),
        missing_sprite_count,
        question_count,
        todo_count: asset_todo.len(),
        blocking: missing_sprite_count > 0 || question_count > 0,
    }
}

pub fn infer_gui_kind_from_request(request: &str) -> String {
    let lower = request.to_ascii_lowercase();
    if request.contains("决议") || lower.contains("decision") {
        "decision_attached".to_string()
    } else if request.contains("顶部") || request.contains("顶栏") || lower.contains("topbar") {
        "topbar_mount".to_string()
    } else if request.contains("地图") || lower.contains("map") {
        "map_window".to_string()
    } else {
        "standalone".to_string()
    }
}

pub fn preferred_gui_request_parent_window_token(
    tokens: &GuiStyleTemplateTokens,
) -> Option<String> {
    ["top_bar", "politics_tab"]
        .iter()
        .find_map(|preferred| {
            tokens
                .parent_window_tokens
                .iter()
                .find(|token| token.as_str() == *preferred)
                .cloned()
        })
        .or_else(|| tokens.parent_window_tokens.first().cloned())
}

pub fn infer_gui_title_from_request(request: &str) -> String {
    let trimmed = request.trim();
    for separator in ['\n', '，', '。', ':', '：'] {
        if let Some((head, _)) = trimmed.split_once(separator) {
            let head = head.trim();
            if (2..=40).contains(&head.chars().count()) {
                return head.to_string();
            }
        }
    }
    if (2..=40).contains(&trimmed.chars().count()) {
        trimmed.to_string()
    } else {
        "自定义GUI界面".to_string()
    }
}

pub fn infer_gui_description_from_request(request: &str) -> String {
    let mut text = request.trim().replace('\n', " ");
    if text.chars().count() > 76 {
        text = text.chars().take(76).collect::<String>();
    }
    if text.is_empty() {
        "由 GUI 请求生成的界面。".to_string()
    } else {
        text
    }
}

pub fn infer_gui_button_label_from_request(request: &str) -> String {
    if request.contains("刷新") {
        "刷新".to_string()
    } else if request.contains("打开") {
        "打开".to_string()
    } else if request.contains("确认") {
        "确认".to_string()
    } else {
        "执行".to_string()
    }
}

pub fn compile_gui_request_visible_text(
    field: &str,
    value: &str,
    index: &GameIndex,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) -> String {
    match compile_author_localisation_placeholders_with_index(value, index) {
        Ok(compiled) => compiled,
        Err(error) => {
            blockers.push(format!("unresolved_visible_text_placeholder:{field}"));
            questions.push(format!(
                "Resolve GUI visible text placeholder in `{field}`: {error}"
            ));
            value.to_string()
        }
    }
}

pub fn extract_author_placeholders(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for placeholder in collect_author_placeholders(text) {
        let value = placeholder.name.trim();
        if !value.is_empty() {
            push_capped_unique(&mut out, value.to_string(), 64);
        }
    }
    out
}

pub(super) fn gui_placeholder_requires_evidence(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.contains("图标")
        || value.contains("国旗")
        || value.contains("旗子")
        || value.contains("领导人")
        || value.contains("颜色")
        || value.contains("红色")
        || value.contains("蓝色")
        || value.contains("绿色")
        || value.contains("黄色")
        || value.contains("tag")
        || lower.contains("cosmetic")
        || lower.contains("sprite")
        || lower.contains("gfx")
}

pub fn resolve_gui_request_placeholder(
    value: &str,
    index: &GameIndex,
) -> GuiRequestResourceResolution {
    if let Some(sprite) = extract_gfx_symbol(value) {
        if index.sprites.contains(&sprite) || is_known_vanilla_gfx(&sprite) {
            return GuiRequestResourceResolution {
                kind: "sprite".to_string(),
                query: value.to_string(),
                status: "resolved".to_string(),
                evidence: vec![format!("indexed_sprite:{sprite}")],
                question: None,
            };
        }
        return GuiRequestResourceResolution {
            kind: "sprite".to_string(),
            query: value.to_string(),
            status: "blocking".to_string(),
            evidence: nearest_string_candidates(&sprite, index.sprites.iter().map(String::as_str), 8)
                .into_iter()
                .map(|candidate| format!("candidate_sprite:{candidate}"))
                .collect(),
            question: Some(format!(
                "Sprite `{sprite}` is not indexed. Provide an existing GFX sprite or approve/register a new GUI asset."
            )),
        };
    }
    if value.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_')
        && (2..=12).contains(&value.len())
    {
        return resolve_gui_request_tag(value, index);
    }
    let wrapped = format!("【{value}】");
    if let Ok(compiled) = compile_author_localisation_placeholders_with_index(&wrapped, index) {
        if compiled != wrapped {
            return GuiRequestResourceResolution {
                kind: "localisation_placeholder".to_string(),
                query: value.to_string(),
                status: "resolved".to_string(),
                evidence: vec![format!("compiled_placeholder:{compiled}")],
                question: None,
            };
        }
    }
    if value.contains("国旗") || value.contains("旗子") || value.contains("领导人") {
        let name = value
            .replace("国旗", "")
            .replace("旗子", "")
            .replace("领导人", "")
            .trim()
            .to_string();
        if let Some(tags) = index.country_name_tags.get(&name) {
            if tags.len() == 1 {
                let tag = tags.iter().next().cloned().unwrap_or_default();
                return GuiRequestResourceResolution {
                    kind: "country_or_cosmetic_tag".to_string(),
                    query: value.to_string(),
                    status: "resolved".to_string(),
                    evidence: vec![format!("country_name:{name}->tag:{tag}")],
                    question: None,
                };
            }
            if !tags.is_empty() {
                return GuiRequestResourceResolution {
                    kind: "country_or_cosmetic_tag".to_string(),
                    query: value.to_string(),
                    status: "blocking".to_string(),
                    evidence: tags.iter().map(|tag| format!("candidate_tag:{tag}")).collect(),
                    question: Some(format!(
                        "Placeholder `{value}` matches multiple tags; choose the exact country/cosmetic tag."
                    )),
                };
            }
        }
    }
    if gui_placeholder_requires_evidence(value) {
        GuiRequestResourceResolution {
            kind: "placeholder".to_string(),
            query: value.to_string(),
            status: "blocking".to_string(),
            evidence: Vec::new(),
            question: Some(gui_placeholder_question(value)),
        }
    } else {
        GuiRequestResourceResolution {
            kind: "placeholder".to_string(),
            query: value.to_string(),
            status: "blocking".to_string(),
            evidence: Vec::new(),
            question: Some(gui_unknown_author_placeholder_question(value)),
        }
    }
}

pub(super) fn gui_unknown_author_placeholder_question(value: &str) -> String {
    format!(
        "Author localisation placeholder `【{value}】` is not resolved by the local index. Provide an exact scripted localisation token, country/cosmetic tag alias evidence, icon sprite, or remove the brackets before final GUI generation."
    )
}

pub fn resolve_gui_request_widget_sprite(
    request: &str,
    index: &GameIndex,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
    asset_questions: &mut Vec<String>,
    asset_todo: &mut Vec<GuiRequestAssetTodo>,
    resource_resolution: &mut Vec<GuiRequestResourceResolution>,
) -> Option<String> {
    let sprite = extract_gui_request_widget_sprite_symbols(request)
        .into_iter()
        .next()?;
    let resolution = resolve_gui_request_sprite_symbol(&sprite, index);
    if resolution.status == "resolved" {
        resource_resolution.push(resolution);
        Some(sprite)
    } else {
        blockers.push(format!("unresolved_gui_widget_sprite:{sprite}"));
        if let Some(question) = resolution.question.clone() {
            questions.push(question);
        }
        push_capped_unique(
            asset_questions,
            format!(
                "Provide indexed GUI button sprite `{sprite}` or authorize a new transparent GUI asset before rerun."
            ),
            32,
        );
        asset_todo.push(gui_request_missing_sprite_asset_todo(&sprite));
        resource_resolution.push(resolution);
        None
    }
}

pub fn resolve_gui_request_icon_widget_sprite(
    request: &str,
    index: &GameIndex,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
    asset_questions: &mut Vec<String>,
    asset_todo: &mut Vec<GuiRequestAssetTodo>,
    resource_resolution: &mut Vec<GuiRequestResourceResolution>,
) -> Option<String> {
    let sprite = extract_gui_request_icon_widget_sprite_symbols(request)
        .into_iter()
        .next()?;
    let resolution = resolve_gui_request_sprite_symbol(&sprite, index);
    if resolution.status == "resolved" {
        resource_resolution.push(resolution);
        Some(sprite)
    } else {
        blockers.push(format!("unresolved_gui_widget_sprite:{sprite}"));
        if let Some(question) = resolution.question.clone() {
            questions.push(question);
        }
        push_capped_unique(
            asset_questions,
            format!(
                "Provide indexed GUI icon sprite `{sprite}` or authorize a new transparent GUI asset before rerun."
            ),
            32,
        );
        asset_todo.push(gui_request_missing_sprite_asset_todo(&sprite));
        resource_resolution.push(resolution);
        None
    }
}

#[derive(Clone, Debug)]
pub struct GuiRequestGeneratedWidget {
    pub id: String,
    pub widget_type: String,
    pub localisation: String,
    pub sprite: Option<String>,
    pub click_effect: Option<String>,
    pub call_scripted_effect: Option<String>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub rows: Option<i32>,
    pub columns: Option<i32>,
    pub placeholder: Option<String>,
}

impl GuiRequestGeneratedWidget {
    pub fn new(id: String, widget_type: &str, localisation: String) -> Self {
        Self {
            id,
            widget_type: widget_type.to_string(),
            localisation,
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
        }
    }

    pub fn to_intent_yaml(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("  - id: {}\n", self.id));
        out.push_str(&format!("    type: {}\n", self.widget_type));
        out.push_str(&format!("    localisation: {}\n", self.localisation));
        if let Some(sprite) = self.sprite.as_deref() {
            out.push_str(&format!("    sprite: {sprite}\n"));
        }
        if let Some(click_effect) = self.click_effect.as_deref() {
            out.push_str(&format!("    click_effect: {click_effect}\n"));
        }
        if let Some(action_call) = self.call_scripted_effect.as_deref() {
            out.push_str(&format!("    call_scripted_effect: {action_call}\n"));
        }
        if let Some(value) = self.x {
            out.push_str(&format!("    x: {value}\n"));
        }
        if let Some(value) = self.y {
            out.push_str(&format!("    y: {value}\n"));
        }
        if let Some(value) = self.width {
            out.push_str(&format!("    width: {value}\n"));
        }
        if let Some(value) = self.height {
            out.push_str(&format!("    height: {value}\n"));
        }
        if let Some(value) = self.rows {
            out.push_str(&format!("    rows: {value}\n"));
        }
        if let Some(value) = self.columns {
            out.push_str(&format!("    columns: {value}\n"));
        }
        if let Some(value) = self.placeholder.as_deref() {
            out.push_str(&format!("    placeholder: {value}\n"));
        }
        out
    }
}

pub fn enforce_gui_request_component_template_plan(
    plan: &GuiRequestComponentTemplatePlan,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
    resource_resolution: &mut Vec<GuiRequestResourceResolution>,
) {
    if plan.requested.is_empty() {
        return;
    }
    for component in &plan.selected {
        resource_resolution.push(GuiRequestResourceResolution {
            kind: "gui_component_template".to_string(),
            query: component.clone(),
            status: "resolved".to_string(),
            evidence: vec![format!("parent_style_component_template:{component}")],
            question: None,
        });
    }
    for component in &plan.missing {
        blockers.push(format!("missing_parent_gui_component_template:{component}"));
        let question = format!(
            "Parent mod style has no `{component}` component template. Provide a parent-mod GUI sample with this component, remove that requested GUI feature, or choose a different indexed style source before final GUI generation."
        );
        questions.push(question.clone());
        resource_resolution.push(GuiRequestResourceResolution {
            kind: "gui_component_template".to_string(),
            query: component.clone(),
            status: "blocking".to_string(),
            evidence: plan
                .available
                .iter()
                .take(16)
                .map(|candidate| format!("available_component_template:{candidate}"))
                .collect(),
            question: Some(question),
        });
    }
}

pub fn gui_request_component_template_plan(
    request: &str,
    style_tokens: &GuiStyleTemplateTokens,
    wants_listbox: bool,
    wants_detail_panel: bool,
    wants_pagination: bool,
    wants_editbox: bool,
    wants_progressbar: bool,
) -> GuiRequestComponentTemplatePlan {
    let mut requested = Vec::new();
    if wants_listbox && wants_detail_panel {
        push_capped_unique(&mut requested, "component:list_detail".to_string(), 16);
    }
    if wants_listbox && wants_detail_panel {
        push_capped_unique(
            &mut requested,
            "component:list_detail_scroll".to_string(),
            16,
        );
    }
    if wants_pagination {
        push_capped_unique(
            &mut requested,
            "component:pagination_buttons".to_string(),
            16,
        );
    }
    if wants_editbox && wants_listbox {
        push_capped_unique(&mut requested, "component:filter_list".to_string(), 16);
    }
    if wants_progressbar && gui_request_mentions_button(request) {
        push_capped_unique(&mut requested, "component:progress_action".to_string(), 16);
    }
    let available = style_tokens
        .component_templates
        .iter()
        .take(40)
        .cloned()
        .collect::<Vec<_>>();
    let mut selected = requested
        .iter()
        .filter(|component| available.iter().any(|candidate| candidate == *component))
        .cloned()
        .collect::<Vec<_>>();
    selected.sort();
    selected.dedup();
    let mut missing = requested
        .iter()
        .filter(|component| !available.iter().any(|candidate| candidate == *component))
        .cloned()
        .collect::<Vec<_>>();
    missing.sort();
    missing.dedup();
    let status = if requested.is_empty() {
        "not_requested"
    } else if missing.is_empty() {
        "selected_parent_component_templates"
    } else if selected.is_empty() {
        "requested_components_missing_parent_style"
    } else {
        "partial_parent_component_templates"
    }
    .to_string();
    GuiRequestComponentTemplatePlan {
        selected,
        available,
        requested,
        missing,
        status,
    }
}

pub(super) fn gui_request_mentions_button(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    ["按钮", "button", "click", "点击"].iter().any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn gui_request_generated_widgets(
    prefix: &str,
    button_id: &str,
    button_label: &str,
    button_sprite: Option<&str>,
    text_widget_label: Option<&str>,
    icon_widget_sprite: Option<&str>,
    progressbar_label: Option<&str>,
    checkbox_label: Option<&str>,
    listbox_label: Option<&str>,
    detail_panel_label: Option<&str>,
    pagination_requested: bool,
    scrollbar_label: Option<&str>,
    editbox_label: Option<&str>,
    gridbox_label: Option<&str>,
    dropdown_label: Option<&str>,
    overlapping_label: Option<&str>,
    component_plan: &GuiRequestComponentTemplatePlan,
    click_effect: &str,
    action_call: Option<&str>,
) -> Vec<GuiRequestGeneratedWidget> {
    let mut widgets = Vec::new();
    let use_list_detail_template = component_plan
        .selected
        .iter()
        .any(|item| item == "component:list_detail" || item == "component:list_detail_scroll");
    let use_pagination_template = component_plan
        .selected
        .iter()
        .any(|item| item == "component:pagination_buttons");
    let use_filter_list_template = component_plan
        .selected
        .iter()
        .any(|item| item == "component:filter_list");
    if let Some(label) = text_widget_label {
        widgets.push(GuiRequestGeneratedWidget::new(
            format!("{}_info_text", prefix),
            "text",
            label.to_string(),
        ));
    }
    if let Some(sprite) = icon_widget_sprite {
        let mut widget =
            GuiRequestGeneratedWidget::new(format!("{}_icon", prefix), "icon", "图标".to_string());
        widget.sprite = Some(sprite.to_string());
        widgets.push(widget);
    }
    if let Some(label) = progressbar_label {
        widgets.push(GuiRequestGeneratedWidget::new(
            format!("{}_progress", prefix),
            "progressbar",
            label.to_string(),
        ));
    }
    if let Some(label) = checkbox_label {
        widgets.push(GuiRequestGeneratedWidget::new(
            format!("{}_checkbox", prefix),
            "checkbox",
            label.to_string(),
        ));
    }
    if let Some(label) = listbox_label {
        let mut widget = GuiRequestGeneratedWidget::new(
            format!("{}_listbox", prefix),
            "listbox",
            label.to_string(),
        );
        if use_list_detail_template || detail_panel_label.is_some() || pagination_requested {
            widget.x = Some(40);
            widget.y = Some(90);
        }
        widget.width = Some(260);
        widget.height = Some(220);
        widget.rows = Some(8);
        widgets.push(widget);
    }
    let auto_scrollbar_label = if listbox_label.is_some()
        && (use_list_detail_template || detail_panel_label.is_some() || pagination_requested)
        && scrollbar_label.is_none()
    {
        Some("列表滚动".to_string())
    } else {
        None
    };
    if let Some(label) = scrollbar_label.or(auto_scrollbar_label.as_deref()) {
        let mut widget = GuiRequestGeneratedWidget::new(
            format!("{}_scrollbar", prefix),
            "scrollbar",
            label.to_string(),
        );
        widget.x = Some(310);
        if use_list_detail_template || detail_panel_label.is_some() || pagination_requested {
            widget.y = Some(90);
        }
        widget.width = Some(18);
        widget.height = Some(220);
        widgets.push(widget);
    }
    if let Some(label) = detail_panel_label {
        let mut widget = GuiRequestGeneratedWidget::new(
            format!("{}_detail_text", prefix),
            "text",
            label.to_string(),
        );
        if use_list_detail_template {
            widget.x = Some(350);
            widget.y = Some(90);
            widget.width = Some(220);
            widget.height = Some(220);
        } else {
            widget.x = Some(350);
            widget.y = Some(90);
            widget.width = Some(180);
            widget.height = Some(220);
        }
        widgets.push(widget);
    }
    if pagination_requested {
        let mut previous = GuiRequestGeneratedWidget::new(
            format!("{}_prev_page_button", prefix),
            "button",
            "上一页".to_string(),
        );
        previous.x = Some(40);
        previous.y = Some(if use_pagination_template { 330 } else { 325 });
        previous.width = Some(100);
        previous.height = Some(34);
        previous.click_effect = Some(format!("prev_{prefix}_page"));
        widgets.push(previous);
        let mut next = GuiRequestGeneratedWidget::new(
            format!("{}_next_page_button", prefix),
            "button",
            "下一页".to_string(),
        );
        next.x = Some(155);
        next.y = Some(if use_pagination_template { 330 } else { 325 });
        next.width = Some(100);
        next.height = Some(34);
        next.click_effect = Some(format!("next_{prefix}_page"));
        widgets.push(next);
    }
    if let Some(label) = editbox_label {
        let mut widget = GuiRequestGeneratedWidget::new(
            format!("{}_editbox", prefix),
            "editbox",
            label.to_string(),
        );
        if use_filter_list_template {
            widget.x = Some(40);
            widget.y = Some(60);
            widget.width = Some(260);
            widget.height = Some(28);
        }
        widget.placeholder = Some(label.to_string());
        widgets.push(widget);
    }
    if let Some(label) = gridbox_label {
        let mut widget = GuiRequestGeneratedWidget::new(
            format!("{}_gridbox", prefix),
            "gridbox",
            label.to_string(),
        );
        widget.rows = Some(3);
        widget.columns = Some(3);
        widgets.push(widget);
    }
    if let Some(label) = dropdown_label {
        widgets.push(GuiRequestGeneratedWidget::new(
            format!("{}_dropdown", prefix),
            "dropdown",
            label.to_string(),
        ));
    }
    if let Some(label) = overlapping_label {
        widgets.push(GuiRequestGeneratedWidget::new(
            format!("{}_overlapping", prefix),
            "overlapping",
            label.to_string(),
        ));
    }
    let mut button =
        GuiRequestGeneratedWidget::new(button_id.to_string(), "button", button_label.to_string());
    button.sprite = button_sprite.map(str::to_string);
    button.click_effect = Some(click_effect.to_string());
    button.call_scripted_effect = action_call.map(str::to_string);
    widgets.push(button);
    widgets
}

pub(super) fn gui_request_missing_sprite_asset_todo(sprite: &str) -> GuiRequestAssetTodo {
    let slug = sanitize_file_stem(
        sprite
            .strip_prefix("GFX_")
            .unwrap_or(sprite)
            .trim_matches(['`', '"', '\'']),
    );
    GuiRequestAssetTodo {
        sprite: sprite.to_string(),
        suggested_texturefile: format!("gfx/interface/gui/{slug}.dds"),
        suggested_gfx_file: "interface/generated_gui_assets.gfx".to_string(),
        dimensions: "match parent-mod button/icon sample; common button baseline 123x34, icon baseline 32x32 or 64x64".to_string(),
        transparent_background: true,
        required_action: "ask user whether this asset already exists; if new, create/approve the image, register spriteTypes, then rerun gui-request-workflow and apply-gui-intent --final-check".to_string(),
    }
}

pub(super) fn extract_gui_request_widget_sprite_symbols(request: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in request.lines() {
        let lower = line.to_ascii_lowercase();
        let explicit_widget_sprite = line.contains("按钮图标")
            || line.contains("按钮皮肤")
            || line.contains("控件图标")
            || line.contains("控件皮肤")
            || lower.contains("button icon")
            || lower.contains("button sprite")
            || lower.contains("widget icon")
            || lower.contains("widget sprite")
            || lower.contains("spritetype");
        if explicit_widget_sprite {
            for sprite in extract_gfx_symbols(line) {
                push_capped_unique(&mut out, sprite, 16);
            }
        }
    }
    out
}

pub(super) fn extract_gui_request_icon_widget_sprite_symbols(request: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in request.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        let explicit_icon_widget = trimmed.contains("显示图标")
            || trimmed.contains("图标控件")
            || trimmed.contains("静态图标")
            || lower.contains("icon widget")
            || lower.contains("static icon")
            || lower.starts_with("icon:")
            || lower.starts_with("icon：")
            || trimmed.starts_with("图标:")
            || trimmed.starts_with("图标：");
        let button_icon = trimmed.contains("按钮图标")
            || lower.contains("button icon")
            || lower.contains("button sprite");
        if explicit_icon_widget && !button_icon {
            for sprite in extract_gfx_symbols(trimmed) {
                push_capped_unique(&mut out, sprite, 16);
            }
        }
    }
    out
}

pub fn extract_gui_request_text_widget_label(request: &str) -> Option<String> {
    for marker in [
        "显示文本",
        "状态文本",
        "说明文本",
        "界面文本",
        "text widget",
        "static text",
    ] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    None
}

pub(super) fn extract_gui_request_named_text_after(request: &str, marker: &str) -> Option<String> {
    for line in request.lines() {
        let Some(pos) = line.find(marker) else {
            continue;
        };
        let rest = &line[pos + marker.len()..];
        let rest = rest.trim_start_matches([':', '：', '=', ' ', '\t']);
        let value = rest
            .split(['\n', '\r'])
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches(['"', '\'', '`']);
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

pub(super) fn resolve_gui_request_sprite_symbol(
    sprite: &str,
    index: &GameIndex,
) -> GuiRequestResourceResolution {
    if index.sprites.contains(sprite) {
        GuiRequestResourceResolution {
            kind: "widget_sprite".to_string(),
            query: sprite.to_string(),
            status: "resolved".to_string(),
            evidence: vec![format!("indexed_sprite:{sprite}")],
            question: None,
        }
    } else {
        GuiRequestResourceResolution {
            kind: "widget_sprite".to_string(),
            query: sprite.to_string(),
            status: "blocking".to_string(),
            evidence: nearest_string_candidates(sprite, index.sprites.iter().map(String::as_str), 8)
                .into_iter()
                .map(|candidate| format!("candidate_sprite:{candidate}"))
                .collect(),
            question: Some(format!(
                "Sprite `{sprite}` is not indexed. Provide an existing spriteType from the game, target mod, or style mod, or authorize/register a new GUI asset before writing."
            )),
        }
    }
}

pub fn resolve_gui_request_tag(tag: &str, index: &GameIndex) -> GuiRequestResourceResolution {
    let tag = tag.trim().trim_matches(['`', '"', '\'']);
    if index.country_tags.contains(tag) {
        GuiRequestResourceResolution {
            kind: "country_tag".to_string(),
            query: tag.to_string(),
            status: "resolved".to_string(),
            evidence: vec![format!("indexed_country_tag:{tag}")],
            question: None,
        }
    } else {
        GuiRequestResourceResolution {
            kind: "country_tag".to_string(),
            query: tag.to_string(),
            status: "blocking".to_string(),
            evidence: nearest_string_candidates(tag, index.country_tags.iter().map(String::as_str), 8)
                .into_iter()
                .map(|candidate| format!("candidate_tag:{candidate}"))
                .collect(),
            question: Some(format!(
                "Country/cosmetic tag `{tag}` is not indexed. Provide an existing tag or the exact cosmetic alias evidence."
            )),
        }
    }
}

pub(super) fn extract_gfx_symbol(value: &str) -> Option<String> {
    extract_gfx_symbols(value).into_iter().next()
}

pub(super) fn extract_gfx_symbols(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find("GFX_") {
        let after = &rest[start..];
        let symbol = after
            .chars()
            .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
            .collect::<String>();
        if symbol.len() > "GFX_".len() {
            push_capped_unique(&mut out, symbol, 32);
        }
        rest = &after["GFX_".len()..];
    }
    out
}

pub fn gui_request_contains_raw_gui_code(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    let compact = lower
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    let raw_gui_assignment = [
        "scripted_gui=",
        "containertype=",
        "containerwindowtype=",
        "instanttextboxtype=",
        "buttontype=",
        "guitypes=",
        "quadtexturesprite=",
        "spritetype=",
        "parent_window_token=",
        "context_type=",
    ]
    .iter()
    .any(|needle| compact.contains(needle));
    let fenced_clausewitz_like =
        compact.contains("```") && compact.contains('=') && compact.contains('{');
    raw_gui_assignment || fenced_clausewitz_like
}

#[derive(Clone, Debug)]
pub struct GuiRequestIdentityOverride {
    pub field: &'static str,
    pub value: String,
}

pub fn enforce_gui_request_identity_overrides(
    request: &str,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
    resource_resolution: &mut Vec<GuiRequestResourceResolution>,
) {
    for override_token in explicit_gui_request_identity_overrides(request) {
        let blocker = format!(
            "untrusted_gui_identity_override:{}:{}",
            override_token.field, override_token.value
        );
        blockers.push(blocker);
        questions.push(format!(
            "GUI identity `{}` was supplied as `{}` inside the request. Final scripted_gui/window/state/effect ids must be generated by hoi4skill from --prefix and verified by output audit; remove this identity override or pass a safe --prefix.",
            override_token.field, override_token.value
        ));
        resource_resolution.push(GuiRequestResourceResolution {
            kind: "gui_generated_identity".to_string(),
            query: format!("{}={}", override_token.field, override_token.value),
            status: "blocking".to_string(),
            evidence: vec![
                "trusted_identity_source:--prefix".to_string(),
                format!("rust_writer_generates:{}", override_token.field),
                "blocked_user_or_ai_supplied_generated_identity".to_string(),
            ],
            question: Some(format!(
                "Should `{}` be used only as --prefix after sanitization, or should the CLI generate a fresh identity from the request?",
                override_token.value
            )),
        });
    }
}

pub(super) fn explicit_gui_request_identity_overrides(
    request: &str,
) -> Vec<GuiRequestIdentityOverride> {
    let specs: &[(&str, &[&str])] = &[
        (
            "scripted_gui_id",
            &[
                "scripted_gui_id",
                "scripted gui id",
                "scripted_gui",
                "scripted gui",
                "脚本GUI",
                "脚本gui",
            ],
        ),
        (
            "window_name",
            &["window_name", "window name", "窗口名", "窗口名称"],
        ),
        (
            "open_flag",
            &["open_flag", "open flag", "打开flag", "打开标记"],
        ),
        (
            "close_button",
            &["close_button", "close button", "关闭按钮id", "关闭按钮ID"],
        ),
        (
            "open_effect",
            &["open_effect", "open effect", "打开效果id", "打开效果ID"],
        ),
        (
            "close_effect",
            &["close_effect", "close effect", "关闭效果id", "关闭效果ID"],
        ),
    ];
    let mut out = Vec::new();
    for (field, markers) in specs {
        if let Some(value) = extract_gui_request_named_token(request, markers) {
            if gui_request_identity_override_value_relevant(&value) {
                push_gui_request_identity_override(&mut out, field, value);
            }
        }
    }
    out
}

pub(super) fn gui_request_identity_override_value_relevant(value: &str) -> bool {
    !value.trim().is_empty()
        && value != "hoi4skill"
        && value != "gui_intent"
        && gui_request_token_looks_identifier(value)
}

pub(super) fn push_gui_request_identity_override(
    out: &mut Vec<GuiRequestIdentityOverride>,
    field: &'static str,
    value: String,
) {
    if !out
        .iter()
        .any(|item| item.field == field && item.value == value)
    {
        out.push(GuiRequestIdentityOverride { field, value });
    }
}

pub fn unsupported_gui_action_requests(request: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in request
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let lower = line.to_ascii_lowercase();
        let explicit_action = line.contains("按钮效果")
            || line.contains("点击效果")
            || line.contains("点击后")
            || line.contains("点击时")
            || line.contains("点击调用")
            || line.contains("按钮点击")
            || line.contains("点击按钮")
            || lower.contains("button effect")
            || lower.contains("click effect")
            || lower.contains("on click")
            || lower.contains("onclick")
            || lower.contains("on_click");
        if explicit_action {
            push_capped_unique(&mut out, line.to_string(), 16);
        }
    }
    out
}

pub fn resolve_gui_request_action_call(
    request: &str,
    index: &GameIndex,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
    resource_resolution: &mut Vec<GuiRequestResourceResolution>,
) -> Option<String> {
    let mut resolved = None;
    for action in unsupported_gui_action_requests(request) {
        if let Some(effect) = extract_gui_action_scripted_effect_call(&action) {
            let resolution = resolve_gui_action_scripted_effect(&effect, index, &action);
            if resolution.status == "resolved" {
                if resolved.is_none() {
                    resolved = Some(effect);
                } else {
                    blockers.push("multiple_gui_action_scripted_effect_calls".to_string());
                    questions.push(
                        "Only one GUI button scripted_effect call is supported in this workflow; split multiple buttons/actions into separate GUI intent cards."
                            .to_string(),
                    );
                }
            } else {
                blockers.push(format!("unknown_gui_action_scripted_effect:{effect}"));
                if let Some(question) = resolution.question.clone() {
                    questions.push(question);
                }
            }
            resource_resolution.push(resolution);
        } else {
            blockers.push(format!(
                "unsupported_gui_action_request:{}",
                sanitize_report_token(&action)
            ));
            questions.push(format!(
                "The request contains GUI action/effect text `{action}`. This workflow currently writes only the safe open/close/refresh GUI shell unless the line names an indexed scripted_effect helper."
            ));
            resource_resolution.push(GuiRequestResourceResolution {
                kind: "gui_action_effect".to_string(),
                query: action,
                status: "blocking".to_string(),
                evidence: vec![
                    "supported_action_shell:open_close_refresh_only".to_string(),
                    "supported_action_call:scripted_effect:<indexed_helper>".to_string(),
                    "required_route:verified_scripted_effect_writer".to_string(),
                ],
                question: Some(
                    "Should this GUI action call an existing scripted_effect, or should a dedicated action writer be added first?".to_string(),
                ),
            });
        }
    }
    resolved
}

pub(super) fn extract_gui_action_scripted_effect_call(line: &str) -> Option<String> {
    extract_gui_request_named_token(
        line,
        &[
            "scripted_effect",
            "scripted effect",
            "scripted-effect",
            "脚本效果",
            "调用效果",
            "调用",
        ],
    )
    .filter(|token| gui_request_token_looks_identifier(token))
}

pub(super) fn resolve_gui_action_scripted_effect(
    effect: &str,
    index: &GameIndex,
    raw: &str,
) -> GuiRequestResourceResolution {
    if index.effects.contains(effect) && !gui_action_call_looks_like_vanilla_effect(effect) {
        GuiRequestResourceResolution {
            kind: "gui_action_scripted_effect".to_string(),
            query: effect.to_string(),
            status: "resolved".to_string(),
            evidence: vec![
                format!("indexed_scripted_effect:{effect}"),
                format!("source_action:{}", sanitize_report_token(raw)),
            ],
            question: None,
        }
    } else {
        let mut evidence =
            nearest_string_candidates(effect, index.effects.iter().map(String::as_str), 8)
                .into_iter()
                .map(|candidate| format!("candidate_scripted_effect:{candidate}"))
                .collect::<Vec<_>>();
        if gui_action_call_looks_like_vanilla_effect(effect) {
            evidence.push("rejected_probable_vanilla_effect_name".to_string());
        }
        GuiRequestResourceResolution {
            kind: "gui_action_scripted_effect".to_string(),
            query: effect.to_string(),
            status: "blocking".to_string(),
            evidence,
            question: Some(format!(
                "Scripted effect `{effect}` is not an indexed reusable scripted_effect helper. Provide an existing helper from common/scripted_effects or add a dedicated action writer."
            )),
        }
    }
}

pub(super) fn gui_request_token_looks_identifier(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= 96
        && token
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
}

pub(super) fn gui_action_call_looks_like_vanilla_effect(effect: &str) -> bool {
    [
        "add_",
        "set_",
        "clr_",
        "remove_",
        "create_",
        "load_",
        "transfer_",
        "annex_",
        "puppet_",
    ]
    .iter()
    .any(|prefix| effect.starts_with(prefix))
}

pub(super) fn sanitize_report_token(value: &str) -> String {
    let compact = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = compact
        .chars()
        .map(|ch| {
            if ch == '\n' || ch == '\r' || ch == '\t' {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>();
    if out.chars().count() > 80 {
        out = out.chars().take(80).collect::<String>();
    }
    out
}

#[derive(Clone, Debug)]
pub struct UnsupportedGuiControlRequest {
    pub control_type: String,
    pub evidence: String,
}

pub fn unsupported_gui_request_controls(request: &str) -> Vec<UnsupportedGuiControlRequest> {
    let lower = request.to_ascii_lowercase();
    let specs: &[(&str, &[&str])] = &[("slider", &["滑条", "滑块", "slider"])];
    let mut out = Vec::new();
    for (control_type, needles) in specs {
        for needle in *needles {
            let found = if needle.is_ascii() {
                lower.contains(&needle.to_ascii_lowercase())
            } else {
                request.contains(needle)
            };
            if found {
                if !out
                    .iter()
                    .any(|item: &UnsupportedGuiControlRequest| item.control_type == *control_type)
                {
                    out.push(UnsupportedGuiControlRequest {
                        control_type: (*control_type).to_string(),
                        evidence: (*needle).to_string(),
                    });
                }
                break;
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub struct SupportedEvidenceGuiControl {
    pub intent_type: &'static str,
    pub clausewitz_type: &'static str,
    pub evidence: &'static str,
}

pub fn gui_request_supported_evidence_controls(request: &str) -> Vec<SupportedEvidenceGuiControl> {
    let mut out = Vec::new();
    if gui_request_mentions_progressbar(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "progressbar",
            clausewitz_type: "progressbarType",
            evidence: "progressbar",
        });
    }
    if gui_request_mentions_checkbox(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "checkbox",
            clausewitz_type: "checkboxType",
            evidence: "checkbox",
        });
    }
    if gui_request_mentions_listbox(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "listbox",
            clausewitz_type: "listboxType",
            evidence: "listbox",
        });
    }
    if gui_request_mentions_scrollbar(request)
        || (gui_request_mentions_listbox(request)
            && (gui_request_mentions_detail_panel(request)
                || gui_request_mentions_pagination(request)))
    {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "scrollbar",
            clausewitz_type: "scrollbarType",
            evidence: "scrollbar",
        });
    }
    if gui_request_mentions_editbox(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "editbox",
            clausewitz_type: "editBoxType",
            evidence: "editbox",
        });
    }
    if gui_request_mentions_gridbox(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "gridbox",
            clausewitz_type: "gridBoxType",
            evidence: "gridbox",
        });
    }
    if gui_request_mentions_dropdown(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "dropdown",
            clausewitz_type: "dropDownBoxType",
            evidence: "dropdown",
        });
    }
    if gui_request_mentions_overlapping(request) {
        out.push(SupportedEvidenceGuiControl {
            intent_type: "overlapping",
            clausewitz_type: "overlappingElementsBoxType",
            evidence: "overlapping",
        });
    }
    out
}

pub fn gui_unsupported_control_clausewitz_type(control_type: &str) -> &'static str {
    match control_type {
        "slider" => "sliderType",
        _ => "unknownClausewitzGuiControlType",
    }
}

pub fn gui_request_mentions_progressbar(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "进度条",
        "进度槽",
        "进度栏",
        "progressbar",
        "progress bar",
        "progress_bar",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn extract_gui_request_progressbar_label(request: &str) -> Option<String> {
    for marker in ["进度条", "进度槽", "进度栏", "progressbar", "progress bar"] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("工业") {
        Some("工业进度".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_checkbox(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    ["复选框", "勾选框", "checkbox", "check box"]
        .iter()
        .any(|needle| {
            if needle.is_ascii() {
                lower.contains(&needle.to_ascii_lowercase())
            } else {
                request.contains(needle)
            }
        })
}

pub fn extract_gui_request_checkbox_label(request: &str) -> Option<String> {
    for marker in ["复选框", "勾选框", "checkbox", "check box"] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("启用") {
        Some("启用".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_listbox(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    ["列表框", "列表", "listbox", "list box"]
        .iter()
        .any(|needle| {
            if needle.is_ascii() {
                lower.contains(&needle.to_ascii_lowercase())
            } else {
                request.contains(needle)
            }
        })
}

pub fn extract_gui_request_listbox_label(request: &str) -> Option<String> {
    for marker in ["列表框", "列表", "listbox", "list box"] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("项目") {
        Some("项目列表".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_detail_panel(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "详情面板",
        "详情",
        "右侧详情",
        "详细信息",
        "detail panel",
        "details panel",
        "detail view",
        "right detail",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn extract_gui_request_detail_panel_label(request: &str) -> Option<String> {
    for marker in [
        "详情面板",
        "右侧详情",
        "详细信息",
        "详情",
        "detail panel",
        "details panel",
        "detail view",
        "right detail",
    ] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    None
}

pub fn gui_request_mentions_pagination(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "分页",
        "上一页",
        "下一页",
        "翻页",
        "page controls",
        "pagination",
        "previous page",
        "next page",
        "prev page",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn gui_request_mentions_scrollbar(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    ["滚动条", "滚动栏", "scrollbar", "scroll bar"]
        .iter()
        .any(|needle| {
            if needle.is_ascii() {
                lower.contains(&needle.to_ascii_lowercase())
            } else {
                request.contains(needle)
            }
        })
}

pub fn extract_gui_request_scrollbar_label(request: &str) -> Option<String> {
    for marker in ["滚动条", "滚动栏", "scrollbar", "scroll bar"] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("滚动") {
        Some("滚动条".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_editbox(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "输入框",
        "文本框",
        "编辑框",
        "editbox",
        "edit box",
        "textbox",
        "text box",
        "input box",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn extract_gui_request_editbox_label(request: &str) -> Option<String> {
    for marker in [
        "输入框",
        "文本框",
        "编辑框",
        "editbox",
        "edit box",
        "textbox",
        "text box",
        "input box",
    ] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("输入") {
        Some("输入".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_gridbox(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    ["网格", "格子", "gridbox", "grid box", "grid"]
        .iter()
        .any(|needle| {
            if needle.is_ascii() {
                lower.contains(&needle.to_ascii_lowercase())
            } else {
                request.contains(needle)
            }
        })
}

pub fn extract_gui_request_gridbox_label(request: &str) -> Option<String> {
    for marker in ["网格", "格子", "gridbox", "grid box", "grid"] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("项目") {
        Some("项目网格".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_dropdown(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "下拉框",
        "下拉菜单",
        "下拉选择",
        "dropdown",
        "drop down",
        "combo box",
        "combobox",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn extract_gui_request_dropdown_label(request: &str) -> Option<String> {
    for marker in [
        "下拉框",
        "下拉菜单",
        "下拉选择",
        "dropdown",
        "drop down",
        "combo box",
        "combobox",
    ] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("选择") {
        Some("选择".to_string())
    } else {
        None
    }
}

pub fn gui_request_mentions_overlapping(request: &str) -> bool {
    let lower = request.to_ascii_lowercase();
    [
        "重叠元素",
        "重叠容器",
        "层叠元素",
        "层叠容器",
        "overlappingelementsbox",
        "overlapping elements box",
        "overlap box",
        "overlapping box",
    ]
    .iter()
    .any(|needle| {
        if needle.is_ascii() {
            lower.contains(&needle.to_ascii_lowercase())
        } else {
            request.contains(needle)
        }
    })
}

pub fn extract_gui_request_overlapping_label(request: &str) -> Option<String> {
    for marker in [
        "重叠元素",
        "重叠容器",
        "层叠元素",
        "层叠容器",
        "overlappingelementsbox",
        "overlapping elements box",
        "overlap box",
        "overlapping box",
    ] {
        if let Some(value) = extract_gui_request_named_text_after(request, marker) {
            return Some(value);
        }
    }
    if request.contains("层") || request.contains("重叠") {
        Some("重叠元素".to_string())
    } else {
        None
    }
}

pub fn extract_gui_request_tag_refs(request: &str) -> Vec<String> {
    let mut out = Vec::new();
    for marker in [
        "tag:",
        "tag：",
        "tag =",
        "TAG:",
        "TAG：",
        "TAG =",
        "目标:",
        "目标：",
        "国家:",
        "国家：",
        "国家/势力:",
        "国家/势力：",
        "country:",
        "country：",
        "country =",
        "Country:",
        "Country：",
        "Country =",
        "target:",
        "target：",
        "target =",
        "Target:",
        "Target：",
        "Target =",
    ] {
        let mut rest = request;
        while let Some(idx) = rest.find(marker) {
            let after = &rest[idx + marker.len()..];
            let tag = after
                .trim_start()
                .trim_start_matches(['`', '"', '\''])
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_')
                .collect::<String>();
            if gui_request_token_looks_country_tag(&tag) {
                push_capped_unique(&mut out, tag, 32);
            }
            rest = after;
        }
    }
    out
}

pub(super) fn gui_request_token_looks_country_tag(token: &str) -> bool {
    (2..=12).contains(&token.len())
        && token
            .chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_')
        && token.chars().any(|ch| ch.is_ascii_uppercase())
}

pub fn extract_gui_request_named_token(request: &str, markers: &[&str]) -> Option<String> {
    for marker in markers {
        if let Some(token) = extract_gui_request_named_token_after(request, marker) {
            return Some(token);
        }
        let lower_request = request.to_ascii_lowercase();
        let lower_marker = marker.to_ascii_lowercase();
        if lower_marker != *marker {
            if let Some(idx) = lower_request.find(&lower_marker) {
                if let Some(after) = request.get(idx + marker.len()..) {
                    if let Some(token) = extract_gui_request_token_from_rest(after) {
                        return Some(token);
                    }
                }
            }
        }
    }
    None
}

pub(super) fn extract_gui_request_named_token_after(request: &str, marker: &str) -> Option<String> {
    let idx = request.find(marker)?;
    let after = request.get(idx + marker.len()..)?;
    extract_gui_request_token_from_rest(after)
}

pub(super) fn extract_gui_request_token_from_rest(rest: &str) -> Option<String> {
    let trimmed = rest.trim_start();
    let trimmed = trimmed
        .trim_start_matches([':', '：', '=', '-', '>', '到', '为'])
        .trim_start();
    let trimmed = trimmed.trim_start_matches(['`', '"', '\'']);
    let token = trimmed
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || matches!(*ch, '_' | '-' | '.'))
        .collect::<String>();
    (!token.is_empty()).then_some(token)
}

pub(super) fn nearest_string_candidates<'a>(
    query: &str,
    values: impl Iterator<Item = &'a str>,
    limit: usize,
) -> Vec<String> {
    let query_lower = query.to_ascii_lowercase();
    let mut out = Vec::new();
    for value in values {
        let lower = value.to_ascii_lowercase();
        if lower.contains(&query_lower) || query_lower.contains(&lower) {
            push_capped_unique(&mut out, value.to_string(), limit);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub fn nearest_or_first_string_candidates<'a>(
    query: &str,
    values: impl Iterator<Item = &'a str>,
    limit: usize,
) -> Vec<String> {
    let values = values.map(str::to_string).collect::<Vec<_>>();
    let nearest = nearest_string_candidates(query, values.iter().map(String::as_str), limit);
    if nearest.is_empty() {
        values.into_iter().take(limit).collect()
    } else {
        nearest
    }
}

pub fn gui_placeholder_question(value: &str) -> String {
    format!(
        "Resolve placeholder `{value}`: provide an indexed GFX sprite, country/cosmetic tag, scripted localisation token, or approve removing the placeholder before final GUI write."
    )
}

pub fn gui_request_recommended_game_code(
    prefix: &str,
    scripted_gui_id: &str,
    window_name: &str,
    title: &str,
    button_label: &str,
) -> Vec<GuiRequestGameCodeCandidate> {
    vec![
        GuiRequestGameCodeCandidate {
            role: "scripted_gui".to_string(),
            relative_path: format!("common/scripted_guis/{scripted_gui_id}.txt"),
            status: "candidate_only_not_written".to_string(),
            reason: "natural_language_request_requires_user_or_ai_selection".to_string(),
            code: format!(
                "scripted_gui = {{\n\t{scripted_gui_id} = {{\n\t\tcontext_type = player_context\n\t\tparent_window_token = <verified_parent_window_token>\n\t\twindow_name = \"{window_name}\"\n\t\tvisible = {{ has_country_flag = open_{prefix} }}\n\t\teffects = {{\n\t\t\tclose_{prefix}_click = {{ close_{prefix}_gui = yes }}\n\t\t}}\n\t}}\n}}\n"
            ),
        },
        GuiRequestGameCodeCandidate {
            role: "interface_gui".to_string(),
            relative_path: format!("interface/{window_name}.gui"),
            status: "candidate_only_not_written".to_string(),
            reason: "sprite_and_layout_must_pass_final_check".to_string(),
            code: format!(
                "guiTypes = {{\n\tcontainerWindowType = {{\n\t\tname = \"{window_name}\"\n\t\tinstantTextBoxType = {{ name = \"{prefix}_title\" text = \"{prefix}_title\" }}\n\t\tbuttonType = {{ name = \"{prefix}_button\" spriteType = \"<verified_GFX_button_sprite>\" text = \"{prefix}_button_text\" }}\n\t}}\n}}\n"
            ),
        },
        GuiRequestGameCodeCandidate {
            role: "localisation".to_string(),
            relative_path: format!("localisation/simp_chinese/{scripted_gui_id}_l_simp_chinese.yml"),
            status: "candidate_only_not_written".to_string(),
            reason: "visible_text_candidate_for_ai_user_selection".to_string(),
            code: format!(
                "l_simp_chinese:\n {prefix}_title:0 \"{}\"\n {prefix}_button_text:0 \"{}\"\n",
                escape_loc_text(title),
                escape_loc_text(button_label),
            ),
        },
    ]
}

pub fn gui_request_blockers_require_evidence_before_code(blockers: &[String]) -> bool {
    !blockers.is_empty()
}

pub fn gui_request_evidence_required_recommended_game_code(
    blockers: &[String],
) -> Vec<GuiRequestGameCodeCandidate> {
    let evidence_items = blockers.to_vec();
    let evidence_text = if evidence_items.is_empty() {
        "missing GUI evidence".to_string()
    } else {
        evidence_items.join(", ")
    };
    let mut candidates = vec![GuiRequestGameCodeCandidate {
        role: "gui_evidence_required".to_string(),
        relative_path: ".hoi4skill/gui_evidence_required.md".to_string(),
        status: "blocked_no_clausewitz_candidate".to_string(),
        reason: "missing_or_unsupported_gui_evidence_blocks_final_code_candidates".to_string(),
        code: format!(
            "No final Clausewitz GUI code is recommended while these blockers are unresolved: `{evidence_text}`. Resolve the listed icons, tags, placeholders, raw GUI snippets, or unsupported controls through indexed evidence or an explicit user choice, then rerun gui-request-workflow. Do not convert this request to a generic buttonType fallback."
        ),
    }];
    for sprite in unresolved_gui_widget_sprites_from_blockers(blockers) {
        let todo = gui_request_missing_sprite_asset_todo(&sprite);
        candidates.push(GuiRequestGameCodeCandidate {
            role: "gui_asset_registration_candidate".to_string(),
            relative_path: todo.suggested_gfx_file.clone(),
            status: "candidate_only_not_written".to_string(),
            reason: "new_gui_asset_requires_user_authorization_and_image_file".to_string(),
            code: format!(
                "spriteTypes = {{\n\tspriteType = {{\n\t\tname = \"{}\"\n\t\ttexturefile = \"{}\"\n\t}}\n}}\n# Required before use: create/approve the transparent image asset, verify dimensions, then rerun strict-code-index and GUI output audit.\n",
                todo.sprite,
                todo.suggested_texturefile,
            ),
        });
    }
    for category in unknown_decision_category_mounts_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "decision_category_mount_candidate".to_string(),
            relative_path: "common/decisions/categories/<user_selected_category>.txt".to_string(),
            status: "candidate_only_not_written".to_string(),
            reason: "decision_attached_gui_requires_indexed_decision_category".to_string(),
            code: format!(
                "# Candidate only for unresolved decision category `{category}`.\n# Prefer choosing an existing indexed decision category from resource_resolution candidates.\n# If the user explicitly approves creating one, rerun the feature/decision writer so the category is indexed before gui-request-workflow writes the GUI.\n<approved_decision_category> = {{\n\ticon = GFX_decision_category_generic_political_reform\n}}\n"
            ),
        });
    }
    for gui_kind in unknown_gui_kinds_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "gui_kind_candidate".to_string(),
            relative_path: ".hoi4skill/gui_kind_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "unknown_gui_kind_requires_supported_writer".to_string(),
            code: format!(
                "No final GUI code is recommended for unsupported gui_kind `{gui_kind}`. Choose one supported writer kind: standalone, topbar_mount, decision_attached, or map_window; then rerun gui-request-workflow so Rust writers assemble the final files."
            ),
        });
    }
    for tag in unresolved_country_or_cosmetic_tags_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "country_or_cosmetic_tag_candidate".to_string(),
            relative_path: ".hoi4skill/gui_tag_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "country_or_cosmetic_tag_requires_indexed_evidence_or_user_choice".to_string(),
            code: format!(
                "No final tag-scoped GUI code is recommended for `{tag}`. Choose an indexed country/cosmetic tag from common/country_tags or related_code_context candidates, or ask the user which existing tag the text means. Do not create a new tag or write GUI files until the chosen tag is indexed and strict-code-index passes."
            ),
        });
    }
    for identity in untrusted_gui_identity_overrides_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "gui_identity_evidence_required".to_string(),
            relative_path: ".hoi4skill/gui_identity_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "user_or_ai_supplied_generated_gui_identity_blocks_final_code".to_string(),
            code: format!(
                "No final GUI code is recommended while `{identity}` is present. Generated identities such as scripted_gui_id, window_name, open_flag, and scripted_effect names must be produced by the Rust writer from a safe --prefix and then verified by gui-output-audit. Remove the identity override, or rerun with --prefix <safe_slug>; do not paste the supplied identity into Clausewitz files."
            ),
        });
    }
    for blocker in style_context_missing_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "style_context_evidence_required".to_string(),
            relative_path: ".hoi4skill/gui_style_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "missing_parent_mod_gui_style_pattern_blocks_final_code".to_string(),
            code: format!(
                "No final GUI code is recommended while `{blocker}` is unresolved. Provide a parent/style mod with matching scripted_gui/interface evidence, or run gui-style-template/large-mod-gui-pattern-audit to select an existing supported GUI family before rerun."
            ),
        });
    }
    for mount in missing_mount_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "mount_evidence_required".to_string(),
            relative_path: ".hoi4skill/gui_mount_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "missing_gui_mount_blocks_final_code".to_string(),
            code: format!(
                "No final GUI code is recommended while `{mount}` is unresolved. Provide an indexed decision_category, parent_window_token, or map_window from target/game/style evidence; do not invent a mount point."
            ),
        });
    }
    for parent in unknown_parent_window_tokens_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "parent_window_token_candidate".to_string(),
            relative_path: ".hoi4skill/gui_mount_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "topbar_or_parent_mount_requires_indexed_parent_window_token".to_string(),
            code: format!(
                "No final parent_window_token code is recommended for `{parent}`. Choose an indexed parent_window_token from the parent mod/game style evidence, or provide a parent mod sample containing the desired mounted GUI."
            ),
        });
    }
    for map_window in unknown_map_windows_from_blockers(blockers) {
        candidates.push(GuiRequestGameCodeCandidate {
            role: "map_window_candidate".to_string(),
            relative_path: ".hoi4skill/gui_map_window_evidence_required.md".to_string(),
            status: "blocked_no_clausewitz_candidate".to_string(),
            reason: "map_window_gui_requires_indexed_map_window_evidence".to_string(),
            code: format!(
                "No final map_window GUI code is recommended for `{map_window}`. Provide a parent mod/game GUI sample with the map window token, then rerun gui-request-workflow."
            ),
        });
    }
    candidates
}

pub(super) fn unresolved_gui_widget_sprites_from_blockers(blockers: &[String]) -> Vec<String> {
    blockers
        .iter()
        .filter_map(|blocker| blocker.strip_prefix("unresolved_gui_widget_sprite:"))
        .map(str::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub(super) fn unknown_decision_category_mounts_from_blockers(blockers: &[String]) -> Vec<String> {
    blocker_suffixes(blockers, "unknown_decision_category_mount:")
}

pub(super) fn unknown_gui_kinds_from_blockers(blockers: &[String]) -> Vec<String> {
    blocker_suffixes(blockers, "unknown_gui_kind:")
}

pub(super) fn unresolved_country_or_cosmetic_tags_from_blockers(
    blockers: &[String],
) -> Vec<String> {
    blocker_suffixes(blockers, "unresolved_country_or_cosmetic_tag_reference:")
}

pub(super) fn untrusted_gui_identity_overrides_from_blockers(blockers: &[String]) -> Vec<String> {
    blockers
        .iter()
        .filter(|blocker| blocker.starts_with("untrusted_gui_identity_override:"))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub(super) fn style_context_missing_blockers(blockers: &[String]) -> Vec<String> {
    blockers
        .iter()
        .filter(|blocker| blocker.starts_with("style_context_missing_"))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub(super) fn missing_mount_blockers(blockers: &[String]) -> Vec<String> {
    blockers
        .iter()
        .filter(|blocker| {
            blocker.starts_with("missing_mount:")
                || *blocker == "unknown_decision_category_mount"
                || *blocker == "unknown_parent_window_token_mount"
                || *blocker == "unknown_map_window_mount"
        })
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub(super) fn unknown_parent_window_tokens_from_blockers(blockers: &[String]) -> Vec<String> {
    blocker_suffixes(blockers, "unknown_parent_window_token_mount:")
}

pub(super) fn unknown_map_windows_from_blockers(blockers: &[String]) -> Vec<String> {
    blocker_suffixes(blockers, "unknown_map_window_mount:")
}

pub(super) fn blocker_suffixes(blockers: &[String], prefix: &str) -> Vec<String> {
    blockers
        .iter()
        .filter_map(|blocker| blocker.strip_prefix(prefix))
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct GuiRequestSmokeSummary {
    pub apply_report_exists: bool,
    pub apply_status: Option<String>,
    pub apply_final_code_safety_status: Option<String>,
    pub output_audit_ok: Option<bool>,
    pub output_plan_audit_ready: Option<bool>,
    pub final_check_ok: Option<bool>,
    pub changed_files: Vec<String>,
    pub decision_mount_written: bool,
    pub scripted_gui_written: bool,
    pub interface_gui_written: bool,
    pub localisation_written: bool,
}

pub(super) fn gui_request_smoke_summary(apply_report: &Path) -> GuiRequestSmokeSummary {
    let Ok(text) = try_read_utf8_lossy(apply_report) else {
        return GuiRequestSmokeSummary::default();
    };
    let changed_files = parse_json_string_array_field(&text, "changed_files")
        .into_iter()
        .collect::<Vec<_>>();
    GuiRequestSmokeSummary {
        apply_report_exists: true,
        apply_status: root_json_string_field(&text, "status"),
        apply_final_code_safety_status: root_json_string_field(&text, "final_code_safety_status"),
        output_audit_ok: status_json_bool_field_values(&text, "output_audit_ok")
            .into_iter()
            .next(),
        output_plan_audit_ready: status_json_bool_field_values(&text, "output_plan_audit_ready")
            .into_iter()
            .next(),
        final_check_ok: status_json_bool_field_values(&text, "final_check_ok")
            .into_iter()
            .next(),
        decision_mount_written: changed_files
            .iter()
            .any(|path| path.starts_with("common/decisions/")),
        scripted_gui_written: changed_files
            .iter()
            .any(|path| path.starts_with("common/scripted_guis/")),
        interface_gui_written: changed_files
            .iter()
            .any(|path| path.starts_with("interface/") && path.ends_with(".gui")),
        localisation_written: changed_files
            .iter()
            .any(|path| path.starts_with("localisation/")),
        changed_files,
    }
}

pub(super) fn gui_request_smoke_summary_json(summary: &GuiRequestSmokeSummary) -> String {
    format!(
        "{{\"apply_report_exists\": {}, \"apply_status\": {}, \"apply_final_code_safety_status\": {}, \"output_audit_ok\": {}, \"output_plan_audit_ready\": {}, \"final_check_ok\": {}, \"changed_file_count\": {}, \"changed_files\": {}, \"decision_mount_written\": {}, \"scripted_gui_written\": {}, \"interface_gui_written\": {}, \"localisation_written\": {}}}",
        json_bool(summary.apply_report_exists),
        json_optional_str(summary.apply_status.as_deref()),
        json_optional_str(summary.apply_final_code_safety_status.as_deref()),
        json_optional_bool(summary.output_audit_ok),
        json_optional_bool(summary.output_plan_audit_ready),
        json_optional_bool(summary.final_check_ok),
        summary.changed_files.len(),
        json_array(&summary.changed_files),
        json_bool(summary.decision_mount_written),
        json_bool(summary.scripted_gui_written),
        json_bool(summary.interface_gui_written),
        json_bool(summary.localisation_written),
    )
}

pub fn write_gui_request_mount_catalog(
    output: &Path,
    mod_root: &Path,
    game_root: &Path,
    style_roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
    style_tokens: &GuiStyleTemplateTokens,
    code_index: &GameIndex,
) -> EngineResult<()> {
    let text = gui_request_mount_catalog_json(
        mod_root,
        game_root,
        style_roots,
        reports,
        style_tokens,
        code_index,
    );
    crate::io_util::write_bytes(output, text)
}

pub(super) fn gui_request_mount_catalog_json(
    mod_root: &Path,
    game_root: &Path,
    style_roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
    style_tokens: &GuiStyleTemplateTokens,
    code_index: &GameIndex,
) -> String {
    let style_mods = style_roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    let parent_tokens = style_tokens
        .parent_window_tokens
        .iter()
        .take(80)
        .map(|token| {
            format!(
                "    {{\"token\": {}, \"status\": \"style_evidence_ready\", \"evidence\": {}, \"repair_rule\": {}}}",
                json_str(token),
                json_array(&gui_mount_catalog_style_evidence(
                    &style_tokens.style_token_evidence,
                    "parent_window_token",
                    token,
                )),
                json_str("Use this value as mount.parent_window_token for topbar/parent-window GUI only after gui-mount-audit passes."),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let map_windows = gui_mount_catalog_window_candidates(reports, style_tokens)
        .into_iter()
        .take(120)
        .map(|window| {
            format!(
                "    {{\"window_name\": {}, \"status\": \"interface_window_evidence_ready\", \"evidence\": {}, \"repair_rule\": {}}}",
                json_str(&window),
                json_array(&gui_mount_catalog_style_evidence(
                    &style_tokens.style_token_evidence,
                    "window_name",
                    &window,
                )),
                json_str("Use this as map_window/window evidence only when it matches the intended parent GUI opening path."),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let decision_categories = code_index
        .decision_categories
        .iter()
        .take(120)
        .map(|category| {
            format!(
                "    {{\"decision_category\": {}, \"status\": \"strict_code_index_ready\", \"evidence\": {}, \"repair_rule\": {}}}",
                json_str(category),
                json_array(&[format!("indexed_decision_category:{category}")]),
                json_str("Use this value as mount.decision_category for decision_attached GUI; do not invent category ids."),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_mount_catalog.v1\",\n  \"status\": \"ready\",\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"style_mods\": {},\n  \"mount_contracts\": {},\n  \"gui_kind_catalog\": {},\n  \"parent_window_token_candidates\": [\n{}\n  ],\n  \"decision_category_candidates\": [\n{}\n  ],\n  \"map_window_candidates\": [\n{}\n  ],\n  \"style_mount_examples\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&style_mods),
        gui_mount_contracts_json(),
        gui_mount_catalog_kind_catalog_json(style_tokens, code_index, reports),
        parent_tokens,
        decision_categories,
        map_windows,
        gui_style_examples_json(reports),
        json_array(&[
            "Unknown parent_window_token, decision_category, or map_window must be chosen from this catalog or supplied with new evidence before final write.".to_string(),
            "Catalog candidates are evidence for authoring; final acceptance still requires gui-mount-audit and strict-code-index.".to_string(),
        ]),
    )
}

pub(super) fn gui_mount_catalog_style_evidence(
    evidence: &[String],
    kind: &str,
    value: &str,
) -> Vec<String> {
    let prefix = format!("{kind}:{value}:");
    evidence
        .iter()
        .filter(|item| item.starts_with(&prefix))
        .take(12)
        .cloned()
        .collect()
}

pub(super) fn gui_mount_catalog_window_candidates(
    reports: &[LargeModGuiPatternProfile],
    style_tokens: &GuiStyleTemplateTokens,
) -> Vec<String> {
    let mut out = style_tokens.window_names.clone();
    for report in reports {
        for window in &report.interface_windows {
            push_capped_unique(&mut out, window.clone(), 500);
        }
    }
    out.sort();
    out.dedup();
    out
}

pub(super) fn gui_mount_catalog_kind_catalog_json(
    style_tokens: &GuiStyleTemplateTokens,
    code_index: &GameIndex,
    reports: &[LargeModGuiPatternProfile],
) -> String {
    let map_window_ready = !gui_mount_catalog_window_candidates(reports, style_tokens).is_empty();
    let items = [
        (
            "standalone",
            true,
            "requires generated scripted_gui/window_name/open-close protocol",
        ),
        (
            "topbar_mount",
            !style_tokens.parent_window_tokens.is_empty(),
            "requires parent_window_token from parent_window_token_candidates",
        ),
        (
            "decision_attached",
            !code_index.decision_categories.is_empty(),
            "requires decision_category from strict-code-index candidates",
        ),
        (
            "map_window",
            map_window_ready,
            "requires map_window/interface window evidence",
        ),
    ]
    .into_iter()
    .map(|(kind, ready, rule)| {
        format!(
            "\"{kind}\": {{\"ready\": {}, \"rule\": {}}}",
            json_bool(ready),
            json_str(rule)
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    format!("{{{items}}}")
}

pub fn write_gui_request_ai_context_contract(
    output: &Path,
    mod_root: &Path,
    game_root: &Path,
    style_roots: &[PathBuf],
    request_path: &Path,
    intent_path: &Path,
    apply_report: &Path,
    mount_catalog: &Path,
    related_code_context: &Path,
    compiled: &GuiRequestCompiledIntent,
    apply_error: Option<&str>,
    ok: bool,
) -> EngineResult<()> {
    let text = gui_request_ai_context_contract_json(
        mod_root,
        game_root,
        style_roots,
        request_path,
        intent_path,
        apply_report,
        mount_catalog,
        related_code_context,
        compiled,
        apply_error,
        ok,
    );
    crate::io_util::write_bytes(output, text)
}

pub(super) fn gui_request_ai_context_contract_json(
    mod_root: &Path,
    game_root: &Path,
    style_roots: &[PathBuf],
    request_path: &Path,
    intent_path: &Path,
    apply_report: &Path,
    mount_catalog: &Path,
    related_code_context: &Path,
    compiled: &GuiRequestCompiledIntent,
    apply_error: Option<&str>,
    ok: bool,
) -> String {
    let style_mods = style_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let apply_blockers = gui_request_apply_report_blockers(apply_report);
    let mut blocked_until_verified = compiled.blockers.clone();
    blocked_until_verified.extend(apply_blockers.iter().cloned());
    if let Some(error) = apply_error {
        blocked_until_verified.push(format!("apply_error:{error}"));
    }
    blocked_until_verified.sort();
    blocked_until_verified.dedup();
    let allowed_edit_surface = if compiled.ok {
        gui_request_allowed_edit_surface_from_intent(&compiled.intent_markdown)
    } else {
        Vec::new()
    };
    let status = if ok {
        "final_gui_written_after_checks"
    } else if compiled.ok {
        "intent_ready_apply_blocked"
    } else {
        "intent_blocked_needs_evidence"
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"style_mods\": {},\n  \"request_source\": {},\n  \"intent_path\": {},\n  \"apply_report\": {},\n  \"gui_mount_catalog\": {},\n  \"related_code_context\": {},\n  \"intent_authoring_allowed\": {},\n  \"final_clausewitz_write_allowed\": {},\n  \"allowed_ai_output\": {},\n  \"allowed_edit_surface\": {},\n  \"required_gates\": {},\n  \"forbidden_ai_output\": {},\n  \"requested_control_support\": {},\n  \"blocking_count\": {},\n  \"blocked_until_verified\": {},\n  \"questions\": {},\n  \"resource_resolution\": {},\n  \"repair_context\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&style_mods),
        json_str(&request_path.display().to_string()),
        json_str(&intent_path.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_str(&mount_catalog.display().to_string()),
        json_str(&related_code_context.display().to_string()),
        json_bool(compiled.ok),
        json_bool(ok),
        json_array(&[
            "hoi4skill.gui_intent.v1 markdown fields only".to_string(),
            "plain-text answers for unresolved icons/tags/mount points only when asked".to_string(),
            "never direct Clausewitz scripted_gui/interface/decision code".to_string(),
        ]),
        json_array(&allowed_edit_surface),
        json_array(&[
            "style-pattern evidence from parent/target mod".to_string(),
            "gui_mount_catalog must list available parent_window_token, decision_category, and map_window candidates".to_string(),
            "resource_resolution must have no blocking items".to_string(),
            "apply-gui-intent --execute --final-check".to_string(),
            "gui-output-audit with strict-code-index when game-root is provided".to_string(),
            "check-text-alignment against the original GUI request".to_string(),
            "validate --strict-code-index against game/root/dependency code index".to_string(),
        ]),
        json_array(&[
            "raw scripted_gui blocks".to_string(),
            "raw interface .gui blocks".to_string(),
            "invented sprites, country tags, cosmetic tags, parent_window_token, map_window, or decision categories".to_string(),
            "using a button/text fallback to imitate an unsupported complex control".to_string(),
        ]),
        gui_request_requested_control_support_json(&compiled.requested_control_support),
        blocked_until_verified.len(),
        json_array(&blocked_until_verified),
        json_array(&compiled.questions),
        gui_request_resource_resolution_json(&compiled.resource_resolution),
        json_array(&[
            "Use gui_related_code_context.json for nearest indexed candidates before asking the user.".to_string(),
            "Use gui_mount_catalog.json when repairing unknown parent_window_token, decision_category, or map_window fields.".to_string(),
            "If no candidate is listed, ask the user for evidence or authorization instead of guessing.".to_string(),
        ]),
        json_array(&large_mod_gui_authoring_stop_conditions()),
    )
}

pub(super) fn gui_request_allowed_edit_surface_from_intent(intent: &str) -> Vec<String> {
    let fields = parse_gui_intent_fields(intent);
    let prefix = fields
        .id_prefix
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .unwrap_or("generated_gui");
    let scripted_gui = fields
        .scripted_gui_id
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .unwrap_or(prefix);
    let window = fields
        .window_name
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .unwrap_or(prefix);
    let mut out = vec![
        format!("common/scripted_guis/{scripted_gui}.txt"),
        format!("interface/{window}.gui"),
        format!("localisation/simp_chinese/{scripted_gui}_l_simp_chinese.yml"),
    ];
    if fields.gui_kind.as_deref() == Some("decision_attached") {
        out.push(format!(
            "common/decisions/categories/{prefix}_gui_mount.txt"
        ));
    } else {
        out.push(format!("common/scripted_effects/{prefix}_gui_effects.txt"));
    }
    out.sort();
    out.dedup();
    out
}

pub fn write_gui_request_related_code_context(
    output: &Path,
    request: &str,
    compiled: &GuiRequestCompiledIntent,
    code_index: &GameIndex,
    style_tokens: &GuiStyleTemplateTokens,
    apply_report: &Path,
    apply_error: Option<&str>,
) -> EngineResult<()> {
    let text = gui_request_related_code_context_json(
        request,
        compiled,
        code_index,
        style_tokens,
        apply_report,
        apply_error,
    );
    crate::io_util::write_bytes(output, text)
}

pub(super) fn gui_request_related_code_context_json(
    request: &str,
    compiled: &GuiRequestCompiledIntent,
    code_index: &GameIndex,
    style_tokens: &GuiStyleTemplateTokens,
    apply_report: &Path,
    apply_error: Option<&str>,
) -> String {
    let queries =
        gui_request_related_code_queries(request, compiled, apply_report, apply_error).into_iter();
    let mut entries = Vec::new();
    for query in queries {
        let candidate_values = gui_request_related_code_candidate_values(
            &query.kind,
            &query.query,
            code_index,
            style_tokens,
        );
        let candidates = candidate_values
            .iter()
            .map(|candidate| gui_request_related_code_candidate_label(&query.kind, candidate))
            .collect::<Vec<_>>();
        let evidence = gui_request_related_code_candidate_evidence(
            &query.kind,
            &candidate_values,
            code_index,
            style_tokens,
        );
        entries.push(format!(
            "    {{\"kind\": {}, \"query\": {}, \"source\": {}, \"retrieval_status\": {}, \"candidate_count\": {}, \"source_count\": {}, \"candidates\": {}, \"candidate_evidence\": {}, \"repair_rule\": {}}}",
            json_str(&query.kind),
            json_str(&query.query),
            json_str(&query.source),
            json_str(if candidates.is_empty() {
                "no_indexed_candidates"
            } else if evidence.is_empty() {
                "candidates_without_source_snippet"
            } else {
                "source_snippets_ready"
            }),
            candidates.len(),
            evidence.len(),
            json_array(&candidates),
            gui_related_code_candidate_evidence_json(&evidence),
            json_str(gui_request_related_code_repair_rule(&query.kind)),
        ));
    }
    let status = if entries.is_empty() {
        "no_blocking_related_code_queries"
    } else {
        "related_code_candidates_ready"
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": {},\n  \"query_count\": {},\n  \"game_root\": {},\n  \"indexed_root_count\": {},\n  \"related_code\": [\n{}\n  ],\n  \"anti_hallucination_rule\": {},\n  \"next_commands\": {}\n}}\n",
        json_str(status),
        entries.len(),
        json_str(&code_index.game_root.display().to_string()),
        code_index.indexed_roots.len(),
        entries.join(",\n"),
        json_str("If a required symbol is absent from candidates, ask the user for evidence or add it through the proper writer; do not invent final GUI code."),
        json_array(&[
            "hoi4skill gui-request-workflow --mod-root <target> --style-mod <parent> --game-root <HOI4 root> --text <request> --require-passed".to_string(),
            "hoi4skill apply-gui-intent --mod-root <target> --input <gui_intent.md> --game-root <HOI4 root> --execute --final-check --require-passed".to_string(),
        ]),
    )
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct GuiRelatedCodeQuery {
    pub kind: String,
    pub query: String,
    pub source: String,
}

pub(super) fn gui_request_related_code_queries(
    request: &str,
    compiled: &GuiRequestCompiledIntent,
    apply_report: &Path,
    apply_error: Option<&str>,
) -> Vec<GuiRelatedCodeQuery> {
    let mut out = BTreeSet::new();
    for item in &compiled.resource_resolution {
        if item.status == "blocking" {
            out.insert(GuiRelatedCodeQuery {
                kind: item.kind.clone(),
                query: item.query.clone(),
                source: "resource_resolution".to_string(),
            });
        }
    }
    for blocker in &compiled.blockers {
        gui_request_related_code_query_from_blocker(blocker, "intent_blocker", &mut out);
    }
    for blocker in gui_request_apply_report_blockers(apply_report) {
        gui_request_related_code_query_from_blocker(
            &blocker,
            "apply_or_final_check_blocker",
            &mut out,
        );
    }
    if let Some(error) = apply_error {
        out.insert(GuiRelatedCodeQuery {
            kind: "apply_error".to_string(),
            query: error.to_string(),
            source: "apply_error".to_string(),
        });
    }
    for sprite in extract_gfx_symbols(request) {
        out.insert(GuiRelatedCodeQuery {
            kind: "sprite".to_string(),
            query: sprite,
            source: "request_gfx_symbol".to_string(),
        });
    }
    out.into_iter().collect()
}
