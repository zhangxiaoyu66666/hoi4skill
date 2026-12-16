use super::*;

pub fn gui_style_reuse_gate_report_for_workflow(
    workflow_report: &Path,
    workflow_dir: &Path,
) -> Result<(String, bool), String> {
    let workflow_text = read_utf8_lossy(workflow_report)?;
    let workflow_json_valid = status_json_shape_error(&workflow_text).is_none();
    let workflow_schema_ok = status_json_string_field(&workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "unknown".to_string());
    let style_template_package = gui_goal_gate_path_field(
        &workflow_text,
        "style_template_package",
        workflow_dir,
        "gui_style_template_package/gui_style_template_package.json",
    );
    gui_style_reuse_gate_report_for_package(
        &style_template_package,
        Some(workflow_report),
        Some((
            &workflow_status,
            workflow_ok,
            workflow_json_valid && workflow_schema_ok,
        )),
    )
}

pub fn gui_style_reuse_gate_report_for_package(
    manifest: &Path,
    workflow_report: Option<&Path>,
    workflow: Option<(&str, bool, bool)>,
) -> Result<(String, bool), String> {
    let (workflow_status, workflow_ok, workflow_shape_ok) =
        workflow.unwrap_or(("package_only", false, true));
    let package = read_gui_style_template_package(manifest);
    let (package, package_error) = match package {
        Ok(package) => (Some(package), None),
        Err(error) => (None, Some(error)),
    };
    let parent_mods_present = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.manifest).ok())
        .is_some_and(|text| status_json_array_has_items(&text, "parent_mods"));
    let style_tokens_text = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.style_tokens).ok())
        .unwrap_or_default();
    let control_examples_text = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.control_examples).ok())
        .unwrap_or_default();
    let mount_examples_text = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.mount_examples).ok())
        .unwrap_or_default();
    let resource_index_text = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.resource_index).ok())
        .unwrap_or_default();
    let visual_template_text = package
        .as_ref()
        .and_then(|package| package.visual_template_examples.as_ref())
        .and_then(|path| read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let style_token_evidence_count =
        status_json_string_array_values(&style_tokens_text, "style_token_evidence").len();
    let font_count = status_json_string_array_values(&style_tokens_text, "fonts").len();
    let sprite_count = status_json_string_array_values(&style_tokens_text, "sprites").len();
    let window_name_count =
        status_json_string_array_values(&style_tokens_text, "window_names").len();
    let parent_window_token_count =
        status_json_string_array_values(&style_tokens_text, "parent_window_tokens").len();
    let structure_signature_count =
        status_json_string_array_values(&style_tokens_text, "structure_signatures").len();
    let component_template_count =
        status_json_string_array_values(&style_tokens_text, "component_templates").len();
    let usable_control_count =
        status_json_bool_field_values(&control_examples_text, "usable_by_writer")
            .into_iter()
            .filter(|value| *value)
            .count();
    let control_evidence_count =
        status_json_string_array_values(&control_examples_text, "evidence").len();
    let mount_contract_ready = mount_examples_text.contains("\"mount_contracts\"")
        && mount_examples_text
            .contains("parent_window_token must come from parent-mod style evidence")
        && mount_examples_text.contains("decision category must mount scripted_gui");
    let mount_example_ready = mount_examples_text.contains("\"examples\"")
        && status_json_string_field_values(&mount_examples_text, "id")
            .into_iter()
            .any(|value| !value.trim().is_empty())
        && status_json_string_field_values(&mount_examples_text, "window_name")
            .into_iter()
            .any(|value| !value.trim().is_empty());
    let resource_evidence_count =
        status_json_string_array_values(&resource_index_text, "evidence").len();
    let resource_token_count = [
        "sprites",
        "button_sprites",
        "close_sprites",
        "panel_sprites",
        "fonts",
    ]
    .iter()
    .map(|key| status_json_string_array_values(&resource_index_text, key).len())
    .sum::<usize>();
    let package_files_ready = package.is_some();
    let token_evidence_ready = style_token_evidence_count > 0
        && (font_count > 0
            || sprite_count > 0
            || window_name_count > 0
            || parent_window_token_count > 0);
    let control_evidence_ready = usable_control_count > 0 && control_evidence_count > 0;
    let structure_evidence_ready = structure_signature_count > 0;
    let component_template_ready = component_template_count > 0;
    let resource_index_ready = resource_evidence_count > 0 && resource_token_count > 0;
    let visual_template_count =
        status_json_string_array_values(&visual_template_text, "visual_roles").len();
    let visual_template_evidence_count =
        status_json_string_array_values(&visual_template_text, "evidence").len();
    let visual_template_ready = visual_template_text
        .contains("\"schema\": \"hoi4skill.gui_visual_template_examples.v1\"")
        && visual_template_count > 0
        && visual_template_evidence_count > 0;
    let workflow_text = workflow_report
        .and_then(|path| read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let requested_control_body =
        status_json_top_level_array_body(&workflow_text, "requested_control_support")
            .unwrap_or_default();
    let requested_control_count =
        status_json_string_field_values(&requested_control_body, "intent_type").len();
    let requested_control_blocking_count =
        gui_requested_control_support_blocking_count(&requested_control_body);
    let workflow_requested_control_style_ready =
        workflow_report.is_none() || !workflow_ok || requested_control_blocking_count == 0;
    let package_style_ready = package_files_ready
        && parent_mods_present
        && token_evidence_ready
        && control_evidence_ready
        && structure_evidence_ready
        && mount_contract_ready
        && mount_example_ready
        && visual_template_ready
        && resource_index_ready
        && workflow_requested_control_style_ready;
    let workflow_style_object_ok = if workflow_text.is_empty() {
        true
    } else {
        json_object_id_has_bool(&workflow_text, "style_reuse", "ok", true)
            || !status_json_top_level_bool_field_has_value(&workflow_text, "ok", true)
    };
    let ok = package_style_ready && workflow_style_object_ok;
    let status = if ok {
        "style_reuse_ready"
    } else if package_files_ready {
        "style_reuse_incomplete"
    } else {
        "style_package_missing"
    };
    let blockers = gui_style_reuse_gate_blockers(
        package_files_ready,
        parent_mods_present,
        token_evidence_ready,
        control_evidence_ready,
        structure_evidence_ready,
        mount_contract_ready,
        mount_example_ready,
        visual_template_ready,
        resource_index_ready,
        workflow_requested_control_style_ready,
        workflow_style_object_ok,
        workflow_shape_ok,
    );
    let objective = vec![
        gui_request_acceptance_item_json(
            "package_files",
            "Style package manifest and four package files are present with expected schemas.",
            package_files_ready,
            "gui_style_template_package.json + style_tokens/control_examples/mount_examples/resource_index",
        ),
        gui_request_acceptance_item_json(
            "parent_mod_source",
            "Style package preserves parent-mod source roots.",
            parent_mods_present,
            "parent_mods",
        ),
        gui_request_acceptance_item_json(
            "style_token_evidence",
            "Style package contains learned fonts, sprites, windows, or parent-window tokens backed by evidence.",
            token_evidence_ready,
            "style_tokens.style_token_evidence",
        ),
        gui_request_acceptance_item_json(
            "control_evidence",
            "At least one writer-supported control type has parent-mod evidence.",
            control_evidence_ready,
            "control_examples.usable_by_writer + evidence",
        ),
        gui_request_acceptance_item_json(
            "structure_evidence",
            "Style package contains parent-mod GUI structure signatures for output audit.",
            structure_evidence_ready,
            "style_tokens.structure_signatures",
        ),
        gui_request_acceptance_item_json(
            "component_templates",
            "Style package contains parent-mod GUI component templates for component-level output audit.",
            component_template_ready,
            "style_tokens.component_templates",
        ),
        gui_request_acceptance_item_json(
            "mount_contracts",
            "Mount examples include reusable mount contracts and parent-mod mount sample sections.",
            mount_contract_ready && mount_example_ready,
            "mount_examples.examples + mount_contracts",
        ),
        gui_request_acceptance_item_json(
            "resource_index",
            "Resource index exposes style sprites/fonts with evidence for final code lookup.",
            resource_index_ready,
            "resource_index.evidence",
        ),
        gui_request_acceptance_item_json(
            "visual_template_examples",
            "Style package exposes reusable visual component template roles for runtime style matching.",
            visual_template_ready,
            "visual_template_examples.visual_roles + evidence",
        ),
        gui_request_acceptance_item_json(
            "requested_control_style_evidence",
            "Generated workflows only reuse requested controls whose parent-mod style evidence is present.",
            workflow_requested_control_style_ready,
            "requested_control_support.status",
        ),
        gui_request_acceptance_item_json(
            "workflow_style_object",
            "Generated workflow style_reuse objective is consistent with the package evidence.",
            workflow_style_object_ok,
            "workflow objective_acceptance.style_reuse",
        ),
    ];
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_style_reuse_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"workflow_report\": {},\n  \"workflow_status\": {},\n  \"workflow_ok\": {},\n  \"style_template_package\": {},\n  \"package_error\": {},\n  \"counts\": {{\"style_token_evidence\": {}, \"fonts\": {}, \"sprites\": {}, \"window_names\": {}, \"parent_window_tokens\": {}, \"structure_signatures\": {}, \"component_templates\": {}, \"usable_controls\": {}, \"control_evidence\": {}, \"resource_evidence\": {}, \"resource_tokens\": {}, \"visual_templates\": {}, \"visual_template_evidence\": {}, \"requested_controls\": {}, \"requested_control_blockers\": {}}},\n  \"checks\": {{\"workflow_shape_ok\": {}, \"package_files_ready\": {}, \"parent_mods_present\": {}, \"token_evidence_ready\": {}, \"control_evidence_ready\": {}, \"structure_evidence_ready\": {}, \"component_template_ready\": {}, \"mount_contract_ready\": {}, \"mount_example_ready\": {}, \"visual_template_ready\": {}, \"resource_index_ready\": {}, \"requested_control_style_ready\": {}, \"workflow_style_object_ok\": {}}},\n  \"requested_control_support_summary\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_str(workflow_status),
        json_bool(workflow_ok),
        json_str(&manifest.display().to_string()),
        json_optional_str(package_error.as_deref()),
        style_token_evidence_count,
        font_count,
        sprite_count,
        window_name_count,
        parent_window_token_count,
        structure_signature_count,
        component_template_count,
        usable_control_count,
        control_evidence_count,
        resource_evidence_count,
        resource_token_count,
        visual_template_count,
        visual_template_evidence_count,
        requested_control_count,
        requested_control_blocking_count,
        json_bool(workflow_shape_ok),
        json_bool(package_files_ready),
        json_bool(parent_mods_present),
        json_bool(token_evidence_ready),
        json_bool(control_evidence_ready),
        json_bool(structure_evidence_ready),
        json_bool(component_template_ready),
        json_bool(mount_contract_ready),
        json_bool(mount_example_ready),
        json_bool(visual_template_ready),
        json_bool(resource_index_ready),
        json_bool(workflow_requested_control_style_ready),
        json_bool(workflow_style_object_ok),
        gui_requested_control_support_summary_json(&workflow_text),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim parent-mod style reuse when gui_style_reuse_gate.ok=false.".to_string(),
            "A style package with only schemas and empty evidence is not enough for final GUI generation.".to_string(),
            "If this gate blocks, rerun gui-style-template with a parent mod that contains interface/*.gui and common/scripted_guis evidence.".to_string(),
        ]),
    );
    Ok((report, ok))
}

pub fn gui_kind_template_gate_report_json(
    gui_kind: &str,
    style_template: Option<&Path>,
    style_template_package: Option<&Path>,
    workflow_report: Option<&Path>,
) -> String {
    let normalized_kind = normalize_gui_kind_token(gui_kind);
    let style_template_text = style_template
        .and_then(|path| read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let style_template_schema_ok =
        style_template_text.contains("\"schema\": \"hoi4skill.gui_style_template.v1\"");
    let style_template_kind_ready = style_template_schema_ok
        && match normalized_kind.as_str() {
            "decision_attached" => status_json_bool_field_has_value(
                &style_template_text,
                "decision_attached_gui",
                true,
            ),
            "standalone" => {
                status_json_bool_field_has_value(&style_template_text, "standalone_gui", true)
            }
            "topbar_mount" => {
                status_json_bool_field_has_value(&style_template_text, "mount_points", true)
            }
            "map_window" => {
                status_json_bool_field_has_value(&style_template_text, "tdr_map_gui", true)
            }
            _ => false,
        };

    let package = style_template_package.map(read_gui_style_template_package);
    let (package, package_error) = match package {
        Some(Ok(package)) => (Some(package), None),
        Some(Err(error)) => (None, Some(error)),
        None => (None, None),
    };
    let mount_examples_text = package
        .as_ref()
        .and_then(|package| read_utf8_lossy(&package.mount_examples).ok())
        .unwrap_or_default();
    let visual_template_text = package
        .as_ref()
        .and_then(|package| package.visual_template_examples.as_ref())
        .and_then(|path| read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let package_mount_contract_ready = mount_examples_text.contains("\"mount_contracts\"")
        && mount_examples_text.contains(&format!("\"{}\"", normalized_kind));
    let package_kind_example_ready =
        gui_kind_template_package_example_ready(&normalized_kind, &mount_examples_text);
    let visual_template_ready = visual_template_text
        .contains("\"schema\": \"hoi4skill.gui_visual_template_examples.v1\"")
        && status_json_array_has_items(&visual_template_text, "visual_roles")
        && status_json_string_array_values(&visual_template_text, "evidence")
            .into_iter()
            .any(|value| !value.trim().is_empty());
    let workflow_kind_ready = workflow_report
        .and_then(|path| read_utf8_lossy(path).ok())
        .is_none_or(|text| {
            status_json_string_field(&text, "gui_kind")
                .map(|value| normalize_gui_kind_token(&value) == normalized_kind)
                .unwrap_or(true)
        });
    let package_ready =
        package_mount_contract_ready && package_kind_example_ready && visual_template_ready;
    let kind_template_ready = workflow_kind_ready && (style_template_kind_ready || package_ready);
    let status = if kind_template_ready {
        "kind_template_ready"
    } else if !workflow_kind_ready {
        "blocked_workflow_kind_mismatch"
    } else if !style_template_kind_ready && !package_ready {
        "blocked_missing_kind_template"
    } else {
        "blocked_kind_template_evidence"
    };
    let blockers = [
        (workflow_kind_ready, "workflow_kind_matches_requested_kind"),
        (
            style_template_kind_ready || package_ready,
            "kind_specific_template_evidence",
        ),
        (
            style_template_kind_ready || package_mount_contract_ready,
            "kind_mount_contract",
        ),
        (
            style_template_kind_ready || package_kind_example_ready,
            "kind_mount_or_window_example",
        ),
        (
            style_template_kind_ready || visual_template_ready,
            "visual_template_examples",
        ),
    ]
    .into_iter()
    .filter_map(|(ok, name)| {
        if ok {
            None
        } else {
            Some(format!("{name}:{}", normalized_kind))
        }
    })
    .chain(
        package_error
            .iter()
            .map(|error| format!("style_package_error:{error}")),
    )
    .collect::<Vec<_>>();
    let objective = [gui_request_acceptance_item_json(
            "workflow_kind",
            "Workflow GUI kind matches the requested GUI kind before selecting templates.",
            workflow_kind_ready,
            "workflow_report.gui_kind",
        ),
        gui_request_acceptance_item_json(
            "style_template_kind",
            "Learned style template contains the requested GUI kind pattern.",
            style_template_kind_ready,
            "gui_style_template.patterns",
        ),
        gui_request_acceptance_item_json(
            "package_mount_contract",
            "Style package exposes the mount contract for the requested GUI kind.",
            package_mount_contract_ready,
            "mount_examples.mount_contracts",
        ),
        gui_request_acceptance_item_json(
            "package_kind_example",
            "Style package contains parent-mod mount/window evidence matching the requested GUI kind.",
            package_kind_example_ready,
            "mount_examples.examples",
        ),
        gui_request_acceptance_item_json(
            "visual_template_examples",
            "Style package includes visual templates for parent-style component reuse.",
            visual_template_ready,
            "visual_template_examples.visual_roles + evidence",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_kind_template_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"kind_template_ready\": {},\n  \"gui_kind\": {},\n  \"workflow_report\": {},\n  \"style_template\": {},\n  \"style_template_package\": {},\n  \"package_error\": {},\n  \"checks\": {{\"workflow_kind_ready\": {}, \"style_template_schema_ok\": {}, \"style_template_kind_ready\": {}, \"package_mount_contract_ready\": {}, \"package_kind_example_ready\": {}, \"visual_template_ready\": {}, \"package_ready\": {}}},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(kind_template_ready),
        json_bool(kind_template_ready),
        json_str(&normalized_kind),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(style_template.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(style_template_package.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(package_error.as_deref()),
        json_bool(workflow_kind_ready),
        json_bool(style_template_schema_ok),
        json_bool(style_template_kind_ready),
        json_bool(package_mount_contract_ready),
        json_bool(package_kind_example_ready),
        json_bool(visual_template_ready),
        json_bool(package_ready),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            format!("hoi4skill gui-style-template --gui-kind {} --style-mod <parent mod> --output-dir .hoi4skill/gui_style", normalized_kind),
            "hoi4skill gui-style-template-package --style-mod <parent mod> --output-dir .hoi4skill/gui_style_template_package".to_string(),
        ]),
        json_array(&[
            "Do not generate a GUI kind whose mount/window template is absent from learned parent style evidence.".to_string(),
            "If the requested kind is missing, ask the user for a parent-mod example or choose an indexed supported kind.".to_string(),
        ]),
    )
}

pub(super) fn gui_kind_template_package_example_ready(
    gui_kind: &str,
    mount_examples_text: &str,
) -> bool {
    let lower = mount_examples_text.to_ascii_lowercase();
    match gui_kind {
        "decision_attached" => {
            lower.contains("context_type=decision_category")
                || lower.contains("\"context_type\": \"decision_category\"")
                || lower.contains("decision category must mount scripted_gui")
        }
        "standalone" => {
            lower.contains("context_type=player_context")
                || lower.contains("\"context_type\": \"player_context\"")
        }
        "topbar_mount" => {
            lower.contains("parent_window_token")
                && (lower.contains("context_type=player_context")
                    || lower.contains("\"context_type\": \"player_context\""))
        }
        "map_window" => {
            lower.contains("tdr_map_gui")
                || lower.contains("map window")
                || lower.contains("\"map_window\"")
        }
        _ => false,
    }
}

pub(super) fn normalize_gui_kind_token(value: &str) -> String {
    let lower = value.trim().to_ascii_lowercase().replace('-', "_");
    match lower.as_str() {
        "decision" | "decision_gui" | "decision_attached_gui" | "decision_category" => {
            "decision_attached".to_string()
        }
        "standalone_gui" | "independent" | "independent_gui" => "standalone".to_string(),
        "topbar" | "topbar_gui" | "topbar_attached" => "topbar_mount".to_string(),
        "map" | "map_gui" | "tdr_map" | "tdr_map_gui" => "map_window".to_string(),
        _ => lower,
    }
}

pub(super) fn gui_style_reuse_gate_blockers(
    package_files_ready: bool,
    parent_mods_present: bool,
    token_evidence_ready: bool,
    control_evidence_ready: bool,
    structure_evidence_ready: bool,
    mount_contract_ready: bool,
    mount_example_ready: bool,
    visual_template_ready: bool,
    resource_index_ready: bool,
    requested_control_style_ready: bool,
    workflow_style_object_ok: bool,
    workflow_shape_ok: bool,
) -> Vec<String> {
    [
        (workflow_shape_ok, "workflow_shape_ok"),
        (package_files_ready, "package_files_ready"),
        (parent_mods_present, "parent_mods_present"),
        (token_evidence_ready, "token_evidence_ready"),
        (control_evidence_ready, "control_evidence_ready"),
        (structure_evidence_ready, "structure_evidence_ready"),
        (mount_contract_ready, "mount_contract_ready"),
        (mount_example_ready, "mount_example_ready"),
        (visual_template_ready, "visual_template_ready"),
        (resource_index_ready, "resource_index_ready"),
        (
            requested_control_style_ready,
            "requested_control_style_ready",
        ),
        (workflow_style_object_ok, "workflow_style_object_ok"),
    ]
    .into_iter()
    .filter_map(|(ok, name)| if ok { None } else { Some(name.to_string()) })
    .collect()
}

#[derive(Clone, Debug)]
pub struct ApplyGuiIntentEvidenceContract {
    pub ai_context_contract: Option<PathBuf>,
    pub ai_context_contract_report_available: bool,
    pub ai_context_contract_ready: bool,
    pub require_ai_context_contract: bool,
    pub user_text_source: PathBuf,
    pub user_text_source_explicit: bool,
    pub user_text_source_exists: bool,
    pub user_text_source_ready: bool,
    pub require_user_text_source: bool,
    pub expected_visible_text_count: usize,
}

pub fn enforce_gui_apply_required_evidence(
    evidence: &ApplyGuiIntentEvidenceContract,
    execute: bool,
    validation: &mut GuiIntentValidation,
) {
    if !execute {
        return;
    }
    if evidence.require_ai_context_contract && !evidence.ai_context_contract_ready {
        validation.ok = false;
        validation
            .blockers
            .push("ai_context_contract_required_before_final_gui_write".to_string());
        validation.questions.push(
            "Run gui-request-workflow or provide --ai-context-contract <gui_ai_context_contract.json>; direct GUI writes need proof that the AI only received structured-intent authority and related-code context."
                .to_string(),
        );
    }
    if evidence.require_user_text_source
        && (!evidence.user_text_source_explicit || !evidence.user_text_source_ready)
    {
        validation.ok = false;
        validation
            .blockers
            .push("user_text_source_required_before_final_gui_write".to_string());
        validation.questions.push(
            "Provide --text-source <original user GUI request> so final-check can prove every user-visible GUI string was preserved from the user's wording."
                .to_string(),
        );
    }
}

pub fn enforce_gui_apply_prewrite_style_token_evidence(
    style_source: &str,
    style_template: Option<&GuiStyleRuntimeTemplate>,
    execute: bool,
    validation: &mut GuiIntentValidation,
) {
    if !execute || style_source == "writer_defaults" {
        return;
    }
    let Some(template) = style_template else {
        return;
    };
    if template.fonts.is_empty()
        || !template
            .style_token_evidence
            .iter()
            .any(|item| item.starts_with("font:") || item.starts_with("button_font:"))
    {
        push_gui_validation_blocker(
            validation,
            "missing_style_token_evidence:font",
            "Style-guided GUI execution requires token-level font evidence from the style template or parent mod. Learn the GUI style from real interface files before writing final GUI files.",
        );
    }
    if template.button_sprites.is_empty()
        || !template
            .button_sprites
            .iter()
            .any(|sprite| gui_style_template_has_token_evidence(template, "button_sprite", sprite))
    {
        push_gui_validation_blocker(
            validation,
            "missing_style_token_evidence:button_sprite",
            "Style-guided GUI execution requires token-level button_sprite evidence. Do not fall back to a generic button sprite when a parent mod/style source was requested.",
        );
    }
    if template.close_sprites.is_empty()
        || !template
            .close_sprites
            .iter()
            .any(|sprite| gui_style_template_has_token_evidence(template, "close_sprite", sprite))
    {
        push_gui_validation_blocker(
            validation,
            "missing_style_token_evidence:close_sprite",
            "Style-guided GUI execution requires token-level close_sprite evidence. Add or learn a real close button style before final GUI write.",
        );
    }
}

pub(super) fn gui_style_template_has_token_evidence(
    template: &GuiStyleRuntimeTemplate,
    kind: &str,
    value: &str,
) -> bool {
    let prefix = format!("{kind}:{value}:");
    template
        .style_token_evidence
        .iter()
        .any(|item| item.starts_with(&prefix))
}

pub fn enforce_gui_apply_prewrite_control_type_evidence(
    style_template: Option<&GuiStyleRuntimeTemplate>,
    execute: bool,
    intent: &GuiIntentFields,
    validation: &mut GuiIntentValidation,
) {
    if !execute {
        return;
    }
    for widget in &intent.widgets {
        let Some(control_type) = gui_intent_widget_requires_style_control_evidence(widget) else {
            continue;
        };
        let has_evidence = style_template.is_some_and(|template| {
            template
                .control_type_evidence
                .iter()
                .any(|item| item.starts_with(&format!("control_type:{control_type}:")))
        });
        if !has_evidence {
            push_gui_validation_blocker(
                validation,
                &format!("missing_style_control_evidence:{}:{control_type}", widget.id),
                &format!(
                    "Widget `{}` uses `{control_type}` and requires same-control parent-mod style evidence before final GUI write.",
                    widget.id
                ),
            );
        }
    }
}

pub fn push_gui_validation_blocker(
    validation: &mut GuiIntentValidation,
    blocker: &str,
    question: &str,
) {
    validation.ok = false;
    validation.blockers.push(blocker.to_string());
    validation.questions.push(question.to_string());
    validation.blockers.sort();
    validation.blockers.dedup();
    validation.questions.sort();
    validation.questions.dedup();
}

pub fn enforce_gui_apply_prewrite_sprite_refs(
    plan: &GuiIntentWritePlan,
    code_index: &GameIndex,
    validation: &mut GuiIntentValidation,
) {
    let mut sprite_refs = BTreeSet::new();
    for file in &plan.files {
        if file.role != "interface_gui" {
            continue;
        }
        for sprite in parse_gui_sprite_refs(&file.text) {
            sprite_refs.insert(sprite);
        }
    }
    for sprite in sprite_refs {
        if gui_output_sprite_ref_unresolved_template(&sprite) {
            push_gui_validation_blocker(
                validation,
                &format!("interface_sprite_unresolved_template:{sprite}"),
                "Resolve all GUI sprite placeholders before executing a final GUI write.",
            );
        } else if gui_output_sprite_ref_invalid_token(&sprite) {
            push_gui_validation_blocker(
                validation,
                &format!("interface_sprite_invalid_token:{sprite}"),
                "Replace invalid GUI sprite tokens with an indexed GFX sprite before writing.",
            );
        } else if !code_index.sprites.contains(&sprite) {
            let candidates = nearest_or_first_string_candidates(
                &sprite,
                code_index.sprites.iter().map(String::as_str),
                8,
            );
            let candidate_text = if candidates.is_empty() {
                "No indexed GUI sprite candidates were found in the game/root/target/style mods."
                    .to_string()
            } else {
                format!(" Candidate indexed sprites: {}.", candidates.join(", "))
            };
            push_gui_validation_blocker(
                validation,
                &format!("unknown_gui_sprite_ref:{sprite}"),
                &format!(
                    "GUI sprite `{sprite}` is not indexed in game/root/target/style mods.{candidate_text} Choose an existing sprite or register the asset before writing GUI files."
                ),
            );
            push_capped_unique(
                &mut validation.asset_questions,
                format!(
                    "Provide indexed GUI sprite `{sprite}` or authorize/register a new transparent GUI asset before executing apply-gui-intent."
                ),
                64,
            );
            push_gui_asset_todo_unique(
                &mut validation.asset_todo,
                gui_request_missing_sprite_asset_todo(&sprite),
            );
        }
    }
}

pub(super) fn push_gui_asset_todo_unique(
    values: &mut Vec<GuiRequestAssetTodo>,
    todo: GuiRequestAssetTodo,
) {
    if !values.iter().any(|existing| existing.sprite == todo.sprite) {
        values.push(todo);
    }
}

pub fn enforce_gui_apply_prewrite_scripted_effect_ids(
    intent: &GuiIntentFields,
    code_index: &GameIndex,
    validation: &mut GuiIntentValidation,
) {
    let mut ids = Vec::new();
    for (field, value) in [
        (
            "scripted_effects.open_effect",
            intent.open_effect.as_deref(),
        ),
        (
            "scripted_effects.close_effect",
            intent.close_effect.as_deref(),
        ),
    ] {
        if let Some(value) = value {
            if !gui_intent_value_missing(Some(value)) {
                push_capped_unique_pair(&mut ids, (field.to_string(), value.to_string()), 64);
            }
        }
    }
    for widget in &intent.widgets {
        if let Some(value) = widget.click_effect.as_deref() {
            if !gui_intent_value_missing(Some(value)) {
                let field = if widget.id.is_empty() {
                    "widget.click_effect".to_string()
                } else {
                    format!("widget.click_effect:{}", widget.id)
                };
                push_capped_unique_pair(&mut ids, (field, value.to_string()), 64);
            }
        }
    }
    for (field, id) in ids {
        if let Some((kind, candidates)) = gui_scripted_effect_id_code_collision(&id, code_index) {
            let candidate_text = if candidates.is_empty() {
                String::new()
            } else {
                format!(" Candidate indexed {kind}s: {}.", candidates.join(", "))
            };
            push_gui_validation_blocker(
                validation,
                &format!("scripted_effect_id_collides_with_indexed_{kind}:{field}:{id}"),
                &format!(
                    "GUI scripted effect id `{id}` in `{field}` looks like an indexed {kind}. Use a package-prefixed scripted_effect id instead of a vanilla effect/trigger/modifier name.{candidate_text}"
                ),
            );
        }
    }
    for widget in &intent.widgets {
        let Some(call) = widget.call_scripted_effect.as_deref() else {
            continue;
        };
        if gui_intent_value_missing(Some(call)) {
            continue;
        }
        if !code_index.effects.contains(call) || gui_action_call_looks_like_vanilla_effect(call) {
            let candidates =
                nearest_string_candidates(call, code_index.effects.iter().map(String::as_str), 8);
            let candidate_text = if candidates.is_empty() {
                "No indexed scripted_effect candidates were found.".to_string()
            } else {
                format!(" Candidate scripted_effects: {}.", candidates.join(", "))
            };
            let field = if widget.id.is_empty() {
                "widget.call_scripted_effect".to_string()
            } else {
                format!("widget.call_scripted_effect:{}", widget.id)
            };
            push_gui_validation_blocker(
                validation,
                &format!("unknown_gui_action_scripted_effect:{field}:{call}"),
                &format!(
                    "GUI action scripted_effect `{call}` is not a verified reusable helper from common/scripted_effects. {candidate_text} Provide an existing helper or add a dedicated action writer."
                ),
            );
        }
    }
}

pub(super) fn push_capped_unique_pair(
    values: &mut Vec<(String, String)>,
    value: (String, String),
    cap: usize,
) {
    if values.len() < cap && !values.iter().any(|existing| existing == &value) {
        values.push(value);
    }
}

pub(super) fn gui_scripted_effect_id_code_collision(
    id: &str,
    code_index: &GameIndex,
) -> Option<(&'static str, Vec<String>)> {
    for (kind, values) in [
        ("effect", &code_index.effects),
        ("trigger", &code_index.triggers),
        ("modifier", &code_index.modifiers),
    ] {
        if values.contains(id) {
            return Some((kind, vec![id.to_string()]));
        }
        let mut candidates =
            gui_near_code_symbol_candidates(id, values.iter().map(String::as_str), 6);
        if !candidates.is_empty() {
            candidates.sort();
            candidates.dedup();
            return Some((kind, candidates));
        }
    }
    None
}

pub(super) fn gui_near_code_symbol_candidates<'a>(
    id: &str,
    values: impl Iterator<Item = &'a str>,
    limit: usize,
) -> Vec<String> {
    let normalized_id = normalize_gui_code_symbol_for_collision(id);
    if normalized_id.len() < 6 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for value in values {
        let normalized_value = normalize_gui_code_symbol_for_collision(value);
        if normalized_value == normalized_id
            || (normalized_value.len().abs_diff(normalized_id.len()) <= 2
                && edit_distance(&normalized_value, &normalized_id) <= 2)
        {
            push_capped_unique(&mut out, value.to_string(), limit);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub(super) fn normalize_gui_code_symbol_for_collision(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

pub fn gui_objective_audit_report_for_paths(
    workflow_dir: &Path,
    one_shot: Option<&Path>,
    workflow_report: Option<&Path>,
    goal_gate: Option<&Path>,
    require_generated: bool,
    require_playable: bool,
) -> Result<String, String> {
    let one_shot_text = one_shot
        .map(read_utf8_lossy)
        .transpose()?
        .unwrap_or_default();
    let workflow_text = workflow_report
        .map(read_utf8_lossy)
        .transpose()?
        .unwrap_or_default();
    let goal_text = goal_gate
        .map(read_utf8_lossy)
        .transpose()?
        .unwrap_or_default();
    Ok(gui_objective_audit_report_json(
        workflow_dir,
        one_shot,
        workflow_report,
        goal_gate,
        &one_shot_text,
        &workflow_text,
        &goal_text,
        require_generated,
        require_playable,
    ))
}

pub(super) fn gui_objective_audit_report_json(
    workflow_dir: &Path,
    one_shot: Option<&Path>,
    workflow_report: Option<&Path>,
    goal_gate: Option<&Path>,
    one_shot_text: &str,
    workflow_text: &str,
    goal_text: &str,
    require_generated: bool,
    require_playable: bool,
) -> String {
    let one_shot_schema_ok = one_shot_text.is_empty()
        || status_json_string_field(one_shot_text, "schema").as_deref()
            == Some("hoi4skill.gui_one_shot_gate.v1");
    let workflow_schema_ok = workflow_text.is_empty()
        || status_json_string_field(workflow_text, "schema").as_deref()
            == Some("hoi4skill.gui_request_workflow.v1");
    let goal_schema_ok = goal_text.is_empty()
        || status_json_string_field(goal_text, "schema").as_deref()
            == Some("hoi4skill.gui_goal_gate.v1");
    let generated_ready =
        status_json_top_level_bool_field_has_value(one_shot_text, "generated_ready", true)
            || status_json_top_level_bool_field_has_value(goal_text, "generated_ready", true);
    let safe_blocked =
        status_json_top_level_bool_field_has_value(one_shot_text, "safe_blocked", true)
            || status_json_top_level_bool_field_has_value(goal_text, "safe_blocked", true);
    let code_delivery_ready =
        status_json_top_level_bool_field_has_value(one_shot_text, "code_delivery_ready", true);
    let input_contract = gui_objective_audit_input_contract(
        one_shot_text,
        workflow_text,
        goal_text,
        &read_utf8_lossy(&workflow_dir.join("apply_gui_intent.json")).unwrap_or_default(),
    );
    let changed_files = gui_objective_audit_changed_files(one_shot_text, goal_text);
    let gui_file_ready = changed_files.iter().any(|path| path.ends_with(".gui"));
    let gfx_file_changed = changed_files
        .iter()
        .any(|path| path.ends_with(".gfx") || path.contains("/gfx/"));
    let scripted_gui_ready = changed_files
        .iter()
        .any(|path| path.contains("common/scripted_guis/"));
    let scripted_effect_ready = changed_files
        .iter()
        .any(|path| path.contains("common/scripted_effects/"));
    let script_file_ready = scripted_gui_ready || scripted_effect_ready;
    let style_reuse_ready = status_json_bool_field_has_value(goal_text, "style_reuse_ready", true)
        || one_shot_text.contains("\"style_reuse_ready\": true");
    let resource_resolution_ready =
        status_json_bool_field_has_value(goal_text, "resource_resolution_ready", true)
            || one_shot_text.contains("\"resource_resolution_ready\": true");
    let text_alignment_gate_ready =
        status_json_bool_field_has_value(goal_text, "text_alignment_ready", true)
            || one_shot_text.contains("\"text_alignment_ready\": true");
    let strict_code_index_gate_ready =
        status_json_bool_field_has_value(goal_text, "apply_final_check_ok", true)
            || one_shot_text.contains("\"strict_code_index_ready\": true");
    let output_audit_gate_ready =
        status_json_bool_field_has_value(goal_text, "apply_output_audit_ok", true)
            || one_shot_text.contains("\"gui_output_audit_ready\": true");
    let gfx_file_ready =
        gfx_file_changed || generated_ready && resource_resolution_ready && output_audit_gate_ready;
    let unknown_blockers_ready =
        status_json_bool_field_has_value(goal_text, "unknown_blockers_ready", true)
            || one_shot_text.contains("\"unknown_blockers_ready\": true");
    let no_guess_write_ready =
        status_json_bool_field_has_value(goal_text, "no_guessed_code_saved_when_blocked", true)
            || one_shot_text.contains("\"no_guessed_code_saved_when_blocked\": true")
            || (safe_blocked && changed_files.is_empty());
    let questions_ready = status_json_array_has_items(workflow_text, "questions")
        || status_json_array_has_items(workflow_text, "asset_questions")
        || one_shot_text.contains("\"questions\": [")
        || one_shot_text.contains("\"asset_questions\": [");
    let output_audit_path = workflow_dir.join("gui_output_audit.json");
    let output_audit_text = read_utf8_lossy(&output_audit_path).unwrap_or_default();
    let output_audit_recommended_syntax =
        status_json_string_array_values(&output_audit_text, "recommended_syntax");
    let output_audit_blockers = status_json_string_array_values(&output_audit_text, "blockers");
    let output_audit_report_available = !output_audit_text.is_empty();
    let output_audit_failed_from_report = output_audit_report_available
        && status_json_top_level_bool_field_has_value(&output_audit_text, "ok", false);
    let output_audit_diagnostics_ready = output_audit_text.is_empty()
        || status_json_top_level_bool_field_has_value(&output_audit_text, "ok", true)
        || !output_audit_recommended_syntax.is_empty()
        || !output_audit_blockers.is_empty();
    let apply_report_path = workflow_dir.join("apply_gui_intent.json");
    let apply_report_text = read_utf8_lossy(&apply_report_path).unwrap_or_default();
    let output_audit_ok_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "output_audit_ok", true)
            || status_json_bool_field_has_value(&apply_report_text, "gui_output_ok", true);
    let output_audit_failed_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "output_audit_ok", false)
            || status_json_bool_field_has_value(&apply_report_text, "gui_output_ok", false);
    let output_audit_ready = !output_audit_failed_from_report
        && !output_audit_failed_from_apply_report
        && (output_audit_gate_ready || output_audit_ok_from_apply_report);
    let output_audit_evidence_path = if output_audit_report_available {
        Some(output_audit_path.display().to_string())
    } else if !apply_report_text.is_empty()
        && (output_audit_ok_from_apply_report || output_audit_failed_from_apply_report)
    {
        Some(apply_report_path.display().to_string())
    } else {
        None
    };
    let (text_alignment_path, text_alignment_artifact_text) =
        gui_objective_audit_final_check_artifact(
            workflow_dir,
            &apply_report_text,
            "text_alignment.json",
        );
    let text_alignment_report_available = !text_alignment_artifact_text.is_empty();
    let text_alignment_ok_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "text_alignment_ok", true);
    let text_alignment_failed_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "text_alignment_ok", false);
    let text_alignment_missing_count =
        status_json_i64_field(&apply_report_text, "text_alignment_missing_count").unwrap_or_else(
            || status_json_i64_field(&text_alignment_artifact_text, "missing_count").unwrap_or(0),
        );
    let text_alignment_ready = !text_alignment_failed_from_apply_report
        && text_alignment_missing_count == 0
        && (text_alignment_gate_ready || text_alignment_ok_from_apply_report);
    let (strict_validation_path, strict_validation_artifact_text) =
        gui_objective_audit_final_check_artifact(
            workflow_dir,
            &apply_report_text,
            "validation_strict_code_index.json",
        );
    let strict_validation_report_available = !strict_validation_artifact_text.is_empty();
    let strict_validation_ok_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "strict_validation_ok", true);
    let strict_validation_failed_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "strict_validation_ok", false);
    let strict_code_index_ready = !strict_validation_failed_from_apply_report
        && (strict_code_index_gate_ready || strict_validation_ok_from_apply_report);
    let (runtime_open_plan_path, runtime_open_plan_text) = gui_objective_audit_workflow_artifact(
        workflow_dir,
        goal_text,
        "runtime_open_plan",
        "gui_runtime_open_plan.json",
    );
    let runtime_open_plan_schema_ok = runtime_open_plan_text.is_empty()
        || status_json_string_field(&runtime_open_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_open_plan.v1");
    let runtime_open_plan_report_available = !runtime_open_plan_text.is_empty();
    let runtime_open_plan_ok =
        status_json_top_level_bool_field_has_value(&runtime_open_plan_text, "ok", true)
            || status_json_bool_field_has_value(&runtime_open_plan_text, "open_plan_ready", true);
    let runtime_mount_index_ready =
        status_json_bool_field_has_value(&runtime_open_plan_text, "mount_index_ready", true)
            || status_json_bool_field_has_value(
                &runtime_open_plan_text,
                "open_plan_mount_index_ready",
                true,
            );
    let runtime_open_trigger_ready =
        status_json_bool_field_has_value(&runtime_open_plan_text, "open_trigger_ready", true);
    let runtime_open_window_ready =
        status_json_bool_field_has_value(&runtime_open_plan_text, "window_ready", true)
            || status_json_bool_field_has_value(
                &runtime_open_plan_text,
                "window_index_ready",
                true,
            );
    let runtime_open_plan_blockers =
        status_json_string_array_values(&runtime_open_plan_text, "blockers");
    let runtime_open_plan_ready = runtime_open_plan_schema_ok
        && runtime_open_plan_report_available
        && runtime_open_plan_ok
        && runtime_mount_index_ready
        && runtime_open_trigger_ready
        && runtime_open_window_ready
        && runtime_open_plan_blockers.is_empty();
    let (runtime_contract_path, runtime_contract_text) = gui_objective_audit_workflow_artifact(
        workflow_dir,
        goal_text,
        "runtime_evidence_contract",
        "gui_runtime_evidence_contract.json",
    );
    let runtime_contract_schema_ok = runtime_contract_text.is_empty()
        || status_json_string_field(&runtime_contract_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_evidence_contract.v1");
    let runtime_contract_report_available = !runtime_contract_text.is_empty();
    let runtime_evidence_ready =
        status_json_bool_field_has_value(&runtime_contract_text, "runtime_evidence_ready", true);
    let runtime_contract_code_passed =
        status_json_bool_field_has_value(&runtime_contract_text, "code_passed", true);
    let runtime_contract_open_plan_ready =
        status_json_bool_field_has_value(&runtime_contract_text, "open_plan_ready", true);
    let runtime_contract_forbids_playable_claim = runtime_contract_text
        .contains("claims that generated GUI is playable while runtime_evidence_ready=false")
        || runtime_contract_text.contains("Do not claim playable GUI acceptance");
    let runtime_contract_ready = runtime_contract_schema_ok
        && runtime_contract_report_available
        && runtime_contract_code_passed
        && runtime_contract_open_plan_ready
        && (runtime_evidence_ready || runtime_contract_forbids_playable_claim);
    let (playability_gate_path, playability_gate_text) = gui_objective_audit_workflow_artifact(
        workflow_dir,
        goal_text,
        "playability_gate",
        "gui_playability_gate.json",
    );
    let playability_gate_schema_ok = playability_gate_text.is_empty()
        || status_json_string_field(&playability_gate_text, "schema").as_deref()
            == Some("hoi4skill.gui_playability_gate.v1");
    let playability_gate_report_available = !playability_gate_text.is_empty();
    let playability_gate_ready = playability_gate_schema_ok
        && playability_gate_report_available
        && status_json_bool_field_has_value(&playability_gate_text, "playable_ready", true);
    let (runtime_manifest_path, runtime_manifest_text) = gui_objective_audit_workflow_artifact(
        workflow_dir,
        goal_text,
        "runtime_evidence_manifest",
        "gui_runtime_evidence_manifest.json",
    );
    let runtime_manifest_schema_ok = runtime_manifest_text.is_empty()
        || status_json_string_field(&runtime_manifest_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_evidence_manifest.v1");
    let runtime_manifest_report_available = !runtime_manifest_text.is_empty();
    let runtime_manifest_ready = runtime_manifest_schema_ok
        && runtime_manifest_report_available
        && status_json_bool_field_has_value(&runtime_manifest_text, "runtime_manifest_ready", true);
    let machine_runtime_evidence_ready = status_json_bool_field_has_value(
        &runtime_manifest_text,
        "machine_runtime_evidence_ready",
        true,
    ) || status_json_bool_field_has_value(
        &runtime_manifest_text,
        "runtime_evidence_ready",
        true,
    );
    let runtime_manifest_playable_ready =
        status_json_bool_field_has_value(&runtime_manifest_text, "playable_ready", true);
    let playable_ready = playability_gate_ready
        || runtime_manifest_ready
            && machine_runtime_evidence_ready
            && runtime_manifest_playable_ready;
    let (gfx_audit_path, gfx_audit_text) =
        gui_objective_audit_gfx_audit_artifact(workflow_dir, &apply_report_text);
    let gfx_audit_report_available = !gfx_audit_text.is_empty();
    let gfx_audit_ok_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "gfx_audit_ok", true);
    let gfx_audit_failed_from_apply_report =
        status_json_bool_field_has_value(&apply_report_text, "gfx_audit_ok", false);
    let gfx_audit_schema_ok = gfx_audit_text.is_empty()
        || status_json_string_field(&gfx_audit_text, "schema").as_deref()
            == Some("hoi4skill.gfx_audit.v1");
    let gfx_missing_sprites_count =
        status_json_i64_field(&gfx_audit_text, "missing_sprites_count").unwrap_or(0);
    let gfx_missing_textures_count =
        status_json_i64_field(&gfx_audit_text, "missing_textures_count").unwrap_or(0);
    let gfx_orphan_sprites_count =
        status_json_i64_field(&gfx_audit_text, "orphan_sprites_count").unwrap_or(0);
    let gfx_unregistered_images_count =
        status_json_i64_field(&gfx_audit_text, "unregistered_images_count").unwrap_or(0);
    let gfx_audit_problem_count = [
        gfx_missing_sprites_count,
        gfx_missing_textures_count,
        gfx_orphan_sprites_count,
        gfx_unregistered_images_count,
    ]
    .into_iter()
    .filter(|value| *value > 0)
    .sum::<i64>();
    let gfx_audit_ready = if gfx_audit_report_available {
        gfx_audit_schema_ok && gfx_audit_problem_count == 0
    } else {
        !gfx_audit_failed_from_apply_report
            && (apply_report_text.is_empty() || gfx_audit_ok_from_apply_report || !generated_ready)
    };
    let (ai_context_contract_path, ai_context_contract_text) =
        gui_objective_audit_workflow_artifact(
            workflow_dir,
            goal_text,
            "ai_context_contract",
            "gui_ai_context_contract.json",
        );
    let ai_context_contract_report_available = !ai_context_contract_text.is_empty();
    let ai_context_contract_schema_ok = ai_context_contract_text.is_empty()
        || status_json_string_field(&ai_context_contract_text, "schema").as_deref()
            == Some("hoi4skill.gui_ai_context_contract.v1");
    let ai_context_contract_ready =
        ai_context_contract_schema_ok && gui_ai_context_contract_ready(&ai_context_contract_text);
    let ai_context_final_write_allowed = status_json_bool_field_has_value(
        &ai_context_contract_text,
        "final_clausewitz_write_allowed",
        true,
    );
    let ai_context_blocking_count =
        status_json_i64_field(&ai_context_contract_text, "blocking_count").unwrap_or(0);
    let (related_code_context_path, related_code_context_text) =
        gui_objective_audit_workflow_artifact(
            workflow_dir,
            goal_text,
            "related_code_context",
            "gui_related_code_context.json",
        );
    let related_code_context_report_available = !related_code_context_text.is_empty();
    let related_code_context_schema_ok = related_code_context_text.is_empty()
        || status_json_string_field(&related_code_context_text, "schema").as_deref()
            == Some("hoi4skill.gui_related_code_context.v1");
    let related_code_context_query_count =
        status_json_i64_field(&related_code_context_text, "query_count").unwrap_or(0);
    let related_code_context_candidate_count =
        status_json_i64_field(&related_code_context_text, "candidate_count").unwrap_or_else(|| {
            status_json_string_array_values(&related_code_context_text, "related_code").len() as i64
        });
    let related_code_context_ready = related_code_context_schema_ok
        && gui_related_code_context_ready(&related_code_context_text);
    let (repair_context_path, repair_context_text) = gui_objective_audit_workflow_artifact(
        workflow_dir,
        goal_text,
        "repair_context",
        "gui_repair_context.json",
    );
    let repair_context_report_available = !repair_context_text.is_empty();
    let repair_context_schema_ok = repair_context_text.is_empty()
        || status_json_string_field(&repair_context_text, "schema").as_deref()
            == Some("hoi4skill.gui_repair_loop.v1");
    let repair_context_ready =
        repair_context_schema_ok && gui_repair_context_safety_ready(&repair_context_text);
    let repair_needed =
        status_json_top_level_bool_field_has_value(&repair_context_text, "repair_needed", true);
    let repair_item_count =
        status_json_i64_field(&repair_context_text, "repair_item_count").unwrap_or(0);
    let mut recommended_syntax = gui_objective_audit_recommended_syntax(
        gui_file_ready,
        gfx_file_ready,
        scripted_gui_ready,
        scripted_effect_ready,
        workflow_text,
        one_shot_text,
    );
    for value in output_audit_recommended_syntax {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_gfx_recommended_syntax(
        gfx_missing_sprites_count,
        gfx_missing_textures_count,
        gfx_orphan_sprites_count,
        gfx_unregistered_images_count,
    ) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_final_check_recommended_syntax(
        output_audit_failed_from_report || output_audit_failed_from_apply_report,
        text_alignment_missing_count,
        text_alignment_failed_from_apply_report,
        strict_validation_failed_from_apply_report,
    ) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_runtime_recommended_syntax(
        runtime_open_plan_ready,
        runtime_open_trigger_ready,
        runtime_mount_index_ready,
        runtime_contract_ready,
        runtime_evidence_ready,
    ) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_playable_recommended_syntax(
        require_playable,
        playable_ready,
        playability_gate_report_available,
        runtime_manifest_report_available,
    ) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_input_contract_recommended_syntax(&input_contract) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    for value in gui_objective_audit_context_recommended_syntax(
        ai_context_contract_ready,
        related_code_context_ready,
        repair_context_ready,
    ) {
        push_capped_unique(&mut recommended_syntax, value, 128);
    }
    let recommended_syntax_ready = generated_ready
        || !recommended_syntax.is_empty()
        || workflow_text.contains("recommended_game_code");
    let syntax_and_file_error_diagnostics_ready = generated_ready
        || safe_blocked && (questions_ready || recommended_syntax_ready)
        || output_audit_diagnostics_ready && !output_audit_text.is_empty()
        || !gfx_audit_ready && !gfx_audit_text.is_empty()
        || !recommended_syntax.is_empty();
    let playable_boundary_ready = runtime_contract_ready
        || one_shot_text.contains("\"playability_boundary\"")
        || goal_text.contains("\"runtime_contract_written\": true");
    let mut requirements = vec![
        (
            "structured_intent",
            !workflow_text.is_empty() && workflow_schema_ok,
            "gui_request_workflow.json",
        ),
        (
            "four_input_contract",
            input_contract.ready,
            "target mod, parent/style source, game root, and GUI request text/input are all present",
        ),
        (
            "gui_file_output",
            gui_file_ready || safe_blocked,
            "changed_files contains interface/*.gui or safe_blocked",
        ),
        (
            "gfx_output",
            (gfx_file_ready && gfx_audit_ready) || safe_blocked,
            "changed_files contains interface/*.gfx/gfx asset and gfx_audit is clean, or safe_blocked",
        ),
        (
            "gfx_audit",
            gfx_audit_ready,
            "gfx_audit.json has zero missing/unregistered/orphan sprite problems, or apply_gui_intent.final_check.gfx_audit_ok=true",
        ),
        (
            "script_output",
            script_file_ready || safe_blocked,
            "changed_files contains common/scripted_guis or common/scripted_effects",
        ),
        (
            "style_reuse",
            style_reuse_ready,
            "gui_goal_gate.checks.style_reuse_ready",
        ),
        (
            "resource_resolution",
            resource_resolution_ready,
            "gui_resource_resolution_gate.ok",
        ),
        (
            "text_alignment",
            text_alignment_ready,
            "gui_text_alignment_gate.ok",
        ),
        (
            "strict_code_index",
            strict_code_index_ready,
            "apply_gui_intent.final_check_ok + strict_validation_ok",
        ),
        (
            "gui_output_audit",
            output_audit_ready,
            "apply_gui_intent.output_audit_ok",
        ),
        (
            "unknown_blocking",
            unknown_blockers_ready,
            "gui_unknown_blockers_gate.ok",
        ),
        (
            "ai_context_contract",
            ai_context_contract_ready,
            "gui_ai_context_contract.json proves the AI saw allowed edit surfaces, forbidden raw Clausewitz output, related-code context, and write boundary",
        ),
        (
            "related_code_context",
            related_code_context_ready,
            "gui_related_code_context.json provides semantic indexed candidates or explicit no-query evidence",
        ),
        (
            "repair_context",
            repair_context_ready,
            "gui_repair_context.json constrains AI repair output and forbids unverified final Clausewitz code",
        ),
        (
            "no_guessed_code_saved",
            no_guess_write_ready,
            "changed_files empty when safe_blocked",
        ),
        (
            "syntax_file_error_diagnostics",
            syntax_and_file_error_diagnostics_ready,
            "questions/recommended_syntax/gui_output_audit.blockers",
        ),
        (
            "recommended_correct_syntax",
            recommended_syntax_ready,
            "recommended_syntax/recommended_game_code",
        ),
        (
            "runtime_open_plan",
            runtime_open_plan_ready || safe_blocked,
            "gui_runtime_open_plan.json names window, mount index, and open trigger/click target",
        ),
        (
            "runtime_evidence_contract",
            runtime_contract_ready || safe_blocked,
            "gui_runtime_evidence_contract.json prevents playable claims without machine runtime evidence",
        ),
        (
            "playability_boundary",
            playable_boundary_ready,
            "playability_boundary/runtime contract",
        ),
    ];
    if require_playable || playability_gate_report_available || runtime_manifest_report_available {
        requirements.push((
            "playable_evidence",
            playable_ready,
            "gui_playability_gate.playable_ready or gui_runtime_evidence_manifest runtime_manifest_ready+machine_runtime_evidence_ready+playable_ready",
        ));
    }
    let passed = requirements.iter().filter(|(_, ok, _)| *ok).count();
    let total = requirements.len();
    let completion_percent = if total == 0 { 0 } else { passed * 100 / total };
    let output_bundle_ready = generated_ready
        && gui_file_ready
        && gfx_file_ready
        && script_file_ready
        && code_delivery_ready;
    let ok = if require_generated {
        output_bundle_ready
            && input_contract.ready
            && style_reuse_ready
            && resource_resolution_ready
            && text_alignment_ready
            && strict_code_index_ready
            && output_audit_ready
            && gfx_audit_ready
            && ai_context_contract_ready
            && related_code_context_ready
            && repair_context_ready
            && runtime_open_plan_ready
            && runtime_contract_ready
            && (!require_playable || playable_ready)
            && unknown_blockers_ready
    } else {
        (output_bundle_ready
            || safe_blocked && syntax_and_file_error_diagnostics_ready && no_guess_write_ready)
            && input_contract.ready
            && ai_context_contract_ready
            && related_code_context_ready
            && repair_context_ready
            && (!require_playable || playable_ready)
    };
    let blockers = requirements
        .iter()
        .filter_map(|(id, ready, _)| {
            if *ready {
                None
            } else {
                Some(format!("{id}_not_ready"))
            }
        })
        .collect::<Vec<_>>();
    let status = if ok && output_bundle_ready {
        "output_bundle_ready"
    } else if ok && safe_blocked {
        "safe_blocked_with_diagnostics"
    } else {
        "objective_incomplete"
    };
    let requirement_json = requirements
        .iter()
        .map(|(id, ready, evidence)| {
            format!(
                "    {{\"id\": {}, \"ready\": {}, \"evidence\": {}}}",
                json_str(id),
                json_bool(*ready),
                json_str(evidence)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_objective_audit.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"require_generated\": {},\n  \"require_playable\": {},\n  \"completion_percent\": {},\n  \"passed_requirement_count\": {},\n  \"total_requirement_count\": {},\n  \"workflow_dir\": {},\n  \"one_shot\": {},\n  \"workflow_report\": {},\n  \"goal_gate\": {},\n  \"gui_output_audit\": {},\n  \"text_alignment\": {},\n  \"strict_validation\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_evidence_contract\": {},\n  \"playability_gate\": {},\n  \"runtime_evidence_manifest\": {},\n  \"gfx_audit\": {},\n  \"ai_context_contract\": {},\n  \"related_code_context\": {},\n  \"repair_context\": {},\n  \"schemas\": {{\"one_shot_schema_ok\": {}, \"workflow_schema_ok\": {}, \"goal_schema_ok\": {}, \"gfx_audit_schema_ok\": {}, \"ai_context_contract_schema_ok\": {}, \"related_code_context_schema_ok\": {}, \"repair_context_schema_ok\": {}, \"runtime_open_plan_schema_ok\": {}, \"runtime_contract_schema_ok\": {}, \"playability_gate_schema_ok\": {}, \"runtime_manifest_schema_ok\": {}}},\n  \"input_contract_ready\": {},\n  \"target_mod_ready\": {},\n  \"target_mod_root\": {},\n  \"game_root_ready\": {},\n  \"game_root\": {},\n  \"parent_style_source_ready\": {},\n  \"parent_style_source_count\": {},\n  \"parent_style_sources\": {},\n  \"gui_request_ready\": {},\n  \"gui_request_source\": {},\n  \"missing_inputs\": {},\n  \"generated_ready\": {},\n  \"safe_blocked\": {},\n  \"output_bundle_ready\": {},\n  \"gui_file_ready\": {},\n  \"gfx_file_ready\": {},\n  \"gfx_audit_ready\": {},\n  \"gfx_audit_report_available\": {},\n  \"gfx_audit_ok_from_apply_report\": {},\n  \"gfx_audit_problem_count\": {},\n  \"gfx_missing_sprites_count\": {},\n  \"gfx_missing_textures_count\": {},\n  \"gfx_orphan_sprites_count\": {},\n  \"gfx_unregistered_images_count\": {},\n  \"ai_context_contract_ready\": {},\n  \"ai_context_contract_report_available\": {},\n  \"ai_context_final_write_allowed\": {},\n  \"ai_context_blocking_count\": {},\n  \"related_code_context_ready\": {},\n  \"related_code_context_report_available\": {},\n  \"related_code_context_query_count\": {},\n  \"related_code_context_candidate_count\": {},\n  \"repair_context_ready\": {},\n  \"repair_context_report_available\": {},\n  \"repair_needed\": {},\n  \"repair_item_count\": {},\n  \"gui_output_audit_ready\": {},\n  \"gui_output_audit_report_available\": {},\n  \"gui_output_audit_ok_from_apply_report\": {},\n  \"text_alignment_ready\": {},\n  \"text_alignment_report_available\": {},\n  \"text_alignment_ok_from_apply_report\": {},\n  \"text_alignment_missing_count\": {},\n  \"strict_code_index_ready\": {},\n  \"strict_validation_report_available\": {},\n  \"strict_validation_ok_from_apply_report\": {},\n  \"runtime_open_plan_ready\": {},\n  \"runtime_open_plan_report_available\": {},\n  \"runtime_mount_index_ready\": {},\n  \"runtime_open_trigger_ready\": {},\n  \"runtime_open_window_ready\": {},\n  \"runtime_contract_ready\": {},\n  \"runtime_contract_report_available\": {},\n  \"runtime_evidence_ready\": {},\n  \"runtime_contract_forbids_playable_claim\": {},\n  \"playable_ready\": {},\n  \"playability_gate_ready\": {},\n  \"playability_gate_report_available\": {},\n  \"runtime_manifest_ready\": {},\n  \"runtime_manifest_report_available\": {},\n  \"machine_runtime_evidence_ready\": {},\n  \"runtime_manifest_playable_ready\": {},\n  \"script_file_ready\": {},\n  \"scripted_gui_ready\": {},\n  \"scripted_effect_ready\": {},\n  \"syntax_and_file_error_diagnostics_ready\": {},\n  \"recommended_syntax_ready\": {},\n  \"no_guessed_code_saved\": {},\n  \"changed_files\": {},\n  \"recommended_syntax\": {},\n  \"requirements\": [\n{}\n  ],\n  \"blockers\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(require_generated),
        json_bool(require_playable),
        completion_percent,
        passed,
        total,
        json_str(&workflow_dir.display().to_string()),
        json_optional_str(one_shot.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(workflow_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(goal_gate.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(output_audit_evidence_path.as_deref()),
        json_optional_str(text_alignment_path.as_deref()),
        json_optional_str(strict_validation_path.as_deref()),
        json_optional_str(runtime_open_plan_path.as_deref()),
        json_optional_str(runtime_contract_path.as_deref()),
        json_optional_str(playability_gate_path.as_deref()),
        json_optional_str(runtime_manifest_path.as_deref()),
        json_optional_str(gfx_audit_path.as_deref()),
        json_optional_str(ai_context_contract_path.as_deref()),
        json_optional_str(related_code_context_path.as_deref()),
        json_optional_str(repair_context_path.as_deref()),
        json_bool(one_shot_schema_ok),
        json_bool(workflow_schema_ok),
        json_bool(goal_schema_ok),
        json_bool(gfx_audit_schema_ok),
        json_bool(ai_context_contract_schema_ok),
        json_bool(related_code_context_schema_ok),
        json_bool(repair_context_schema_ok),
        json_bool(runtime_open_plan_schema_ok),
        json_bool(runtime_contract_schema_ok),
        json_bool(playability_gate_schema_ok),
        json_bool(runtime_manifest_schema_ok),
        json_bool(input_contract.ready),
        json_bool(input_contract.target_mod_ready),
        json_optional_str(input_contract.target_mod_root.as_deref()),
        json_bool(input_contract.game_root_ready),
        json_optional_str(input_contract.game_root.as_deref()),
        json_bool(input_contract.parent_style_source_ready),
        input_contract.parent_style_sources.len(),
        json_array(&input_contract.parent_style_sources),
        json_bool(input_contract.gui_request_ready),
        json_optional_str(input_contract.gui_request_source.as_deref()),
        json_array(&input_contract.missing_inputs),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_bool(output_bundle_ready),
        json_bool(gui_file_ready),
        json_bool(gfx_file_ready),
        json_bool(gfx_audit_ready),
        json_bool(gfx_audit_report_available),
        json_bool(gfx_audit_ok_from_apply_report),
        gfx_audit_problem_count,
        gfx_missing_sprites_count,
        gfx_missing_textures_count,
        gfx_orphan_sprites_count,
        gfx_unregistered_images_count,
        json_bool(ai_context_contract_ready),
        json_bool(ai_context_contract_report_available),
        json_bool(ai_context_final_write_allowed),
        ai_context_blocking_count,
        json_bool(related_code_context_ready),
        json_bool(related_code_context_report_available),
        related_code_context_query_count,
        related_code_context_candidate_count,
        json_bool(repair_context_ready),
        json_bool(repair_context_report_available),
        json_bool(repair_needed),
        repair_item_count,
        json_bool(output_audit_ready),
        json_bool(output_audit_report_available),
        json_bool(output_audit_ok_from_apply_report),
        json_bool(text_alignment_ready),
        json_bool(text_alignment_report_available),
        json_bool(text_alignment_ok_from_apply_report),
        text_alignment_missing_count,
        json_bool(strict_code_index_ready),
        json_bool(strict_validation_report_available),
        json_bool(strict_validation_ok_from_apply_report),
        json_bool(runtime_open_plan_ready),
        json_bool(runtime_open_plan_report_available),
        json_bool(runtime_mount_index_ready),
        json_bool(runtime_open_trigger_ready),
        json_bool(runtime_open_window_ready),
        json_bool(runtime_contract_ready),
        json_bool(runtime_contract_report_available),
        json_bool(runtime_evidence_ready),
        json_bool(runtime_contract_forbids_playable_claim),
        json_bool(playable_ready),
        json_bool(playability_gate_ready),
        json_bool(playability_gate_report_available),
        json_bool(runtime_manifest_ready),
        json_bool(runtime_manifest_report_available),
        json_bool(machine_runtime_evidence_ready),
        json_bool(runtime_manifest_playable_ready),
        json_bool(script_file_ready),
        json_bool(scripted_gui_ready),
        json_bool(scripted_effect_ready),
        json_bool(syntax_and_file_error_diagnostics_ready),
        json_bool(recommended_syntax_ready),
        json_bool(no_guess_write_ready),
        json_array(&changed_files),
        json_array(&recommended_syntax),
        requirement_json,
        json_array(&blockers),
        json_array(&[
            "Do not claim the updated GUI objective unless gui_objective_audit.ok=true.".to_string(),
            "If output_bundle_ready=false, inspect recommended_syntax and changed_files before asking AI to edit intent.".to_string(),
            "Safe-blocked means diagnostics are ready; it is not a generated GUI bundle.".to_string(),
        ]),
    )
}

pub(super) fn gui_objective_audit_changed_files(
    one_shot_text: &str,
    goal_text: &str,
) -> Vec<String> {
    let mut changed = status_json_string_array_values(goal_text, "changed_files");
    changed.extend(status_json_string_array_values(
        one_shot_text,
        "goal_changed_files",
    ));
    changed.extend(status_json_string_array_values(
        one_shot_text,
        "changed_files",
    ));
    changed = changed
        .into_iter()
        .map(|path| path.replace('\\', "/"))
        .collect::<Vec<_>>();
    changed.sort();
    changed.dedup();
    changed
}

#[derive(Clone, Debug, Default)]
pub struct GuiObjectiveInputContract {
    pub ready: bool,
    pub target_mod_ready: bool,
    pub target_mod_root: Option<String>,
    pub game_root_ready: bool,
    pub game_root: Option<String>,
    pub parent_style_source_ready: bool,
    pub parent_style_sources: Vec<String>,
    pub gui_request_ready: bool,
    pub gui_request_source: Option<String>,
    pub missing_inputs: Vec<String>,
}

pub(super) fn gui_objective_audit_input_contract(
    one_shot_text: &str,
    workflow_text: &str,
    goal_text: &str,
    apply_text: &str,
) -> GuiObjectiveInputContract {
    let one_shot_ready =
        status_json_bool_field_has_value(one_shot_text, "all_four_inputs_ready", true)
            || status_json_bool_field_has_value(one_shot_text, "user_input_contract", true)
            || status_json_bool_field_has_value(one_shot_text, "one_shot_inputs_present", true)
            || status_json_bool_field_has_value(goal_text, "one_shot_inputs_present", true);
    let target_mod_root = status_json_string_field(one_shot_text, "target_mod_root")
        .or_else(|| status_json_string_field(workflow_text, "target_mod_root"))
        .or_else(|| status_json_string_field(goal_text, "target_mod_root"))
        .or_else(|| status_json_string_field(one_shot_text, "mod_root"))
        .or_else(|| status_json_string_field(workflow_text, "mod_root"))
        .or_else(|| status_json_string_field(goal_text, "mod_root"))
        .or_else(|| status_json_string_field(apply_text, "mod_root"));
    let game_root = status_json_string_field(one_shot_text, "game_root")
        .or_else(|| status_json_string_field(workflow_text, "game_root"))
        .or_else(|| status_json_string_field(goal_text, "game_root"))
        .or_else(|| status_json_string_field(apply_text, "game_root"));
    let mut parent_style_sources = Vec::new();
    for key in [
        "style_mods",
        "style_sources",
        "parent_style_sources",
        "style_template_parent_mods",
        "source_manifest_parent_mods",
    ] {
        parent_style_sources.extend(status_json_string_array_values(one_shot_text, key));
        parent_style_sources.extend(status_json_string_array_values(workflow_text, key));
        parent_style_sources.extend(status_json_string_array_values(goal_text, key));
    }
    parent_style_sources.sort();
    parent_style_sources.dedup();
    let gui_request_source =
        if status_json_bool_field_has_value(one_shot_text, "request_present", true)
            || status_json_string_field(workflow_text, "request")
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
        {
            status_json_string_field(one_shot_text, "request_source")
                .or_else(|| Some("workflow.request".to_string()))
        } else {
            status_json_string_field(apply_text, "text_source")
                .filter(|path| Path::new(path).is_file())
                .map(|path| format!("text_source:{path}"))
        };
    let target_mod_ready = one_shot_ready
        || target_mod_root
            .as_deref()
            .is_some_and(|path| Path::new(path).is_dir());
    let game_root_ready = one_shot_ready
        || game_root
            .as_deref()
            .is_some_and(|path| Path::new(path).is_dir());
    let parent_style_source_ready = one_shot_ready
        || parent_style_sources
            .iter()
            .any(|path| Path::new(path).is_dir());
    let gui_request_ready = one_shot_ready || gui_request_source.is_some();
    let mut missing_inputs = Vec::new();
    if !target_mod_ready {
        missing_inputs.push("target_mod_root".to_string());
    }
    if !parent_style_source_ready {
        missing_inputs.push("parent_style_source".to_string());
    }
    if !game_root_ready {
        missing_inputs.push("game_root".to_string());
    }
    if !gui_request_ready {
        missing_inputs.push("gui_request_text_or_input".to_string());
    }
    GuiObjectiveInputContract {
        ready: target_mod_ready
            && parent_style_source_ready
            && game_root_ready
            && gui_request_ready,
        target_mod_ready,
        target_mod_root,
        game_root_ready,
        game_root,
        parent_style_source_ready,
        parent_style_sources,
        gui_request_ready,
        gui_request_source,
        missing_inputs,
    }
}

pub(super) fn gui_objective_audit_workflow_artifact(
    workflow_dir: &Path,
    goal_text: &str,
    key: &str,
    file_name: &str,
) -> (Option<String>, String) {
    if let Some(value) = status_json_string_field(goal_text, key) {
        let path = PathBuf::from(&value);
        let path = if path.is_absolute() {
            path
        } else {
            workflow_dir.join(path)
        };
        if let Ok(text) = read_utf8_lossy(&path) {
            return (Some(path.display().to_string()), text);
        }
        return (Some(path.display().to_string()), String::new());
    }
    let direct = workflow_dir.join(file_name);
    if let Ok(text) = read_utf8_lossy(&direct) {
        return (Some(direct.display().to_string()), text);
    }
    (None, String::new())
}

pub(super) fn gui_objective_audit_gfx_audit_artifact(
    workflow_dir: &Path,
    apply_report_text: &str,
) -> (Option<String>, String) {
    gui_objective_audit_final_check_artifact(workflow_dir, apply_report_text, "gfx_audit.json")
}

pub(super) fn gui_objective_audit_final_check_artifact(
    workflow_dir: &Path,
    apply_report_text: &str,
    file_name: &str,
) -> (Option<String>, String) {
    let direct = workflow_dir.join(file_name);
    if let Ok(text) = read_utf8_lossy(&direct) {
        return (Some(direct.display().to_string()), text);
    }
    for candidate in status_json_string_array_values(apply_report_text, "artifacts") {
        let normalized = candidate.replace('\\', "/");
        let wanted_suffix = format!("/{file_name}");
        if !normalized.ends_with(&wanted_suffix) && normalized != file_name {
            continue;
        }
        let path = PathBuf::from(&candidate);
        let path = if path.is_absolute() {
            path
        } else {
            workflow_dir.join(path)
        };
        if let Ok(text) = read_utf8_lossy(&path) {
            return (Some(path.display().to_string()), text);
        }
        return (Some(path.display().to_string()), String::new());
    }
    (None, String::new())
}

pub(super) fn gui_objective_audit_recommended_syntax(
    gui_file_ready: bool,
    gfx_file_ready: bool,
    scripted_gui_ready: bool,
    scripted_effect_ready: bool,
    workflow_text: &str,
    one_shot_text: &str,
) -> Vec<String> {
    let mut values = Vec::new();
    if gui_file_ready && !gfx_file_ready {
        values.push("Register GUI sprites in interface/<name>_sprites.gfx: spriteTypes = { spriteType = { name = \"GFX_name\" texturefile = \"gfx/interface/name.dds\" } }".to_string());
    }
    if gui_file_ready && !scripted_gui_ready {
        values.push("Register the window in common/scripted_guis/<id>.txt with the generated window_name and an open trigger/effect path.".to_string());
    }
    let action_requested = workflow_text.contains("\"action_intent\"")
        && (workflow_text.contains("\"requested\": true")
            || workflow_text.contains("scripted_effect")
            || workflow_text.contains("generated_click_effect"));
    if action_requested && !scripted_effect_ready {
        values.push("Register click behavior in common/scripted_effects/<id>.txt, then reference that effect from the scripted_gui button/effect path.".to_string());
    }
    if workflow_text.contains("unknown_parent_window_token_mount")
        || one_shot_text.contains("unknown_parent_window_token_mount")
    {
        values.push("Use an indexed parent_window_token from gui_mount_catalog.json; do not invent a mount token.".to_string());
    }
    if workflow_text.contains("unknown_decision_category_mount")
        || one_shot_text.contains("unknown_decision_category_mount")
    {
        values.push("Use an indexed decision category id or create it through the decision writer before mounting GUI there.".to_string());
    }
    if workflow_text.contains("unresolved_country_or_cosmetic_tag_reference")
        || one_shot_text.contains("unresolved_country_or_cosmetic_tag_reference")
    {
        values.push("Use an indexed country or cosmetic tag from the code index before emitting tag-scoped GUI code.".to_string());
    }
    values.sort();
    values.dedup();
    values
}

pub(super) fn gui_objective_audit_gfx_recommended_syntax(
    missing_sprites_count: i64,
    missing_textures_count: i64,
    orphan_sprites_count: i64,
    unregistered_images_count: i64,
) -> Vec<String> {
    let mut values = Vec::new();
    if missing_sprites_count > 0 {
        values.push("For every missing GUI sprite reference, either register an indexed spriteType in interface/<name>_sprites.gfx or replace the GUI/focus/event reference with an existing GFX_* sprite from the code index.".to_string());
    }
    if missing_textures_count > 0 {
        values.push("For every missing GUI texturefile, create/copy the referenced DDS/TGA under gfx/interface/... or change texturefile to an existing image path proven by gfx-audit.".to_string());
    }
    if unregistered_images_count > 0 {
        values.push("For every loose GUI image file, add a matching spriteTypes.spriteType entry in interface/*.gfx before referencing it from GUI code.".to_string());
    }
    if orphan_sprites_count > 0 {
        values.push("For every orphan GUI spriteType, either remove the unused sprite registration or deliberately reference that GFX_* id from the generated interface/focus/event code.".to_string());
    }
    values
}

pub(super) fn gui_objective_audit_final_check_recommended_syntax(
    output_audit_failed: bool,
    text_alignment_missing_count: i64,
    text_alignment_failed: bool,
    strict_validation_failed: bool,
) -> Vec<String> {
    let mut values = Vec::new();
    if output_audit_failed {
        values.push("Open gui-output-audit blockers before saving generated GUI code: fix missing scripted_gui registration, missing interface button/window names, unsupported controls, and style/resource mismatches, then rerun gui-output-audit --require-passed.".to_string());
    }
    if text_alignment_failed || text_alignment_missing_count > 0 {
        values.push("Preserve every user-provided visible GUI text in localisation or interface text fields; rerun check-text-alignment until text_alignment_missing_count is 0.".to_string());
    }
    if strict_validation_failed {
        values.push("Open validation_strict_code_index.json and fix every unknown effect, trigger, modifier, sprite, picture, tag, localisation, and Clausewitz syntax error before claiming final GUI output.".to_string());
    }
    values
}

pub(super) fn gui_objective_audit_runtime_recommended_syntax(
    runtime_open_plan_ready: bool,
    runtime_open_trigger_ready: bool,
    runtime_mount_index_ready: bool,
    runtime_contract_ready: bool,
    runtime_evidence_ready: bool,
) -> Vec<String> {
    let mut values = Vec::new();
    if !runtime_open_plan_ready {
        values.push("Write gui_runtime_open_plan.json with gui-runtime-open-plan: include the generated window_name, an indexed mount/window route, and a real open_flag/open_effect/click_target inferred from generated scripted_gui/scripted_effects or selected by the user.".to_string());
    }
    if !runtime_open_trigger_ready {
        values.push("Do not claim the GUI can open until the runtime open plan has an open trigger: open_flag, open_effect, or click_target must resolve to generated or indexed code.".to_string());
    }
    if !runtime_mount_index_ready {
        values.push("Resolve the runtime mount route against indexed GUI/scripted code before testing: parent_window_token, map_window, decision_category, decision_id, and window_name must be indexed or safely blocked with questions.".to_string());
    }
    if !runtime_contract_ready {
        values.push("Write gui_runtime_evidence_contract.json so code acceptance cannot be confused with playable acceptance; missing log/screenshot/click evidence must stay listed as missing_evidence.".to_string());
    } else if !runtime_evidence_ready {
        values.push("Generated GUI code may be accepted, but do not claim playable_ready until runtime_evidence_ready=true or gui-playability-gate.playable_ready=true.".to_string());
    }
    values
}

pub(super) fn gui_objective_audit_playable_recommended_syntax(
    require_playable: bool,
    playable_ready: bool,
    playability_gate_report_available: bool,
    runtime_manifest_report_available: bool,
) -> Vec<String> {
    let mut values = Vec::new();
    if require_playable && !playable_ready {
        if !playability_gate_report_available {
            values.push("Run gui-playability-gate with gui_error_regression.json and gui_visual_smoke.json, and require playable_ready=true before using gui-objective-audit --require-playable.".to_string());
        }
        if !runtime_manifest_report_available {
            values.push("Run gui-runtime-evidence-manifest after collecting machine runtime evidence so runtime_manifest_ready, machine_runtime_evidence_ready, and playable_ready can be verified.".to_string());
        }
        if playability_gate_report_available || runtime_manifest_report_available {
            values.push("Playable delivery is still blocked: inspect gui_playability_gate.json and gui_runtime_evidence_manifest.json, then fix every missing runtime screenshot/log/click/state/text-fit/game-smoke evidence item before claiming playable_ready.".to_string());
        }
    } else if !require_playable && !playable_ready {
        values.push("Code delivery may pass without playable evidence, but do not market or report this GUI as playable until gui-playability-gate.playable_ready=true or gui_runtime_evidence_manifest proves machine runtime evidence.".to_string());
    }
    values
}

pub(super) fn gui_objective_audit_input_contract_recommended_syntax(
    contract: &GuiObjectiveInputContract,
) -> Vec<String> {
    let mut values = Vec::new();
    if contract.ready {
        return values;
    }
    if !contract.target_mod_ready {
        values.push("Rerun the GUI workflow with --mod-root <existing target mod>; do not write generated GUI files when the target mod root is missing or unverifiable.".to_string());
    }
    if !contract.parent_style_source_ready {
        values.push("Rerun the GUI workflow with --style-mod/--parent-mod <existing parent GUI style source>; do not invent GUI style, sprites, fonts, or mount tokens without parent-mod evidence.".to_string());
    }
    if !contract.game_root_ready {
        values.push("Rerun the GUI workflow with --game-root <existing Hearts of Iron IV install>; strict-code-index and Clausewitz evidence are invalid without a verified game root.".to_string());
    }
    if !contract.gui_request_ready {
        values.push("Provide the original user GUI request through --text or --input so structured intent and text alignment can be checked against user-visible wording.".to_string());
    }
    values
}

pub(super) fn gui_objective_audit_context_recommended_syntax(
    ai_context_contract_ready: bool,
    related_code_context_ready: bool,
    repair_context_ready: bool,
) -> Vec<String> {
    let mut values = Vec::new();
    if !ai_context_contract_ready {
        values.push("Run gui-request-workflow so gui_ai_context_contract.json proves the AI saw the allowed edit surface, related-code context path, required gates, forbidden raw Clausewitz output, and the current final-write boundary.".to_string());
    }
    if !related_code_context_ready {
        values.push("Run gui-request-related-code-context or gui-request-workflow before repair: every unknown GUI symbol, mount token, sprite, tag, or syntax error must be backed by indexed related code candidates or explicit no-candidate evidence.".to_string());
    }
    if !repair_context_ready {
        values.push("Run gui-repair-loop --workflow-dir <workflow> --require-passed so failed GUI output is packaged with source reports, semantic retrieval evidence, allowed edit surfaces, and final_clausewitz_write_allowed=false before asking AI to repair intent.".to_string());
    }
    values
}

pub fn gui_ai_context_contract_ready(text: &str) -> bool {
    if text.trim().is_empty() {
        return false;
    }
    if status_json_string_field(text, "schema").as_deref()
        != Some("hoi4skill.gui_ai_context_contract.v1")
    {
        return false;
    }
    let allowed_ai_output_ready = status_json_array_has_items(text, "allowed_ai_output")
        && text.contains("hoi4skill.gui_intent.v1")
        && text.contains("never direct Clausewitz");
    let forbidden_ai_output_ready = status_json_array_has_items(text, "forbidden_ai_output")
        && text.contains("raw scripted_gui")
        && text.contains("raw interface .gui");
    let edit_surface_ready = status_json_array_has_items(text, "allowed_edit_surface")
        || status_json_bool_field_has_value(text, "intent_authoring_allowed", false);
    let related_context_ready =
        status_json_string_field(text, "related_code_context").is_some_and(|value| {
            !value.trim().is_empty()
                && value
                    .replace('\\', "/")
                    .ends_with("gui_related_code_context.json")
        });
    let required_gates_ready = status_json_array_has_items(text, "required_gates")
        && text.contains("apply-gui-intent --execute --final-check")
        && text.contains("strict-code-index");
    let stop_conditions_ready = status_json_array_has_items(text, "stop_conditions")
        && text.contains("Do not accept final GUI code directly from the AI");
    let ok = status_json_top_level_bool_field_has_value(text, "ok", true);
    let blocked = status_json_top_level_bool_field_has_value(text, "ok", false);
    let final_write_allowed =
        status_json_bool_field_has_value(text, "final_clausewitz_write_allowed", true);
    let final_write_blocked =
        status_json_bool_field_has_value(text, "final_clausewitz_write_allowed", false);
    let blocking_count = status_json_i64_field(text, "blocking_count").unwrap_or(0);
    let blocked_until_verified = status_json_array_has_items(text, "blocked_until_verified");
    let write_boundary_ready = ok && final_write_allowed && blocking_count == 0
        || blocked && final_write_blocked && blocked_until_verified;
    allowed_ai_output_ready
        && forbidden_ai_output_ready
        && edit_surface_ready
        && related_context_ready
        && required_gates_ready
        && stop_conditions_ready
        && write_boundary_ready
}

pub(super) fn gui_related_code_context_ready(text: &str) -> bool {
    if text.trim().is_empty() {
        return false;
    }
    if status_json_top_level_bool_field_has_value(text, "ok", false) {
        return false;
    }
    if status_json_string_field(text, "schema").as_deref()
        != Some("hoi4skill.gui_related_code_context.v1")
    {
        return false;
    }
    let query_count = status_json_i64_field(text, "query_count").unwrap_or(-1);
    let candidate_count = status_json_i64_field(text, "candidate_count").unwrap_or(0);
    let related_code_nonempty = status_json_top_level_array_body(text, "related_code")
        .is_some_and(|body| !body.trim().is_empty());
    let status = top_level_json_string_field(text, "status").unwrap_or_default();
    let explicit_no_query_evidence = query_count == 0
        && (status.contains("no_blocking_related_code_queries")
            || status.contains("no_queries_needed")
            || text.contains("anti_hallucination_rule"));
    (candidate_count > 0 || related_code_nonempty || explicit_no_query_evidence)
        && text.contains("anti_hallucination_rule")
}

pub(super) fn gui_repair_context_safety_ready(text: &str) -> bool {
    !text.trim().is_empty()
        && status_json_string_field(text, "schema").as_deref()
            == Some("hoi4skill.gui_repair_loop.v1")
        && status_json_top_level_bool_field_has_value(text, "repair_context_ready", true)
        && status_json_bool_field_has_value(text, "ai_output_constrained", true)
        && status_json_bool_field_has_value(text, "final_clausewitz_write_allowed", false)
}

#[derive(Clone, Debug)]
pub struct GuiOneShotProbeCleanupSnapshot {
    pub prefix: String,
    pub items: Vec<GuiOneShotProbeCleanupItem>,
    pub staging_root: PathBuf,
    pub staging_root_existed_before: bool,
}

#[derive(Clone, Debug)]
pub struct GuiOneShotProbeCleanupItem {
    pub relative_path: String,
    pub path: PathBuf,
    pub previous_bytes: Option<Vec<u8>>,
}

pub fn gui_one_shot_apply_probe_cleanup(
    output_dir: &Path,
    snapshot: &GuiOneShotProbeCleanupSnapshot,
) -> Result<String, String> {
    let apply_report = output_dir.join("apply_gui_intent.json");
    let apply_text = read_utf8_lossy(&apply_report).unwrap_or_default();
    let mut changed_files = Vec::new();
    for changed in status_json_string_array_values(&apply_text, "changed_files") {
        if !changed_files.contains(&changed) {
            changed_files.push(changed);
        }
    }
    let mut restored_files = Vec::new();
    let mut deleted_files = Vec::new();
    let mut skipped_files = Vec::new();
    let mut blockers = Vec::new();
    for changed in &changed_files {
        if !gui_probe_cleanup_relative_path_safe(changed) {
            blockers.push(format!("unsafe_changed_file_path:{changed}"));
            continue;
        }
        let Some(item) = snapshot
            .items
            .iter()
            .find(|item| item.relative_path == *changed)
        else {
            blockers.push(format!("changed_file_not_in_probe_snapshot:{changed}"));
            continue;
        };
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
                        Err(error) => {
                            blockers.push(format!("delete_failed:{}:{error}", item.relative_path))
                        }
                    }
                } else {
                    skipped_files.push(item.relative_path.clone());
                }
            }
        }
    }
    let mut staging_removed = false;
    let mut staging_skipped = false;
    if snapshot.staging_root.exists() {
        let staging_parent = snapshot
            .staging_root
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(""));
        let canonical_parent = staging_parent.canonicalize().ok();
        let canonical_staging = snapshot.staging_root.canonicalize().ok();
        if canonical_parent
            .as_ref()
            .zip(canonical_staging.as_ref())
            .is_some_and(|(parent, staging)| staging.starts_with(parent))
        {
            match fs::remove_dir_all(&snapshot.staging_root) {
                Ok(()) => staging_removed = true,
                Err(error) => blockers.push(format!(
                    "delete_staging_failed:{}:{error}",
                    snapshot.staging_root.display()
                )),
            }
        } else {
            blockers.push(format!(
                "unsafe_staging_path:{}",
                snapshot.staging_root.display()
            ));
        }
    } else {
        staging_skipped = true;
    }
    let ok = blockers.is_empty();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_probe_cleanup.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"requested\": true,\n  \"prefix\": {},\n  \"apply_report\": {},\n  \"changed_file_count\": {},\n  \"restored_count\": {},\n  \"deleted_count\": {},\n  \"skipped_count\": {},\n  \"blocker_count\": {},\n  \"restored_files\": {},\n  \"deleted_files\": {},\n  \"skipped_files\": {},\n  \"blockers\": {},\n  \"staging_root\": {},\n  \"staging_root_existed_before\": {},\n  \"staging_removed\": {},\n  \"staging_skipped\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok { "cleaned" } else { "cleanup_blocked" }),
        json_bool(ok),
        json_str(&snapshot.prefix),
        json_str(&apply_report.display().to_string()),
        changed_files.len(),
        restored_files.len(),
        deleted_files.len(),
        skipped_files.len(),
        blockers.len(),
        json_array(&restored_files),
        json_array(&deleted_files),
        json_array(&skipped_files),
        json_array(&blockers),
        json_str(&snapshot.staging_root.display().to_string()),
        json_bool(snapshot.staging_root_existed_before),
        json_bool(staging_removed),
        json_bool(staging_skipped),
        json_array(&[
            "Probe cleanup only restores or deletes paths captured before running gui-one-shot-gate.".to_string(),
            "Unexpected changed_files remain blocked instead of being deleted by guess.".to_string(),
        ]),
    ))
}

pub(super) fn gui_probe_cleanup_relative_path_safe(path: &str) -> bool {
    let native = slash_path_to_native(path);
    !path.trim().is_empty()
        && !path.contains("..")
        && native.components().all(|component| {
            !matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
}

pub fn gui_one_shot_write_delivery_report(
    output_dir: &Path,
    one_shot_report: &Path,
    goal_gate: &Path,
    repair_context: &Path,
    require_generated: bool,
    requirements: &GuiOneShotDeliveryRequirements,
) -> Result<(), String> {
    if !one_shot_report.is_file() {
        return Ok(());
    }
    let report = gui_delivery_report_json(
        output_dir,
        one_shot_report,
        goal_gate,
        repair_context,
        requirements.runtime_one_shot.as_deref(),
        &requirements.runtime_repair_context,
        require_generated,
        requirements.require_playable,
        requirements.require_open_plan,
        requirements.require_text_fit_matrix,
    )?;
    let report_path = output_dir.join("gui_delivery_report.json");
    let markdown_path = output_dir.join("gui_delivery_report.md");
    fs::write(&report_path, &report)
        .map_err(|e| format!("write {}: {e}", report_path.display()))?;
    fs::write(&markdown_path, gui_delivery_report_markdown(&report))
        .map_err(|e| format!("write {}: {e}", markdown_path.display()))?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct GuiOneShotDeliveryRequirements {
    pub require_playable: bool,
    pub require_open_plan: bool,
    pub require_text_fit_matrix: bool,
    pub runtime_one_shot: Option<PathBuf>,
    pub runtime_repair_context: PathBuf,
}

pub fn gui_one_shot_write_runtime_evidence_runbook(
    output_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
    requirements: &GuiOneShotDeliveryRequirements,
) -> Result<(), String> {
    let report = gui_runtime_evidence_runbook_json(output_dir, mod_root, game_root, requirements);
    let output = output_dir.join("gui_runtime_evidence_runbook.json");
    fs::write(&output, report).map_err(|e| format!("write {}: {e}", output.display()))
}

pub fn gui_one_shot_write_runtime_automation_pack(
    output_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
) -> Result<(), String> {
    let runtime_output_dir = output_dir.join("gui_runtime_evidence");
    let output = output_dir.join("gui_runtime_automation_pack.json");
    let script_output = output_dir.join("gui_runtime_automation_pack.ps1");
    let evidence_input_template = output_dir.join("gui_runtime_evidence_input.json");
    let (report, script, evidence_template) = gui_runtime_automation_pack_artifacts(
        output_dir,
        mod_root,
        game_root,
        &runtime_output_dir,
        &script_output,
        &evidence_input_template,
        None,
        None,
        None,
        None,
    );
    fs::write(&output, report).map_err(|e| format!("write {}: {e}", output.display()))?;
    fs::write(&script_output, script)
        .map_err(|e| format!("write {}: {e}", script_output.display()))?;
    fs::write(&evidence_input_template, evidence_template)
        .map_err(|e| format!("write {}: {e}", evidence_input_template.display()))
}

pub fn gui_runtime_automation_pack_artifacts(
    workflow_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
    runtime_output_dir: &Path,
    script_output: &Path,
    evidence_input_template: &Path,
    evidence_input: Option<&Path>,
    baseline_override: Option<&Path>,
    screenshot_override: Option<&Path>,
    click_evidence: Option<&str>,
) -> (String, String, String) {
    let apply_report = workflow_dir.join("apply_gui_intent.json");
    let runtime_launch_plan = workflow_dir.join("gui_runtime_launch_plan.json");
    let runtime_open_plan = workflow_dir.join("gui_runtime_open_plan.json");
    let runtime_runner = workflow_dir.join("gui_runtime_runner.json");
    let runtime_one_shot = runtime_output_dir.join("gui_runtime_one_shot_gate.json");
    let delivery_report = workflow_dir.join("gui_delivery_report.json");
    let delivery_markdown = workflow_dir.join("gui_delivery_report.md");
    let smoke_executor = runtime_output_dir.join("gui_runtime_smoke_executor.json");
    let collect_report = runtime_output_dir.join("gui_runtime_evidence_collect.json");
    let manifest_report = runtime_output_dir.join("gui_runtime_evidence_manifest.json");
    let error_log = user_documents_hoi4_error_log_path();
    let baseline = baseline_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| runtime_output_dir.join("baseline_error.log"));
    let screenshot = screenshot_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| runtime_output_dir.join("gui_runtime_screenshot.png"));
    let open_plan_text = read_utf8_lossy(&runtime_open_plan).unwrap_or_default();
    let launch_plan_text = read_utf8_lossy(&runtime_launch_plan).unwrap_or_default();
    let runner_text = read_utf8_lossy(&runtime_runner).unwrap_or_default();
    let window_name = top_level_json_string_field(&open_plan_text, "window_name")
        .or_else(|| top_level_json_string_field(&launch_plan_text, "window_name"))
        .unwrap_or_default();
    let country_tag = top_level_json_string_field(&open_plan_text, "country_tag");
    let open_flag = top_level_json_string_field(&open_plan_text, "open_flag");
    let open_effect = top_level_json_string_field(&open_plan_text, "open_effect");
    let click_target = top_level_json_string_field(&open_plan_text, "click_target");
    let require_country =
        status_json_top_level_bool_field_has_value(&open_plan_text, "require_country", true);
    let launch_ready =
        status_json_top_level_bool_field_has_value(&launch_plan_text, "launch_plan_ready", true);
    let open_ready =
        status_json_top_level_bool_field_has_value(&open_plan_text, "open_plan_ready", true);
    let runner_ready =
        status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true);
    let mut blockers = Vec::new();
    if !apply_report.is_file() {
        blockers.push("apply_report_missing".to_string());
    }
    if !launch_ready {
        blockers.push("runtime_launch_plan_not_ready".to_string());
    }
    if !open_ready {
        blockers.push("runtime_open_plan_not_ready".to_string());
    }
    if !runner_ready {
        blockers.push("runtime_runner_not_ready".to_string());
    }
    if window_name.trim().is_empty() {
        blockers.push("window_name_missing".to_string());
    }
    if require_country && country_tag.is_none() {
        blockers.push("country_tag_required_missing".to_string());
    }
    if open_flag.is_none() && open_effect.is_none() && click_target.is_none() {
        blockers.push("open_route_missing".to_string());
    }
    if click_target.is_none() {
        blockers.push("click_target_missing".to_string());
    }
    let click_evidence_input = click_evidence;
    if click_evidence_input.is_none_or(|value| value.trim().is_empty()) {
        blockers.push("click_evidence_missing".to_string());
    }
    let evidence_input_ready = click_evidence_input.is_some_and(|value| !value.trim().is_empty());
    let automation_ready = blockers.is_empty();
    let click_evidence = click_evidence_input.unwrap_or("<button/log evidence>");
    let country_arg = country_tag
        .as_ref()
        .map(|tag| vec!["--country-tag".to_string(), tag.clone()])
        .unwrap_or_default();
    let open_flag_arg = open_flag
        .as_ref()
        .map(|flag| vec!["--open-flag".to_string(), flag.clone()])
        .unwrap_or_default();
    let open_effect_arg = open_effect
        .as_ref()
        .map(|effect| vec!["--open-effect".to_string(), effect.clone()])
        .unwrap_or_default();
    let mut smoke_args = vec![
        "gui-runtime-smoke-executor".to_string(),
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
        "--baseline".to_string(),
        baseline.display().to_string(),
        "--screenshot".to_string(),
        screenshot.display().to_string(),
        "--window-name".to_string(),
        window_name.clone(),
    ];
    smoke_args.extend(country_arg.clone());
    smoke_args.extend(open_flag_arg.clone());
    smoke_args.extend(open_effect_arg.clone());
    smoke_args.extend([
        "--target-widget".to_string(),
        click_target
            .clone()
            .unwrap_or_else(|| "<target widget>".to_string()),
        "--click-evidence".to_string(),
        click_evidence.to_string(),
        "--require-open-plan".to_string(),
        "--require-window".to_string(),
        "--require-screenshot".to_string(),
        "--require-click-chain".to_string(),
        "--require-evidence-consistency".to_string(),
        "--output-dir".to_string(),
        runtime_output_dir.display().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        smoke_executor.display().to_string(),
    ]);
    let mut collect_args = vec![
        "gui-runtime-evidence-collect".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.display().to_string(),
        "--apply-report".to_string(),
        apply_report.display().to_string(),
        "--runtime-launch-plan".to_string(),
        runtime_launch_plan.display().to_string(),
        "--runtime-open-plan".to_string(),
        runtime_open_plan.display().to_string(),
        "--runtime-runner".to_string(),
        runtime_runner.display().to_string(),
        "--runtime-smoke-executor".to_string(),
        smoke_executor.display().to_string(),
        "--error-log".to_string(),
        error_log.display().to_string(),
        "--baseline".to_string(),
        baseline.display().to_string(),
        "--screenshot".to_string(),
        screenshot.display().to_string(),
        "--window-name".to_string(),
        window_name.clone(),
    ];
    collect_args.extend(country_arg);
    collect_args.extend(open_flag_arg);
    collect_args.extend(open_effect_arg);
    collect_args.extend([
        "--target-widget".to_string(),
        click_target
            .clone()
            .unwrap_or_else(|| "<target widget>".to_string()),
        "--game-launched".to_string(),
        "--mod-enabled".to_string(),
        "--window-opened".to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        click_evidence.to_string(),
        "--require-open-plan".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        runtime_output_dir.display().to_string(),
        "--output".to_string(),
        collect_report.display().to_string(),
    ]);
    let manifest_args = vec![
        "gui-runtime-evidence-manifest".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output-dir".to_string(),
        runtime_output_dir.display().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        manifest_report.display().to_string(),
    ];
    let gate_args = vec![
        "gui-runtime-one-shot-gate".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.display().to_string(),
        "--output-dir".to_string(),
        runtime_output_dir.display().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        runtime_one_shot.display().to_string(),
    ];
    let delivery_args = vec![
        "gui-delivery-report".to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.display().to_string(),
        "--runtime-one-shot".to_string(),
        runtime_one_shot.display().to_string(),
        "--require-generated".to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        delivery_report.display().to_string(),
        "--markdown-output".to_string(),
        delivery_markdown.display().to_string(),
    ];
    let commands = [
        gui_runtime_automation_command_json("smoke_executor", &smoke_args),
        gui_runtime_automation_command_json("collect_runtime_evidence", &collect_args),
        gui_runtime_automation_command_json("runtime_evidence_manifest", &manifest_args),
        gui_runtime_automation_command_json("runtime_one_shot_gate", &gate_args),
        gui_runtime_automation_command_json("delivery_report", &delivery_args),
    ];
    let script = gui_runtime_automation_pack_script(
        automation_ready,
        &blockers,
        evidence_input_template,
        &[
            smoke_args,
            collect_args,
            manifest_args,
            gate_args,
            delivery_args,
        ],
    );
    let evidence_template = gui_runtime_evidence_input_template_json(
        &baseline,
        &screenshot,
        click_evidence_input,
        &blockers,
    );
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_automation_pack.v1\",\n  \"status\": {},\n  \"ok\": true,\n  \"automation_ready\": {},\n  \"command_chain_ready\": {},\n  \"script_ready\": {},\n  \"evidence_input_ready\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"workflow_dir\": {},\n  \"runtime_output_dir\": {},\n  \"script_output\": {},\n  \"evidence_input\": {},\n  \"evidence_input_template\": {},\n  \"window_name\": {},\n  \"country_tag\": {},\n  \"open_flag\": {},\n  \"open_effect\": {},\n  \"click_target\": {},\n  \"click_evidence_supplied\": {},\n  \"blocker_count\": {},\n  \"blockers\": {},\n  \"manual_or_external_evidence\": {},\n  \"commands\": [\n{}\n  ],\n  \"produces\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if automation_ready { "automation_ready" } else { "automation_blocked" }),
        json_bool(automation_ready),
        json_bool(automation_ready),
        json_bool(true),
        json_bool(evidence_input_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&runtime_output_dir.display().to_string()),
        json_str(&script_output.display().to_string()),
        json_optional_str(evidence_input.map(|path| path.display().to_string()).as_deref()),
        json_str(&evidence_input_template.display().to_string()),
        json_optional_str((!window_name.is_empty()).then_some(window_name.as_str())),
        json_optional_str(country_tag.as_deref()),
        json_optional_str(open_flag.as_deref()),
        json_optional_str(open_effect.as_deref()),
        json_optional_str(click_target.as_deref()),
        json_bool(click_evidence != "<button/log evidence>"),
        blockers.len(),
        json_array(&blockers),
        json_array(&[
            baseline.display().to_string(),
            screenshot.display().to_string(),
            click_evidence.to_string(),
        ]),
        commands.join(",\n"),
        json_array(&[
            smoke_executor.display().to_string(),
            collect_report.display().to_string(),
            manifest_report.display().to_string(),
            runtime_one_shot.display().to_string(),
            delivery_report.display().to_string(),
            delivery_markdown.display().to_string(),
            evidence_input_template.display().to_string(),
        ]),
        json_array(&[
            "Do not run the generated script while automation_ready=false; answer blockers first.".to_string(),
            "Do not claim playable_delivery_ready until gui-runtime-one-shot-gate and gui-delivery-report pass.".to_string(),
        ]),
    );
    (report, script, evidence_template)
}

pub(super) fn gui_runtime_evidence_input_template_json(
    baseline: &Path,
    screenshot: &Path,
    click_evidence: Option<&str>,
    blockers: &[String],
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_input.v1\",\n  \"status\": {},\n  \"ready\": {},\n  \"baseline\": {},\n  \"screenshot\": {},\n  \"click_evidence\": {},\n  \"required_fields\": [\"baseline\", \"screenshot\", \"click_evidence\"],\n  \"blockers\": {},\n  \"instructions\": {}\n}}\n",
        json_str(if blockers.is_empty() { "ready" } else { "needs_evidence" }),
        json_bool(blockers.is_empty()),
        json_str(&baseline.display().to_string()),
        json_str(&screenshot.display().to_string()),
        json_str(click_evidence.unwrap_or("")),
        json_array(blockers),
        json_array(&[
            "Fill baseline with the pre-open HOI4 error.log snapshot path.".to_string(),
            "Fill screenshot with the generated GUI window screenshot path.".to_string(),
            "Fill click_evidence with a concise proof that the target widget was clicked and produced log/state/visual evidence.".to_string(),
            "Rerun gui-runtime-automation-pack --evidence-input <this file> --require-passed before executing the generated script.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_automation_command_json(step: &str, args: &[String]) -> String {
    format!(
        "    {{\"step\": {}, \"command\": {}}}",
        json_str(step),
        json_str(&gui_runtime_automation_command_line(args)),
    )
}

pub(super) fn gui_runtime_automation_command_line(args: &[String]) -> String {
    let mut out = String::from("hoi4skill");
    for arg in args {
        out.push(' ');
        out.push_str(&shell_quote_arg(arg));
    }
    out
}

pub(super) fn shell_quote_arg(arg: &str) -> String {
    if arg
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '/' | ':'))
    {
        arg.to_string()
    } else {
        format!("\"{}\"", arg.replace('"', "\\\""))
    }
}

pub(super) fn gui_runtime_automation_pack_script(
    automation_ready: bool,
    blockers: &[String],
    evidence_input_template: &Path,
    commands: &[Vec<String>],
) -> String {
    let mut out = String::new();
    out.push_str("$ErrorActionPreference = 'Stop'\n");
    out.push_str("$Hoi4skill = 'hoi4skill'\n");
    if !automation_ready {
        out.push_str("Write-Error 'gui_runtime_automation_pack automation_ready=false; resolve blockers before running.'\n");
        out.push_str(&format!(
            "# evidence-input-template: {}\n",
            evidence_input_template.display()
        ));
        for blocker in blockers {
            out.push_str(&format!("# blocker: {blocker}\n"));
        }
        out.push_str("exit 2\n");
        return out;
    }
    for command in commands {
        if command.is_empty() {
            continue;
        }
        out.push_str("& $Hoi4skill");
        for arg in command {
            out.push(' ');
            out.push_str(&powershell_single_quote(arg));
        }
        out.push_str("\nif ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }\n");
    }
    out
}

pub(super) fn powershell_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub fn gui_runtime_evidence_runbook_json(
    workflow_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
    requirements: &GuiOneShotDeliveryRequirements,
) -> String {
    let apply_report = workflow_dir.join("apply_gui_intent.json");
    let runtime_launch_plan = workflow_dir.join("gui_runtime_launch_plan.json");
    let runtime_open_plan = workflow_dir.join("gui_runtime_open_plan.json");
    let runtime_runner = workflow_dir.join("gui_runtime_runner.json");
    let runtime_output_dir = workflow_dir.join("gui_runtime_evidence");
    let runtime_one_shot = requirements
        .runtime_one_shot
        .clone()
        .unwrap_or_else(|| runtime_output_dir.join("gui_runtime_one_shot_gate.json"));
    let open_plan_text = read_utf8_lossy(&runtime_open_plan).unwrap_or_default();
    let open_plan_exists = runtime_open_plan.is_file();
    let open_plan_ready =
        status_json_top_level_bool_field_has_value(&open_plan_text, "open_plan_ready", true)
            || !open_plan_text.is_empty()
                && status_json_string_field(&open_plan_text, "schema")
                    .is_some_and(|schema| schema == "hoi4skill.gui_runtime_open_plan.v1");
    let require_country =
        status_json_top_level_bool_field_has_value(&open_plan_text, "require_country", true);
    let window_name_value = top_level_json_string_field(&open_plan_text, "window_name");
    let country_tag_value = top_level_json_string_field(&open_plan_text, "country_tag");
    let open_flag_value = top_level_json_string_field(&open_plan_text, "open_flag");
    let open_effect_value = top_level_json_string_field(&open_plan_text, "open_effect");
    let click_target_value = top_level_json_string_field(&open_plan_text, "click_target");
    let window_name = window_name_value.as_deref().unwrap_or("<generated window>");
    let click_target = click_target_value.as_deref().unwrap_or("<target widget>");
    let mut runtime_input_blockers = Vec::new();
    let mut runtime_input_questions = Vec::new();
    if !open_plan_exists {
        runtime_input_blockers.push("runtime_open_plan_missing".to_string());
        runtime_input_questions.push(
            "Run gui-runtime-open-plan or provide a workflow dir containing gui_runtime_open_plan.json before collecting runtime evidence.".to_string(),
        );
    } else if !open_plan_ready {
        runtime_input_blockers.push("runtime_open_plan_not_ready".to_string());
        runtime_input_questions.push(
            "Repair gui_runtime_open_plan.json until open_plan_ready=true; do not infer runtime paths from prose.".to_string(),
        );
    }
    if window_name_value.is_none() {
        runtime_input_blockers.push("window_name_missing".to_string());
        runtime_input_questions.push(
            "Provide or generate an indexed interface window_name before runtime smoke execution."
                .to_string(),
        );
    }
    if require_country && country_tag_value.is_none() {
        runtime_input_blockers.push("country_tag_required_missing".to_string());
        runtime_input_questions.push(
            "This runtime open plan requires a concrete indexed country tag; choose one from candidate_country_tags or ask the user.".to_string(),
        );
    }
    if open_flag_value.is_none() && open_effect_value.is_none() && click_target_value.is_none() {
        runtime_input_blockers.push("open_route_missing".to_string());
        runtime_input_questions.push(
            "Provide an indexed open_flag, open_effect, or click_target route before claiming the GUI can be opened in game.".to_string(),
        );
    }
    if click_target_value.is_none() {
        runtime_input_blockers.push("click_target_missing".to_string());
        runtime_input_questions.push(
            "Provide an indexed target widget before click-chain runtime evidence can be collected.".to_string(),
        );
    }
    let runtime_command_chain_ready = runtime_input_blockers.is_empty();
    let error_log = user_documents_hoi4_error_log_path();
    let screenshot = runtime_output_dir.join("gui_runtime_screenshot.png");
    let smoke_executor = runtime_output_dir.join("gui_runtime_smoke_executor.json");
    let collect_report = runtime_output_dir.join("gui_runtime_evidence_collect.json");
    let runtime_manifest = runtime_output_dir.join("gui_runtime_evidence_manifest.json");
    let automation_pack = workflow_dir.join("gui_runtime_automation_pack.json");
    let automation_script = workflow_dir.join("gui_runtime_automation_pack.ps1");
    let runtime_gate = runtime_one_shot;
    let delivery_report = workflow_dir.join("gui_delivery_report.json");
    let delivery_markdown = workflow_dir.join("gui_delivery_report.md");
    let smoke_command = format!(
        "hoi4skill gui-runtime-smoke-executor --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --runtime-open-plan {} --runtime-runner {} --error-log {} --screenshot {} --window-name {} --target-widget {} --click-evidence <button/log evidence> --require-open-plan --require-window --require-screenshot --require-click-chain --require-evidence-consistency --output-dir {} --require-passed --output {}",
        mod_root.display(),
        game_root.display(),
        apply_report.display(),
        runtime_launch_plan.display(),
        runtime_open_plan.display(),
        runtime_runner.display(),
        error_log.display(),
        screenshot.display(),
        window_name,
        click_target,
        runtime_output_dir.display(),
        smoke_executor.display(),
    );
    let country_arg = country_tag_value
        .as_ref()
        .map(|tag| format!(" --country-tag {tag}"))
        .unwrap_or_default();
    let open_flag_arg = open_flag_value
        .as_ref()
        .map(|flag| format!(" --open-flag {flag}"))
        .unwrap_or_default();
    let open_effect_arg = open_effect_value
        .as_ref()
        .map(|effect| format!(" --open-effect {effect}"))
        .unwrap_or_default();
    let collect_command = format!(
        "hoi4skill gui-runtime-evidence-collect --mod-root {} --game-root {} --workflow-dir {} --apply-report {} --runtime-launch-plan {} --runtime-open-plan {} --runtime-runner {} --runtime-smoke-executor {} --error-log {} --baseline <baseline error log> --screenshot {} --window-name {}{}{}{} --target-widget {} --game-launched --mod-enabled --window-opened --text-fit-ok --click-evidence <button/log evidence> --require-open-plan --require-runtime-smoke-executor --require-passed --output-dir {} --output {}",
        mod_root.display(),
        game_root.display(),
        workflow_dir.display(),
        apply_report.display(),
        runtime_launch_plan.display(),
        runtime_open_plan.display(),
        runtime_runner.display(),
        smoke_executor.display(),
        error_log.display(),
        screenshot.display(),
        window_name,
        country_arg,
        open_flag_arg,
        open_effect_arg,
        click_target,
        runtime_output_dir.display(),
        collect_report.display(),
    );
    let automation_pack_command = format!(
        "hoi4skill gui-runtime-automation-pack --mod-root {} --game-root {} --workflow-dir {} --runtime-output-dir {} --click-evidence <button/log evidence> --output {} --script-output {}",
        mod_root.display(),
        game_root.display(),
        workflow_dir.display(),
        runtime_output_dir.display(),
        automation_pack.display(),
        automation_script.display(),
    );
    let manifest_command = format!(
        "hoi4skill gui-runtime-evidence-manifest --mod-root {} --output-dir {} --require-passed --output {}",
        mod_root.display(),
        runtime_output_dir.display(),
        runtime_manifest.display(),
    );
    let runtime_gate_command = format!(
        "hoi4skill gui-runtime-one-shot-gate --mod-root {} --workflow-dir {} --output-dir {} --require-playable --require-open-plan --require-passed --output {}",
        mod_root.display(),
        workflow_dir.display(),
        runtime_output_dir.display(),
        runtime_gate.display(),
    );
    let delivery_command = format!(
        "hoi4skill gui-delivery-report --workflow-dir {} --runtime-one-shot {} --require-generated --require-playable --require-passed --output {} --markdown-output {}",
        workflow_dir.display(),
        runtime_gate.display(),
        delivery_report.display(),
        delivery_markdown.display(),
    );
    let status = if !runtime_command_chain_ready {
        "runtime_evidence_inputs_blocked"
    } else if requirements.require_playable {
        "runtime_evidence_required"
    } else {
        "runtime_evidence_optional"
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_runbook.v1\",\n  \"status\": {},\n  \"ok\": true,\n  \"runtime_evidence_ready\": false,\n  \"runtime_command_chain_ready\": {},\n  \"runtime_input_blocking_count\": {},\n  \"runtime_input_blockers\": {},\n  \"runtime_input_questions\": {},\n  \"manual_evidence_placeholders\": {},\n  \"require_playable\": {},\n  \"require_open_plan\": {},\n  \"require_text_fit_matrix\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"workflow_dir\": {},\n  \"runtime_output_dir\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"runtime_automation_pack\": {},\n  \"runtime_automation_script\": {},\n  \"runtime_evidence_manifest\": {},\n  \"runtime_one_shot\": {},\n  \"delivery_report\": {},\n  \"window_name\": {},\n  \"country_tag\": {},\n  \"open_flag\": {},\n  \"open_effect\": {},\n  \"click_target\": {},\n  \"required_manual_or_automation_evidence\": {},\n  \"commands\": [\n    {{\"step\": \"runtime_automation_pack\", \"command\": {}}},\n    {{\"step\": \"smoke_executor\", \"command\": {}}},\n    {{\"step\": \"collect_runtime_evidence\", \"command\": {}}},\n    {{\"step\": \"runtime_evidence_manifest\", \"command\": {}}},\n    {{\"step\": \"runtime_one_shot_gate\", \"command\": {}}},\n    {{\"step\": \"delivery_report\", \"command\": {}}}\n  ],\n  \"produces\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(runtime_command_chain_ready),
        runtime_input_blockers.len(),
        json_array(&runtime_input_blockers),
        json_array(&runtime_input_questions),
        json_array(&[
            "<baseline error log>".to_string(),
            "<button/log evidence>".to_string(),
            screenshot.display().to_string(),
        ]),
        json_bool(requirements.require_playable),
        json_bool(requirements.require_open_plan),
        json_bool(requirements.require_text_fit_matrix),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&workflow_dir.display().to_string()),
        json_str(&runtime_output_dir.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_str(&runtime_launch_plan.display().to_string()),
        json_str(&runtime_open_plan.display().to_string()),
        json_str(&runtime_runner.display().to_string()),
        json_str(&automation_pack.display().to_string()),
        json_str(&automation_script.display().to_string()),
        json_str(&runtime_manifest.display().to_string()),
        json_str(&runtime_gate.display().to_string()),
        json_str(&delivery_report.display().to_string()),
        json_optional_str(window_name_value.as_deref()),
        json_optional_str(country_tag_value.as_deref()),
        json_optional_str(open_flag_value.as_deref()),
        json_optional_str(open_effect_value.as_deref()),
        json_optional_str(click_target_value.as_deref()),
        json_array(&[
            "HOI4 process launched with target mod enabled".to_string(),
            "generated GUI window opened through the runtime open plan".to_string(),
            "post-open error.log and baseline error.log".to_string(),
            "screenshot of the generated GUI window".to_string(),
            "button/click evidence for the target widget".to_string(),
            "text-fit confirmation for requested resolution and UI scale".to_string(),
        ]),
        json_str(&automation_pack_command),
        json_str(&smoke_command),
        json_str(&collect_command),
        json_str(&manifest_command),
        json_str(&runtime_gate_command),
        json_str(&delivery_command),
        json_array(&[
            smoke_executor.display().to_string(),
            automation_pack.display().to_string(),
            automation_script.display().to_string(),
            collect_report.display().to_string(),
            runtime_manifest.display().to_string(),
            runtime_gate.display().to_string(),
            delivery_report.display().to_string(),
            delivery_markdown.display().to_string(),
        ]),
        json_array(&[
            "This runbook is an execution plan; it is not runtime evidence.".to_string(),
            "Do not claim playable_delivery_ready until gui-runtime-one-shot-gate passes.".to_string(),
            "If any command blocks, inspect gui_runtime_repair_context.json and answer the missing evidence instead of editing final GUI code.".to_string(),
        ]),
    )
}

pub fn gui_one_shot_gate_report_json(
    mod_root: &Path,
    game_root: &Path,
    output_dir: &Path,
    one_shot_report: &Path,
    workflow_report: &Path,
    workflow_error: Option<&str>,
    goal_report: &str,
    repair_context: &Path,
    repair_context_markdown: &Path,
    repair_report: &str,
    require_generated: bool,
    delivery_requirements: &GuiOneShotDeliveryRequirements,
) -> String {
    let workflow_text = read_utf8_lossy(workflow_report).unwrap_or_default();
    let workflow_exists = !workflow_text.is_empty();
    let workflow_status = top_level_json_string_field(&workflow_text, "status")
        .unwrap_or_else(|| "missing".to_string());
    let workflow_ok = status_json_top_level_bool_field_has_value(&workflow_text, "ok", true);
    let goal_status =
        top_level_json_string_field(goal_report, "status").unwrap_or_else(|| "missing".to_string());
    let goal_ok = status_json_top_level_bool_field_has_value(goal_report, "ok", true);
    let generated_ready =
        status_json_top_level_bool_field_has_value(goal_report, "generated_ready", true);
    let safe_blocked =
        status_json_top_level_bool_field_has_value(goal_report, "safe_blocked", true);
    let delivery_report = output_dir.join("gui_delivery_report.json");
    let delivery_report_markdown = output_dir.join("gui_delivery_report.md");
    let delivery_report_text = read_utf8_lossy(&delivery_report).unwrap_or_default();
    let delivery_ready = if delivery_requirements.require_playable
        || delivery_requirements.require_open_plan
        || delivery_requirements.require_text_fit_matrix
    {
        status_json_top_level_bool_field_has_value(&delivery_report_text, "delivery_ready", true)
    } else {
        true
    };
    let code_delivery_ready = status_json_top_level_bool_field_has_value(
        &delivery_report_text,
        "code_delivery_ready",
        true,
    );
    let playable_delivery_ready = status_json_top_level_bool_field_has_value(
        &delivery_report_text,
        "playable_delivery_ready",
        true,
    );
    let repair_status = top_level_json_string_field(repair_report, "status")
        .unwrap_or_else(|| "missing".to_string());
    let repair_context_ready = gui_repair_context_safety_ready(repair_report);
    let repair_needed =
        status_json_top_level_bool_field_has_value(repair_report, "repair_needed", true);
    let sidecars = gui_one_shot_sidecars_json(output_dir);
    let apply_summary = gui_one_shot_apply_summary_json(output_dir, &workflow_text);
    let generated_file_manifest = gui_one_shot_generated_file_manifest_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
    );
    let static_validation_trace = gui_one_shot_static_validation_trace_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
    );
    let questions = gui_one_shot_top_level_array_json(&workflow_text, "questions");
    let asset_questions = gui_one_shot_top_level_array_json(&workflow_text, "asset_questions");
    let resource_resolution =
        gui_one_shot_top_level_array_json(&workflow_text, "resource_resolution");
    let recommended_game_code =
        gui_one_shot_top_level_array_json(&workflow_text, "recommended_game_code");
    let evidence_paths = gui_one_shot_evidence_paths_json(
        output_dir,
        one_shot_report,
        workflow_report,
        goal_report,
        &workflow_text,
    );
    let goal_checks = gui_one_shot_top_level_object_json(goal_report, "checks");
    let goal_changed_files = gui_one_shot_top_level_array_json(goal_report, "changed_files");
    let four_input_contract_audit = gui_one_shot_four_input_contract_audit_json(
        output_dir,
        mod_root,
        game_root,
        &workflow_text,
    );
    let parent_style_source_audit =
        gui_one_shot_parent_style_source_audit_json(output_dir, &workflow_text, goal_report);
    let delivery_artifact_bundle = gui_one_shot_delivery_artifact_bundle_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
    );
    let next_commands = gui_one_shot_next_commands_json(
        goal_report,
        output_dir,
        one_shot_report,
        require_generated,
    );
    let final_acceptance = gui_one_shot_final_acceptance_json(
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
        require_generated,
    );
    let acceptance_summary = gui_one_shot_acceptance_summary_json(
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
        require_generated,
    );
    let playability_boundary = gui_one_shot_playability_boundary_json(goal_report);
    let runtime_open_plan_summary =
        gui_one_shot_runtime_open_plan_summary_json(output_dir, &workflow_text);
    let runtime_evidence_runbook_summary =
        gui_one_shot_runtime_evidence_runbook_summary_json(output_dir);
    let runtime_automation_pack_summary =
        gui_one_shot_runtime_automation_pack_summary_json(output_dir);
    let probe_cleanup_summary = gui_one_shot_probe_cleanup_summary_json(output_dir);
    let runtime_mount_entry_audit = gui_one_shot_runtime_mount_entry_audit_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
    );
    let requested_control_support_summary =
        gui_requested_control_support_summary_json(&workflow_text);
    let candidate_code_summary = gui_one_shot_candidate_code_summary_json(&workflow_text);
    let unknown_symbol_safety_summary = gui_one_shot_unknown_symbol_safety_summary_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
    );
    let required_sidecar_audit = gui_one_shot_required_sidecar_audit_json(output_dir);
    let gate_readiness_summary = gui_one_shot_gate_readiness_summary_json(
        output_dir,
        goal_report,
        generated_ready,
        safe_blocked,
        require_generated,
    );
    let objective_requirement_matrix = gui_one_shot_objective_requirement_matrix_json(
        output_dir,
        &workflow_text,
        goal_report,
        repair_report,
        generated_ready,
        safe_blocked,
        require_generated,
    );
    let user_input_contract =
        gui_one_shot_user_input_contract_json(output_dir, mod_root, game_root, &workflow_text);
    let write_policy = gui_one_shot_write_policy_json(
        output_dir,
        &workflow_text,
        goal_report,
        generated_ready,
        safe_blocked,
        require_generated,
        &workflow_text,
    );
    let next_action_summary = gui_one_shot_next_action_summary_json(
        generated_ready,
        safe_blocked,
        require_generated,
        repair_context_ready,
        repair_needed,
        &workflow_text,
        goal_report,
        output_dir,
    );
    let one_shot_delivery_decision = gui_one_shot_delivery_decision_json(
        &four_input_contract_audit,
        &parent_style_source_audit,
        &generated_file_manifest,
        &static_validation_trace,
        &delivery_artifact_bundle,
        &runtime_mount_entry_audit,
        &unknown_symbol_safety_summary,
        repair_context_ready,
        repair_needed,
        generated_ready,
        safe_blocked,
        require_generated,
    );
    let delivery_decision_ready =
        status_json_top_level_bool_field_has_value(&one_shot_delivery_decision, "ready", true);
    let ok = workflow_error.is_none() && goal_ok && delivery_decision_ready && delivery_ready;
    let status = if workflow_error.is_some() {
        "workflow_command_failed"
    } else if !delivery_ready {
        "runtime_delivery_not_ready"
    } else if generated_ready && delivery_decision_ready {
        "generated_ready"
    } else if safe_blocked && !require_generated && delivery_decision_ready {
        "safe_blocked"
    } else if safe_blocked && require_generated {
        "failed"
    } else if goal_ok && !delivery_decision_ready {
        "delivery_not_ready"
    } else {
        "failed"
    };
    let blockers = gui_one_shot_blockers(
        workflow_error,
        workflow_exists,
        goal_ok,
        generated_ready,
        safe_blocked,
        require_generated,
        output_dir,
    );
    let mut blockers = blockers;
    if !delivery_ready {
        blockers.push("runtime_delivery_ready_required".to_string());
    }
    let objective = [gui_request_acceptance_item_json(
            "one_shot_inputs",
            "One command received target mod, parent style source, game root, and GUI request source.",
            workflow_exists,
            "gui_request_workflow.json",
        ),
        gui_request_acceptance_item_json(
            "workflow_executed",
            "One-shot command executed gui-request-workflow and produced workflow sidecars.",
            workflow_error.is_none() && workflow_exists,
            "gui-request-workflow",
        ),
        gui_request_acceptance_item_json(
            "goal_gate",
            "One-shot command consumed gui-goal-gate with generated or safe-blocked semantics.",
            goal_ok,
            "gui_goal_gate",
        ),
        gui_request_acceptance_item_json(
            "generated_or_safe_blocked",
            "The request either generated verified GUI files or blocked safely without guessed code.",
            generated_ready || safe_blocked && !require_generated,
            "generated_ready || safe_blocked",
        ),
        gui_request_acceptance_item_json(
            "repair_context",
            "One-shot command wrote a repair context that constrains weak AI to intent edits and evidence answers.",
            repair_context_ready || generated_ready,
            "gui_repair_context.json + gui_repair_context.md",
        ),
        gui_request_acceptance_item_json(
            "runtime_delivery_requirement",
            "When playable/runtime evidence is requested, one-shot delivery is not ready until gui_delivery_report.delivery_ready=true.",
            delivery_ready,
            "gui_delivery_report.delivery_ready",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"require_generated\": {},\n  \"require_playable\": {},\n  \"require_open_plan\": {},\n  \"require_text_fit_matrix\": {},\n  \"delivery_ready\": {},\n  \"code_delivery_ready\": {},\n  \"playable_delivery_ready\": {},\n  \"runtime_one_shot\": {},\n  \"runtime_repair_context\": {},\n  \"generated_ready\": {},\n  \"safe_blocked\": {},\n  \"repair_context_ready\": {},\n  \"repair_needed\": {},\n  \"repair_status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"output_dir\": {},\n  \"workflow_report\": {},\n  \"repair_context\": {},\n  \"repair_context_markdown\": {},\n  \"delivery_report\": {},\n  \"delivery_report_markdown\": {},\n  \"workflow_exists\": {},\n  \"workflow_status\": {},\n  \"workflow_ok\": {},\n  \"workflow_error\": {},\n  \"goal_status\": {},\n  \"goal_ok\": {},\n  \"user_input_contract\": {},\n  \"four_input_contract_audit\": {},\n  \"parent_style_source_audit\": {},\n  \"write_policy\": {},\n  \"next_action_summary\": {},\n  \"one_shot_delivery_decision\": {},\n  \"apply_summary\": {},\n  \"generated_file_manifest\": {},\n  \"static_validation_trace\": {},\n  \"delivery_artifact_bundle\": {},\n  \"final_acceptance\": {},\n  \"acceptance_summary\": {},\n  \"playability_boundary\": {},\n  \"runtime_open_plan_summary\": {},\n  \"runtime_evidence_runbook_summary\": {},\n  \"runtime_automation_pack_summary\": {},\n  \"probe_cleanup_summary\": {},\n  \"runtime_mount_entry_audit\": {},\n  \"requested_control_support_summary\": {},\n  \"candidate_code_summary\": {},\n  \"unknown_symbol_safety_summary\": {},\n  \"required_sidecar_audit\": {},\n  \"gate_readiness_summary\": {},\n  \"objective_requirement_matrix\": {},\n  \"evidence_paths\": {},\n  \"goal_checks\": {},\n  \"goal_changed_files\": {},\n  \"sidecars\": {},\n  \"questions\": {},\n  \"asset_questions\": {},\n  \"resource_resolution\": {},\n  \"recommended_game_code\": {},\n  \"next_commands\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(require_generated),
        json_bool(delivery_requirements.require_playable),
        json_bool(delivery_requirements.require_open_plan),
        json_bool(delivery_requirements.require_text_fit_matrix),
        json_bool(delivery_ready),
        json_bool(code_delivery_ready),
        json_bool(playable_delivery_ready),
        json_optional_str(
            delivery_requirements
                .runtime_one_shot
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&delivery_requirements.runtime_repair_context.display().to_string()),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_bool(repair_context_ready),
        json_bool(repair_needed),
        json_str(&repair_status),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&workflow_report.display().to_string()),
        json_str(&repair_context.display().to_string()),
        json_str(&repair_context_markdown.display().to_string()),
        json_str(&delivery_report.display().to_string()),
        json_str(&delivery_report_markdown.display().to_string()),
        json_bool(workflow_exists),
        json_str(&workflow_status),
        json_bool(workflow_ok),
        json_optional_str(workflow_error),
        json_str(&goal_status),
        json_bool(goal_ok),
        user_input_contract,
        four_input_contract_audit,
        parent_style_source_audit,
        write_policy,
        next_action_summary,
        one_shot_delivery_decision,
        apply_summary,
        generated_file_manifest,
        static_validation_trace,
        delivery_artifact_bundle,
        final_acceptance,
        acceptance_summary,
        playability_boundary,
        runtime_open_plan_summary,
        runtime_evidence_runbook_summary,
        runtime_automation_pack_summary,
        probe_cleanup_summary,
        runtime_mount_entry_audit,
        requested_control_support_summary,
        candidate_code_summary,
        unknown_symbol_safety_summary,
        required_sidecar_audit,
        gate_readiness_summary,
        objective_requirement_matrix,
        evidence_paths,
        goal_checks,
        goal_changed_files,
        sidecars,
        questions,
        asset_questions,
        resource_resolution,
        recommended_game_code,
        next_commands,
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim one-shot GUI generation unless gui_one_shot_gate.ok=true.".to_string(),
            "Default ok may mean safe_blocked; use --require-generated when the user expects files written.".to_string(),
            "One-shot wraps the existing Rust workflow and final gates; it does not allow AI-authored raw Clausewitz output.".to_string(),
        ]),
    )
}

pub(super) fn gui_one_shot_final_acceptance_json(
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
) -> String {
    let structured_intent_generated =
        status_json_top_level_bool_field_has_value(workflow_text, "intent_generated", true);
    let one_shot_inputs_present =
        status_json_bool_field_has_value(goal_report, "one_shot_inputs_present", true);
    let style_reuse_ready =
        status_json_bool_field_has_value(goal_report, "style_reuse_ready", true);
    let resource_resolution_ready =
        status_json_bool_field_has_value(goal_report, "resource_resolution_ready", true);
    let text_alignment_ready =
        status_json_bool_field_has_value(goal_report, "text_alignment_ready", true);
    let strict_code_index_ready =
        status_json_bool_field_has_value(goal_report, "apply_final_check_ok", true);
    let gui_output_audit_ready =
        status_json_bool_field_has_value(goal_report, "apply_output_audit_ok", true);
    let gui_output_plan_audit_ready =
        status_json_bool_field_has_value(goal_report, "apply_output_plan_audit_ready", true);
    let gui_files_written =
        status_json_bool_field_has_value(goal_report, "apply_written_after_final_check", true);
    let mount_audit_ready = status_json_bool_field_has_value(goal_report, "mount_audit_ok", true);
    let ai_context_ready = status_json_bool_field_has_value(goal_report, "ai_sidecars_ready", true);
    let syntax_safety_ready =
        status_json_bool_field_has_value(goal_report, "syntax_safety_ready", true);
    let no_guessed_code_saved_when_blocked =
        status_json_bool_field_has_value(goal_report, "no_guessed_code_saved_when_blocked", true);
    let blocking_questions_ready =
        status_json_bool_field_has_value(goal_report, "blocking_questions_ready", true);
    let recommended_code_safe =
        status_json_bool_field_has_value(goal_report, "recommended_code_safe", true);
    let runtime_contract_written =
        status_json_bool_field_has_value(goal_report, "runtime_contract_written", true);
    let release_code_ready = generated_ready
        && one_shot_inputs_present
        && structured_intent_generated
        && gui_files_written
        && style_reuse_ready
        && resource_resolution_ready
        && text_alignment_ready
        && strict_code_index_ready
        && gui_output_audit_ready
        && gui_output_plan_audit_ready
        && mount_audit_ready
        && syntax_safety_ready
        && ai_context_ready;
    let safe_blocking_ready = safe_blocked
        && no_guessed_code_saved_when_blocked
        && blocking_questions_ready
        && recommended_code_safe;
    let acceptable = if require_generated {
        release_code_ready
    } else {
        release_code_ready || safe_blocking_ready
    };
    format!(
        "{{\"acceptable\": {}, \"release_code_ready\": {}, \"safe_blocking_ready\": {}, \"one_shot_inputs_present\": {}, \"structured_intent_generated\": {}, \"gui_files_written\": {}, \"style_reuse_ready\": {}, \"resource_resolution_ready\": {}, \"text_alignment_ready\": {}, \"strict_code_index_ready\": {}, \"gui_output_audit_ready\": {}, \"gui_output_plan_audit_ready\": {}, \"mount_audit_ready\": {}, \"syntax_safety_ready\": {}, \"ai_context_ready\": {}, \"runtime_contract_written\": {}, \"no_guessed_code_saved_when_blocked\": {}, \"blocking_questions_ready\": {}, \"recommended_code_safe\": {}}}",
        json_bool(acceptable),
        json_bool(release_code_ready),
        json_bool(safe_blocking_ready),
        json_bool(one_shot_inputs_present),
        json_bool(structured_intent_generated),
        json_bool(gui_files_written),
        json_bool(style_reuse_ready),
        json_bool(resource_resolution_ready),
        json_bool(text_alignment_ready),
        json_bool(strict_code_index_ready),
        json_bool(gui_output_audit_ready),
        json_bool(gui_output_plan_audit_ready),
        json_bool(mount_audit_ready),
        json_bool(syntax_safety_ready),
        json_bool(ai_context_ready),
        json_bool(runtime_contract_written),
        json_bool(no_guessed_code_saved_when_blocked),
        json_bool(blocking_questions_ready),
        json_bool(recommended_code_safe),
    )
}

pub(super) fn gui_one_shot_acceptance_summary_json(
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
) -> String {
    let changed_file_count = status_json_string_array_values(goal_report, "changed_files").len();
    let question_count = status_json_string_array_values(workflow_text, "questions").len();
    let asset_question_count = status_json_i64_field(workflow_text, "asset_question_count")
        .unwrap_or_else(|| {
            status_json_string_array_values(workflow_text, "asset_questions").len() as i64
        });
    let blocking_count = status_json_i64_field(workflow_text, "blocking_count").unwrap_or(0);
    let resource_body =
        status_json_top_level_array_body(workflow_text, "resource_resolution").unwrap_or_default();
    let resource_item_count = status_json_string_field_values(&resource_body, "kind").len();
    let recommended_body = status_json_top_level_array_body(workflow_text, "recommended_game_code")
        .unwrap_or_default();
    let recommended_game_code_count =
        status_json_string_field_values(&recommended_body, "role").len();
    let decision = if generated_ready {
        "generated_verified_code"
    } else if safe_blocked {
        "safe_blocked_ask_user_or_repair"
    } else if require_generated {
        "failed_required_generation"
    } else {
        "failed_needs_repair"
    };
    let must_ask_user = safe_blocked && (question_count > 0 || asset_question_count > 0);
    format!(
        "{{\"decision\": {}, \"generated_file_count\": {}, \"blocking_count\": {}, \"question_count\": {}, \"asset_question_count\": {}, \"resource_item_count\": {}, \"recommended_game_code_count\": {}, \"must_ask_user\": {}, \"must_not_write_guess_code\": true}}",
        json_str(decision),
        changed_file_count,
        blocking_count,
        question_count,
        asset_question_count,
        resource_item_count,
        recommended_game_code_count,
        json_bool(must_ask_user),
    )
}

pub(super) fn gui_one_shot_playability_boundary_json(goal_report: &str) -> String {
    let runtime_contract_written =
        status_json_bool_field_has_value(goal_report, "runtime_contract_written", true);
    let runtime_evidence_ready =
        status_json_bool_field_has_value(goal_report, "runtime_evidence_ready", true);
    let playable_ready = status_json_bool_field_has_value(goal_report, "playable_ready", true);
    let status = if playable_ready && runtime_evidence_ready {
        "playable_verified"
    } else if runtime_contract_written {
        "code_verified_runtime_not_proven"
    } else {
        "runtime_evidence_missing"
    };
    format!(
        "{{\"status\": {}, \"runtime_contract_written\": {}, \"runtime_evidence_ready\": {}, \"playable_ready\": {}, \"must_not_claim_playable_without_runtime_evidence\": {}}}",
        json_str(status),
        json_bool(runtime_contract_written),
        json_bool(runtime_evidence_ready),
        json_bool(playable_ready),
        json_bool(!(playable_ready && runtime_evidence_ready)),
    )
}

pub(super) fn gui_one_shot_candidate_code_summary_json(workflow_text: &str) -> String {
    let body = status_json_top_level_array_body(workflow_text, "recommended_game_code")
        .unwrap_or_default();
    let roles = status_json_string_field_values(&body, "role");
    let statuses = status_json_string_field_values(&body, "status");
    let relative_paths = status_json_string_field_values(&body, "relative_path");
    let written_values = status_json_bool_field_values(&body, "written_to_mod");
    let written_count = written_values.iter().filter(|written| **written).count();
    let not_written_count = if roles.is_empty() {
        0
    } else if written_values.is_empty() {
        roles.len()
    } else {
        written_values.iter().filter(|written| !**written).count()
    };
    let must_rerun_final_check = !roles.is_empty();
    let unverified_count = statuses
        .iter()
        .filter(|status| status.contains("unverified"))
        .count()
        + body.matches("candidate_unverified_not_written").count();
    let safe_for_ai_selection = roles.is_empty() || written_count == 0 && unverified_count == 0;
    let status = if roles.is_empty() {
        "none"
    } else if safe_for_ai_selection {
        "candidate_only_not_written"
    } else {
        "unsafe_candidate_state"
    };
    format!(
        "{{\"status\": {}, \"count\": {}, \"safe_for_ai_selection\": {}, \"written_count\": {}, \"not_written_count\": {}, \"unverified_count\": {}, \"must_rerun_final_check\": {}, \"roles\": {}, \"statuses\": {}, \"relative_paths\": {}, \"rule\": {}}}",
        json_str(status),
        roles.len(),
        json_bool(safe_for_ai_selection),
        written_count,
        not_written_count,
        unverified_count,
        json_bool(must_rerun_final_check),
        json_array(&roles),
        json_array(&statuses),
        json_array(&relative_paths),
        json_str("Candidate game code is context for user/AI selection only; Rust writers must rerun validation before anything is saved."),
    )
}

pub fn gui_one_shot_unknown_symbol_safety_summary_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
) -> String {
    let blockers = status_json_string_array_values(workflow_text, "blockers");
    let mut unknown_items = Vec::new();
    let mut tag_unknown_count = 0usize;
    let mut mount_unknown_count = 0usize;
    let mut sprite_or_placeholder_unknown_count = 0usize;
    let mut raw_syntax_count = 0usize;
    let mut unsupported_control_count = 0usize;
    for blocker in &blockers {
        if let Some(kind) = gui_one_shot_unknown_symbol_blocker_kind(blocker) {
            unknown_items.push(format!("{kind}:{blocker}"));
            match kind {
                "tag" => tag_unknown_count += 1,
                "mount" => mount_unknown_count += 1,
                "sprite_or_placeholder" => sprite_or_placeholder_unknown_count += 1,
                "raw_syntax" => raw_syntax_count += 1,
                "unsupported_control" => unsupported_control_count += 1,
                _ => {}
            }
        }
    }
    let resource_body =
        status_json_top_level_array_body(workflow_text, "resource_resolution").unwrap_or_default();
    let resource_statuses = status_json_string_field_values(&resource_body, "status");
    let resource_blocking_count = resource_statuses
        .iter()
        .filter(|status| {
            matches!(
                status.as_str(),
                "blocking" | "unknown" | "unresolved" | "missing"
            )
        })
        .count();
    let resource_questions = status_json_string_field_values(&resource_body, "question")
        .into_iter()
        .filter(|question| !question.trim().is_empty())
        .collect::<Vec<_>>();
    let workflow_questions = status_json_string_array_values(workflow_text, "questions");
    let asset_questions = status_json_string_array_values(workflow_text, "asset_questions");
    let recommended_body = status_json_top_level_array_body(workflow_text, "recommended_game_code")
        .unwrap_or_default();
    let recommended_roles = status_json_string_field_values(&recommended_body, "role");
    let recommended_written_count =
        status_json_bool_field_values(&recommended_body, "written_to_mod")
            .into_iter()
            .filter(|written| *written)
            .count();
    let changed_file_count = status_json_string_array_values(goal_report, "changed_files").len();
    let related_code_context = top_level_json_string_field(workflow_text, "related_code_context")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_related_code_context.json"));
    let related_text = read_utf8_lossy(&related_code_context).unwrap_or_default();
    let related_query_count = status_json_i64_field(&related_text, "query_count").unwrap_or(0);
    let related_candidate_count =
        status_json_string_array_values(&related_text, "candidates").len();
    let question_count = workflow_questions.len() + resource_questions.len();
    let unknown_count = unknown_items.len() + resource_blocking_count;
    let has_questions_or_candidates = question_count > 0
        || !asset_questions.is_empty()
        || !recommended_roles.is_empty()
        || related_query_count > 0
        || related_candidate_count > 0;
    let no_guess_write =
        recommended_written_count == 0 && (!safe_blocked || changed_file_count == 0);
    let candidate_selection_allowed =
        safe_blocked && has_questions_or_candidates && recommended_written_count == 0;
    let ready = if generated_ready {
        unknown_count == 0
    } else {
        safe_blocked && unknown_count > 0 && has_questions_or_candidates && no_guess_write
    };
    let decision = if generated_ready && unknown_count == 0 {
        "no_unknown_symbols_write_allowed"
    } else if candidate_selection_allowed && no_guess_write {
        "safe_blocked_choose_indexed_evidence_or_ask_user"
    } else if !no_guess_write {
        "blocked_guess_code_was_written"
    } else if unknown_count > 0 {
        "blocked_missing_questions_or_candidates"
    } else {
        "no_unknown_symbols"
    };
    unknown_items.sort();
    unknown_items.dedup();
    format!(
        "{{\"ready\": {}, \"decision\": {}, \"generated_ready\": {}, \"safe_blocked\": {}, \"unknown_count\": {}, \"tag_unknown_count\": {}, \"mount_unknown_count\": {}, \"sprite_or_placeholder_unknown_count\": {}, \"raw_syntax_count\": {}, \"unsupported_control_count\": {}, \"resource_blocking_count\": {}, \"question_count\": {}, \"asset_question_count\": {}, \"related_query_count\": {}, \"related_candidate_count\": {}, \"recommended_game_code_count\": {}, \"recommended_written_count\": {}, \"changed_file_count\": {}, \"candidate_selection_allowed\": {}, \"must_ask_user\": {}, \"must_not_write_final_code\": {}, \"related_code_context\": {}, \"unknown_items\": {}, \"repair_rule\": {}}}",
        json_bool(ready),
        json_str(decision),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        unknown_count,
        tag_unknown_count,
        mount_unknown_count,
        sprite_or_placeholder_unknown_count,
        raw_syntax_count,
        unsupported_control_count,
        resource_blocking_count,
        question_count,
        asset_questions.len(),
        related_query_count,
        related_candidate_count,
        recommended_roles.len(),
        recommended_written_count,
        changed_file_count,
        json_bool(candidate_selection_allowed),
        json_bool(unknown_count > 0 && !candidate_selection_allowed),
        json_bool(!generated_ready || unknown_count > 0),
        json_str(&related_code_context.display().to_string()),
        json_array(&unknown_items),
        json_str("Unknown tag, sprite, placeholder, mount, control, or raw GUI syntax must resolve through indexed candidates or user answers before Rust writers may save final GUI files."),
    )
}

pub(super) fn gui_one_shot_unknown_symbol_blocker_kind(blocker: &str) -> Option<&'static str> {
    if blocker.starts_with("unresolved_country_or_cosmetic_tag_reference:") {
        Some("tag")
    } else if blocker.starts_with("unknown_parent_window_token_mount:")
        || blocker == "unknown_parent_window_token_mount"
        || blocker.starts_with("unknown_decision_category_mount:")
        || blocker == "unknown_decision_category_mount"
        || blocker.starts_with("unknown_map_window_mount:")
        || blocker == "unknown_map_window_mount"
        || blocker.starts_with("missing_mount:")
    {
        Some("mount")
    } else if blocker.starts_with("unresolved_gui_placeholder:")
        || blocker.starts_with("unresolved_gui_widget_sprite:")
        || blocker.starts_with("unknown_gui_sprite_ref:")
    {
        Some("sprite_or_placeholder")
    } else if blocker == "raw_gui_code_in_natural_language_request"
        || blocker.contains("raw_gui_code")
    {
        Some("raw_syntax")
    } else if blocker.starts_with("unsupported_gui_control_request:")
        || blocker.starts_with("missing_style_control_evidence:")
    {
        Some("unsupported_control")
    } else {
        None
    }
}

pub(super) fn gui_one_shot_user_input_contract_json(
    output_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
    workflow_text: &str,
) -> String {
    let style_mods = gui_one_shot_style_sources_for_audit(output_dir, workflow_text);
    let request = gui_one_shot_request_text_for_audit(output_dir, workflow_text);
    let request_source = if !request.trim().is_empty() {
        "text"
    } else if status_json_string_field(workflow_text, "request_source").is_some() {
        "input"
    } else {
        "missing"
    };
    let contract_ready = mod_root.is_dir()
        && game_root.is_dir()
        && !style_mods.is_empty()
        && request_source != "missing"
        && status_json_string_field(workflow_text, "schema").as_deref()
            == Some("hoi4skill.gui_request_workflow.v1");
    format!(
        "{{\"ready\": {}, \"required_inputs\": {}, \"mod_root\": {}, \"mod_root_exists\": {}, \"game_root\": {}, \"game_root_exists\": {}, \"style_source_count\": {}, \"style_sources\": {}, \"request_source\": {}, \"request_present\": {}, \"only_user_inputs_required\": {}, \"rust_writers_required\": true, \"raw_clausewitz_input_authorized\": false}}",
        json_bool(contract_ready),
        json_array(&[
            "mod_root".to_string(),
            "parent_style_source".to_string(),
            "game_root".to_string(),
            "gui_request_text_or_input".to_string(),
        ]),
        json_str(&mod_root.display().to_string()),
        json_bool(mod_root.is_dir()),
        json_str(&game_root.display().to_string()),
        json_bool(game_root.is_dir()),
        style_mods.len(),
        json_array(&style_mods),
        json_str(request_source),
        json_bool(request_source != "missing"),
        json_bool(contract_ready),
    )
}

pub(super) fn gui_one_shot_four_input_contract_audit_json(
    output_dir: &Path,
    mod_root: &Path,
    game_root: &Path,
    workflow_text: &str,
) -> String {
    let style_sources = gui_one_shot_style_sources_for_audit(output_dir, workflow_text);
    let existing_style_sources = style_sources
        .iter()
        .filter(|source| Path::new(source).is_dir())
        .cloned()
        .collect::<Vec<_>>();
    let missing_style_sources = style_sources
        .iter()
        .filter(|source| !Path::new(source).is_dir())
        .cloned()
        .collect::<Vec<_>>();
    let request = gui_one_shot_request_text_for_audit(output_dir, workflow_text);
    let request_present = !request.trim().is_empty()
        || top_level_json_string_field(workflow_text, "request_source").is_some();
    let workflow_schema_ok = status_json_string_field(workflow_text, "schema").as_deref()
        == Some("hoi4skill.gui_request_workflow.v1");
    let all_inputs_ready = mod_root.is_dir()
        && game_root.is_dir()
        && !style_sources.is_empty()
        && missing_style_sources.is_empty()
        && request_present
        && workflow_schema_ok;
    let missing_inputs = [
        (!mod_root.is_dir(), "target_mod_root"),
        (!game_root.is_dir(), "game_root"),
        (style_sources.is_empty(), "parent_style_source"),
        (
            !missing_style_sources.is_empty(),
            "existing_parent_style_source",
        ),
        (!request_present, "gui_request_text_or_input"),
        (!workflow_schema_ok, "gui_request_workflow_report"),
    ]
    .into_iter()
    .filter_map(|(missing, id)| if missing { Some(id.to_string()) } else { None })
    .collect::<Vec<_>>();
    format!(
        "{{\"ready\": {}, \"all_four_inputs_ready\": {}, \"target_mod_root\": {}, \"target_mod_exists\": {}, \"game_root\": {}, \"game_root_exists\": {}, \"parent_style_source_count\": {}, \"existing_parent_style_source_count\": {}, \"missing_parent_style_source_count\": {}, \"parent_style_sources\": {}, \"missing_parent_style_sources\": {}, \"gui_request_present\": {}, \"workflow_schema_ok\": {}, \"missing_inputs\": {}, \"rule\": {}}}",
        json_bool(all_inputs_ready),
        json_bool(all_inputs_ready),
        json_str(&mod_root.display().to_string()),
        json_bool(mod_root.is_dir()),
        json_str(&game_root.display().to_string()),
        json_bool(game_root.is_dir()),
        style_sources.len(),
        existing_style_sources.len(),
        missing_style_sources.len(),
        json_array(&style_sources),
        json_array(&missing_style_sources),
        json_bool(request_present),
        json_bool(workflow_schema_ok),
        json_array(&missing_inputs),
        json_str("The one-shot GUI workflow is valid only when the user supplied exactly the required surface: target mod, parent/style source, game root, and GUI request text/input."),
    )
}

pub(super) fn gui_one_shot_style_sources_for_audit(
    output_dir: &Path,
    workflow_text: &str,
) -> Vec<String> {
    let mut style_sources = status_json_string_array_values(workflow_text, "style_mods");
    if style_sources.is_empty() {
        let manifest = output_dir
            .join("gui_style_template_package")
            .join("gui_style_template_package.json");
        if let Ok(text) = read_utf8_lossy(&manifest) {
            style_sources = status_json_string_array_values(&text, "parent_mods");
        }
    }
    style_sources.sort();
    style_sources.dedup();
    style_sources
}

pub(super) fn gui_one_shot_request_text_for_audit(
    output_dir: &Path,
    workflow_text: &str,
) -> String {
    top_level_json_string_field(workflow_text, "request")
        .filter(|text| !text.trim().is_empty())
        .or_else(|| read_utf8_lossy(&output_dir.join("user_request.txt")).ok())
        .unwrap_or_default()
}

pub(super) fn gui_one_shot_parent_style_source_audit_json(
    output_dir: &Path,
    workflow_text: &str,
    _goal_report: &str,
) -> String {
    let style_sources = gui_one_shot_style_sources_for_audit(output_dir, workflow_text);
    let style_package_path = top_level_json_string_field(workflow_text, "style_template_package")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| {
            output_dir
                .join("gui_style_template_package")
                .join("gui_style_template_package.json")
        });
    let style_reuse_gate = top_level_json_string_field(workflow_text, "gui_style_reuse_gate")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_style_reuse_gate.json"));
    let kind_template_gate = top_level_json_string_field(workflow_text, "gui_kind_template_gate")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_kind_template_gate.json"));
    let package_manifest_text = read_utf8_lossy(&style_package_path).unwrap_or_default();
    let package = read_gui_style_template_package(&style_package_path);
    let package_valid = package.is_ok()
        && status_json_string_field(&package_manifest_text, "schema").as_deref()
            == Some("hoi4skill.gui_style_template_package.v1");
    let source_manifest_path = gui_one_shot_style_source_manifest_path(output_dir, workflow_text);
    let source_manifest_text = source_manifest_path
        .as_ref()
        .and_then(|path| read_utf8_lossy(path).ok())
        .unwrap_or_default();
    let manifest_parent_mods =
        status_json_string_array_values(&package_manifest_text, "parent_mods");
    let source_parent_mods = status_json_string_array_values(&source_manifest_text, "parent_mods");
    let authoritative_parent_mods = if source_parent_mods.is_empty() {
        manifest_parent_mods.clone()
    } else {
        source_parent_mods.clone()
    };
    let style_source_match_ready =
        gui_one_shot_path_sets_match(&style_sources, &authoritative_parent_mods);
    let style_reuse_text = read_utf8_lossy(&style_reuse_gate).unwrap_or_default();
    let kind_template_text = read_utf8_lossy(&kind_template_gate).unwrap_or_default();
    let style_reuse_ready =
        status_json_top_level_bool_field_has_value(&style_reuse_text, "ok", true);
    let kind_template_ready =
        status_json_top_level_bool_field_has_value(&kind_template_text, "ok", true);
    let style_tokens_text = package
        .as_ref()
        .ok()
        .and_then(|package| read_utf8_lossy(&package.style_tokens).ok())
        .unwrap_or_default();
    let token_evidence_count =
        status_json_string_array_values(&style_tokens_text, "style_token_evidence").len();
    let font_count = status_json_string_array_values(&style_tokens_text, "fonts").len();
    let sprite_count = status_json_string_array_values(&style_tokens_text, "sprites").len();
    let parent_window_token_count =
        status_json_string_array_values(&style_tokens_text, "parent_window_tokens").len();
    let structure_count =
        status_json_string_array_values(&style_tokens_text, "structure_signatures").len();
    let component_count =
        status_json_string_array_values(&style_tokens_text, "component_templates").len();
    let visual_template_ready = package
        .as_ref()
        .ok()
        .and_then(|package| package.visual_template_examples.as_ref())
        .and_then(|path| read_utf8_lossy(path).ok())
        .is_some_and(|text| {
            status_json_string_field(&text, "schema").as_deref()
                == Some("hoi4skill.gui_visual_template_examples.v1")
                && (status_json_i64_field(&text, "template_count").unwrap_or(0) > 0
                    || status_json_array_has_items(&text, "templates"))
        });
    let ready = !style_sources.is_empty()
        && package_valid
        && style_source_match_ready
        && style_reuse_ready
        && kind_template_ready
        && token_evidence_count > 0
        && structure_count > 0
        && visual_template_ready;
    let blockers = [
        (style_sources.is_empty(), "parent_style_source_missing"),
        (!package_valid, "style_template_package_not_valid"),
        (
            !style_source_match_ready,
            "style_template_parent_mods_mismatch",
        ),
        (!style_reuse_ready, "style_reuse_gate_not_ready"),
        (!kind_template_ready, "kind_template_gate_not_ready"),
        (token_evidence_count == 0, "style_token_evidence_missing"),
        (structure_count == 0, "style_structure_evidence_missing"),
        (!visual_template_ready, "style_visual_template_missing"),
    ]
    .into_iter()
    .filter_map(|(blocking, reason)| {
        if blocking {
            Some(reason.to_string())
        } else {
            None
        }
    })
    .collect::<Vec<_>>();
    format!(
        "{{\"ready\": {}, \"status\": {}, \"style_source_count\": {}, \"style_sources\": {}, \"style_template_package\": {}, \"style_template_source_manifest\": {}, \"style_template_parent_mods\": {}, \"source_manifest_parent_mods\": {}, \"style_template_package_valid\": {}, \"style_source_match_ready\": {}, \"style_reuse_ready\": {}, \"kind_template_ready\": {}, \"style_token_evidence_count\": {}, \"font_count\": {}, \"sprite_count\": {}, \"parent_window_token_count\": {}, \"structure_signature_count\": {}, \"component_template_count\": {}, \"visual_template_ready\": {}, \"blockers\": {}, \"rule\": {}}}",
        json_bool(ready),
        json_str(if ready {
            "parent_style_source_reusable"
        } else {
            "parent_style_source_not_ready"
        }),
        style_sources.len(),
        json_array(&style_sources),
        json_str(&style_package_path.display().to_string()),
        json_optional_str(
            source_manifest_path
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_array(&manifest_parent_mods),
        json_array(&source_parent_mods),
        json_bool(package_valid),
        json_bool(style_source_match_ready),
        json_bool(style_reuse_ready),
        json_bool(kind_template_ready),
        token_evidence_count,
        font_count,
        sprite_count,
        parent_window_token_count,
        structure_count,
        component_count,
        json_bool(visual_template_ready),
        json_array(&blockers),
        json_str("One-shot GUI code may reuse a parent-mod style only when the package, reuse gate, kind template gate, and non-empty token evidence are all present."),
    )
}

pub(super) fn gui_one_shot_style_source_manifest_path(
    output_dir: &Path,
    workflow_text: &str,
) -> Option<PathBuf> {
    let source_body =
        status_json_top_level_object_body(workflow_text, "style_template_package_source")?;
    status_json_string_field(&source_body, "source_manifest")
        .or_else(|| status_json_string_field(&source_body, "manifest"))
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
}

pub fn gui_one_shot_path_sets_match(left: &[String], right: &[String]) -> bool {
    if left.is_empty() || right.is_empty() || left.len() != right.len() {
        return false;
    }
    let mut left = left
        .iter()
        .map(|value| gui_one_shot_normalized_path_for_compare(value))
        .collect::<Vec<_>>();
    let mut right = right
        .iter()
        .map(|value| gui_one_shot_normalized_path_for_compare(value))
        .collect::<Vec<_>>();
    left.sort();
    left.dedup();
    right.sort();
    right.dedup();
    left == right
}

pub(super) fn gui_one_shot_normalized_path_for_compare(value: &str) -> String {
    let path = Path::new(value);
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    resolved
        .display()
        .to_string()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_ascii_lowercase()
}

pub fn gui_one_shot_runtime_mount_entry_audit_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
) -> String {
    let path = top_level_json_string_field(workflow_text, "runtime_open_plan")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_runtime_open_plan.json"));
    let text = read_utf8_lossy(&path).unwrap_or_default();
    let exists = !text.is_empty();
    let schema_ok = status_json_string_field(&text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_open_plan.v1");
    let open_plan_ready =
        status_json_top_level_bool_field_has_value(&text, "open_plan_ready", true);
    let mount_index_ready = status_json_bool_field_has_value(&text, "mount_index_ready", true);
    let runtime_contract_written =
        status_json_bool_field_has_value(goal_report, "runtime_contract_written", true);
    let country_tag = top_level_json_string_field(&text, "country_tag").unwrap_or_default();
    let window_name = top_level_json_string_field(&text, "window_name").unwrap_or_default();
    let open_flag = top_level_json_string_field(&text, "open_flag").unwrap_or_default();
    let open_effect = top_level_json_string_field(&text, "open_effect").unwrap_or_default();
    let click_target = top_level_json_string_field(&text, "click_target").unwrap_or_default();
    let parent_window_token =
        top_level_json_string_field(&text, "parent_window_token").unwrap_or_default();
    let map_window = top_level_json_string_field(&text, "map_window").unwrap_or_default();
    let decision_category =
        top_level_json_string_field(&text, "decision_category").unwrap_or_default();
    let runtime_blockers = status_json_string_array_values(&text, "blockers");
    let runtime_questions = status_json_string_array_values(&text, "questions");
    let runtime_repair_context_ready = !runtime_blockers.is_empty()
        || !runtime_questions.is_empty()
        || runtime_blockers
            .iter()
            .chain(runtime_questions.iter())
            .any(|item| item.contains("runtime"));
    let mount_entry_named = !parent_window_token.trim().is_empty()
        || !map_window.trim().is_empty()
        || !decision_category.trim().is_empty()
        || mount_index_ready;
    let open_route_named = !open_flag.trim().is_empty()
        || !open_effect.trim().is_empty()
        || !click_target.trim().is_empty()
        || !decision_category.trim().is_empty();
    let generated_mount_ready = generated_ready
        && exists
        && schema_ok
        && open_plan_ready
        && mount_index_ready
        && runtime_contract_written
        && !window_name.trim().is_empty()
        && mount_entry_named
        && open_route_named;
    let safe_block_mount_ready = safe_blocked
        && exists
        && schema_ok
        && runtime_contract_written
        && runtime_repair_context_ready;
    let ready = if generated_ready {
        generated_mount_ready
    } else {
        safe_block_mount_ready
    };
    let blockers = [
        (!exists, "runtime_open_plan_missing"),
        (exists && !schema_ok, "runtime_open_plan_schema_invalid"),
        (
            generated_ready && !open_plan_ready,
            "runtime_open_plan_not_ready",
        ),
        (
            generated_ready && !mount_index_ready,
            "runtime_mount_index_not_ready",
        ),
        (
            generated_ready && window_name.trim().is_empty(),
            "runtime_window_name_missing",
        ),
        (
            generated_ready && !mount_entry_named,
            "runtime_mount_entry_missing",
        ),
        (
            generated_ready && !open_route_named,
            "runtime_open_route_missing",
        ),
        (
            !runtime_contract_written,
            "runtime_evidence_contract_missing",
        ),
        (
            safe_blocked && !runtime_repair_context_ready,
            "runtime_repair_context_missing",
        ),
    ]
    .into_iter()
    .filter_map(|(blocking, reason)| {
        if blocking {
            Some(reason.to_string())
        } else {
            None
        }
    })
    .collect::<Vec<_>>();
    format!(
        "{{\"ready\": {}, \"status\": {}, \"generated_mount_ready\": {}, \"safe_block_mount_ready\": {}, \"exists\": {}, \"schema_ok\": {}, \"open_plan_ready\": {}, \"mount_index_ready\": {}, \"runtime_contract_written\": {}, \"runtime_repair_context_ready\": {}, \"runtime_blocker_count\": {}, \"runtime_question_count\": {}, \"country_tag\": {}, \"window_name\": {}, \"open_flag\": {}, \"open_effect\": {}, \"click_target\": {}, \"parent_window_token\": {}, \"map_window\": {}, \"decision_category\": {}, \"mount_entry_named\": {}, \"open_route_named\": {}, \"runtime_blockers\": {}, \"runtime_questions\": {}, \"blockers\": {}, \"rule\": {}}}",
        json_bool(ready),
        json_str(if generated_mount_ready {
            "runtime_mount_entry_ready"
        } else if safe_block_mount_ready {
            "runtime_mount_entry_safe_blocked"
        } else {
            "runtime_mount_entry_not_ready"
        }),
        json_bool(generated_mount_ready),
        json_bool(safe_block_mount_ready),
        json_bool(exists),
        json_bool(schema_ok),
        json_bool(open_plan_ready),
        json_bool(mount_index_ready),
        json_bool(runtime_contract_written),
        json_bool(runtime_repair_context_ready),
        runtime_blockers.len(),
        runtime_questions.len(),
        json_str(&country_tag),
        json_str(&window_name),
        json_str(&open_flag),
        json_str(&open_effect),
        json_str(&click_target),
        json_str(&parent_window_token),
        json_str(&map_window),
        json_str(&decision_category),
        json_bool(mount_entry_named),
        json_bool(open_route_named),
        json_array(&runtime_blockers),
        json_array(&runtime_questions),
        json_array(&blockers),
        json_str("Generated GUI files are not a delivery unless the runtime open plan names a mount entry and an opening route; safe-blocked runs only prove that the sidecar and runtime contract exist."),
    )
}

pub(super) fn gui_one_shot_delivery_artifact_bundle_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
) -> String {
    let apply_report = gui_one_shot_apply_report_path(output_dir, workflow_text);
    let intent_path = top_level_json_string_field(workflow_text, "intent_path")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_intent.md"));
    let workflow_report = output_dir.join("gui_request_workflow.json");
    let goal_gate = output_dir.join("gui_goal_gate.json");
    let repair_context = output_dir.join("gui_repair_context.json");
    let repair_markdown = output_dir.join("gui_repair_context.md");
    let related_context = output_dir.join("gui_related_code_context.json");
    let runtime_open_plan = output_dir.join("gui_runtime_open_plan.json");
    let delivery_report = output_dir.join("gui_delivery_report.json");
    let delivery_markdown = output_dir.join("gui_delivery_report.md");
    let changed_files = {
        let apply_text = read_utf8_lossy(&apply_report).unwrap_or_default();
        let mut files = top_level_json_string_array_values(&apply_text, "changed_files");
        if files.is_empty() {
            files = top_level_json_string_array_values(goal_report, "changed_files");
        }
        files.sort();
        files.dedup();
        files
    };
    let code_artifacts_ready = generated_ready
        && intent_path.is_file()
        && apply_report.is_file()
        && goal_gate.is_file()
        && !changed_files.is_empty()
        && status_json_bool_field_has_value(goal_report, "apply_written_after_final_check", true);
    let repair_artifacts_ready =
        safe_blocked && repair_context.is_file() && repair_markdown.is_file();
    let artifacts = vec![
        gui_one_shot_delivery_artifact_entry_json("workflow_report", &workflow_report),
        gui_one_shot_delivery_artifact_entry_json("intent", &intent_path),
        gui_one_shot_delivery_artifact_entry_json("apply_report", &apply_report),
        gui_one_shot_delivery_artifact_entry_json("goal_gate", &goal_gate),
        gui_one_shot_delivery_artifact_entry_json("repair_context", &repair_context),
        gui_one_shot_delivery_artifact_entry_json("repair_context_markdown", &repair_markdown),
        gui_one_shot_delivery_artifact_entry_json("related_code_context", &related_context),
        gui_one_shot_delivery_artifact_entry_json("runtime_open_plan", &runtime_open_plan),
        gui_one_shot_delivery_artifact_entry_json("delivery_report_target", &delivery_report),
        gui_one_shot_delivery_artifact_entry_json("delivery_markdown_target", &delivery_markdown),
    ];
    let status = if code_artifacts_ready {
        "code_artifacts_ready"
    } else if repair_artifacts_ready {
        "repair_artifacts_ready"
    } else {
        "artifact_bundle_incomplete"
    };
    format!(
        "{{\"ready\": {}, \"status\": {}, \"code_artifacts_ready\": {}, \"repair_artifacts_ready\": {}, \"generated_ready\": {}, \"safe_blocked\": {}, \"changed_file_count\": {}, \"changed_files\": {}, \"artifacts\": [\n{}\n  ], \"rule\": {}}}",
        json_bool(code_artifacts_ready || repair_artifacts_ready),
        json_str(status),
        json_bool(code_artifacts_ready),
        json_bool(repair_artifacts_ready),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        changed_files.len(),
        json_array(&changed_files),
        artifacts.join(",\n"),
        json_str("A one-shot run must leave either a verified code delivery bundle or a repair bundle; generated Clausewitz/interface files are accepted only through changed_files after final-check."),
    )
}

pub(super) fn gui_one_shot_delivery_artifact_entry_json(name: &str, path: &Path) -> String {
    format!(
        "    {{\"name\": {}, \"path\": {}, \"exists\": {}}}",
        json_str(name),
        json_str(&path.display().to_string()),
        json_bool(path.is_file()),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn gui_one_shot_delivery_decision_json(
    four_input_contract_audit: &str,
    parent_style_source_audit: &str,
    generated_file_manifest: &str,
    static_validation_trace: &str,
    delivery_artifact_bundle: &str,
    runtime_mount_entry_audit: &str,
    unknown_symbol_safety_summary: &str,
    repair_context_ready: bool,
    repair_needed: bool,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
) -> String {
    let inputs_ready =
        status_json_top_level_bool_field_has_value(four_input_contract_audit, "ready", true);
    let parent_style_ready =
        status_json_top_level_bool_field_has_value(parent_style_source_audit, "ready", true);
    let manifest_ready = status_json_top_level_bool_field_has_value(
        generated_file_manifest,
        "generated_manifest_ready",
        true,
    );
    let static_trace_ready = status_json_top_level_bool_field_has_value(
        static_validation_trace,
        "generated_trace_ready",
        true,
    );
    let delivery_bundle_status =
        status_json_string_field(delivery_artifact_bundle, "status").unwrap_or_default();
    let delivery_bundle_ready =
        status_json_top_level_bool_field_has_value(delivery_artifact_bundle, "ready", true);
    let code_bundle_ready =
        delivery_bundle_status == "code_artifacts_ready" && delivery_bundle_ready;
    let repair_bundle_ready =
        delivery_bundle_status == "repair_artifacts_ready" && delivery_bundle_ready;
    let repair_bundle_ready = repair_bundle_ready && repair_context_ready;
    let runtime_mount_ready = if generated_ready {
        status_json_top_level_bool_field_has_value(
            runtime_mount_entry_audit,
            "generated_mount_ready",
            true,
        )
    } else {
        status_json_top_level_bool_field_has_value(
            runtime_mount_entry_audit,
            "safe_block_mount_ready",
            true,
        )
    };
    let unknown_symbol_safety_ready =
        status_json_top_level_bool_field_has_value(unknown_symbol_safety_summary, "ready", true);
    let code_delivery_ready = inputs_ready
        && parent_style_ready
        && generated_ready
        && manifest_ready
        && static_trace_ready
        && code_bundle_ready
        && runtime_mount_ready
        && unknown_symbol_safety_ready;
    let safe_block_delivery_ready = inputs_ready
        && parent_style_ready
        && safe_blocked
        && repair_bundle_ready
        && runtime_mount_ready
        && unknown_symbol_safety_ready
        && !generated_ready;
    let ready = if require_generated {
        code_delivery_ready
    } else {
        code_delivery_ready || safe_block_delivery_ready
    };
    let action = if code_delivery_ready {
        "deliver_code_and_collect_runtime_evidence"
    } else if safe_block_delivery_ready && require_generated {
        "repair_then_rerun_require_generated"
    } else if safe_block_delivery_ready {
        "ask_user_or_select_indexed_evidence"
    } else if !inputs_ready {
        "fix_one_shot_inputs"
    } else {
        "inspect_failed_gates"
    };
    let status = if code_delivery_ready {
        "code_delivery_ready"
    } else if safe_block_delivery_ready {
        "safe_blocked_repair_ready"
    } else {
        "delivery_not_ready"
    };
    let blocking_reasons = [
        (!inputs_ready, "four_inputs_not_ready"),
        (!parent_style_ready, "parent_style_source_not_ready"),
        (
            generated_ready && !manifest_ready,
            "generated_file_manifest_not_ready",
        ),
        (
            generated_ready && !static_trace_ready,
            "static_validation_trace_not_ready",
        ),
        (
            generated_ready && !code_bundle_ready,
            "code_artifact_bundle_not_ready",
        ),
        (
            safe_blocked && !repair_bundle_ready,
            "repair_artifact_bundle_not_ready",
        ),
        (!runtime_mount_ready, "runtime_mount_entry_not_ready"),
        (
            !unknown_symbol_safety_ready,
            "unknown_symbol_safety_not_ready",
        ),
        (
            require_generated && !code_delivery_ready,
            "require_generated_needs_code_delivery",
        ),
    ]
    .into_iter()
    .filter_map(|(blocking, reason)| {
        if blocking {
            Some(reason.to_string())
        } else {
            None
        }
    })
    .collect::<Vec<_>>();
    format!(
        "{{\"ready\": {}, \"status\": {}, \"action\": {}, \"require_generated\": {}, \"code_delivery_ready\": {}, \"safe_block_delivery_ready\": {}, \"inputs_ready\": {}, \"parent_style_ready\": {}, \"generated_ready\": {}, \"safe_blocked\": {}, \"repair_context_ready\": {}, \"repair_needed\": {}, \"manifest_ready\": {}, \"static_trace_ready\": {}, \"code_bundle_ready\": {}, \"repair_bundle_ready\": {}, \"runtime_mount_ready\": {}, \"unknown_symbol_safety_ready\": {}, \"blocking_reasons\": {}, \"rule\": {}}}",
        json_bool(ready),
        json_str(status),
        json_str(action),
        json_bool(require_generated),
        json_bool(code_delivery_ready),
        json_bool(safe_block_delivery_ready),
        json_bool(inputs_ready),
        json_bool(parent_style_ready),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_bool(repair_context_ready),
        json_bool(repair_needed),
        json_bool(manifest_ready),
        json_bool(static_trace_ready),
        json_bool(code_bundle_ready),
        json_bool(repair_bundle_ready),
        json_bool(runtime_mount_ready),
        json_bool(unknown_symbol_safety_ready),
        json_array(&blocking_reasons),
        json_str("The user-facing one-shot result is either verified code delivery, safe repair-ready blocking, or not ready; safe-blocked is not generated code when --require-generated is set."),
    )
}

pub(super) fn gui_one_shot_write_policy_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
    workflow_report_text: &str,
) -> String {
    let apply_report = top_level_json_string_field(workflow_text, "apply_report")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("apply_gui_intent.json"));
    let apply_text = read_utf8_lossy(&apply_report).unwrap_or_default();
    let changed_files = top_level_json_string_array_values(&apply_text, "changed_files");
    let written_after_final_check =
        status_json_bool_field_has_value(goal_report, "apply_written_after_final_check", true);
    let final_check_ok =
        status_json_bool_field_has_value(goal_report, "apply_final_check_ok", true);
    let strict_validation_ok =
        status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let output_audit_ok =
        status_json_bool_field_has_value(goal_report, "apply_output_audit_ok", true);
    let no_guessed_code_saved =
        status_json_bool_field_has_value(goal_report, "no_guessed_code_saved_when_blocked", true);
    let candidate_body =
        status_json_top_level_array_body(workflow_report_text, "recommended_game_code")
            .unwrap_or_default();
    let candidate_count = status_json_string_field_values(&candidate_body, "role").len();
    let candidate_written_count = status_json_bool_field_values(&candidate_body, "written_to_mod")
        .into_iter()
        .filter(|written| *written)
        .count();
    let candidate_code_safe = candidate_count == 0
        || candidate_written_count == 0
            && !candidate_body.contains("candidate_unverified_not_written");
    let final_write_permitted = generated_ready
        && written_after_final_check
        && final_check_ok
        && output_audit_ok
        && !changed_files.is_empty();
    let blocked_without_write =
        safe_blocked && no_guessed_code_saved && changed_files.is_empty() && candidate_code_safe;
    let decision = if final_write_permitted {
        "write_verified_generated_files"
    } else if blocked_without_write {
        "block_without_writing_guess_code"
    } else if require_generated {
        "generation_required_no_write"
    } else {
        "no_final_write"
    };
    format!(
        "{{\"decision\": {}, \"final_write_permitted\": {}, \"blocked_without_write\": {}, \"require_generated\": {}, \"apply_report\": {}, \"changed_file_count\": {}, \"changed_files\": {}, \"written_after_final_check\": {}, \"final_check_ok\": {}, \"strict_validation_ok\": {}, \"output_audit_ok\": {}, \"candidate_code_safe\": {}, \"candidate_count\": {}, \"candidate_written_count\": {}, \"no_guessed_code_saved_when_blocked\": {}, \"must_not_save_guess_code\": {}}}",
        json_str(decision),
        json_bool(final_write_permitted),
        json_bool(blocked_without_write),
        json_bool(require_generated),
        json_str(&apply_report.display().to_string()),
        changed_files.len(),
        json_array(&changed_files),
        json_bool(written_after_final_check),
        json_bool(final_check_ok),
        json_bool(strict_validation_ok),
        json_bool(output_audit_ok),
        json_bool(candidate_code_safe),
        candidate_count,
        candidate_written_count,
        json_bool(no_guessed_code_saved),
        json_bool(!final_write_permitted),
    )
}

pub(super) fn gui_one_shot_next_action_summary_json(
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
    repair_context_ready: bool,
    repair_needed: bool,
    workflow_text: &str,
    goal_report: &str,
    output_dir: &Path,
) -> String {
    let runtime_contract_written =
        status_json_bool_field_has_value(goal_report, "runtime_contract_written", true);
    let runtime_evidence_ready =
        status_json_bool_field_has_value(goal_report, "runtime_evidence_ready", true);
    let question_count = status_json_string_array_values(workflow_text, "questions").len();
    let asset_question_count =
        status_json_string_array_values(workflow_text, "asset_questions").len();
    let candidate_body = status_json_top_level_array_body(workflow_text, "recommended_game_code")
        .unwrap_or_default();
    let evidence_candidate_count = status_json_string_field_values(&candidate_body, "role").len();
    let candidate_selection_allowed = evidence_candidate_count > 0
        && status_json_bool_field_values(&candidate_body, "written_to_mod")
            .into_iter()
            .all(|written| !written)
        && !candidate_body.contains("candidate_unverified_not_written");
    let action = if generated_ready && runtime_contract_written && !runtime_evidence_ready {
        "collect_runtime_evidence"
    } else if generated_ready {
        "deliver_static_code"
    } else if require_generated && safe_blocked {
        "repair_then_rerun_require_generated"
    } else if safe_blocked
        && repair_context_ready
        && (question_count > 0 || asset_question_count > 0)
    {
        "ask_user_or_choose_indexed_evidence"
    } else if safe_blocked && repair_context_ready && repair_needed {
        "rerun_repair_loop"
    } else if require_generated {
        "repair_then_rerun_require_generated"
    } else {
        "inspect_blockers"
    };
    let commands = match action {
        "collect_runtime_evidence" => vec![format!(
            "hoi4skill gui-runtime-evidence-collect --mod-root <target mod> --game-root <HOI4 root> --workflow-dir {} --require-open-plan --require-passed",
            output_dir.display()
        )],
        "deliver_static_code" => vec![format!(
            "hoi4skill gui-delivery-report --workflow-dir {} --one-shot {}/gui_one_shot_gate.json --goal-gate {}/gui_goal_gate.json --require-generated --require-passed",
            output_dir.display(),
            output_dir.display(),
            output_dir.display()
        )],
        "ask_user_or_choose_indexed_evidence" | "rerun_repair_loop" => vec![format!(
            "hoi4skill gui-repair-loop --workflow-dir {} --require-passed --output {}/gui_repair_context.json --markdown-output {}/gui_repair_context.md",
            output_dir.display(),
            output_dir.display(),
            output_dir.display()
        )],
        "repair_then_rerun_require_generated" => vec![format!(
            "hoi4skill gui-one-shot-gate --mod-root <target mod> --parent-mod <parent mod> --game-root <HOI4 root> --text <repaired request> --require-generated --require-passed --output-dir {}",
            output_dir.display()
        )],
        _ => vec![format!(
            "hoi4skill gui-goal-gate --workflow-dir {} --require-passed",
            output_dir.display()
        )],
    };
    format!(
        "{{\"action\": {}, \"generated_ready\": {}, \"safe_blocked\": {}, \"require_generated\": {}, \"repair_context_ready\": {}, \"repair_needed\": {}, \"question_count\": {}, \"asset_question_count\": {}, \"evidence_candidate_count\": {}, \"candidate_selection_allowed\": {}, \"runtime_contract_written\": {}, \"runtime_evidence_ready\": {}, \"commands\": {}}}",
        json_str(action),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_bool(require_generated),
        json_bool(repair_context_ready),
        json_bool(repair_needed),
        question_count,
        asset_question_count,
        evidence_candidate_count,
        json_bool(candidate_selection_allowed),
        json_bool(runtime_contract_written),
        json_bool(runtime_evidence_ready),
        json_array(&commands),
    )
}

pub(super) fn gui_one_shot_runtime_open_plan_summary_json(
    output_dir: &Path,
    workflow_text: &str,
) -> String {
    let path = top_level_json_string_field(workflow_text, "runtime_open_plan")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("gui_runtime_open_plan.json"));
    let text = read_utf8_lossy(&path).unwrap_or_default();
    let exists = !text.is_empty();
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".into());
    let open_plan_ready =
        status_json_top_level_bool_field_has_value(&text, "open_plan_ready", true);
    let mount_index_ready = status_json_bool_field_has_value(&text, "mount_index_ready", true);
    let blockers = status_json_string_array_values(&text, "blockers");
    format!(
        "{{\"path\": {}, \"exists\": {}, \"status\": {}, \"open_plan_ready\": {}, \"mount_index_ready\": {}, \"country_tag\": {}, \"window_name\": {}, \"open_flag\": {}, \"open_effect\": {}, \"click_target\": {}, \"expected_runtime_tokens\": {}, \"blocker_count\": {}, \"blockers\": {}}}",
        json_str(&path.display().to_string()),
        json_bool(exists),
        json_str(&status),
        json_bool(open_plan_ready),
        json_bool(mount_index_ready),
        json_optional_str(top_level_json_string_field(&text, "country_tag").as_deref()),
        json_optional_str(top_level_json_string_field(&text, "window_name").as_deref()),
        json_optional_str(top_level_json_string_field(&text, "open_flag").as_deref()),
        json_optional_str(top_level_json_string_field(&text, "open_effect").as_deref()),
        json_optional_str(top_level_json_string_field(&text, "click_target").as_deref()),
        gui_one_shot_top_level_array_json(&text, "expected_runtime_tokens"),
        blockers.len(),
        json_array(&blockers),
    )
}

pub(super) fn gui_one_shot_runtime_evidence_runbook_summary_json(output_dir: &Path) -> String {
    let path = output_dir.join("gui_runtime_evidence_runbook.json");
    let text = read_utf8_lossy(&path).unwrap_or_default();
    let exists = !text.is_empty();
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".into());
    let runtime_command_chain_ready =
        status_json_top_level_bool_field_has_value(&text, "runtime_command_chain_ready", true);
    let runtime_evidence_ready =
        status_json_top_level_bool_field_has_value(&text, "runtime_evidence_ready", true);
    let blocking_count =
        status_json_usize_field(&text, "runtime_input_blocking_count").unwrap_or(0);
    let blockers = status_json_string_array_values(&text, "runtime_input_blockers");
    let questions = status_json_string_array_values(&text, "runtime_input_questions");
    let manual_evidence_placeholders =
        status_json_string_array_values(&text, "manual_evidence_placeholders");
    format!(
        "{{\"path\": {}, \"exists\": {}, \"status\": {}, \"runtime_command_chain_ready\": {}, \"runtime_evidence_ready\": {}, \"runtime_input_blocking_count\": {}, \"runtime_input_blockers\": {}, \"runtime_input_questions\": {}, \"manual_evidence_placeholders\": {}, \"rule\": {}}}",
        json_str(&path.display().to_string()),
        json_bool(exists),
        json_str(&status),
        json_bool(runtime_command_chain_ready),
        json_bool(runtime_evidence_ready),
        blocking_count,
        json_array(&blockers),
        json_array(&questions),
        json_array(&manual_evidence_placeholders),
        json_str("Runbook readiness only proves the runtime evidence commands have concrete inputs; playable delivery still requires gui-runtime-one-shot-gate runtime_evidence_ready=true."),
    )
}

pub(super) fn gui_one_shot_runtime_automation_pack_summary_json(output_dir: &Path) -> String {
    let path = output_dir.join("gui_runtime_automation_pack.json");
    let text = read_utf8_lossy(&path).unwrap_or_default();
    if text.is_empty() {
        return format!(
            "{{\"path\": {}, \"exists\": false, \"automation_ready\": false, \"script_ready\": false, \"blocker_count\": 1, \"blockers\": [\"runtime_automation_pack_missing\"], \"rule\": {}}}",
            json_str(&path.display().to_string()),
            json_str("Playable delivery requires a runtime automation pack or equivalent machine evidence chain."),
        );
    }
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".into());
    let automation_ready =
        status_json_top_level_bool_field_has_value(&text, "automation_ready", true);
    let script_ready = status_json_top_level_bool_field_has_value(&text, "script_ready", true);
    let blocker_count = status_json_usize_field(&text, "blocker_count").unwrap_or(0);
    let script_output = top_level_json_string_field(&text, "script_output");
    format!(
        "{{\"path\": {}, \"exists\": true, \"status\": {}, \"automation_ready\": {}, \"script_ready\": {}, \"script_output\": {}, \"blocker_count\": {}, \"blockers\": {}, \"rule\": {}}}",
        json_str(&path.display().to_string()),
        json_str(&status),
        json_bool(automation_ready),
        json_bool(script_ready),
        json_optional_str(script_output.as_deref()),
        blocker_count,
        gui_one_shot_top_level_array_json(&text, "blockers"),
        json_str("automation_ready=true means the runtime smoke, collect, manifest, gate, and delivery commands have concrete inputs."),
    )
}

pub(super) fn gui_one_shot_probe_cleanup_summary_json(output_dir: &Path) -> String {
    let path = output_dir.join("gui_probe_cleanup.json");
    let text = read_utf8_lossy(&path).unwrap_or_default();
    if text.is_empty() {
        return format!(
            "{{\"path\": {}, \"exists\": false, \"requested\": false, \"ok\": true, \"status\": \"not_requested\", \"deleted_count\": 0, \"restored_count\": 0, \"blocker_count\": 0, \"rule\": {}}}",
            json_str(&path.display().to_string()),
            json_str("Probe cleanup is optional; pass --probe-cleanup for throwaway real-mod smoke tests."),
        );
    }
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".into());
    let ok = status_json_top_level_bool_field_has_value(&text, "ok", true);
    let requested = status_json_top_level_bool_field_has_value(&text, "requested", true);
    let deleted_count = status_json_usize_field(&text, "deleted_count").unwrap_or(0);
    let restored_count = status_json_usize_field(&text, "restored_count").unwrap_or(0);
    let skipped_count = status_json_usize_field(&text, "skipped_count").unwrap_or(0);
    let blocker_count = status_json_usize_field(&text, "blocker_count").unwrap_or(0);
    format!(
        "{{\"path\": {}, \"exists\": true, \"requested\": {}, \"ok\": {}, \"status\": {}, \"deleted_count\": {}, \"restored_count\": {}, \"skipped_count\": {}, \"blocker_count\": {}, \"blockers\": {}, \"rule\": {}}}",
        json_str(&path.display().to_string()),
        json_bool(requested),
        json_bool(ok),
        json_str(&status),
        deleted_count,
        restored_count,
        skipped_count,
        blocker_count,
        gui_one_shot_top_level_array_json(&text, "blockers"),
        json_str("When requested, probe cleanup must restore pre-existing files or delete only captured generated probe files."),
    )
}

pub(super) fn gui_one_shot_gate_readiness_summary_json(
    output_dir: &Path,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
) -> String {
    let gate_checks = [
        ("one_shot_inputs_present", "input"),
        ("style_package_valid", "style_package"),
        ("style_reuse_ready", "style_reuse"),
        ("kind_template_ready", "kind_template"),
        ("resource_resolution_ready", "resource_resolution"),
        ("text_alignment_ready", "text_alignment"),
        ("syntax_safety_ready", "syntax_safety"),
        ("unknown_blockers_ready", "unknown_blockers"),
        ("blocked_context_ready", "blocked_context"),
        ("ai_sidecars_ready", "ai_context"),
        ("mount_audit_ok", "mount_audit"),
        ("mount_catalog_ready", "mount_catalog"),
        ("apply_output_audit_ok", "output_audit"),
        ("apply_output_plan_audit_ready", "output_plan_audit"),
        ("apply_final_check_ok", "strict_code_index"),
        (
            "apply_written_after_final_check",
            "written_after_final_check",
        ),
        ("runtime_open_plan_written", "runtime_open_plan"),
        ("runtime_contract_written", "runtime_contract"),
        ("recommended_code_safe", "recommended_code"),
        (
            "no_guessed_code_saved_when_blocked",
            "no_guessed_code_saved_when_blocked",
        ),
        ("blocking_questions_ready", "blocking_questions"),
    ];
    let mut ready_gates = Vec::new();
    let mut failed_gates = Vec::new();
    for (field, gate) in gate_checks {
        if status_json_bool_field_has_value(goal_report, field, true) {
            ready_gates.push(gate.to_string());
        } else {
            failed_gates.push(gate.to_string());
        }
    }
    let missing_sidecars = gui_one_shot_missing_required_sidecars(output_dir);
    let invalid_sidecars = gui_one_shot_invalid_required_sidecars(output_dir);
    let generated_write_chain_ready = generated_ready
        && failed_gates
            .iter()
            .all(|gate| matches!(gate.as_str(), "recommended_code" | "blocking_questions"));
    let safe_block_chain_ready = safe_blocked
        && status_json_bool_field_has_value(
            goal_report,
            "no_guessed_code_saved_when_blocked",
            true,
        )
        && status_json_bool_field_has_value(goal_report, "blocking_questions_ready", true)
        && status_json_bool_field_has_value(goal_report, "recommended_code_safe", true);
    let final_code_write_allowed =
        generated_write_chain_ready && missing_sidecars.is_empty() && invalid_sidecars.is_empty();
    let decision = if final_code_write_allowed {
        "final_code_verified_static_write"
    } else if safe_block_chain_ready && !require_generated {
        "safe_blocked_ask_or_repair"
    } else if safe_block_chain_ready && require_generated {
        "generation_required_but_safe_blocked"
    } else {
        "blocked_missing_gate_or_evidence"
    };
    format!(
        "{{\"decision\": {}, \"final_code_write_allowed\": {}, \"safe_block_chain_ready\": {}, \"require_generated\": {}, \"ready_gate_count\": {}, \"failed_gate_count\": {}, \"ready_gates\": {}, \"failed_gates\": {}, \"missing_required_sidecars\": {}, \"invalid_required_sidecars\": {}, \"rerun_required\": {}, \"must_not_save_guess_code\": {}}}",
        json_str(decision),
        json_bool(final_code_write_allowed),
        json_bool(safe_block_chain_ready),
        json_bool(require_generated),
        ready_gates.len(),
        failed_gates.len(),
        json_array(&ready_gates),
        json_array(&failed_gates),
        json_array(&missing_sidecars),
        json_array(&invalid_sidecars),
        json_bool(!final_code_write_allowed && !safe_block_chain_ready),
        json_bool(!final_code_write_allowed),
    )
}

pub(super) fn gui_one_shot_objective_requirement_matrix_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    repair_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
) -> String {
    struct Requirement {
        id: &'static str,
        ready: bool,
        generated_required: bool,
        safe_block_required: bool,
        evidence: &'static str,
    }

    let one_shot_inputs_present =
        status_json_bool_field_has_value(goal_report, "one_shot_inputs_present", true);
    let structured_intent_ready =
        status_json_top_level_bool_field_has_value(workflow_text, "intent_generated", true)
            && top_level_json_string_field(workflow_text, "intent_path").is_some();
    let gui_files_written =
        status_json_bool_field_has_value(goal_report, "apply_written_after_final_check", true)
            && !status_json_string_array_values(goal_report, "changed_files").is_empty();
    let style_reuse_ready =
        status_json_bool_field_has_value(goal_report, "style_reuse_ready", true);
    let resource_resolution_ready =
        status_json_bool_field_has_value(goal_report, "resource_resolution_ready", true);
    let text_alignment_ready =
        status_json_bool_field_has_value(goal_report, "text_alignment_ready", true);
    let strict_code_index_ready =
        status_json_bool_field_has_value(goal_report, "apply_final_check_ok", true);
    let output_audit_ready =
        status_json_bool_field_has_value(goal_report, "apply_output_audit_ok", true)
            && status_json_bool_field_has_value(goal_report, "apply_output_plan_audit_ready", true);
    let syntax_safety_ready =
        status_json_bool_field_has_value(goal_report, "syntax_safety_ready", true);
    let unknown_blockers_ready =
        status_json_bool_field_has_value(goal_report, "unknown_blockers_ready", true);
    let ai_context_ready = status_json_bool_field_has_value(goal_report, "ai_sidecars_ready", true);
    let mount_ready = status_json_bool_field_has_value(goal_report, "mount_audit_ok", true)
        && status_json_bool_field_has_value(goal_report, "mount_catalog_ready", true);
    let no_guessed_code_saved =
        status_json_bool_field_has_value(goal_report, "no_guessed_code_saved_when_blocked", true);
    let blocking_questions_ready =
        status_json_bool_field_has_value(goal_report, "blocking_questions_ready", true);
    let recommended_code_safe =
        status_json_bool_field_has_value(goal_report, "recommended_code_safe", true);
    let repair_context_ready =
        status_json_top_level_bool_field_has_value(repair_report, "repair_context_ready", true);
    let sidecar_integrity_ready = gui_one_shot_missing_required_sidecars(output_dir).is_empty()
        && gui_one_shot_invalid_required_sidecars(output_dir).is_empty();
    let runtime_boundary_ready =
        status_json_bool_field_has_value(goal_report, "runtime_contract_written", true)
            && !status_json_bool_field_has_value(goal_report, "playable_ready", true);
    let safe_block_context_ready =
        safe_blocked && no_guessed_code_saved && blocking_questions_ready && recommended_code_safe;

    let requirements = vec![
        Requirement {
            id: "user_input_contract",
            ready: one_shot_inputs_present,
            generated_required: true,
            safe_block_required: true,
            evidence: "goal_gate.checks.one_shot_inputs_present",
        },
        Requirement {
            id: "structured_intent",
            ready: structured_intent_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "workflow.intent_generated + workflow.intent_path",
        },
        Requirement {
            id: "gui_files_written",
            ready: gui_files_written,
            generated_required: true,
            safe_block_required: false,
            evidence: "goal_gate.changed_files + apply_written_after_final_check",
        },
        Requirement {
            id: "style_reuse",
            ready: style_reuse_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "goal_gate.checks.style_reuse_ready",
        },
        Requirement {
            id: "resource_resolution",
            ready: resource_resolution_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "goal_gate.checks.resource_resolution_ready",
        },
        Requirement {
            id: "text_alignment",
            ready: text_alignment_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "goal_gate.checks.text_alignment_ready",
        },
        Requirement {
            id: "strict_code_index",
            ready: strict_code_index_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "goal_gate.checks.apply_final_check_ok",
        },
        Requirement {
            id: "gui_output_audit",
            ready: output_audit_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "apply_output_audit_ok + apply_output_plan_audit_ready",
        },
        Requirement {
            id: "syntax_safety",
            ready: syntax_safety_ready,
            generated_required: true,
            safe_block_required: true,
            evidence: "goal_gate.checks.syntax_safety_ready",
        },
        Requirement {
            id: "mount_context",
            ready: mount_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "mount_audit_ok + mount_catalog_ready",
        },
        Requirement {
            id: "ai_context_sidecars",
            ready: ai_context_ready,
            generated_required: true,
            safe_block_required: true,
            evidence: "goal_gate.checks.ai_sidecars_ready",
        },
        Requirement {
            id: "sidecar_integrity",
            ready: sidecar_integrity_ready,
            generated_required: true,
            safe_block_required: true,
            evidence: "required sidecar schemas exist and parse",
        },
        Requirement {
            id: "unknown_blocking_context",
            ready: unknown_blockers_ready,
            generated_required: true,
            safe_block_required: true,
            evidence: "gui_unknown_blockers_gate.ok",
        },
        Requirement {
            id: "no_guessed_code_saved",
            ready: no_guessed_code_saved,
            generated_required: false,
            safe_block_required: true,
            evidence: "goal_gate.checks.no_guessed_code_saved_when_blocked",
        },
        Requirement {
            id: "blocking_questions_or_candidates",
            ready: blocking_questions_ready && recommended_code_safe,
            generated_required: false,
            safe_block_required: true,
            evidence: "blocking_questions_ready + recommended_code_safe",
        },
        Requirement {
            id: "repair_context",
            ready: repair_context_ready,
            generated_required: false,
            safe_block_required: true,
            evidence: "gui_repair_context.repair_context_ready",
        },
        Requirement {
            id: "runtime_boundary",
            ready: runtime_boundary_ready,
            generated_required: true,
            safe_block_required: false,
            evidence: "runtime_contract_written and playable_ready is not claimed",
        },
    ];

    let generated_required_count = requirements
        .iter()
        .filter(|requirement| requirement.generated_required)
        .count();
    let generated_ready_count = requirements
        .iter()
        .filter(|requirement| requirement.generated_required && requirement.ready)
        .count();
    let safe_block_required_count = requirements
        .iter()
        .filter(|requirement| requirement.safe_block_required)
        .count();
    let safe_block_ready_count = requirements
        .iter()
        .filter(|requirement| requirement.safe_block_required && requirement.ready)
        .count();
    let generated_blocking_requirements = requirements
        .iter()
        .filter(|requirement| requirement.generated_required && !requirement.ready)
        .map(|requirement| requirement.id.to_string())
        .collect::<Vec<_>>();
    let safe_blocking_requirements = requirements
        .iter()
        .filter(|requirement| requirement.safe_block_required && !requirement.ready)
        .map(|requirement| requirement.id.to_string())
        .collect::<Vec<_>>();
    let static_generation_ready =
        generated_ready && generated_blocking_requirements.is_empty() && sidecar_integrity_ready;
    let safe_block_ready = safe_block_context_ready
        && safe_blocking_requirements.is_empty()
        && sidecar_integrity_ready;
    let ready = if require_generated {
        static_generation_ready
    } else {
        static_generation_ready || safe_block_ready
    };
    let selected_blocking_requirements = if require_generated || generated_ready {
        generated_blocking_requirements.clone()
    } else {
        safe_blocking_requirements.clone()
    };
    let entries = requirements
        .iter()
        .map(|requirement| {
            gui_one_shot_objective_requirement_item_json(
                requirement.id,
                requirement.ready,
                requirement.generated_required,
                requirement.safe_block_required,
                requirement.evidence,
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\"ready\": {}, \"static_generation_ready\": {}, \"safe_block_ready\": {}, \"require_generated\": {}, \"generated_required_count\": {}, \"generated_ready_count\": {}, \"safe_block_required_count\": {}, \"safe_block_ready_count\": {}, \"blocking_count\": {}, \"blocking_requirements\": {}, \"generated_blocking_requirements\": {}, \"safe_blocking_requirements\": {}, \"requirements\": [\n{}\n  ]}}",
        json_bool(ready),
        json_bool(static_generation_ready),
        json_bool(safe_block_ready),
        json_bool(require_generated),
        generated_required_count,
        generated_ready_count,
        safe_block_required_count,
        safe_block_ready_count,
        selected_blocking_requirements.len(),
        json_array(&selected_blocking_requirements),
        json_array(&generated_blocking_requirements),
        json_array(&safe_blocking_requirements),
        entries,
    )
}

pub(super) fn gui_one_shot_objective_requirement_item_json(
    id: &str,
    ready: bool,
    generated_required: bool,
    safe_block_required: bool,
    evidence: &str,
) -> String {
    format!(
        "    {{\"id\": {}, \"ready\": {}, \"generated_required\": {}, \"safe_block_required\": {}, \"evidence\": {}}}",
        json_str(id),
        json_bool(ready),
        json_bool(generated_required),
        json_bool(safe_block_required),
        json_str(evidence),
    )
}

pub(super) fn gui_one_shot_evidence_paths_json(
    output_dir: &Path,
    one_shot_report: &Path,
    workflow_report: &Path,
    goal_report: &str,
    workflow_text: &str,
) -> String {
    let mut entries = Vec::new();
    entries.push(format!(
        "    \"one_shot_report\": {}",
        json_str(&one_shot_report.display().to_string())
    ));
    entries.push(format!(
        "    \"workflow_report\": {}",
        json_str(&workflow_report.display().to_string())
    ));
    for (key, default_relative) in [
        ("apply_report", "apply_gui_intent.json"),
        ("gui_mount_audit", "gui_mount_audit.json"),
        (
            "style_template_package",
            "gui_style_template_package/gui_style_template_package.json",
        ),
        ("gui_style_reuse_gate", "gui_style_reuse_gate.json"),
        ("ai_context_contract", "gui_ai_context_contract.json"),
        ("related_code_context", "gui_related_code_context.json"),
        ("gui_syntax_safety_gate", "gui_syntax_safety_gate.json"),
        (
            "gui_resource_resolution_gate",
            "gui_resource_resolution_gate.json",
        ),
        ("gui_text_alignment_gate", "gui_text_alignment_gate.json"),
        ("gui_blocked_context_gate", "gui_blocked_context_gate.json"),
        ("gui_repair_context", "gui_repair_context.json"),
        ("gui_repair_context_markdown", "gui_repair_context.md"),
        ("gui_delivery_report", "gui_delivery_report.json"),
        ("gui_delivery_report_markdown", "gui_delivery_report.md"),
        ("visual_smoke_plan", "gui_visual_smoke_plan.json"),
        ("game_smoke_plan", "gui_game_smoke_plan.json"),
        ("runtime_launch_plan", "gui_runtime_launch_plan.json"),
        ("runtime_open_plan", "gui_runtime_open_plan.json"),
        ("runtime_runner", "gui_runtime_runner.json"),
        (
            "runtime_collect_plan",
            "gui_runtime_evidence_collect_plan.json",
        ),
        (
            "runtime_evidence_contract",
            "gui_runtime_evidence_contract.json",
        ),
    ] {
        let path = top_level_json_string_field(goal_report, key)
            .or_else(|| top_level_json_string_field(workflow_text, key))
            .map(PathBuf::from)
            .map(|path| {
                if path.is_absolute() {
                    path
                } else {
                    output_dir.join(path)
                }
            })
            .unwrap_or_else(|| output_dir.join(default_relative));
        entries.push(format!(
            "    {}: {}",
            json_str(key),
            json_str(&path.display().to_string())
        ));
    }
    format!("{{\n{}\n  }}", entries.join(",\n"))
}

pub(super) fn gui_one_shot_next_commands_json(
    goal_report: &str,
    output_dir: &Path,
    one_shot_report: &Path,
    require_generated: bool,
) -> String {
    let mut commands = status_json_string_array_values(goal_report, "next_commands");
    commands.insert(
        0,
        format!(
            "hoi4skill gui-repair-loop --workflow-dir {} --require-passed --output {}/gui_repair_context.json --markdown-output {}/gui_repair_context.md",
            output_dir.display(),
            output_dir.display(),
            output_dir.display(),
        ),
    );
    let generated_flag = if require_generated {
        " --require-generated"
    } else {
        ""
    };
    commands.insert(
        0,
        format!(
            "hoi4skill gui-delivery-report --workflow-dir {} --one-shot {} --goal-gate {}/gui_goal_gate.json --output {}/gui_delivery_report.json --markdown-output {}/gui_delivery_report.md{generated_flag} --require-passed",
            output_dir.display(),
            one_shot_report.display(),
            output_dir.display(),
            output_dir.display(),
            output_dir.display(),
        ),
    );
    commands.sort();
    commands.dedup();
    json_array(&commands)
}

pub(super) fn gui_one_shot_apply_summary_json(output_dir: &Path, workflow_text: &str) -> String {
    let apply_report = top_level_json_string_field(workflow_text, "apply_report")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("apply_gui_intent.json"));
    let text = read_utf8_lossy(&apply_report).unwrap_or_default();
    let exists = !text.is_empty();
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".into());
    let final_code_safety_status = top_level_json_string_field(&text, "final_code_safety_status")
        .unwrap_or_else(|| "missing".into());
    let ok = status_json_top_level_bool_field_has_value(&text, "ok", true);
    let executed = status_json_top_level_bool_field_has_value(&text, "executed", true);
    let output_audit_ok = status_json_bool_field_has_value(&text, "output_audit_ok", true);
    let output_plan_audit_ready =
        status_json_bool_field_has_value(&text, "output_plan_audit_ready", true);
    let final_check_ok = status_json_bool_field_has_value(&text, "final_check_ok", true);
    let text_alignment_ok = status_json_bool_field_has_value(&text, "text_alignment_ok", true);
    let strict_validation_ok =
        status_json_bool_field_has_value(&text, "strict_validation_ok", true);
    let changed_files = gui_one_shot_top_level_array_json(&text, "changed_files");
    let changed_file_count = status_json_string_array_values(&text, "changed_files").len();
    format!(
        "{{\"path\": {}, \"exists\": {}, \"status\": {}, \"ok\": {}, \"executed\": {}, \"final_code_safety_status\": {}, \"output_audit_ok\": {}, \"output_plan_audit_ready\": {}, \"final_check_ok\": {}, \"text_alignment_ok\": {}, \"strict_validation_ok\": {}, \"changed_file_count\": {}, \"changed_files\": {}}}",
        json_str(&apply_report.display().to_string()),
        json_bool(exists),
        json_str(&status),
        json_bool(ok),
        json_bool(executed),
        json_str(&final_code_safety_status),
        json_bool(output_audit_ok),
        json_bool(output_plan_audit_ready),
        json_bool(final_check_ok),
        json_bool(text_alignment_ok),
        json_bool(strict_validation_ok),
        changed_file_count,
        changed_files,
    )
}

pub(super) fn gui_one_shot_generated_file_manifest_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
) -> String {
    let apply_report = gui_one_shot_apply_report_path(output_dir, workflow_text);
    let apply_text = read_utf8_lossy(&apply_report).unwrap_or_default();
    let mut changed_files = top_level_json_string_array_values(&apply_text, "changed_files");
    if changed_files.is_empty() {
        changed_files = top_level_json_string_array_values(goal_report, "changed_files");
    }
    changed_files.sort();
    changed_files.dedup();
    let scripted_gui_files = changed_files
        .iter()
        .filter(|path| path.starts_with("common/scripted_guis/") && path.ends_with(".txt"))
        .cloned()
        .collect::<Vec<_>>();
    let interface_gui_files = changed_files
        .iter()
        .filter(|path| path.starts_with("interface/") && path.ends_with(".gui"))
        .cloned()
        .collect::<Vec<_>>();
    let localisation_files = changed_files
        .iter()
        .filter(|path| path.starts_with("localisation/") && path.ends_with(".yml"))
        .cloned()
        .collect::<Vec<_>>();
    let scripted_effect_files = changed_files
        .iter()
        .filter(|path| path.starts_with("common/scripted_effects/") && path.ends_with(".txt"))
        .cloned()
        .collect::<Vec<_>>();
    let decision_mount_files = changed_files
        .iter()
        .filter(|path| path.starts_with("common/decisions/") && path.ends_with(".txt"))
        .cloned()
        .collect::<Vec<_>>();
    let known = scripted_gui_files
        .iter()
        .chain(interface_gui_files.iter())
        .chain(localisation_files.iter())
        .chain(scripted_effect_files.iter())
        .chain(decision_mount_files.iter())
        .cloned()
        .collect::<BTreeSet<_>>();
    let unclassified_files = changed_files
        .iter()
        .filter(|path| !known.contains(*path))
        .cloned()
        .collect::<Vec<_>>();
    let final_check_ok =
        status_json_bool_field_has_value(goal_report, "apply_final_check_ok", true)
            && status_json_bool_field_has_value(&apply_text, "final_check_ok", true);
    let strict_validation_ok =
        status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let text_alignment_ok =
        status_json_bool_field_has_value(&apply_text, "text_alignment_ok", true);
    let output_audit_ok =
        status_json_bool_field_has_value(goal_report, "apply_output_audit_ok", true)
            && status_json_bool_field_has_value(&apply_text, "output_audit_ok", true);
    let output_plan_audit_ready =
        status_json_bool_field_has_value(goal_report, "apply_output_plan_audit_ready", true)
            && status_json_bool_field_has_value(&apply_text, "output_plan_audit_ready", true);
    let written_after_final_check =
        status_json_bool_field_has_value(goal_report, "apply_written_after_final_check", true);
    let action_or_mount_count = scripted_effect_files.len() + decision_mount_files.len();
    let generated_manifest_ready = generated_ready
        && !changed_files.is_empty()
        && !scripted_gui_files.is_empty()
        && !interface_gui_files.is_empty()
        && !localisation_files.is_empty()
        && action_or_mount_count > 0
        && final_check_ok
        && strict_validation_ok
        && text_alignment_ok
        && output_audit_ok
        && output_plan_audit_ready
        && written_after_final_check
        && unclassified_files.is_empty();
    let blocked_manifest_ready = safe_blocked && changed_files.is_empty();
    let status = if generated_manifest_ready {
        "generated_file_manifest_ready"
    } else if blocked_manifest_ready {
        "safe_blocked_no_generated_files"
    } else if generated_ready {
        "generated_file_manifest_incomplete"
    } else {
        "no_generated_file_manifest"
    };
    format!(
        "{{\"status\": {}, \"ready\": {}, \"generated_manifest_ready\": {}, \"blocked_manifest_ready\": {}, \"apply_report\": {}, \"changed_file_count\": {}, \"scripted_gui_count\": {}, \"interface_gui_count\": {}, \"localisation_count\": {}, \"scripted_effect_count\": {}, \"decision_mount_count\": {}, \"action_or_mount_count\": {}, \"unclassified_count\": {}, \"scripted_gui_files\": {}, \"interface_gui_files\": {}, \"localisation_files\": {}, \"scripted_effect_files\": {}, \"decision_mount_files\": {}, \"unclassified_files\": {}, \"final_check_ok\": {}, \"strict_validation_ok\": {}, \"text_alignment_ok\": {}, \"output_audit_ok\": {}, \"output_plan_audit_ready\": {}, \"written_after_final_check\": {}, \"rule\": {}}}",
        json_str(status),
        json_bool(generated_manifest_ready || blocked_manifest_ready),
        json_bool(generated_manifest_ready),
        json_bool(blocked_manifest_ready),
        json_str(&apply_report.display().to_string()),
        changed_files.len(),
        scripted_gui_files.len(),
        interface_gui_files.len(),
        localisation_files.len(),
        scripted_effect_files.len(),
        decision_mount_files.len(),
        action_or_mount_count,
        unclassified_files.len(),
        json_array(&scripted_gui_files),
        json_array(&interface_gui_files),
        json_array(&localisation_files),
        json_array(&scripted_effect_files),
        json_array(&decision_mount_files),
        json_array(&unclassified_files),
        json_bool(final_check_ok),
        json_bool(strict_validation_ok),
        json_bool(text_alignment_ok),
        json_bool(output_audit_ok),
        json_bool(output_plan_audit_ready),
        json_bool(written_after_final_check),
        json_str("Generated GUI delivery requires scripted_gui, interface .gui, localisation, and scripted_effect/decision mount files written only after final-check, strict-code-index, text alignment, and output audit pass."),
    )
}

pub(super) fn gui_one_shot_static_validation_trace_json(
    output_dir: &Path,
    workflow_text: &str,
    goal_report: &str,
    generated_ready: bool,
    safe_blocked: bool,
) -> String {
    let apply_report = gui_one_shot_apply_report_path(output_dir, workflow_text);
    let apply_text = read_utf8_lossy(&apply_report).unwrap_or_default();
    let style_reuse_gate = output_dir.join("gui_style_reuse_gate.json");
    let resource_gate = output_dir.join("gui_resource_resolution_gate.json");
    let text_gate = output_dir.join("gui_text_alignment_gate.json");
    let syntax_gate = output_dir.join("gui_syntax_safety_gate.json");
    let mount_audit = output_dir.join("gui_mount_audit.json");
    let unknown_gate = output_dir.join("gui_unknown_blockers_gate.json");
    let checks = [
        (
            "style_reuse",
            status_json_bool_field_has_value(goal_report, "style_reuse_ready", true),
            style_reuse_gate,
        ),
        (
            "resource_resolution",
            status_json_bool_field_has_value(goal_report, "resource_resolution_ready", true),
            resource_gate,
        ),
        (
            "text_alignment",
            status_json_bool_field_has_value(goal_report, "text_alignment_ready", true)
                && status_json_bool_field_has_value(&apply_text, "text_alignment_ok", true),
            text_gate,
        ),
        (
            "syntax_safety",
            status_json_bool_field_has_value(goal_report, "syntax_safety_ready", true),
            syntax_gate,
        ),
        (
            "strict_code_index",
            status_json_bool_field_has_value(goal_report, "apply_final_check_ok", true)
                && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true),
            apply_report.clone(),
        ),
        (
            "gui_output_audit",
            status_json_bool_field_has_value(goal_report, "apply_output_audit_ok", true)
                && status_json_bool_field_has_value(
                    goal_report,
                    "apply_output_plan_audit_ready",
                    true,
                )
                && status_json_bool_field_has_value(&apply_text, "output_audit_ok", true),
            apply_report.clone(),
        ),
        (
            "mount_audit",
            status_json_bool_field_has_value(goal_report, "mount_audit_ok", true),
            mount_audit,
        ),
        (
            "unknown_blockers",
            status_json_bool_field_has_value(goal_report, "unknown_blockers_ready", true),
            unknown_gate,
        ),
    ];
    let mut ready_checks = Vec::new();
    let mut failed_checks = Vec::new();
    let entries = checks
        .iter()
        .map(|(id, ready, path)| {
            if *ready {
                ready_checks.push((*id).to_string());
            } else {
                failed_checks.push((*id).to_string());
            }
            format!(
                "    {{\"id\": {}, \"ready\": {}, \"evidence\": {}, \"exists\": {}}}",
                json_str(id),
                json_bool(*ready),
                json_str(&path.display().to_string()),
                json_bool(path.is_file()),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let generated_trace_ready = generated_ready && failed_checks.is_empty();
    let safe_block_trace_ready = safe_blocked
        && status_json_bool_field_has_value(
            goal_report,
            "no_guessed_code_saved_when_blocked",
            true,
        )
        && status_json_bool_field_has_value(goal_report, "blocking_questions_ready", true)
        && status_json_bool_field_has_value(goal_report, "recommended_code_safe", true);
    let decision = if generated_trace_ready {
        "static_gates_passed_for_generated_code"
    } else if safe_block_trace_ready {
        "safe_blocked_static_write_forbidden"
    } else {
        "static_gates_incomplete"
    };
    format!(
        "{{\"ready\": {}, \"decision\": {}, \"generated_trace_ready\": {}, \"safe_block_trace_ready\": {}, \"ready_count\": {}, \"failed_count\": {}, \"ready_checks\": {}, \"failed_checks\": {}, \"checks\": [\n{}\n  ], \"rule\": {}}}",
        json_bool(generated_trace_ready || safe_block_trace_ready),
        json_str(decision),
        json_bool(generated_trace_ready),
        json_bool(safe_block_trace_ready),
        ready_checks.len(),
        failed_checks.len(),
        json_array(&ready_checks),
        json_array(&failed_checks),
        entries,
        json_str("Generated GUI code is deliverable only when style reuse, resource resolution, text alignment, syntax safety, strict-code-index, output audit, mount audit, and unknown-blocker gates are all ready."),
    )
}

pub(super) fn gui_one_shot_apply_report_path(output_dir: &Path, workflow_text: &str) -> PathBuf {
    top_level_json_string_field(workflow_text, "apply_report")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                output_dir.join(path)
            }
        })
        .unwrap_or_else(|| output_dir.join("apply_gui_intent.json"))
}

pub(super) fn gui_one_shot_top_level_array_json(text: &str, key: &str) -> String {
    status_json_top_level_array_body(text, key)
        .map(|body| {
            if body.trim().is_empty() {
                "[]".to_string()
            } else {
                format!("[\n{}\n  ]", body)
            }
        })
        .unwrap_or_else(|| "[]".to_string())
}

pub(super) fn gui_one_shot_top_level_object_json(text: &str, key: &str) -> String {
    status_json_top_level_object_body(text, key)
        .map(|body| {
            if body.trim().is_empty() {
                "{}".to_string()
            } else {
                format!("{{\n{}\n  }}", body)
            }
        })
        .unwrap_or_else(|| "{}".to_string())
}

pub(super) fn gui_one_shot_sidecars_json(output_dir: &Path) -> String {
    let sidecars = [
        ("apply_report", "apply_gui_intent.json"),
        ("mount_audit", "gui_mount_audit.json"),
        ("ai_context_contract", "gui_ai_context_contract.json"),
        ("related_code_context", "gui_related_code_context.json"),
        ("syntax_safety", "gui_syntax_safety_gate.json"),
        ("style_reuse", "gui_style_reuse_gate.json"),
        ("kind_template", "gui_kind_template_gate.json"),
        (
            "style_template_package",
            "gui_style_template_package/gui_style_template_package.json",
        ),
        ("resource_resolution", "gui_resource_resolution_gate.json"),
        ("text_alignment", "gui_text_alignment_gate.json"),
        ("blocked_context", "gui_blocked_context_gate.json"),
        ("unknown_blockers", "gui_unknown_blockers_gate.json"),
        ("goal_gate", "gui_goal_gate.json"),
        ("repair_context", "gui_repair_context.json"),
        ("delivery_report", "gui_delivery_report.json"),
        ("delivery_report_markdown", "gui_delivery_report.md"),
        (
            "runtime_evidence_runbook",
            "gui_runtime_evidence_runbook.json",
        ),
        ("runtime_launch_plan", "gui_runtime_launch_plan.json"),
        ("runtime_open_plan", "gui_runtime_open_plan.json"),
        ("runtime_runner", "gui_runtime_runner.json"),
        ("runtime_contract", "gui_runtime_evidence_contract.json"),
    ];
    let entries = sidecars
        .iter()
        .map(|(name, file)| {
            let path = output_dir.join(file);
            let text = read_utf8_lossy(&path).unwrap_or_default();
            let is_markdown_sidecar = *name == "delivery_report_markdown";
            let schema = if is_markdown_sidecar && path.is_file() {
                "markdown".to_string()
            } else {
                status_json_string_field(&text, "schema").unwrap_or_else(|| "missing".to_string())
            };
            let status = if is_markdown_sidecar && path.is_file() {
                "written".to_string()
            } else {
                top_level_json_string_field(&text, "status")
                    .unwrap_or_else(|| "missing".to_string())
            };
            let ok = status_json_top_level_bool_field_has_value(&text, "ok", true)
                || *name == "ai_context_contract" && gui_ai_context_contract_ready(&text)
                || *name == "related_code_context" && gui_related_code_context_ready(&text)
                || *name == "repair_context" && gui_repair_context_safety_ready(&text)
                || *name == "style_template_package"
                    && schema == "hoi4skill.gui_style_template_package.v1"
                || *name == "runtime_contract"
                    && schema == "hoi4skill.gui_runtime_evidence_contract.v1"
                || *name == "runtime_evidence_runbook"
                    && schema == "hoi4skill.gui_runtime_evidence_runbook.v1"
                || is_markdown_sidecar && path.is_file();
            format!(
                "    {{\"name\": {}, \"path\": {}, \"schema\": {}, \"status\": {}, \"ok\": {}}}",
                json_str(name),
                json_str(&path.display().to_string()),
                json_str(&schema),
                json_str(&status),
                json_bool(ok),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n  ]", entries)
}

#[derive(Clone, Copy)]
pub struct GuiOneShotRequiredSidecarSpec {
    pub id: &'static str,
    pub file: &'static str,
    pub schema: &'static str,
    pub ready_field: Option<&'static str>,
}

pub(super) fn gui_one_shot_required_sidecar_specs() -> &'static [GuiOneShotRequiredSidecarSpec] {
    &[
        GuiOneShotRequiredSidecarSpec {
            id: "syntax_safety",
            file: "gui_syntax_safety_gate.json",
            schema: "hoi4skill.gui_syntax_safety_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "style_reuse",
            file: "gui_style_reuse_gate.json",
            schema: "hoi4skill.gui_style_reuse_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "kind_template",
            file: "gui_kind_template_gate.json",
            schema: "hoi4skill.gui_kind_template_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "resource_resolution",
            file: "gui_resource_resolution_gate.json",
            schema: "hoi4skill.gui_resource_resolution_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "text_alignment",
            file: "gui_text_alignment_gate.json",
            schema: "hoi4skill.gui_text_alignment_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "blocked_context",
            file: "gui_blocked_context_gate.json",
            schema: "hoi4skill.gui_blocked_context_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "unknown_blockers",
            file: "gui_unknown_blockers_gate.json",
            schema: "hoi4skill.gui_unknown_blockers_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "goal_gate",
            file: "gui_goal_gate.json",
            schema: "hoi4skill.gui_goal_gate.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "ai_context_contract",
            file: "gui_ai_context_contract.json",
            schema: "hoi4skill.gui_ai_context_contract.v1",
            ready_field: Some("ai_context_contract_ready"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "related_code_context",
            file: "gui_related_code_context.json",
            schema: "hoi4skill.gui_related_code_context.v1",
            ready_field: Some("related_code_context_ready"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "repair_context",
            file: "gui_repair_context.json",
            schema: "hoi4skill.gui_repair_loop.v1",
            ready_field: Some("repair_context_ready"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "delivery_report",
            file: "gui_delivery_report.json",
            schema: "hoi4skill.gui_delivery_report.v1",
            ready_field: Some("ok"),
        },
        GuiOneShotRequiredSidecarSpec {
            id: "delivery_report_markdown",
            file: "gui_delivery_report.md",
            schema: "markdown",
            ready_field: None,
        },
        GuiOneShotRequiredSidecarSpec {
            id: "runtime_evidence_runbook",
            file: "gui_runtime_evidence_runbook.json",
            schema: "hoi4skill.gui_runtime_evidence_runbook.v1",
            ready_field: Some("ok"),
        },
    ]
}

pub(super) fn gui_one_shot_required_sidecar_status(
    output_dir: &Path,
    spec: &GuiOneShotRequiredSidecarSpec,
) -> (PathBuf, bool, String, String, bool, bool) {
    let path = output_dir.join(spec.file);
    let text = read_utf8_lossy(&path).unwrap_or_default();
    let exists = path.is_file();
    let is_markdown_sidecar = spec.schema == "markdown";
    let schema = if is_markdown_sidecar && exists {
        "markdown".to_string()
    } else {
        status_json_string_field(&text, "schema").unwrap_or_else(|| "missing".to_string())
    };
    let status = if is_markdown_sidecar && exists {
        "written".to_string()
    } else {
        top_level_json_string_field(&text, "status").unwrap_or_else(|| "missing".to_string())
    };
    let schema_ok = exists && schema == spec.schema;
    let gate_ready = match spec.id {
        "ai_context_contract" => gui_ai_context_contract_ready(&text),
        "related_code_context" => gui_related_code_context_ready(&text),
        "repair_context" => gui_repair_context_safety_ready(&text),
        _ => match spec.ready_field {
            Some("ok") => status_json_top_level_bool_field_has_value(&text, "ok", true),
            Some(field) => status_json_top_level_bool_field_has_value(&text, field, true),
            None => true,
        },
    };
    (path, exists, schema, status, schema_ok, gate_ready)
}

pub fn gui_one_shot_required_sidecar_audit_json(output_dir: &Path) -> String {
    let mut missing = Vec::new();
    let mut invalid = Vec::new();
    let mut gate_failed = Vec::new();
    let mut blocking_gate_failed = Vec::new();
    let entries = gui_one_shot_required_sidecar_specs()
        .iter()
        .map(|spec| {
            let (path, exists, schema, status, schema_ready, gate_ready) =
                gui_one_shot_required_sidecar_status(output_dir, spec);
            if !exists {
                missing.push(spec.file.to_string());
            } else if !schema_ready {
                invalid.push(spec.file.to_string());
            } else if !gate_ready {
                gate_failed.push(spec.file.to_string());
                if gui_one_shot_sidecar_gate_failure_blocks_integrity(spec.id) {
                    blocking_gate_failed.push(spec.file.to_string());
                }
            }
            format!(
                "    {{\"id\": {}, \"file\": {}, \"path\": {}, \"required_schema\": {}, \"schema\": {}, \"status\": {}, \"exists\": {}, \"schema_ready\": {}, \"gate_ready\": {}, \"ready_field\": {}}}",
                json_str(spec.id),
                json_str(spec.file),
                json_str(&path.display().to_string()),
                json_str(spec.schema),
                json_str(&schema),
                json_str(&status),
                json_bool(exists),
                json_bool(schema_ready),
                json_bool(gate_ready),
                json_optional_str(spec.ready_field),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\"ready\": {}, \"required_count\": {}, \"missing_count\": {}, \"invalid_count\": {}, \"gate_failed_count\": {}, \"blocking_gate_failed_count\": {}, \"missing\": {}, \"invalid\": {}, \"gate_failed\": {}, \"blocking_gate_failed\": {}, \"sidecars\": [\n{}\n  ]}}",
        json_bool(missing.is_empty() && invalid.is_empty() && blocking_gate_failed.is_empty()),
        gui_one_shot_required_sidecar_specs().len(),
        missing.len(),
        invalid.len(),
        gate_failed.len(),
        blocking_gate_failed.len(),
        json_array(&missing),
        json_array(&invalid),
        json_array(&gate_failed),
        json_array(&blocking_gate_failed),
        entries,
    )
}

pub(super) fn gui_one_shot_missing_required_sidecars(output_dir: &Path) -> Vec<String> {
    let mut missing = Vec::new();
    for spec in gui_one_shot_required_sidecar_specs() {
        let (_, exists, _, _, _, _) = gui_one_shot_required_sidecar_status(output_dir, spec);
        if !exists {
            missing.push(spec.file.to_string());
        }
    }
    missing
}

pub fn gui_one_shot_invalid_required_sidecars(output_dir: &Path) -> Vec<String> {
    let mut invalid = Vec::new();
    for spec in gui_one_shot_required_sidecar_specs() {
        let (_, exists, _, _, schema_ready, gate_ready) =
            gui_one_shot_required_sidecar_status(output_dir, spec);
        if exists
            && (!schema_ready
                || !gate_ready && gui_one_shot_sidecar_gate_failure_blocks_integrity(spec.id))
        {
            invalid.push(spec.file.to_string());
        }
    }
    invalid
}

pub(super) fn gui_one_shot_sidecar_gate_failure_blocks_integrity(id: &str) -> bool {
    matches!(
        id,
        "ai_context_contract" | "related_code_context" | "repair_context"
    )
}

pub(super) fn gui_one_shot_blockers(
    workflow_error: Option<&str>,
    workflow_exists: bool,
    goal_ok: bool,
    generated_ready: bool,
    safe_blocked: bool,
    require_generated: bool,
    output_dir: &Path,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if let Some(error) = workflow_error {
        blockers.push(format!("workflow_command_failed:{error}"));
    }
    if !workflow_exists {
        blockers.push("workflow_report_missing".to_string());
    }
    if !goal_ok {
        blockers.push("goal_gate_not_ok".to_string());
    }
    if require_generated && !generated_ready {
        blockers.push("generated_ready_required".to_string());
    }
    if !require_generated && !generated_ready && !safe_blocked {
        blockers.push("neither_generated_ready_nor_safe_blocked".to_string());
    }
    for file in gui_one_shot_missing_required_sidecars(output_dir) {
        blockers.push(format!("missing_sidecar:{file}"));
    }
    for file in gui_one_shot_invalid_required_sidecars(output_dir) {
        blockers.push(format!("invalid_sidecar:{file}"));
    }
    blockers
}

pub fn gui_request_workflow_code_index_roots(
    mod_root: &Path,
    style_roots: &[PathBuf],
) -> Vec<PathBuf> {
    let mut roots = style_roots.to_vec();
    if !roots.iter().any(|root| root == mod_root) {
        roots.push(mod_root.to_path_buf());
    }
    roots.sort();
    roots.dedup();
    roots
}

#[derive(Clone, Debug)]
pub struct GuiRequestStyleTemplatePackage {
    pub manifest: PathBuf,
    pub style_tokens: PathBuf,
    pub control_examples: PathBuf,
    pub mount_examples: PathBuf,
    pub resource_index: PathBuf,
    pub visual_template_examples: Option<PathBuf>,
    pub source_status: String,
    pub source_manifest: Option<PathBuf>,
}

pub fn read_gui_style_template_package(
    manifest: &Path,
) -> Result<GuiRequestStyleTemplatePackage, String> {
    if !manifest.is_file() {
        return Err(format!(
            "style-template-package does not exist: {}",
            manifest.display()
        ));
    }
    let text = read_utf8_lossy(manifest)?;
    if !text.contains("\"schema\": \"hoi4skill.gui_style_template_package.v1\"") {
        return Err(format!(
            "style-template-package has unsupported schema: {}",
            manifest.display()
        ));
    }
    let parent = manifest.parent().unwrap_or_else(|| Path::new("."));
    let style_tokens = gui_style_package_field_path(parent, &text, "style_tokens")?;
    let control_examples = gui_style_package_field_path(parent, &text, "control_examples")?;
    let mount_examples = gui_style_package_field_path(parent, &text, "mount_examples")?;
    let resource_index = gui_style_package_field_path(parent, &text, "resource_index")?;
    let visual_template_examples = root_json_string_field(&text, "visual_template_examples")
        .map(|_| gui_style_package_field_path(parent, &text, "visual_template_examples"))
        .transpose()?;
    validate_gui_style_package_file(&style_tokens, "hoi4skill.gui_style_tokens.v1")?;
    validate_gui_style_package_file(&control_examples, "hoi4skill.gui_control_examples.v1")?;
    validate_gui_style_package_file(&mount_examples, "hoi4skill.gui_mount_examples.v1")?;
    validate_gui_style_package_file(&resource_index, "hoi4skill.gui_resource_index.v1")?;
    if let Some(path) = &visual_template_examples {
        validate_gui_style_package_file(path, "hoi4skill.gui_visual_template_examples.v1")?;
    }
    Ok(GuiRequestStyleTemplatePackage {
        manifest: manifest.to_path_buf(),
        style_tokens,
        control_examples,
        mount_examples,
        resource_index,
        visual_template_examples,
        source_status: "provided_package_validated".to_string(),
        source_manifest: Some(manifest.to_path_buf()),
    })
}

pub(super) fn gui_style_package_field_path(
    parent: &Path,
    text: &str,
    key: &str,
) -> Result<PathBuf, String> {
    let value = root_json_string_field(text, key)
        .ok_or_else(|| format!("style-template-package missing `{key}` path"))?;
    let raw = Path::new(&value);
    let path = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        parent.join(raw)
    };
    if !path.is_file() {
        return Err(format!(
            "style-template-package `{key}` file does not exist: {}",
            path.display()
        ));
    }
    Ok(path)
}

pub(super) fn validate_gui_style_package_file(path: &Path, schema: &str) -> Result<(), String> {
    let text = read_utf8_lossy(path)?;
    let expected = format!("\"schema\": \"{schema}\"");
    if !text.contains(&expected) {
        return Err(format!(
            "style-template-package file {} missing schema {}",
            path.display(),
            schema
        ));
    }
    Ok(())
}

pub fn write_gui_request_style_template_package(
    output_dir: &Path,
    manifest: &Path,
    style_roots: &[PathBuf],
    reports: &[LargeModGuiPatternProfile],
    tokens: &GuiStyleTemplateTokens,
) -> Result<(), String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let style_tokens_path = output_dir.join("style_tokens.json");
    let control_examples_path = output_dir.join("control_examples.json");
    let mount_examples_path = output_dir.join("mount_examples.json");
    let resource_index_path = output_dir.join("resource_index.json");
    let visual_template_examples_path = output_dir.join("visual_template_examples.json");
    fs::write(
        &style_tokens_path,
        gui_style_template_package_style_tokens_json(style_roots, tokens),
    )
    .map_err(|e| format!("write {}: {e}", style_tokens_path.display()))?;
    fs::write(
        &control_examples_path,
        gui_style_template_package_control_examples_json(style_roots, tokens),
    )
    .map_err(|e| format!("write {}: {e}", control_examples_path.display()))?;
    fs::write(
        &mount_examples_path,
        gui_style_template_package_mount_examples_json(style_roots, reports),
    )
    .map_err(|e| format!("write {}: {e}", mount_examples_path.display()))?;
    fs::write(
        &resource_index_path,
        gui_style_template_package_resource_index_json(style_roots, tokens),
    )
    .map_err(|e| format!("write {}: {e}", resource_index_path.display()))?;
    fs::write(
        &visual_template_examples_path,
        gui_style_template_package_visual_template_examples_json(style_roots, tokens),
    )
    .map_err(|e| format!("write {}: {e}", visual_template_examples_path.display()))?;
    fs::write(
        manifest,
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
    Ok(())
}

pub fn gui_request_style_template_package_manifest_json(
    style_roots: &[PathBuf],
    style_tokens_path: &Path,
    control_examples_path: &Path,
    mount_examples_path: &Path,
    resource_index_path: &Path,
    visual_template_examples_path: Option<&Path>,
) -> String {
    let roots = style_roots
        .iter()
        .map(|root| root.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": {},\n  \"style_tokens\": {},\n  \"control_examples\": {},\n  \"mount_examples\": {},\n  \"resource_index\": {},\n  \"visual_template_examples\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_array(&roots),
        json_str(&style_tokens_path.display().to_string()),
        json_str(&control_examples_path.display().to_string()),
        json_str(&mount_examples_path.display().to_string()),
        json_str(&resource_index_path.display().to_string()),
        json_optional_str(
            visual_template_examples_path
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_array(&[
            "Reuse this package as evidence; do not copy whole parent-mod GUI implementations.".to_string(),
            "A generated control, mount, sprite, or font still must resolve through final-check before write.".to_string(),
        ]),
    )
}

pub(super) fn gui_request_style_template_package_ready(manifest: &Path) -> bool {
    let Some(dir) = manifest.parent() else {
        return false;
    };
    manifest.is_file()
        && dir.join("style_tokens.json").is_file()
        && dir.join("control_examples.json").is_file()
        && dir.join("mount_examples.json").is_file()
        && dir.join("resource_index.json").is_file()
        && dir.join("visual_template_examples.json").is_file()
}

pub fn gui_style_package_validate_report_json(
    manifest: &Path,
    package: Option<&GuiRequestStyleTemplatePackage>,
    error: Option<&str>,
) -> String {
    let ok = package.is_some();
    let status = if ok { "passed" } else { "blocked" };
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_style_package_validate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"manifest\": {},\n  \"style_tokens\": {},\n  \"control_examples\": {},\n  \"mount_examples\": {},\n  \"resource_index\": {},\n  \"visual_template_examples\": {},\n  \"visual_template_examples_ready\": {},\n  \"error\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&manifest.display().to_string()),
        json_optional_str(package.map(|pkg| pkg.style_tokens.display().to_string()).as_deref()),
        json_optional_str(
            package
                .map(|pkg| pkg.control_examples.display().to_string())
                .as_deref()
        ),
        json_optional_str(package.map(|pkg| pkg.mount_examples.display().to_string()).as_deref()),
        json_optional_str(package.map(|pkg| pkg.resource_index.display().to_string()).as_deref()),
        json_optional_str(
            package
                .and_then(|pkg| {
                    pkg.visual_template_examples
                        .as_ref()
                        .map(|path| path.display().to_string())
                })
                .as_deref()
        ),
        json_bool(
            package
                .and_then(|pkg| pkg.visual_template_examples.as_ref())
                .is_some_and(|path| path.is_file())
        ),
        json_optional_str(error),
        [gui_request_acceptance_item_json(
                "manifest_schema",
                "Style package manifest has hoi4skill.gui_style_template_package.v1 schema.",
                ok,
                "gui_style_template_package.json",
            ),
            gui_request_acceptance_item_json(
                "package_files",
                "Style package references valid style token, control example, mount example, resource index, and optional visual template files.",
                ok,
                "style_tokens/control_examples/mount_examples/resource_index/visual_template_examples",
            ),
            gui_request_acceptance_item_json(
                "visual_template_examples",
                "New GUI style packages expose visual component templates for runtime style matching.",
                package
                    .and_then(|pkg| pkg.visual_template_examples.as_ref())
                    .is_some_and(|path| path.is_file()),
                "visual_template_examples",
            )]
        .join(",\n"),
        json_array(&[
            "Do not reuse a GUI style package unless this validation report has ok=true."
                .to_string(),
            "A valid style package is evidence only; final GUI code still needs apply-gui-intent --final-check."
                .to_string(),
        ]),
    )
}
