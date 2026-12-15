#[allow(unused_imports)]
use super::*;

pub(super) fn gui_request_apply_report_blockers(apply_report: &Path) -> Vec<String> {
    read_utf8_lossy(apply_report)
        .ok()
        .map(|text| {
            parse_json_string_array_field(&text, "blockers")
                .into_iter()
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn gui_request_related_code_query_from_blocker(
    blocker: &str,
    source: &str,
    out: &mut BTreeSet<GuiRelatedCodeQuery>,
) {
    for (prefix, kind) in [
        ("unresolved_gui_widget_sprite:", "sprite"),
        ("unknown_gui_sprite_ref:", "sprite"),
        ("interface_sprite_unknown_in_strict_code_index:", "sprite"),
        ("unknown_decision_category_mount:", "decision_category"),
        ("unknown_parent_window_token_mount:", "parent_window_token"),
        ("unknown_map_window_mount:", "map_window"),
        ("unknown_gui_action_scripted_effect:", "scripted_effect"),
        ("missing_style_control_evidence:", "gui_control_type"),
        ("unsupported_gui_control_request:", "gui_control_type"),
        (
            "unresolved_country_or_cosmetic_tag_reference:",
            "country_or_cosmetic_tag",
        ),
    ] {
        if let Some(value) = blocker.strip_prefix(prefix) {
            let query = value.split(':').next_back().unwrap_or(value).trim();
            if !query.is_empty() {
                out.insert(GuiRelatedCodeQuery {
                    kind: kind.to_string(),
                    query: query.to_string(),
                    source: source.to_string(),
                });
            }
        }
    }
}

pub(super) fn gui_request_related_code_candidate_values(
    kind: &str,
    query: &str,
    code_index: &GameIndex,
    style_tokens: &GuiStyleTemplateTokens,
) -> Vec<String> {
    let candidates = match kind {
        "sprite" | "widget_sprite" => nearest_or_first_string_candidates(
            query,
            code_index.sprites.iter().map(String::as_str),
            8,
        ),
        "country_tag" | "country_or_cosmetic_tag" | "localisation_placeholder" => {
            nearest_or_first_string_candidates(
                query,
                code_index.country_tags.iter().map(String::as_str),
                8,
            )
        }
        "decision_category" | "decision_category_mount" => nearest_or_first_string_candidates(
            query,
            code_index.decision_categories.iter().map(String::as_str),
            8,
        ),
        "parent_window_token" => nearest_or_first_string_candidates(
            query,
            style_tokens.parent_window_tokens.iter().map(String::as_str),
            8,
        ),
        "map_window" => nearest_or_first_string_candidates(
            query,
            style_tokens.window_names.iter().map(String::as_str),
            8,
        ),
        "scripted_effect" | "gui_action_scripted_effect" => nearest_or_first_string_candidates(
            query,
            code_index.effects.iter().map(String::as_str),
            8,
        ),
        "gui_control_type" => {
            let direct = gui_style_control_type_evidence(style_tokens, query);
            if direct.is_empty() {
                nearest_or_first_string_candidates(
                    query,
                    style_tokens
                        .control_type_evidence
                        .iter()
                        .map(String::as_str),
                    8,
                )
            } else {
                direct
            }
        }
        _ => Vec::new(),
    };
    candidates
}

pub(super) fn gui_request_related_code_candidate_label(kind: &str, candidate: &str) -> String {
    format!("{kind}:{candidate}")
}

#[derive(Clone, Debug)]
pub(super) struct GuiRelatedCodeCandidateEvidence {
    pub(super) value: String,
    pub(super) source_root: String,
    pub(super) relative_path: String,
    pub(super) line: usize,
    pub(super) snippet: String,
}

pub(super) fn gui_request_related_code_candidate_evidence(
    kind: &str,
    candidates: &[String],
    code_index: &GameIndex,
    style_tokens: &GuiStyleTemplateTokens,
) -> Vec<GuiRelatedCodeCandidateEvidence> {
    let mut out = Vec::new();
    if kind == "gui_control_type" {
        for candidate in candidates {
            if let Some(evidence) = gui_related_code_style_control_candidate_evidence(candidate) {
                out.push(evidence);
            }
            if out.len() >= 16 {
                break;
            }
        }
        if !out.is_empty() {
            return out;
        }
        for candidate in &style_tokens.control_type_evidence {
            if let Some(evidence) = gui_related_code_style_control_candidate_evidence(candidate) {
                out.push(evidence);
            }
            if out.len() >= 4 {
                break;
            }
        }
        return out;
    }
    let roots = gui_related_code_source_roots(code_index);
    for candidate in candidates {
        if let Some(evidence) = gui_related_code_find_candidate_source(kind, candidate, &roots) {
            out.push(evidence);
        }
        if out.len() >= 16 {
            break;
        }
    }
    out
}

pub(super) fn gui_related_code_style_control_candidate_evidence(
    candidate: &str,
) -> Option<GuiRelatedCodeCandidateEvidence> {
    let rest = candidate.strip_prefix("control_type:")?;
    let (before_line, line_text) = rest.rsplit_once(":line")?;
    let line = line_text.parse::<usize>().ok()?;
    let (control_type, source_and_relative) = before_line.split_once(':')?;
    let split_at = source_and_relative
        .find(":interface/")
        .or_else(|| source_and_relative.find(":Interface/"))?;
    let source_root = source_and_relative[..split_at].to_string();
    let relative_path = source_and_relative[split_at + 1..].to_string();
    Some(GuiRelatedCodeCandidateEvidence {
        value: control_type.to_string(),
        source_root,
        relative_path,
        line,
        snippet: format!("parent_mod_gui_control_type:{control_type}"),
    })
}

pub(super) fn gui_related_code_source_roots(code_index: &GameIndex) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if code_index.game_root.is_dir() {
        roots.push(code_index.game_root.clone());
    }
    for root in &code_index.indexed_roots {
        if root.is_dir() && !roots.iter().any(|existing| existing == root) {
            roots.push(root.clone());
        }
    }
    roots
}

pub(super) fn gui_related_code_find_candidate_source(
    kind: &str,
    candidate: &str,
    roots: &[PathBuf],
) -> Option<GuiRelatedCodeCandidateEvidence> {
    for root in roots {
        let Ok(files) = collect_files(root) else {
            continue;
        };
        for path in files {
            if !gui_related_code_file_relevant_for_kind(kind, root, &path) {
                continue;
            }
            let Ok(text) = read_utf8_lossy(&path) else {
                continue;
            };
            for (idx, line) in text.lines().enumerate() {
                if gui_related_code_line_matches(kind, line, candidate) {
                    return Some(GuiRelatedCodeCandidateEvidence {
                        value: candidate.to_string(),
                        source_root: root.display().to_string(),
                        relative_path: relative_slash_path(root, &path),
                        line: idx + 1,
                        snippet: gui_related_code_snippet(line),
                    });
                }
            }
        }
    }
    None
}

pub(super) fn gui_related_code_file_relevant_for_kind(
    kind: &str,
    root: &Path,
    path: &Path,
) -> bool {
    let rel = relative_slash_path(root, path).to_ascii_lowercase();
    match kind {
        "sprite" | "widget_sprite" => rel.starts_with("interface/") && rel.ends_with(".gfx"),
        "country_tag" | "country_or_cosmetic_tag" | "localisation_placeholder" => {
            rel.starts_with("common/country_tags/") && rel.ends_with(".txt")
        }
        "decision_category" | "decision_category_mount" => {
            rel.starts_with("common/decisions/") && rel.ends_with(".txt")
        }
        "parent_window_token" => rel.starts_with("common/scripted_guis/") && rel.ends_with(".txt"),
        "map_window" => rel.starts_with("interface/") && rel.ends_with(".gui"),
        "scripted_effect" | "gui_action_scripted_effect" => {
            rel.starts_with("common/scripted_effects/") && rel.ends_with(".txt")
        }
        _ => false,
    }
}

pub(super) fn gui_related_code_line_matches(kind: &str, line: &str, candidate: &str) -> bool {
    let code = line.split('#').next().unwrap_or("").trim();
    if code.is_empty() || !code.contains(candidate) {
        return false;
    }
    match kind {
        "sprite" | "widget_sprite" => {
            code.contains("spriteType")
                || code.contains("quadTextureSprite")
                || code.contains("name")
        }
        "country_tag" | "country_or_cosmetic_tag" | "localisation_placeholder" => {
            code.starts_with(candidate)
                || code
                    .strip_prefix(candidate)
                    .is_some_and(|rest| rest.trim_start().starts_with('='))
        }
        "decision_category" | "decision_category_mount" => code.starts_with(candidate),
        "parent_window_token" => code.contains("parent_window_token"),
        "map_window" => code.contains("name"),
        "scripted_effect" | "gui_action_scripted_effect" => code.starts_with(candidate),
        _ => code.contains(candidate),
    }
}

pub(super) fn gui_related_code_snippet(line: &str) -> String {
    let compact = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > 240 {
        compact.chars().take(240).collect()
    } else {
        compact
    }
}

pub(super) fn gui_related_code_candidate_evidence_json(
    values: &[GuiRelatedCodeCandidateEvidence],
) -> String {
    let entries = values
        .iter()
        .map(|item| {
            format!(
                "      {{\"value\": {}, \"source_root\": {}, \"relative_path\": {}, \"line\": {}, \"snippet\": {}}}",
                json_str(&item.value),
                json_str(&item.source_root),
                json_str(&item.relative_path),
                item.line,
                json_str(&item.snippet),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    format!("[\n{}\n    ]", entries)
}

pub(super) fn gui_request_related_code_repair_rule(kind: &str) -> &'static str {
    match kind {
        "sprite" | "widget_sprite" => {
            "Use an indexed spriteType or ask the user to approve/register a new GUI asset before rerun."
        }
        "country_tag" | "country_or_cosmetic_tag" | "localisation_placeholder" => {
            "Use an indexed country/cosmetic tag or ask the user which tag the placeholder means."
        }
        "decision_category" | "decision_category_mount" => {
            "Use an indexed decision category; create a new category only through the proper decision writer after user approval."
        }
        "parent_window_token" => {
            "Use an indexed parent_window_token from parent-mod style evidence; do not invent mount tokens."
        }
        "map_window" => {
            "Use an indexed interface window from parent-mod/game GUI evidence; do not invent map windows."
        }
        "scripted_effect" | "gui_action_scripted_effect" => {
            "Call an indexed reusable scripted_effect helper, or add a dedicated action writer before GUI generation."
        }
        "gui_control_type" => {
            "Use same-control parent-mod/vanilla GUI evidence and a supported writer; if writer_supported=false, add a writer before final Clausewitz output."
        }
        _ => "Treat this as evidence-only context; ask for user clarification if no candidate proves the symbol.",
    }
}

pub(super) fn root_json_string_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let idx = text.find(&needle)?;
    assignment_value_token(text.get(idx + needle.len()..)?.trim_start())
}

pub(super) fn top_level_json_string_field(text: &str, key: &str) -> Option<String> {
    let root = parse_status_json_value(text)?;
    root.as_object()?.get(key)?.as_str().map(str::to_string)
}

pub(super) fn write_gui_workflow_stage_trace(
    path: &Path,
    current_stage: &str,
    completed_stages: &[String],
    started_at: Instant,
    note: Option<&str>,
) -> Result<(), String> {
    let text = format!(
        "{{\n  \"schema\": \"hoi4skill.gui_workflow_stage_trace.v1\",\n  \"current_stage\": {},\n  \"completed_stage_count\": {},\n  \"completed_stages\": {},\n  \"elapsed_ms\": {},\n  \"note\": {}\n}}\n",
        json_str(current_stage),
        completed_stages.len(),
        json_array(completed_stages),
        started_at.elapsed().as_millis(),
        json_optional_str(note),
    );
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

pub(super) fn gui_request_workflow_report_json(
    mod_root: &Path,
    game_root: &Path,
    style_roots: &[PathBuf],
    request: &str,
    compiled: &GuiRequestCompiledIntent,
    intent_path: &Path,
    apply_report: &Path,
    mount_audit: &Path,
    mount_catalog: &Path,
    ai_context_contract: &Path,
    related_code_context: &Path,
    visual_smoke_plan: &Path,
    game_smoke_plan: &Path,
    runtime_launch_plan: &Path,
    runtime_open_plan: &Path,
    runtime_runner: &Path,
    runtime_collect_plan: &Path,
    runtime_evidence_contract: &Path,
    syntax_safety_gate: &Path,
    style_reuse_gate: &Path,
    kind_template_gate: &Path,
    resource_resolution_gate: &Path,
    text_alignment_gate: &Path,
    blocked_context_gate: &Path,
    unknown_blockers_gate: &Path,
    goal_gate: &Path,
    runtime_text_fit_matrix: &Path,
    stage_trace: &Path,
    style_template_package: &GuiRequestStyleTemplatePackage,
    apply_error: Option<&str>,
    mount_audit_error: Option<&str>,
    ok: bool,
) -> String {
    let smoke_summary = gui_request_smoke_summary(apply_report);
    let mount_audit_text = read_utf8_lossy(mount_audit).unwrap_or_default();
    let mount_audit_ok = mount_audit.is_file()
        && status_json_string_field(&mount_audit_text, "schema").as_deref()
            == Some("hoi4skill.gui_mount_audit.v1")
        && status_json_bool_field_has_value(&mount_audit_text, "ok", true)
        && mount_audit_error.is_none();
    let style_mods = style_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let recommended = if ok {
        String::new()
    } else if apply_error.is_some() {
        gui_request_apply_blocked_recommended_game_code_json(
            apply_report,
            related_code_context,
            apply_error,
        )
    } else if mount_audit_error.is_some() || !mount_audit_ok && compiled.ok {
        gui_request_mount_blocked_recommended_game_code_json(mount_audit, mount_audit_error)
    } else {
        compiled
            .recommended_game_code
            .iter()
            .map(gui_request_game_code_candidate_json)
            .collect::<Vec<_>>()
            .join(",\n")
    };
    let final_code_safety_status = gui_request_final_code_safety_status(compiled, ok);
    let gui_kind = gui_request_workflow_report_gui_kind_from_compiled(compiled, request);
    let objective_acceptance = gui_request_workflow_objective_acceptance_json(
        compiled,
        &smoke_summary,
        apply_report,
        ai_context_contract,
        related_code_context,
        mount_catalog,
        game_smoke_plan,
        runtime_launch_plan,
        runtime_open_plan,
        runtime_runner,
        runtime_collect_plan,
        runtime_evidence_contract,
        style_template_package,
        apply_error,
        mount_audit,
        mount_audit_error,
        ok,
    );
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"final_code_safety_status\": {},\n  \"smoke_summary\": {},\n  \"objective_acceptance\": {},\n  \"ai_context_contract\": {},\n  \"related_code_context\": {},\n  \"visual_smoke_plan\": {},\n  \"game_smoke_plan\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"runtime_collect_plan\": {},\n  \"runtime_evidence_contract\": {},\n  \"runtime_text_fit_matrix\": {},\n  \"gui_workflow_stage_trace\": {},\n  \"gui_syntax_safety_gate\": {},\n  \"gui_style_reuse_gate\": {},\n  \"gui_kind_template_gate\": {},\n  \"gui_resource_resolution_gate\": {},\n  \"gui_text_alignment_gate\": {},\n  \"gui_blocked_context_gate\": {},\n  \"gui_unknown_blockers_gate\": {},\n  \"gui_goal_gate\": {},\n  \"gui_mount_audit\": {},\n  \"gui_mount_catalog\": {},\n  \"style_template_package\": {},\n  \"style_template_package_source\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"style_mods\": {},\n  \"gui_kind\": {},\n  \"request\": {},\n  \"intent_generated\": {},\n  \"intent_path\": {},\n  \"apply_report\": {},\n  \"apply_error\": {},\n  \"mount_audit_error\": {},\n  \"control_support_matrix\": {},\n  \"requested_control_support\": {},\n  \"component_template_plan\": {},\n  \"action_intent\": {},\n  \"asset_pipeline\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"asset_question_count\": {},\n  \"asset_questions\": {},\n  \"asset_todo\": {},\n  \"resource_resolution\": {},\n  \"recommended_game_code\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if ok {
            "applied"
        } else if compiled.ok && apply_error.is_none() && !mount_audit_ok {
            "mount_blocked"
        } else if compiled.ok {
            "apply_blocked"
        } else {
            "intent_blocked"
        }),
        json_bool(ok),
        json_str(final_code_safety_status),
        gui_request_smoke_summary_json(&smoke_summary),
        objective_acceptance,
        json_str(&ai_context_contract.display().to_string()),
        json_str(&related_code_context.display().to_string()),
        json_str(&visual_smoke_plan.display().to_string()),
        json_str(&game_smoke_plan.display().to_string()),
        json_str(&runtime_launch_plan.display().to_string()),
        json_str(&runtime_open_plan.display().to_string()),
        json_str(&runtime_runner.display().to_string()),
        json_str(&runtime_collect_plan.display().to_string()),
        json_str(&runtime_evidence_contract.display().to_string()),
        json_str(&runtime_text_fit_matrix.display().to_string()),
        json_str(&stage_trace.display().to_string()),
        json_str(&syntax_safety_gate.display().to_string()),
        json_str(&style_reuse_gate.display().to_string()),
        json_str(&kind_template_gate.display().to_string()),
        json_str(&resource_resolution_gate.display().to_string()),
        json_str(&text_alignment_gate.display().to_string()),
        json_str(&blocked_context_gate.display().to_string()),
        json_str(&unknown_blockers_gate.display().to_string()),
        json_str(&goal_gate.display().to_string()),
        json_str(&mount_audit.display().to_string()),
        json_str(&mount_catalog.display().to_string()),
        json_str(&style_template_package.manifest.display().to_string()),
        gui_request_style_template_package_source_json(style_template_package),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&style_mods),
        json_str(&gui_kind),
        json_str(request),
        json_bool(compiled.ok),
        json_str(&intent_path.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_optional_str(apply_error),
        json_optional_str(mount_audit_error),
        gui_control_support_matrix_json(),
        gui_request_requested_control_support_json(&compiled.requested_control_support),
        gui_request_component_template_plan_json(&compiled.component_template_plan),
        gui_request_action_intent_json(&compiled.action_intent),
        gui_request_asset_pipeline_json(&compiled.asset_pipeline),
        compiled.blockers.len(),
        json_array(&compiled.blockers),
        json_array(&compiled.questions),
        compiled.asset_questions.len(),
        json_array(&compiled.asset_questions),
        gui_request_asset_todo_json(&compiled.asset_todo),
        gui_request_resource_resolution_json(&compiled.resource_resolution),
        recommended,
        json_array(&[
            "Do not write final GUI files when intent_blocked or apply_blocked.".to_string(),
            "Unknown icons, flags, leaders, cosmetic tags, sprites, or mount points must be resolved by indexed evidence or user choice before rerun.".to_string(),
            "Recommended game code is candidate-only unless a subsequent apply-gui-intent --execute --final-check report passes.".to_string(),
            "GUI code acceptance is not playable visual acceptance; run gui-visual-smoke with window, screenshot, text-fit, and click evidence before claiming in-game usability.".to_string(),
        ]),
    )
}

pub(super) fn gui_request_workflow_report_gui_kind(report: &str, request: &str) -> String {
    status_json_string_field(report, "gui_kind")
        .unwrap_or_else(|| infer_gui_kind_from_request(request))
}

pub(super) fn gui_request_workflow_report_gui_kind_from_compiled(
    compiled: &GuiRequestCompiledIntent,
    request: &str,
) -> String {
    compiled
        .intent_markdown
        .lines()
        .find_map(|line| line.trim().strip_prefix("gui_kind:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| infer_gui_kind_from_request(request))
}

pub(super) fn gui_request_visual_smoke_plan_json(
    mod_root: &Path,
    game_root: &Path,
    apply_report: &Path,
    code_passed: bool,
) -> String {
    let status = if code_passed {
        "needs_visual_evidence"
    } else {
        "blocked_until_code_passes"
    };
    let next_command = format!(
        "hoi4skill gui-visual-smoke --mod-root {} --game-root {} --apply-report {} --window-name <generated window> --window-opened --screenshot <screenshot.png> --resolution 1920x1080 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
        mod_root.display(),
        game_root.display(),
        apply_report.display(),
    );
    let playability_gate_command = format!(
        "hoi4skill gui-playability-gate --mod-root {} --apply-report {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --require-passed --output .hoi4skill/gui_playability_gate.json",
        mod_root.display(),
        apply_report.display(),
    );
    let text_fit_matrix_command = format!(
        "hoi4skill gui-runtime-text-fit-matrix --mod-root {} --visual-smoke .hoi4skill/gui_visual_smoke.json --text-fit-report .hoi4skill/gui_text_fit_report.json --require-resolution 1920x1080 --require-ui-scale 1.0 --require-text-fit-report --require-passed --output .hoi4skill/gui_runtime_text_fit_matrix.json",
        mod_root.display(),
    );
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_visual_smoke_plan.v1\",\n  \"status\": {},\n  \"code_passed\": {},\n  \"visual_passed\": false,\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"apply_report\": {},\n  \"required_evidence\": {},\n  \"next_command\": {},\n  \"text_fit_matrix_command\": {},\n  \"playability_gate_command\": {},\n  \"release_gate_chain\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(code_passed),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_array(&[
            "window_opened evidence from game log or human/automation run".to_string(),
            "screenshot path or equivalent visual evidence".to_string(),
            "resolution and UI scale evidence, starting with 1920x1080".to_string(),
            "text-fit evidence proving visible text does not overflow".to_string(),
            "click evidence for key buttons/effects".to_string(),
        ]),
        json_str(&next_command),
        json_str(&text_fit_matrix_command),
        json_str(&playability_gate_command),
        json_array(&[
            "run gui-error-regression with a baseline error report".to_string(),
            "run gui-visual-smoke with window/screenshot/text/click evidence".to_string(),
            "run gui-runtime-text-fit-matrix for required resolution/UI-scale text overflow coverage".to_string(),
            "run gui-playability-gate and require playable_ready=true".to_string(),
        ]),
        json_array(&[
            "Do not claim playable GUI acceptance while visual_passed=false.".to_string(),
            "Code-passed GUI still requires in-game smoke evidence before release readiness.".to_string(),
        ]),
    )
}

pub(super) fn gui_request_game_smoke_plan_json(
    mod_root: &Path,
    game_root: &Path,
    apply_report: &Path,
    visual_smoke_plan: &Path,
    code_passed: bool,
) -> String {
    let hoi4_exe = game_root.join("hoi4.exe");
    let exe_ok = hoi4_exe.is_file();
    let error_log = user_documents_hoi4_error_log_path();
    let status = if !code_passed {
        "blocked_until_code_passes"
    } else if exe_ok {
        "ready_for_runtime_evidence"
    } else {
        "needs_valid_hoi4_exe"
    };
    let game_smoke_report = ".hoi4skill/gui_game_smoke.json";
    let next_commands = vec![
        format!(
            "hoi4skill gui-error-regression --mod-root {} --input {} --baseline <baseline error report> --require-passed --output .hoi4skill/gui_error_regression.json",
            mod_root.display(),
            error_log.display(),
        ),
        format!(
            "hoi4skill gui-visual-smoke --mod-root {} --game-root {} --apply-report {} --window-name <generated window> --window-opened --screenshot <screenshot.png> --resolution 1920x1080 --ui-scale 1.0 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
            mod_root.display(),
            game_root.display(),
            apply_report.display(),
        ),
        format!(
            "hoi4skill gui-game-smoke-report --mod-root {} --apply-report {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-launched --mod-enabled --window-name <generated window> --window-opened --screenshot <screenshot.png> --text-fit-ok --click-evidence <button/log evidence> --require-passed --output {}",
            mod_root.display(),
            apply_report.display(),
            game_smoke_report,
        ),
        format!(
            "hoi4skill gui-playability-gate --mod-root {} --apply-report {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-smoke {} --require-game-smoke --require-passed --output .hoi4skill/gui_playability_gate.json",
            mod_root.display(),
            apply_report.display(),
            game_smoke_report,
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_game_smoke_plan.v1\",\n  \"status\": {},\n  \"code_passed\": {},\n  \"runtime_evidence_passed\": false,\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"hoi4_exe\": {},\n  \"hoi4_exe_exists\": {},\n  \"apply_report\": {},\n  \"visual_smoke_plan\": {},\n  \"expected_error_log\": {},\n  \"required_runtime_evidence\": {},\n  \"runtime_report_target\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(code_passed),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&hoi4_exe.display().to_string()),
        json_bool(exe_ok),
        json_str(&apply_report.display().to_string()),
        json_str(&visual_smoke_plan.display().to_string()),
        json_str(&error_log.display().to_string()),
        json_array(&[
            "HOI4 launched with the target mod enabled".to_string(),
            "target country/save opens the generated GUI window".to_string(),
            "post-run error.log captured after opening and clicking the GUI".to_string(),
            "runtime report sets game_smoke_passed=true only after the window path is proven"
                .to_string(),
        ]),
        json_str(game_smoke_report),
        json_array(&next_commands),
        json_array(&[
            "Do not claim runtime or playable acceptance from this plan alone.".to_string(),
            "Convert actual launch, log, screenshot, text-fit, and click evidence into gui_game_smoke.json before requiring game smoke.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_launch_plan_json(
    mod_root: &Path,
    game_root: &Path,
    apply_report: Option<&Path>,
    window_name: Option<&str>,
) -> String {
    let hoi4_exe = game_root.join("hoi4.exe");
    let descriptor = mod_root.join("descriptor.mod");
    let exe_ok = hoi4_exe.is_file();
    let descriptor_ok = descriptor.is_file();
    let apply_text = apply_report
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default();
    let code_passed = apply_text.as_deref().map(|text| {
        status_json_top_level_bool_field_has_value(text, "ok", true)
            && status_json_top_level_bool_field_has_value(text, "final_check_ok", true)
            && status_json_bool_field_has_value(text, "strict_validation_ok", true)
    });
    let launch_plan_ready = exe_ok && descriptor_ok && code_passed.unwrap_or(true);
    let status = if !exe_ok {
        "needs_hoi4_exe"
    } else if !descriptor_ok {
        "needs_descriptor"
    } else if code_passed == Some(false) {
        "blocked_until_code_passes"
    } else {
        "ready_to_launch"
    };
    let error_log = user_documents_hoi4_error_log_path();
    let inferred_window_name = apply_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "window_name"));
    let resolved_window_name = window_name
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .or(inferred_window_name.as_deref());
    let launch_command = format!(
        "\"{}\" -mod=\"{}\"",
        hoi4_exe.display(),
        descriptor.display(),
    );
    let followup = vec![
        format!(
            "capture pre-run error.log baseline from {}",
            error_log.display()
        ),
        "launch Hearts of Iron IV with the target mod enabled".to_string(),
        "open the generated GUI window in a test country/save".to_string(),
        "capture screenshot and post-run error.log after opening and clicking the GUI".to_string(),
        format!(
            "hoi4skill gui-game-smoke-report --mod-root {} --apply-report {} --runtime-launch-plan <this file> --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-launched --mod-enabled --window-opened --screenshot <screenshot.png> --text-fit-ok --click-evidence <button/log evidence> --require-launch-plan --require-passed --output .hoi4skill/gui_game_smoke.json",
            mod_root.display(),
            apply_report
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<applied_gui_intent.json>".to_string()),
        ),
    ];
    let objective = [
        gui_request_acceptance_item_json(
            "hoi4_exe",
            "Hearts of Iron IV executable exists before runtime GUI testing.",
            exe_ok,
            "game_root/hoi4.exe",
        ),
        gui_request_acceptance_item_json(
            "target_descriptor",
            "Target mod descriptor exists before runtime launch.",
            descriptor_ok,
            "mod_root/descriptor.mod",
        ),
        gui_request_acceptance_item_json(
            "code_ready",
            "Generated GUI code passed final checks before launch planning.",
            code_passed.unwrap_or(true),
            "apply_report.ok + final_check_ok + strict_validation_ok when apply_report is supplied",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"launch_plan_ready\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"hoi4_exe\": {},\n  \"hoi4_exe_exists\": {},\n  \"descriptor\": {},\n  \"descriptor_exists\": {},\n  \"apply_report\": {},\n  \"code_passed\": {},\n  \"window_name\": {},\n  \"expected_error_log\": {},\n  \"launch_command\": {},\n  \"required_followup\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(launch_plan_ready),
        json_bool(launch_plan_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&hoi4_exe.display().to_string()),
        json_bool(exe_ok),
        json_str(&descriptor.display().to_string()),
        json_bool(descriptor_ok),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        code_passed.map(json_bool).unwrap_or("null"),
        json_optional_str(resolved_window_name),
        json_str(&error_log.display().to_string()),
        json_str(&launch_command),
        json_array(&followup),
        objective.join(",\n"),
        json_array(&[
            "Do not claim runtime GUI evidence from this launch plan alone.".to_string(),
            "Do not run gui-game-smoke-report with --require-launch-plan unless launch_plan_ready=true.".to_string(),
            "If hoi4.exe, descriptor.mod, or code final-check is missing, fix that evidence before runtime testing.".to_string(),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_open_plan_json(
    mod_root: &Path,
    apply_report: Option<&Path>,
    runtime_launch_plan: Option<&Path>,
    gui_kind: Option<&str>,
    country_tag: Option<&str>,
    window_name: Option<&str>,
    parent_window_token: Option<&str>,
    map_window: Option<&str>,
    decision_category: Option<&str>,
    decision_id: Option<&str>,
    open_flag: Option<&str>,
    open_effect: Option<&str>,
    click_target: Option<&str>,
    expected_tokens: &[String],
    require_country: bool,
    require_decision_route: bool,
    require_decision_id: bool,
    strict_code_index: bool,
    code_index: Option<&GameIndex>,
) -> Result<String, String> {
    let apply_text = read_optional_existing_report(apply_report)?;
    let launch_text = read_optional_existing_report(runtime_launch_plan)?;
    let code_passed = apply_text.is_empty()
        || status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
            && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
            && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let launch_plan_ready = launch_text.is_empty()
        || status_json_string_field(&launch_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_launch_plan.v1")
            && status_json_top_level_bool_field_has_value(&launch_text, "launch_plan_ready", true);
    let inferred = gui_runtime_open_plan_infer_values(mod_root, &apply_text, &launch_text)?;
    let resolved_gui_kind = gui_kind
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "gui_kind"));
    let inferred_window_name = if !apply_text.is_empty() {
        status_json_string_field(&apply_text, "window_name")
    } else {
        None
    }
    .or_else(|| {
        if !launch_text.is_empty() {
            status_json_string_field(&launch_text, "window_name")
        } else {
            None
        }
    });
    let resolved_window_name = window_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or(inferred_window_name)
        .or_else(|| inferred.window_name.clone());
    let resolved_parent_window_token = parent_window_token
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "parent_window_token"));
    let resolved_map_window = map_window
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "map_window"));
    let resolved_country_tag = country_tag
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "country_tag"))
        .or_else(|| status_json_string_field(&apply_text, "tag"))
        .or_else(|| inferred.country_tag.clone());
    let resolved_decision_category = decision_category
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "decision_category"))
        .or_else(|| inferred.decision_category.clone());
    let resolved_decision_id = decision_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "decision_id"))
        .or_else(|| inferred.decision_id.clone());
    let resolved_open_flag = open_flag
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "open_flag"))
        .or_else(|| inferred.open_flag.clone());
    let resolved_open_effect = open_effect
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "open_effect"))
        .or_else(|| inferred.open_effect.clone());
    let resolved_click_target = click_target
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&apply_text, "click_target"))
        .or_else(|| status_json_string_field(&apply_text, "target_widget"))
        .or_else(|| inferred.click_target.clone());
    let window_ready = resolved_window_name
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let gui_kind_ready = resolved_gui_kind.as_deref().is_none_or(|value| {
        matches!(
            value,
            "standalone" | "decision_attached" | "topbar_mount" | "map_window"
        )
    });
    let parent_window_token_ready = resolved_parent_window_token
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let map_window_ready = resolved_map_window
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let country_ready = resolved_country_tag
        .as_deref()
        .is_some_and(gui_request_token_looks_country_tag);
    let decision_category_ready = resolved_decision_category
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let decision_id_ready = resolved_decision_id
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let open_flag_ready = resolved_open_flag
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let open_effect_ready = resolved_open_effect
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let click_target_ready = resolved_click_target
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let open_trigger_ready = open_flag_ready || open_effect_ready || click_target_ready;
    let scripted_gui_files = gui_runtime_open_plan_changed_or_profile_files(
        mod_root,
        &apply_text,
        "common/scripted_guis",
        &["txt"],
    )?;
    let mut scripted_gui_entries = Vec::new();
    for file in &scripted_gui_files {
        scripted_gui_entries.extend(parse_scripted_gui_entries(mod_root, file)?);
    }
    let interface_files = gui_runtime_open_plan_interface_files(mod_root, &apply_text)?;
    let interface_windows = gui_runtime_interface_window_evidence(mod_root, &interface_files)?;
    let window_index_evidence = resolved_window_name
        .as_deref()
        .map(|window| gui_runtime_window_name_evidence(&interface_windows, window))
        .unwrap_or_default();
    let parent_window_index_evidence = resolved_parent_window_token
        .as_deref()
        .map(|parent| gui_runtime_parent_window_token_evidence(&scripted_gui_entries, parent))
        .unwrap_or_default();
    let map_window_index_evidence = resolved_map_window
        .as_deref()
        .map(|window| gui_runtime_window_name_evidence(&interface_windows, window))
        .unwrap_or_default();
    let window_index_ready = window_ready && !window_index_evidence.is_empty();
    let parent_window_index_required = resolved_parent_window_token.is_some()
        || resolved_gui_kind.as_deref() == Some("topbar_mount");
    let parent_window_index_ready = !parent_window_index_required
        || parent_window_token_ready && !parent_window_index_evidence.is_empty();
    let map_window_index_required =
        resolved_map_window.is_some() || resolved_gui_kind.as_deref() == Some("map_window");
    let map_window_index_ready =
        !map_window_index_required || map_window_ready && !map_window_index_evidence.is_empty();
    let mount_index_ready =
        gui_kind_ready && window_index_ready && parent_window_index_ready && map_window_index_ready;
    let decision_files = gui_runtime_open_plan_changed_or_profile_files(
        mod_root,
        &apply_text,
        "common/decisions",
        &["txt"],
    )?;
    let decision_routes = gui_runtime_parse_decision_routes(mod_root, &decision_files)?;
    let decision_category_index_evidence = resolved_decision_category
        .as_deref()
        .map(|category| gui_runtime_decision_category_evidence(&decision_routes, category))
        .unwrap_or_default();
    let decision_id_index_evidence = resolved_decision_id
        .as_deref()
        .map(|decision| {
            gui_runtime_decision_id_evidence(
                &decision_routes,
                resolved_decision_category.as_deref(),
                decision,
            )
        })
        .unwrap_or_default();
    let decision_category_index_required =
        require_decision_route || resolved_decision_category.is_some();
    let decision_id_index_required = require_decision_id || resolved_decision_id.is_some();
    let decision_category_index_ready = !decision_category_index_required
        || decision_category_ready && !decision_category_index_evidence.is_empty();
    let decision_id_index_ready =
        !decision_id_index_required || decision_id_ready && !decision_id_index_evidence.is_empty();
    let decision_route_index_ready = decision_category_index_ready && decision_id_index_ready;
    let country_index_ready = !strict_code_index
        || resolved_country_tag.as_deref().is_none()
        || code_index.is_some_and(|index| {
            resolved_country_tag
                .as_ref()
                .is_some_and(|tag| index.country_tags.contains(tag))
        });
    let open_effect_index_ready = !strict_code_index
        || resolved_open_effect.as_deref().is_none()
        || code_index.is_some_and(|index| {
            resolved_open_effect
                .as_ref()
                .is_some_and(|effect| index.effects.contains(effect))
        });
    let click_target_evidence = if strict_code_index {
        resolved_click_target
            .as_deref()
            .map(|target| {
                gui_runtime_open_plan_click_target_evidence(mod_root, &apply_text, target)
            })
            .transpose()?
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let click_target_index_ready =
        !strict_code_index || resolved_click_target.is_none() || !click_target_evidence.is_empty();
    let strict_code_index_ready = !strict_code_index
        || country_index_ready && open_effect_index_ready && click_target_index_ready;
    let mut runtime_tokens = expected_tokens
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if let Some(window) = &resolved_window_name {
        push_capped_unique(&mut runtime_tokens, window.clone(), 16);
    }
    if let Some(flag) = &resolved_open_flag {
        push_capped_unique(&mut runtime_tokens, flag.clone(), 16);
    }
    let expected_state_ready = !runtime_tokens.is_empty()
        && runtime_tokens
            .iter()
            .all(|value| !gui_intent_identifier_unsafe(value));
    let country_required = require_country || resolved_country_tag.is_some();
    let country_check_ready = !country_required || country_ready;
    let decision_route_ready = !require_decision_route || decision_category_ready;
    let decision_id_check_ready = !require_decision_id || decision_id_ready;
    let open_plan_ready = code_passed
        && launch_plan_ready
        && window_ready
        && mount_index_ready
        && country_check_ready
        && decision_route_ready
        && decision_id_check_ready
        && decision_route_index_ready
        && open_trigger_ready
        && expected_state_ready
        && strict_code_index_ready;
    let mut blockers = Vec::new();
    if !code_passed {
        blockers.push("apply_report_not_final_checked".to_string());
    }
    if !launch_plan_ready {
        blockers.push("runtime_launch_plan_not_ready".to_string());
    }
    if !window_ready {
        blockers.push("missing_or_unsafe_window_name".to_string());
    }
    if !gui_kind_ready {
        if let Some(kind) = &resolved_gui_kind {
            blockers.push(format!("unsupported_runtime_gui_kind:{kind}"));
        }
    }
    if window_ready && window_index_evidence.is_empty() {
        if let Some(window) = &resolved_window_name {
            blockers.push(format!("unknown_runtime_window_name:{window}"));
        }
    }
    if parent_window_index_required && !parent_window_index_ready {
        if let Some(parent) = &resolved_parent_window_token {
            blockers.push(format!("unknown_runtime_parent_window_token:{parent}"));
        } else {
            blockers.push("missing_runtime_parent_window_token".to_string());
        }
    }
    if map_window_index_required && !map_window_index_ready {
        if let Some(window) = &resolved_map_window {
            blockers.push(format!("unknown_runtime_map_window:{window}"));
        } else {
            blockers.push("missing_runtime_map_window".to_string());
        }
    }
    if !country_check_ready {
        blockers.push("missing_or_unsafe_country_tag".to_string());
    }
    if !decision_route_ready {
        blockers.push("missing_decision_category_route".to_string());
    }
    if !decision_id_check_ready {
        blockers.push("missing_decision_id_route".to_string());
    }
    if decision_category_ready && decision_category_index_evidence.is_empty() {
        if let Some(category) = &resolved_decision_category {
            blockers.push(format!("unknown_runtime_decision_category:{category}"));
        }
    }
    if decision_id_ready && decision_id_index_evidence.is_empty() {
        if let Some(decision) = &resolved_decision_id {
            blockers.push(format!("unknown_runtime_decision_id:{decision}"));
        }
    }
    if !open_trigger_ready {
        blockers.push("missing_runtime_open_trigger".to_string());
    }
    if !expected_state_ready {
        blockers.push("missing_runtime_expected_token".to_string());
    }
    if strict_code_index && !country_index_ready {
        if let Some(tag) = &resolved_country_tag {
            blockers.push(format!("unindexed_runtime_country_tag:{tag}"));
        }
    }
    if strict_code_index && !open_effect_index_ready {
        if let Some(effect) = &resolved_open_effect {
            blockers.push(format!("unindexed_runtime_open_effect:{effect}"));
        }
    }
    if strict_code_index && !click_target_index_ready {
        if let Some(target) = &resolved_click_target {
            blockers.push(format!("unindexed_runtime_click_target_widget:{target}"));
        }
    }
    let mut questions = Vec::new();
    if !window_ready {
        questions.push("Which generated GUI window name should be opened?".to_string());
    }
    if !gui_kind_ready {
        questions.push(
            "Which GUI kind should this runtime route use: standalone, decision_attached, topbar_mount, or map_window?"
                .to_string(),
        );
    }
    if window_ready && window_index_evidence.is_empty() {
        questions.push(
            "Which indexed interface window name should be opened for runtime testing?".to_string(),
        );
    }
    if parent_window_index_required && !parent_window_index_ready {
        questions.push(
            "Which indexed parent_window_token from common/scripted_guis should mount this topbar GUI?"
                .to_string(),
        );
    }
    if map_window_index_required && !map_window_index_ready {
        questions.push(
            "Which indexed interface map window should be used as the map GUI mount?".to_string(),
        );
    }
    if !country_check_ready {
        questions.push(
            "Which country tag or save context should be used for runtime GUI testing?".to_string(),
        );
    }
    if !decision_route_ready {
        questions.push(
            "Which decision category/scripted_gui mount should open this decision-attached GUI?"
                .to_string(),
        );
    }
    if !decision_id_check_ready {
        questions.push(
            "Which decision id should be clicked or exercised in the runtime smoke?".to_string(),
        );
    }
    if decision_category_ready && decision_category_index_evidence.is_empty() {
        questions.push(
            "Which indexed decision category from common/decisions should mount this GUI?"
                .to_string(),
        );
    }
    if decision_id_ready && decision_id_index_evidence.is_empty() {
        questions.push(
            "Which indexed decision id under the selected category should be clicked?".to_string(),
        );
    }
    if !open_trigger_ready {
        questions.push("How does the tester open this GUI in game: country flag, scripted effect, decision button, or concrete widget click target?".to_string());
    }
    if !expected_state_ready {
        questions
            .push("Which log or state token proves the generated GUI actually opened?".to_string());
    }
    if strict_code_index && !country_index_ready {
        questions.push(
            "Which indexed country tag should be used for the runtime open path?".to_string(),
        );
    }
    if strict_code_index && !open_effect_index_ready {
        questions
            .push("Which indexed scripted_effect opens or prepares this GUI state?".to_string());
    }
    if strict_code_index && !click_target_index_ready {
        questions.push(
            "Which generated .gui widget name should be clicked to open or exercise this GUI?"
                .to_string(),
        );
    }
    let mut indexed_evidence = Vec::new();
    if country_index_ready {
        if let Some(tag) = &resolved_country_tag {
            push_capped_unique(
                &mut indexed_evidence,
                format!("indexed_country_tag:{tag}"),
                24,
            );
        }
    }
    if open_effect_index_ready {
        if let Some(effect) = &resolved_open_effect {
            push_capped_unique(
                &mut indexed_evidence,
                format!("indexed_scripted_effect:{effect}"),
                24,
            );
        }
    }
    let mut mount_index_evidence = Vec::new();
    for evidence in window_index_evidence
        .iter()
        .chain(parent_window_index_evidence.iter())
        .chain(map_window_index_evidence.iter())
    {
        push_capped_unique(&mut mount_index_evidence, evidence.clone(), 24);
        push_capped_unique(&mut indexed_evidence, evidence.clone(), 24);
    }
    for evidence in &click_target_evidence {
        push_capped_unique(&mut indexed_evidence, evidence.clone(), 24);
    }
    let mut decision_route_index_evidence = Vec::new();
    for evidence in decision_category_index_evidence
        .iter()
        .chain(decision_id_index_evidence.iter())
    {
        push_capped_unique(&mut decision_route_index_evidence, evidence.clone(), 24);
        push_capped_unique(&mut indexed_evidence, evidence.clone(), 24);
    }
    let candidate_country_tags = if strict_code_index && !country_index_ready {
        code_index
            .map(|index| {
                gui_runtime_open_plan_index_candidates(
                    resolved_country_tag.as_deref().unwrap_or(""),
                    index.country_tags.iter().map(String::as_str),
                    8,
                )
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let candidate_open_effects = if strict_code_index && !open_effect_index_ready {
        code_index
            .map(|index| {
                gui_runtime_open_plan_index_candidates(
                    resolved_open_effect.as_deref().unwrap_or(""),
                    index.effects.iter().map(String::as_str),
                    8,
                )
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let candidate_click_targets = if strict_code_index && !click_target_index_ready {
        gui_runtime_open_plan_widget_candidates(mod_root, &apply_text, 12)?
    } else if resolved_click_target.is_none() {
        inferred.candidate_click_targets.clone()
    } else {
        Vec::new()
    };
    let candidate_open_flags = if resolved_open_flag.is_none() {
        inferred.candidate_open_flags.clone()
    } else {
        Vec::new()
    };
    let candidate_window_names = if !window_index_ready {
        gui_runtime_window_candidates(
            resolved_window_name.as_deref().unwrap_or(""),
            &interface_windows,
            16,
        )
    } else {
        Vec::new()
    };
    let candidate_parent_window_tokens =
        if parent_window_index_required && !parent_window_index_ready {
            gui_runtime_parent_window_token_candidates(
                resolved_parent_window_token.as_deref().unwrap_or(""),
                &scripted_gui_entries,
                16,
            )
        } else {
            Vec::new()
        };
    let candidate_map_windows = if map_window_index_required && !map_window_index_ready {
        gui_runtime_window_candidates(
            resolved_map_window.as_deref().unwrap_or(""),
            &interface_windows,
            16,
        )
    } else {
        Vec::new()
    };
    let candidate_decision_categories =
        if resolved_decision_category.is_none() || !decision_category_index_ready {
            let mut candidates = inferred.candidate_decision_categories.clone();
            for candidate in gui_runtime_decision_category_candidates(
                resolved_decision_category.as_deref().unwrap_or(""),
                &decision_routes,
                12,
            ) {
                push_capped_unique(&mut candidates, candidate, 24);
            }
            candidates
        } else {
            Vec::new()
        };
    let candidate_decision_ids = if resolved_decision_id.is_none() || !decision_id_index_ready {
        let mut candidates = inferred.candidate_decision_ids.clone();
        let candidate_category = if decision_category_index_ready {
            resolved_decision_category.as_deref()
        } else {
            None
        };
        for candidate in gui_runtime_decision_id_candidates(
            resolved_decision_id.as_deref().unwrap_or(""),
            candidate_category,
            &decision_routes,
            16,
        ) {
            push_capped_unique(&mut candidates, candidate, 24);
        }
        candidates
    } else {
        Vec::new()
    };
    let inference_ready = !inferred.evidence.is_empty();
    let status = if open_plan_ready {
        "open_plan_ready"
    } else if !code_passed {
        "blocked_until_code_passes"
    } else if !launch_plan_ready {
        "blocked_until_launch_plan_ready"
    } else if !window_ready {
        "blocked_until_window_name"
    } else if !country_check_ready {
        "blocked_until_country_context"
    } else if !mount_index_ready {
        "blocked_until_gui_mount_index"
    } else if !decision_route_ready {
        "blocked_until_decision_route"
    } else if !decision_id_check_ready {
        "blocked_until_decision_id"
    } else if !decision_route_index_ready {
        "blocked_until_decision_route_index"
    } else if !open_trigger_ready {
        "blocked_until_open_trigger"
    } else if !strict_code_index_ready {
        "blocked_until_strict_code_index"
    } else {
        "blocked_until_expected_runtime_token"
    };
    let next_command_window = if window_index_ready {
        resolved_window_name
            .as_deref()
            .unwrap_or("<generated_window>")
            .to_string()
    } else {
        gui_runtime_open_plan_preferred_candidate_token("window-name", &candidate_window_names)
            .unwrap_or_else(|| "<generated_window>".to_string())
    };
    let next_command_country = if !strict_code_index || country_index_ready {
        resolved_country_tag
            .as_deref()
            .unwrap_or("<TAG>")
            .to_string()
    } else {
        gui_runtime_open_plan_preferred_candidate_token("country-tag", &candidate_country_tags)
            .unwrap_or_else(|| "<TAG>".to_string())
    };
    let next_command_open_flag = resolved_open_flag
        .as_deref()
        .filter(|value| !gui_intent_identifier_unsafe(value))
        .unwrap_or("<country_flag_or_state>")
        .to_string();
    let next_command_token = runtime_tokens
        .iter()
        .find(|token| *token == &next_command_window)
        .map(String::as_str)
        .unwrap_or(next_command_window.as_str());
    let next_commands = vec![
        format!(
            "hoi4skill gui-runtime-open-plan --mod-root {} --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --country-tag {} --window-name {} --open-flag {} --expect-log-token {} --require-country --require-passed --output .hoi4skill/gui_runtime_open_plan.json",
            mod_root.display(),
            next_command_country,
            next_command_window,
            next_command_open_flag,
            next_command_token,
        ),
        format!(
            "hoi4skill gui-runtime-evidence-contract --mod-root {} --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --runtime-open-plan .hoi4skill/gui_runtime_open_plan.json --require-open-plan --runtime-runner .hoi4skill/gui_runtime_runner.json --runtime-smoke-executor .hoi4skill/gui_runtime_smoke_executor.json --require-runtime-smoke-executor --require-passed --output .hoi4skill/gui_runtime_evidence_contract.json",
            mod_root.display(),
        ),
    ];
    let runtime_candidate_count = candidate_country_tags.len()
        + candidate_open_effects.len()
        + candidate_open_flags.len()
        + candidate_click_targets.len()
        + candidate_window_names.len()
        + candidate_parent_window_tokens.len()
        + candidate_map_windows.len()
        + candidate_decision_categories.len()
        + candidate_decision_ids.len();
    let candidate_selection_allowed = !open_plan_ready && runtime_candidate_count > 0;
    let runtime_repair_actions = gui_runtime_open_plan_repair_actions(
        code_passed,
        launch_plan_ready,
        window_ready,
        window_index_ready,
        parent_window_index_required,
        parent_window_index_ready,
        map_window_index_required,
        map_window_index_ready,
        country_check_ready,
        country_index_ready,
        decision_route_ready,
        decision_id_check_ready,
        decision_route_index_ready,
        open_trigger_ready,
        expected_state_ready,
        strict_code_index,
        open_effect_index_ready,
        click_target_index_ready,
        &candidate_country_tags,
        &candidate_open_effects,
        &candidate_open_flags,
        &candidate_click_targets,
        &candidate_window_names,
        &candidate_parent_window_tokens,
        &candidate_map_windows,
        &candidate_decision_categories,
        &candidate_decision_ids,
    );
    let recommended_runtime_code = gui_runtime_open_plan_recommended_runtime_code(
        mod_root,
        if window_index_ready {
            resolved_window_name.as_deref()
        } else {
            None
        },
        if !strict_code_index || country_index_ready {
            resolved_country_tag.as_deref()
        } else {
            None
        },
        resolved_open_flag.as_deref(),
        if !strict_code_index || open_effect_index_ready {
            resolved_open_effect.as_deref()
        } else {
            None
        },
        if !strict_code_index || click_target_index_ready {
            resolved_click_target.as_deref()
        } else {
            None
        },
        if parent_window_index_ready {
            resolved_parent_window_token.as_deref()
        } else {
            None
        },
        if map_window_index_ready {
            resolved_map_window.as_deref()
        } else {
            None
        },
        if decision_category_index_ready {
            resolved_decision_category.as_deref()
        } else {
            None
        },
        if decision_id_index_ready {
            resolved_decision_id.as_deref()
        } else {
            None
        },
        runtime_tokens.first().map(String::as_str),
        strict_code_index,
        &candidate_country_tags,
        &candidate_open_effects,
        &candidate_open_flags,
        &candidate_click_targets,
        &candidate_window_names,
        &candidate_parent_window_tokens,
        &candidate_map_windows,
        &candidate_decision_categories,
        &candidate_decision_ids,
        open_plan_ready,
    );
    let objective = vec![
        gui_request_acceptance_item_json(
            "code_final_check",
            "Generated GUI code passed final checks before runtime opening is planned.",
            code_passed,
            "apply_report.ok + final_check_ok + strict_validation_ok when apply_report is supplied",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "HOI4 launch preconditions are ready before planning the in-game open path.",
            launch_plan_ready,
            "gui_runtime_launch_plan.launch_plan_ready when supplied",
        ),
        gui_request_acceptance_item_json(
            "country_context",
            "Runtime test names a concrete country tag or intentionally non-country context.",
            country_check_ready,
            "country_tag",
        ),
        gui_request_acceptance_item_json(
            "window_name",
            "Runtime test names the generated GUI window to open.",
            window_ready && window_index_ready,
            "indexed_interface_window_name",
        ),
        gui_request_acceptance_item_json(
            "gui_mount_index",
            "Runtime GUI kind, parent token, map window, and target window resolve against generated GUI/scripted code.",
            mount_index_ready,
            "mount_index_evidence or candidate mount questions",
        ),
        gui_request_acceptance_item_json(
            "open_trigger",
            "Runtime test names how the GUI is opened in game.",
            open_trigger_ready,
            "open_flag or open_effect or click_target",
        ),
        gui_request_acceptance_item_json(
            "open_route_inference",
            "When the user omits runtime path values, CLI uses only unique values inferred from generated GUI/scripted code.",
            inference_ready || open_trigger_ready,
            "inference_evidence",
        ),
        gui_request_acceptance_item_json(
            "decision_route",
            "Decision-attached GUI runtime route names an indexed decision category mount when required.",
            decision_route_ready,
            "decision_category or inferred_decision_category",
        ),
        gui_request_acceptance_item_json(
            "decision_id_route",
            "When required, runtime smoke names the concrete decision id to click or exercise.",
            decision_id_check_ready,
            "decision_id or inferred_decision_id",
        ),
        gui_request_acceptance_item_json(
            "decision_route_index",
            "Decision category and decision id route values resolve against common/decisions when supplied or required.",
            decision_route_index_ready,
            "indexed_decision_category/indexed_decision_id evidence or candidate questions",
        ),
        gui_request_acceptance_item_json(
            "expected_runtime_token",
            "Runtime test names a log/state token that proves the window opened.",
            expected_state_ready,
            "expect_log_token or inferred window_name/open_flag",
        ),
        gui_request_acceptance_item_json(
            "strict_code_index",
            "When strict mode is enabled, runtime country, scripted_effect, and click target resolve against indexed game/mod code.",
            strict_code_index_ready,
            "indexed_evidence or candidate_* questions",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"open_plan_ready\": {},\n  \"require_country\": {},\n  \"require_decision_route\": {},\n  \"require_decision_id\": {},\n  \"strict_code_index\": {},\n  \"mod_root\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"gui_kind\": {},\n  \"country_tag\": {},\n  \"window_name\": {},\n  \"parent_window_token\": {},\n  \"map_window\": {},\n  \"decision_category\": {},\n  \"decision_id\": {},\n  \"decision_scripted_gui\": {},\n  \"open_flag\": {},\n  \"open_effect\": {},\n  \"click_target\": {},\n  \"expected_runtime_tokens\": {},\n  \"inference_evidence\": {},\n  \"indexed_evidence\": {},\n  \"mount_index_evidence\": {},\n  \"decision_route_index_evidence\": {},\n  \"candidate_country_tags\": {},\n  \"candidate_open_effects\": {},\n  \"candidate_open_flags\": {},\n  \"candidate_click_targets\": {},\n  \"candidate_window_names\": {},\n  \"candidate_parent_window_tokens\": {},\n  \"candidate_map_windows\": {},\n  \"candidate_decision_categories\": {},\n  \"candidate_decision_ids\": {},\n  \"runtime_candidate_count\": {},\n  \"candidate_selection_allowed\": {},\n  \"runtime_repair_actions\": {},\n  \"recommended_runtime_code\": {},\n  \"checks\": {{\"code_passed\": {}, \"launch_plan_ready\": {}, \"gui_kind_ready\": {}, \"country_ready\": {}, \"window_ready\": {}, \"window_index_ready\": {}, \"parent_window_token_ready\": {}, \"parent_window_index_ready\": {}, \"map_window_ready\": {}, \"map_window_index_ready\": {}, \"mount_index_ready\": {}, \"decision_category_ready\": {}, \"decision_id_ready\": {}, \"decision_category_index_ready\": {}, \"decision_id_index_ready\": {}, \"decision_route_ready\": {}, \"decision_id_check_ready\": {}, \"decision_route_index_ready\": {}, \"open_trigger_ready\": {}, \"expected_state_ready\": {}, \"country_index_ready\": {}, \"open_effect_index_ready\": {}, \"click_target_index_ready\": {}, \"strict_code_index_ready\": {}}},\n  \"blockers\": {},\n  \"questions\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(open_plan_ready),
        json_bool(open_plan_ready),
        json_bool(country_required),
        json_bool(require_decision_route),
        json_bool(require_decision_id),
        json_bool(strict_code_index),
        json_str(&mod_root.display().to_string()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(resolved_gui_kind.as_deref()),
        json_optional_str(resolved_country_tag.as_deref()),
        json_optional_str(resolved_window_name.as_deref()),
        json_optional_str(resolved_parent_window_token.as_deref()),
        json_optional_str(resolved_map_window.as_deref()),
        json_optional_str(resolved_decision_category.as_deref()),
        json_optional_str(resolved_decision_id.as_deref()),
        json_optional_str(inferred.decision_scripted_gui.as_deref()),
        json_optional_str(resolved_open_flag.as_deref()),
        json_optional_str(resolved_open_effect.as_deref()),
        json_optional_str(resolved_click_target.as_deref()),
        json_array(&runtime_tokens),
        json_array(&inferred.evidence),
        json_array(&indexed_evidence),
        json_array(&mount_index_evidence),
        json_array(&decision_route_index_evidence),
        json_array(&candidate_country_tags),
        json_array(&candidate_open_effects),
        json_array(&candidate_open_flags),
        json_array(&candidate_click_targets),
        json_array(&candidate_window_names),
        json_array(&candidate_parent_window_tokens),
        json_array(&candidate_map_windows),
        json_array(&candidate_decision_categories),
        json_array(&candidate_decision_ids),
        runtime_candidate_count,
        json_bool(candidate_selection_allowed),
        json_array(&runtime_repair_actions),
        json_array(&recommended_runtime_code),
        json_bool(code_passed),
        json_bool(launch_plan_ready),
        json_bool(gui_kind_ready),
        json_bool(country_ready),
        json_bool(window_ready),
        json_bool(window_index_ready),
        json_bool(parent_window_token_ready),
        json_bool(parent_window_index_ready),
        json_bool(map_window_ready),
        json_bool(map_window_index_ready),
        json_bool(mount_index_ready),
        json_bool(decision_category_ready),
        json_bool(decision_id_ready),
        json_bool(decision_category_index_ready),
        json_bool(decision_id_index_ready),
        json_bool(decision_route_ready),
        json_bool(decision_id_check_ready),
        json_bool(decision_route_index_ready),
        json_bool(open_trigger_ready),
        json_bool(expected_state_ready),
        json_bool(country_index_ready),
        json_bool(open_effect_index_ready),
        json_bool(click_target_index_ready),
        json_bool(strict_code_index_ready),
        json_array(&blockers),
        json_array(&questions),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not claim a GUI is playable from launch_plan alone; open_plan must explain the in-game path.".to_string(),
            "Do not invent country tags, open flags, scripted effects, or click targets; unresolved values must stay blocking.".to_string(),
            "If open_plan_ready=false, ask the user for the missing runtime path evidence before collecting acceptance.".to_string(),
        ]),
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_open_plan_repair_actions(
    code_passed: bool,
    launch_plan_ready: bool,
    window_ready: bool,
    window_index_ready: bool,
    parent_window_index_required: bool,
    parent_window_index_ready: bool,
    map_window_index_required: bool,
    map_window_index_ready: bool,
    country_check_ready: bool,
    country_index_ready: bool,
    decision_route_ready: bool,
    decision_id_check_ready: bool,
    decision_route_index_ready: bool,
    open_trigger_ready: bool,
    expected_state_ready: bool,
    strict_code_index: bool,
    open_effect_index_ready: bool,
    click_target_index_ready: bool,
    candidate_country_tags: &[String],
    candidate_open_effects: &[String],
    candidate_open_flags: &[String],
    candidate_click_targets: &[String],
    candidate_window_names: &[String],
    candidate_parent_window_tokens: &[String],
    candidate_map_windows: &[String],
    candidate_decision_categories: &[String],
    candidate_decision_ids: &[String],
) -> Vec<String> {
    let mut actions = Vec::new();
    if !code_passed {
        actions.push("Rerun apply-gui-intent --execute --final-check --require-passed before planning runtime opening; runtime routes cannot repair unverified GUI code.".to_string());
    }
    if !launch_plan_ready {
        actions.push("Run gui-runtime-launch-plan and fix missing hoi4.exe/descriptor/final-check evidence before collecting runtime proof.".to_string());
    }
    if !window_ready || !window_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "window-name",
            candidate_window_names,
            "Ask the user which generated interface window should open.",
        ));
    }
    if parent_window_index_required && !parent_window_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "parent-window-token",
            candidate_parent_window_tokens,
            "Ask the user to choose an indexed parent_window_token from gui_mount_catalog.json.",
        ));
    }
    if map_window_index_required && !map_window_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "map-window",
            candidate_map_windows,
            "Ask the user to choose an indexed map window; do not invent interface window names.",
        ));
    }
    if !country_check_ready || strict_code_index && !country_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "country-tag",
            candidate_country_tags,
            "Ask the user which indexed country tag/save context should be used.",
        ));
    }
    if !decision_route_ready || !decision_route_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "decision-category",
            candidate_decision_categories,
            "Ask the user to choose an indexed decision category with a scripted_gui mount.",
        ));
    }
    if !decision_id_check_ready || !decision_route_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "decision-id",
            candidate_decision_ids,
            "Ask the user which indexed decision id should be clicked or exercised.",
        ));
    }
    if !open_trigger_ready {
        if !candidate_open_effects.is_empty() {
            actions.push(gui_runtime_open_plan_choose_or_ask(
                "open-effect",
                candidate_open_effects,
                "Ask for an indexed scripted_effect that opens the GUI.",
            ));
        } else if !candidate_open_flags.is_empty() {
            actions.push(gui_runtime_open_plan_choose_or_ask(
                "open-flag",
                candidate_open_flags,
                "Ask for the country flag/state token that makes the generated scripted_gui visible.",
            ));
        } else {
            actions.push(gui_runtime_open_plan_choose_or_ask(
                "click-target",
                candidate_click_targets,
                "Ask how the GUI opens in game: open_flag, indexed open_effect, or generated click_target.",
            ));
        }
    }
    if strict_code_index && !open_effect_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "open-effect",
            candidate_open_effects,
            "Choose an indexed scripted_effect from common/scripted_effects or rerun apply-gui-intent so Rust emits the helper.",
        ));
    }
    if strict_code_index && !click_target_index_ready {
        actions.push(gui_runtime_open_plan_choose_or_ask(
            "click-target",
            candidate_click_targets,
            "Choose a generated .gui widget name; do not invent a runtime click target.",
        ));
    }
    if !expected_state_ready {
        actions.push("Provide --expect-log-token or --expect-state-token using the generated window_name/open_flag so runtime evidence can prove the GUI opened.".to_string());
    }
    actions.sort();
    actions.dedup();
    actions
}

pub(super) fn gui_runtime_open_plan_choose_or_ask(
    field: &str,
    candidates: &[String],
    fallback: &str,
) -> String {
    if let Some(candidate) = gui_runtime_open_plan_preferred_candidate_token(field, candidates) {
        format!(
            "Choose --{field} {candidate} from indexed candidates, or ask the user to choose from the full candidate list."
        )
    } else {
        fallback.to_string()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_open_plan_recommended_runtime_code(
    mod_root: &Path,
    resolved_window_name: Option<&str>,
    resolved_country_tag: Option<&str>,
    resolved_open_flag: Option<&str>,
    resolved_open_effect: Option<&str>,
    resolved_click_target: Option<&str>,
    resolved_parent_window_token: Option<&str>,
    resolved_map_window: Option<&str>,
    resolved_decision_category: Option<&str>,
    resolved_decision_id: Option<&str>,
    runtime_token: Option<&str>,
    strict_code_index: bool,
    candidate_country_tags: &[String],
    candidate_open_effects: &[String],
    candidate_open_flags: &[String],
    candidate_click_targets: &[String],
    candidate_window_names: &[String],
    candidate_parent_window_tokens: &[String],
    candidate_map_windows: &[String],
    candidate_decision_categories: &[String],
    candidate_decision_ids: &[String],
    open_plan_ready: bool,
) -> Vec<String> {
    if open_plan_ready {
        return Vec::new();
    }
    let window = gui_runtime_open_plan_resolved_or_candidate(
        resolved_window_name,
        candidate_window_names,
        "<generated_window>",
    );
    let country = gui_runtime_open_plan_resolved_or_candidate(
        resolved_country_tag,
        candidate_country_tags,
        "<TAG>",
    );
    let open_flag = gui_runtime_open_plan_resolved_or_candidate(
        resolved_open_flag,
        candidate_open_flags,
        "<open_flag_or_state_token>",
    );
    let open_effect = gui_runtime_open_plan_resolved_or_candidate(
        resolved_open_effect,
        candidate_open_effects,
        "<indexed_open_effect>",
    );
    let click_target = gui_runtime_open_plan_resolved_or_candidate(
        resolved_click_target,
        candidate_click_targets,
        "<generated_click_target>",
    );
    let token = runtime_token.unwrap_or(&window);
    let mut command = format!(
        "hoi4skill gui-runtime-open-plan --mod-root {} --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --country-tag {country} --window-name {window} --expect-log-token {token}",
        mod_root.display(),
    );
    if resolved_open_effect.is_some() || !candidate_open_effects.is_empty() {
        command.push_str(&format!(" --open-effect {open_effect}"));
    } else if resolved_click_target.is_some() || !candidate_click_targets.is_empty() {
        command.push_str(&format!(" --click-target {click_target}"));
    } else {
        command.push_str(&format!(" --open-flag {open_flag}"));
    }
    if let Some(parent) = resolved_parent_window_token {
        command.push_str(&format!(" --parent-window-token {parent}"));
    } else if let Some(candidate) = candidate_parent_window_tokens.first() {
        command.push_str(&format!(
            " --parent-window-token {}",
            gui_runtime_open_plan_candidate_token(candidate)
        ));
    }
    if let Some(map_window) = resolved_map_window {
        command.push_str(&format!(" --map-window {map_window}"));
    } else if let Some(candidate) =
        gui_runtime_open_plan_preferred_candidate_token("map-window", candidate_map_windows)
    {
        command.push_str(&format!(" --map-window {candidate}"));
    }
    if let Some(category) = resolved_decision_category {
        command.push_str(&format!(" --decision-category {category}"));
    } else if let Some(candidate) = candidate_decision_categories.first() {
        command.push_str(&format!(
            " --decision-category {}",
            gui_runtime_open_plan_candidate_token(candidate)
        ));
    }
    if let Some(decision) = resolved_decision_id {
        command.push_str(&format!(" --decision-id {decision}"));
    } else if let Some(candidate) = candidate_decision_ids.first() {
        command.push_str(&format!(
            " --decision-id {}",
            gui_runtime_open_plan_candidate_token(candidate)
        ));
    }
    if strict_code_index {
        command.push_str(" --strict-code-index --game-root <HOI4 root>");
    }
    command.push_str(" --require-passed --output .hoi4skill/gui_runtime_open_plan.json");

    let mut out = vec![command];
    if resolved_open_effect.is_none() && candidate_open_effects.is_empty() {
        out.push(format!(
            "Candidate only, do not write without user approval: common/scripted_effects/<gui>_runtime_open.txt\n{open_effect} = {{\n\tset_country_flag = {open_flag}\n}}"
        ));
    }
    out
}

pub(super) fn gui_runtime_open_plan_resolved_or_candidate(
    resolved: Option<&str>,
    candidates: &[String],
    placeholder: &str,
) -> String {
    resolved
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            candidates
                .first()
                .map(|candidate| gui_runtime_open_plan_candidate_token(candidate))
        })
        .unwrap_or_else(|| placeholder.to_string())
}

pub(super) fn gui_runtime_open_plan_preferred_candidate_token(
    field: &str,
    candidates: &[String],
) -> Option<String> {
    if field == "map-window" {
        if let Some(candidate) = candidates
            .iter()
            .map(|candidate| gui_runtime_open_plan_candidate_token(candidate))
            .find(|token| token.to_ascii_lowercase().contains("map"))
        {
            return Some(candidate);
        }
    }
    candidates
        .first()
        .map(|candidate| gui_runtime_open_plan_candidate_token(candidate))
}

pub(super) fn gui_runtime_open_plan_candidate_token(candidate: &str) -> String {
    candidate
        .split('@')
        .next()
        .unwrap_or(candidate)
        .split(" -> ")
        .next()
        .unwrap_or(candidate)
        .trim()
        .to_string()
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiRuntimeOpenPlanInference {
    pub(super) country_tag: Option<String>,
    pub(super) window_name: Option<String>,
    pub(super) decision_category: Option<String>,
    pub(super) decision_id: Option<String>,
    pub(super) decision_scripted_gui: Option<String>,
    pub(super) open_flag: Option<String>,
    pub(super) open_effect: Option<String>,
    pub(super) click_target: Option<String>,
    pub(super) candidate_open_flags: Vec<String>,
    pub(super) candidate_click_targets: Vec<String>,
    pub(super) candidate_decision_categories: Vec<String>,
    pub(super) candidate_decision_ids: Vec<String>,
    pub(super) evidence: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiRuntimeDecisionRoute {
    pub(super) category: String,
    pub(super) scripted_gui: Option<String>,
    pub(super) decisions: Vec<String>,
    pub(super) path: String,
    pub(super) line: usize,
}

pub(super) fn gui_runtime_open_plan_infer_values(
    mod_root: &Path,
    apply_text: &str,
    launch_text: &str,
) -> Result<GuiRuntimeOpenPlanInference, String> {
    let mut out = GuiRuntimeOpenPlanInference::default();
    let interface_files = gui_runtime_open_plan_interface_files(mod_root, apply_text)?;
    let scripted_gui_files = gui_runtime_open_plan_changed_or_profile_files(
        mod_root,
        apply_text,
        "common/scripted_guis",
        &["txt"],
    )?;
    let scripted_effect_files = gui_runtime_open_plan_changed_or_profile_files(
        mod_root,
        apply_text,
        "common/scripted_effects",
        &["txt"],
    )?;
    let decision_files = gui_runtime_open_plan_changed_or_profile_files(
        mod_root,
        apply_text,
        "common/decisions",
        &["txt"],
    )?;

    let mut window_candidates = Vec::new();
    if let Some(window) = status_json_string_field(apply_text, "window_name") {
        push_capped_unique(&mut window_candidates, window, 16);
    }
    if let Some(window) = status_json_string_field(launch_text, "window_name") {
        push_capped_unique(&mut window_candidates, window, 16);
    }
    for file in &interface_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for widget in parse_gui_layout_widgets(&text, &relative) {
            if widget.control_type == "containerWindowType" {
                if let Some(name) = widget.name {
                    push_capped_unique(&mut window_candidates, name, 16);
                }
            }
        }
    }
    if let Some(unique) = gui_runtime_unique_candidate(&window_candidates) {
        out.window_name = Some(unique.clone());
        out.evidence.push(format!("inferred_window_name:{unique}"));
    }

    let decision_routes = gui_runtime_parse_decision_routes(mod_root, &decision_files)?;
    let mut scripted_gui_entries = Vec::new();
    for file in &scripted_gui_files {
        scripted_gui_entries.extend(parse_scripted_gui_entries(mod_root, file)?);
    }
    let mounted_routes = decision_routes
        .iter()
        .filter(|route| route.scripted_gui.is_some())
        .collect::<Vec<_>>();
    for route in &mounted_routes {
        let scripted_gui = route.scripted_gui.as_deref().unwrap_or("");
        push_capped_unique(
            &mut out.candidate_decision_categories,
            format!(
                "{} -> {} @ {}:{}",
                route.category, scripted_gui, route.path, route.line
            ),
            24,
        );
    }
    let category_values = mounted_routes
        .iter()
        .map(|route| route.category.clone())
        .collect::<Vec<_>>();
    if let Some(unique_category) = gui_runtime_unique_candidate(&category_values) {
        if let Some(route) = mounted_routes
            .iter()
            .find(|route| route.category == unique_category)
        {
            out.decision_category = Some(unique_category.clone());
            out.evidence
                .push(format!("inferred_decision_category:{unique_category}"));
            if let Some(scripted_gui) = route.scripted_gui.clone() {
                out.decision_scripted_gui = Some(scripted_gui.clone());
                out.evidence
                    .push(format!("inferred_decision_scripted_gui:{scripted_gui}"));
                if let Some(entry) = scripted_gui_entries.iter().find(|entry| {
                    entry.id == scripted_gui
                        && entry.context_type.as_deref() == Some("decision_category")
                }) {
                    if let Some(window) = entry.window_name.as_deref() {
                        out.window_name = Some(window.to_string());
                        out.evidence
                            .push(format!("inferred_decision_window:{window}"));
                    }
                }
            }
            for decision in &route.decisions {
                push_capped_unique(
                    &mut out.candidate_decision_ids,
                    format!("{} @ {}:{}", decision, route.path, route.line),
                    24,
                );
            }
            if let Some(unique_decision) = gui_runtime_unique_candidate(&route.decisions) {
                out.decision_id = Some(unique_decision.clone());
                out.evidence
                    .push(format!("inferred_decision_id:{unique_decision}"));
            }
        }
    }

    let mut country_candidates = Vec::new();
    for file in &scripted_gui_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for tag in gui_runtime_extract_country_tags(&text) {
            push_capped_unique(&mut country_candidates, format!("{tag}@{relative}"), 16);
        }
    }
    let country_values = country_candidates
        .iter()
        .filter_map(|item| item.split('@').next().map(str::to_string))
        .collect::<Vec<_>>();
    if let Some(unique) = gui_runtime_unique_candidate(&country_values) {
        out.country_tag = Some(unique.clone());
        out.evidence.push(format!("inferred_country_tag:{unique}"));
    }

    let mut open_flag_candidates = Vec::new();
    for file in scripted_effect_files
        .iter()
        .chain(scripted_gui_files.iter())
        .chain(decision_files.iter())
    {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for flag in gui_runtime_extract_set_country_flags(&text) {
            push_capped_unique(&mut open_flag_candidates, format!("{flag}@{relative}"), 24);
        }
    }
    out.candidate_open_flags = open_flag_candidates.clone();
    let open_flag_values = open_flag_candidates
        .iter()
        .filter_map(|item| item.split('@').next().map(str::to_string))
        .collect::<Vec<_>>();
    if let Some(unique) = gui_runtime_unique_candidate(&open_flag_values) {
        out.open_flag = Some(unique.clone());
        out.evidence.push(format!("inferred_open_flag:{unique}"));
    }

    let mut effect_candidates = Vec::new();
    for file in &scripted_effect_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for (effect, line) in gui_runtime_extract_named_blocks(&text) {
            let lower = effect.to_ascii_lowercase();
            let window_hit = out
                .window_name
                .as_deref()
                .map(|window| lower.contains(&window.to_ascii_lowercase().replace("_window", "")))
                .unwrap_or(false);
            if lower.contains("open") || lower.contains("gui") || window_hit {
                push_capped_unique(
                    &mut effect_candidates,
                    format!("{effect}@{relative}:{line}"),
                    16,
                );
            }
        }
    }
    let effect_values = effect_candidates
        .iter()
        .filter_map(|item| item.split('@').next().map(str::to_string))
        .collect::<Vec<_>>();
    if let Some(unique) = gui_runtime_unique_candidate(&effect_values) {
        out.open_effect = Some(unique.clone());
        out.evidence.push(format!("inferred_open_effect:{unique}"));
    }

    let mut click_candidates = Vec::new();
    for file in &interface_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for widget in parse_gui_layout_widgets(&text, &relative) {
            if widget.control_type == "containerWindowType" {
                continue;
            }
            let Some(name) = widget.name.as_deref() else {
                continue;
            };
            if gui_layout_widget_has_click_point(&widget) {
                push_capped_unique(
                    &mut click_candidates,
                    format!("{name}@{relative}:{}", widget.line),
                    24,
                );
            }
        }
    }
    out.candidate_click_targets = click_candidates
        .iter()
        .map(|candidate| candidate.replace('@', " @ "))
        .collect();
    let click_values = click_candidates
        .iter()
        .filter_map(|item| item.split('@').next().map(str::to_string))
        .collect::<Vec<_>>();
    if let Some(unique) = gui_runtime_unique_candidate(&click_values) {
        out.click_target = Some(unique.clone());
        out.evidence.push(format!("inferred_click_target:{unique}"));
    }
    out.evidence.sort();
    out.evidence.dedup();
    Ok(out)
}

pub(super) fn gui_runtime_open_plan_changed_or_profile_files(
    mod_root: &Path,
    apply_text: &str,
    relative_dir: &str,
    extensions: &[&str],
) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for changed in parse_json_string_array_field(apply_text, "changed_files") {
        let normalized = changed.replace('\\', "/");
        if !normalized.starts_with(relative_dir) {
            continue;
        }
        let extension_ok = extensions
            .iter()
            .any(|ext| normalized.ends_with(&format!(".{ext}")));
        if !extension_ok {
            continue;
        }
        let path = if Path::new(&changed).is_absolute() {
            PathBuf::from(&changed)
        } else {
            mod_root.join(slash_path_to_native(&changed))
        };
        if path.is_file() {
            files.push(path);
        }
    }
    if files.is_empty() {
        files.extend(
            collect_profile_files_relative(
                mod_root,
                &mod_root.join(slash_path_to_native(relative_dir)),
                extensions,
                5000,
            )?
            .into_iter()
            .map(|relative| mod_root.join(slash_path_to_native(&relative))),
        );
    }
    Ok(dedupe_paths(files))
}

pub(super) fn gui_runtime_parse_decision_routes(
    mod_root: &Path,
    decision_files: &[PathBuf],
) -> Result<Vec<GuiRuntimeDecisionRoute>, String> {
    let mut routes = Vec::new();
    for file in decision_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        let mut current: Option<GuiRuntimeDecisionRoute> = None;
        let mut depth = 0i32;
        for (idx, raw_line) in text.lines().enumerate() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if current.is_none() {
                if let Some(category) = block_header_name(line) {
                    current = Some(GuiRuntimeDecisionRoute {
                        category,
                        scripted_gui: None,
                        decisions: Vec::new(),
                        path: relative.clone(),
                        line: idx + 1,
                    });
                    if let Some(route) = current.as_mut() {
                        if let Some(scripted_gui) = large_mod_assignment_value(line, "scripted_gui")
                        {
                            route.scripted_gui = Some(scripted_gui);
                        }
                    }
                    depth = brace_delta(line);
                }
                continue;
            }

            let before_depth = depth;
            if let Some(route) = current.as_mut() {
                if let Some(scripted_gui) = large_mod_assignment_value(line, "scripted_gui") {
                    route.scripted_gui = Some(scripted_gui);
                }
                if before_depth == 1 {
                    if let Some(decision) = block_header_name(line) {
                        if gui_runtime_decision_block_name_looks_like_decision(&decision) {
                            push_capped_unique(&mut route.decisions, decision, 64);
                        }
                    }
                }
            }
            depth += brace_delta(line);
            if depth <= 0 {
                if let Some(route) = current.take() {
                    routes.push(route);
                }
                depth = 0;
            }
        }
        if let Some(route) = current.take() {
            routes.push(route);
        }
    }
    Ok(routes)
}

pub(super) fn gui_runtime_decision_block_name_looks_like_decision(name: &str) -> bool {
    !matches!(
        name,
        "visible"
            | "available"
            | "allowed"
            | "target_trigger"
            | "complete_effect"
            | "remove_effect"
            | "cancel_effect"
            | "timeout_effect"
            | "ai_will_do"
            | "days_remove"
            | "modifier"
            | "custom_cost_trigger"
            | "highlight_states"
            | "show_effect_tooltip"
    )
}

pub(super) fn gui_runtime_decision_category_evidence(
    routes: &[GuiRuntimeDecisionRoute],
    category: &str,
) -> Vec<String> {
    let mut evidence = Vec::new();
    for route in routes {
        if route.category == category {
            push_capped_unique(
                &mut evidence,
                format!(
                    "indexed_decision_category:{}:{}:{}",
                    route.category, route.path, route.line
                ),
                24,
            );
        }
    }
    evidence
}

pub(super) fn gui_runtime_decision_id_evidence(
    routes: &[GuiRuntimeDecisionRoute],
    category: Option<&str>,
    decision: &str,
) -> Vec<String> {
    let mut evidence = Vec::new();
    for route in routes {
        if category.is_some_and(|expected| expected != route.category) {
            continue;
        }
        if route
            .decisions
            .iter()
            .any(|candidate| candidate == decision)
        {
            push_capped_unique(
                &mut evidence,
                format!(
                    "indexed_decision_id:{}:{}:{}:{}",
                    decision, route.category, route.path, route.line
                ),
                24,
            );
        }
    }
    evidence
}

pub(super) fn gui_runtime_decision_category_candidates(
    query: &str,
    routes: &[GuiRuntimeDecisionRoute],
    limit: usize,
) -> Vec<String> {
    let values = routes
        .iter()
        .map(|route| route.category.as_str())
        .collect::<Vec<_>>();
    let nearest = gui_runtime_open_plan_index_candidates(query, values.iter().copied(), limit);
    let mut candidates = Vec::new();
    for category in nearest {
        if let Some(route) = routes.iter().find(|route| route.category == category) {
            push_capped_unique(
                &mut candidates,
                format!("{} @ {}:{}", route.category, route.path, route.line),
                limit,
            );
        }
    }
    candidates
}

pub(super) fn gui_runtime_decision_id_candidates(
    query: &str,
    category: Option<&str>,
    routes: &[GuiRuntimeDecisionRoute],
    limit: usize,
) -> Vec<String> {
    let mut all = Vec::new();
    for route in routes {
        if category.is_some_and(|expected| expected != route.category) {
            continue;
        }
        for decision in &route.decisions {
            push_capped_unique(
                &mut all,
                format!("{decision} @ {}:{}", route.path, route.line),
                limit * 2,
            );
        }
    }
    let values = all
        .iter()
        .filter_map(|item| item.split('@').next().map(str::trim))
        .collect::<Vec<_>>();
    let nearest = gui_runtime_open_plan_index_candidates(query, values.iter().copied(), limit);
    let mut candidates = Vec::new();
    for decision in nearest {
        if let Some(item) = all.iter().find(|item| {
            item.split('@')
                .next()
                .is_some_and(|value| value.trim() == decision)
        }) {
            push_capped_unique(&mut candidates, item.clone(), limit);
        }
    }
    candidates
}

pub(super) fn gui_runtime_unique_candidate(values: &[String]) -> Option<String> {
    let mut unique = values
        .iter()
        .filter_map(|value| {
            let value = value.trim();
            if value.is_empty() || gui_intent_identifier_unsafe(value) {
                None
            } else {
                Some(value.to_string())
            }
        })
        .collect::<Vec<_>>();
    unique.sort();
    unique.dedup();
    if unique.len() == 1 {
        unique.into_iter().next()
    } else {
        None
    }
}

pub(super) fn gui_runtime_extract_country_tags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') {
            continue;
        }
        for key in ["tag", "country"] {
            let marker = format!("{key} = ");
            if let Some((_, value)) = trimmed.split_once(&marker) {
                let token = value
                    .split(|ch: char| ch.is_whitespace() || ch == '#' || ch == '}')
                    .next()
                    .unwrap_or("")
                    .trim_matches('"');
                if gui_request_token_looks_country_tag(token) {
                    push_capped_unique(&mut out, token.to_string(), 24);
                }
            }
        }
    }
    out
}

pub(super) fn gui_runtime_extract_set_country_flags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || !trimmed.contains("set_country_flag") {
            continue;
        }
        for token in assignment_values(trimmed, "set_country_flag") {
            if !token.is_empty() && !gui_intent_identifier_unsafe(&token) {
                push_capped_unique(&mut out, token, 24);
            }
        }
    }
    out
}

pub(super) fn gui_runtime_extract_named_blocks(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || !trimmed.contains('=') || !trimmed.contains('{') {
            continue;
        }
        let Some((name, _)) = trimmed.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if !name.is_empty() && !gui_intent_identifier_unsafe(name) {
            out.push((name.to_string(), idx + 1));
        }
    }
    out
}

pub(super) fn gui_runtime_open_plan_click_target_evidence(
    mod_root: &Path,
    apply_text: &str,
    target: &str,
) -> Result<Vec<String>, String> {
    let mut evidence = Vec::new();
    for file in gui_runtime_open_plan_interface_files(mod_root, apply_text)? {
        let text = read_utf8_lossy(&file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, &file);
        for widget in parse_gui_layout_widgets(&text, &relative) {
            if widget.name.as_deref() == Some(target) {
                push_capped_unique(
                    &mut evidence,
                    format!("indexed_gui_widget:{target}:{relative}:{}", widget.line),
                    24,
                );
            }
        }
    }
    Ok(evidence)
}

pub(super) fn gui_runtime_interface_window_evidence(
    mod_root: &Path,
    interface_files: &[PathBuf],
) -> Result<Vec<(String, String, usize)>, String> {
    let mut windows = Vec::new();
    for file in interface_files {
        let text = read_utf8_lossy(file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, file);
        for widget in parse_gui_layout_widgets(&text, &relative) {
            if widget.control_type != "containerWindowType" {
                continue;
            }
            if let Some(name) = widget.name {
                if windows.len() < 5000
                    && !windows.iter().any(|(existing, path, line)| {
                        existing == &name && path == &relative && *line == widget.line
                    })
                {
                    windows.push((name, relative.clone(), widget.line));
                }
            }
        }
    }
    Ok(windows)
}

pub(super) fn gui_runtime_window_name_evidence(
    windows: &[(String, String, usize)],
    window: &str,
) -> Vec<String> {
    let mut evidence = Vec::new();
    for (name, path, line) in windows {
        if name == window {
            push_capped_unique(
                &mut evidence,
                format!("indexed_gui_window:{name}:{path}:{line}"),
                24,
            );
        }
    }
    evidence
}

pub(super) fn gui_runtime_window_candidates(
    query: &str,
    windows: &[(String, String, usize)],
    limit: usize,
) -> Vec<String> {
    let values = windows
        .iter()
        .map(|(name, _, _)| name.as_str())
        .collect::<Vec<_>>();
    let nearest = gui_runtime_open_plan_index_candidates(query, values.iter().copied(), limit);
    let mut candidates = Vec::new();
    for window in nearest {
        if let Some((name, path, line)) = windows.iter().find(|(name, _, _)| name == &window) {
            push_capped_unique(&mut candidates, format!("{name} @ {path}:{line}"), limit);
        }
    }
    candidates
}

pub(super) fn gui_runtime_parent_window_token_evidence(
    entries: &[ScriptedGuiEntry],
    parent: &str,
) -> Vec<String> {
    let mut evidence = Vec::new();
    for entry in entries {
        if entry.parent_window_token.as_deref() == Some(parent) {
            push_capped_unique(
                &mut evidence,
                format!(
                    "indexed_parent_window_token:{}:{}:{}:{}",
                    parent, entry.id, entry.path, entry.line
                ),
                24,
            );
        }
    }
    evidence
}

pub(super) fn gui_runtime_parent_window_token_candidates(
    query: &str,
    entries: &[ScriptedGuiEntry],
    limit: usize,
) -> Vec<String> {
    let mut all = Vec::new();
    for entry in entries {
        if let Some(parent) = entry.parent_window_token.as_deref() {
            push_capped_unique(
                &mut all,
                format!("{parent} @ {}:{} ({})", entry.path, entry.line, entry.id),
                limit * 2,
            );
        }
    }
    let values = all
        .iter()
        .filter_map(|item| item.split('@').next().map(str::trim))
        .collect::<Vec<_>>();
    let nearest = gui_runtime_open_plan_index_candidates(query, values.iter().copied(), limit);
    let mut candidates = Vec::new();
    for parent in nearest {
        if let Some(item) = all.iter().find(|item| {
            item.split('@')
                .next()
                .is_some_and(|value| value.trim() == parent)
        }) {
            push_capped_unique(&mut candidates, item.clone(), limit);
        }
    }
    candidates
}

pub(super) fn gui_runtime_open_plan_index_candidates<'a>(
    query: &str,
    values: impl Iterator<Item = &'a str>,
    limit: usize,
) -> Vec<String> {
    let all = values.map(str::to_string).collect::<Vec<_>>();
    let nearest = nearest_string_candidates(query, all.iter().map(String::as_str), limit);
    if nearest.is_empty() {
        all.into_iter().take(limit).collect()
    } else {
        nearest
    }
}

pub(super) fn gui_runtime_open_plan_widget_candidates(
    mod_root: &Path,
    apply_text: &str,
    limit: usize,
) -> Result<Vec<String>, String> {
    let mut candidates = Vec::new();
    for file in gui_runtime_open_plan_interface_files(mod_root, apply_text)? {
        let text = read_utf8_lossy(&file)?;
        let relative = gui_runtime_open_plan_relative_path(mod_root, &file);
        for widget in parse_gui_layout_widgets(&text, &relative) {
            if let Some(name) = widget.name {
                push_capped_unique(
                    &mut candidates,
                    format!("{name} @ {relative}:{}", widget.line),
                    limit,
                );
            }
        }
    }
    Ok(candidates)
}

pub(super) fn gui_runtime_open_plan_interface_files(
    mod_root: &Path,
    apply_text: &str,
) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for changed in parse_json_string_array_field(apply_text, "changed_files") {
        let normalized = changed.replace('\\', "/");
        if !normalized.starts_with("interface/") || !normalized.ends_with(".gui") {
            continue;
        }
        let path = if Path::new(&changed).is_absolute() {
            PathBuf::from(&changed)
        } else {
            mod_root.join(slash_path_to_native(&changed))
        };
        if path.is_file() {
            files.push(path);
        }
    }
    if files.is_empty() {
        files.extend(
            collect_profile_files_relative(mod_root, &mod_root.join("interface"), &["gui"], 5000)?
                .into_iter()
                .map(|relative| mod_root.join(slash_path_to_native(&relative))),
        );
    }
    Ok(dedupe_paths(files))
}

pub(super) fn gui_runtime_open_plan_relative_path(mod_root: &Path, path: &Path) -> String {
    path.strip_prefix(mod_root)
        .ok()
        .map(slash_path)
        .unwrap_or_else(|| path.display().to_string())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_runner_report_json(
    mod_root: &Path,
    game_root: &Path,
    runtime_session_plan: Option<&Path>,
    apply_report: Option<&Path>,
    runtime_launch_plan: Option<&Path>,
    error_log: &Path,
    baseline_output: &Path,
    screenshot_output: Option<&Path>,
    window_name: Option<&str>,
    extra_args: &[String],
    require_session_plan: bool,
    execute: bool,
) -> Result<String, String> {
    let session_text = read_optional_existing_report(runtime_session_plan)?;
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let launch_plan_text = if let Some(path) = runtime_launch_plan.filter(|path| path.is_file()) {
        read_utf8_lossy(path)?
    } else {
        gui_runtime_launch_plan_json(mod_root, game_root, apply_report, window_name)
    };
    let launch_plan_ready = status_json_string_field(&launch_plan_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_launch_plan.v1")
        && status_json_top_level_bool_field_has_value(&launch_plan_text, "launch_plan_ready", true);
    let hoi4_exe = status_json_string_field(&launch_plan_text, "hoi4_exe")
        .map(PathBuf::from)
        .unwrap_or_else(|| game_root.join("hoi4.exe"));
    let descriptor = status_json_string_field(&launch_plan_text, "descriptor")
        .map(PathBuf::from)
        .unwrap_or_else(|| mod_root.join("descriptor.mod"));
    let resolved_window_name = window_name
        .map(str::to_string)
        .or_else(|| {
            status_json_string_field(&launch_plan_text, "window_name")
                .filter(|value| !value.trim().is_empty())
        })
        .or_else(|| {
            status_json_string_field(&session_text, "window_name")
                .filter(|value| !value.trim().is_empty())
        });
    let mut command_args = vec![format!("-mod={}", descriptor.display())];
    command_args.extend(extra_args.iter().cloned());
    let launch_command = format!(
        "\"{}\" {}",
        hoi4_exe.display(),
        command_args
            .iter()
            .map(|arg| {
                if arg.contains(' ') {
                    format!("\"{arg}\"")
                } else {
                    arg.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    );
    let mut baseline_status = "not_copied_dry_run".to_string();
    let mut baseline_copied = false;
    if execute {
        if error_log.is_file() {
            if let Some(parent) = baseline_output.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::copy(error_log, baseline_output).map_err(|e| {
                format!(
                    "copy {} to {}: {e}",
                    error_log.display(),
                    baseline_output.display()
                )
            })?;
            baseline_status = "copied".to_string();
            baseline_copied = true;
        } else {
            baseline_status = "source_missing".to_string();
        }
    }
    let mut process_started = false;
    let mut process_id = None;
    let mut launch_error = None;
    if execute && launch_plan_ready {
        match Command::new(&hoi4_exe).args(&command_args).spawn() {
            Ok(child) => {
                process_id = Some(child.id());
                process_started = true;
            }
            Err(error) => {
                launch_error = Some(error.to_string());
            }
        }
    }
    let runner_ready = session_plan_ready && launch_plan_ready && (!execute || process_started);
    let status = if runner_ready && execute {
        "launched"
    } else if runner_ready {
        "ready_dry_run"
    } else if !session_plan_ready {
        "blocked_until_session_plan_ready"
    } else if !launch_plan_ready {
        "blocked_until_launch_plan_ready"
    } else {
        "launch_failed"
    };
    let next_commands = vec![
        format!(
            "hoi4skill gui-error-regression --mod-root {} --input {} --baseline {} --require-passed --output .hoi4skill/gui_error_regression.json",
            mod_root.display(),
            error_log.display(),
            baseline_output.display(),
        ),
        format!(
            "hoi4skill gui-visual-smoke --mod-root {} --game-root {} --apply-report {} --window-name {} --window-opened --screenshot {} --resolution 1920x1080 --ui-scale 1.0 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
            mod_root.display(),
            game_root.display(),
            apply_report
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
            resolved_window_name
                .as_deref()
                .unwrap_or("<generated window>"),
            screenshot_output
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<screenshot.png>".to_string()),
        ),
        format!(
            "hoi4skill gui-game-smoke-report --mod-root {} --apply-report {} --runtime-launch-plan {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-launched --mod-enabled --window-opened --screenshot {} --text-fit-ok --click-evidence <button/log evidence> --require-launch-plan --require-passed --output .hoi4skill/gui_game_smoke.json",
            mod_root.display(),
            apply_report
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| ".hoi4skill/gui_runtime_launch_plan.json".to_string()),
            screenshot_output
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<screenshot.png>".to_string()),
        ),
    ];
    let objective = [
        gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, runner consumes a ready runtime session plan before launch.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "Runtime launch plan is ready before the runner starts HOI4.",
            launch_plan_ready,
            "gui_runtime_launch_plan.launch_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "baseline_error_log",
            "When executing, the pre-run error.log baseline is captured if it exists.",
            !execute || baseline_copied || !error_log.is_file(),
            "baseline_output",
        ),
        gui_request_acceptance_item_json(
            "process_start",
            "When executing, HOI4 process start is reported with pid or launch_error.",
            !execute || process_started,
            "process_started + process_id",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"runner_ready\": {},\n  \"require_session_plan\": {},\n  \"session_plan_ready\": {},\n  \"executed\": {},\n  \"process_started\": {},\n  \"process_id\": {},\n  \"launch_error\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"runtime_session_plan\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"launch_plan_ready\": {},\n  \"hoi4_exe\": {},\n  \"descriptor\": {},\n  \"window_name\": {},\n  \"launch_command\": {},\n  \"launch_args\": {},\n  \"error_log\": {},\n  \"baseline_output\": {},\n  \"baseline_status\": {},\n  \"screenshot_output\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(runner_ready),
        json_bool(runner_ready),
        json_bool(require_session_plan),
        json_bool(session_plan_ready),
        json_bool(execute),
        json_bool(process_started),
        process_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(launch_error.as_deref()),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(launch_plan_ready),
        json_str(&hoi4_exe.display().to_string()),
        json_str(&descriptor.display().to_string()),
        json_optional_str(resolved_window_name.as_deref()),
        json_str(&launch_command),
        json_array(&command_args),
        json_str(&error_log.display().to_string()),
        json_str(&baseline_output.display().to_string()),
        json_str(&baseline_status),
        json_optional_str(screenshot_output.map(|path| path.display().to_string()).as_deref()),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "The runner report is launch evidence only; it is not visual or game-smoke acceptance.".to_string(),
            "Do not claim playable GUI until gui-game-smoke-report and gui-playability-gate pass.".to_string(),
            "Use --execute only when the user intentionally wants HOI4 to start.".to_string(),
        ]),
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_smoke_executor_report_json(
    mod_root: &Path,
    game_root: &Path,
    output_dir: &Path,
    apply_report: &Path,
    runtime_launch_plan: &Path,
    runtime_open_plan: Option<&Path>,
    runtime_session_plan: Option<&Path>,
    error_log: &Path,
    baseline_output: &Path,
    screenshot_output: &Path,
    before_screenshot_output: &Path,
    after_screenshot_output: &Path,
    window_name: Option<&str>,
    target_widget: Option<&str>,
    runner_report: &Path,
    runner_error: Option<&str>,
    window_probe_report: &Path,
    window_error: Option<&str>,
    window_attempts: usize,
    wait_window: bool,
    wait_timeout_ms: u64,
    log_probe_report: &Path,
    log_error: Option<&str>,
    screenshot_report: &Path,
    screenshot_error: Option<&str>,
    layout_probe_report: &Path,
    layout_error: Option<&str>,
    click_plan_report: &Path,
    click_plan_error: Option<&str>,
    click_probe_report: &Path,
    click_probe_error: Option<&str>,
    state_probe_report: &Path,
    state_probe_error: Option<&str>,
    evidence_bundle_report: &Path,
    evidence_bundle_error: Option<&str>,
    execute: bool,
    capture: bool,
    require_open_plan: bool,
    require_executed: bool,
    require_window: bool,
    require_log_window: bool,
    require_screenshot: bool,
    click_chain_requested: bool,
    require_click_chain: bool,
    require_evidence_consistency: bool,
    require_screenshot_delta: bool,
) -> String {
    let runner_text = read_optional_existing_report(Some(runner_report)).unwrap_or_default();
    let window_text = read_optional_existing_report(Some(window_probe_report)).unwrap_or_default();
    let log_text = read_optional_existing_report(Some(log_probe_report)).unwrap_or_default();
    let screenshot_text =
        read_optional_existing_report(Some(screenshot_report)).unwrap_or_default();
    let layout_text = read_optional_existing_report(Some(layout_probe_report)).unwrap_or_default();
    let click_plan_text =
        read_optional_existing_report(Some(click_plan_report)).unwrap_or_default();
    let click_probe_text =
        read_optional_existing_report(Some(click_probe_report)).unwrap_or_default();
    let state_probe_text =
        read_optional_existing_report(Some(state_probe_report)).unwrap_or_default();
    let evidence_bundle_text =
        read_optional_existing_report(Some(evidence_bundle_report)).unwrap_or_default();
    let open_plan_text = read_optional_existing_report(runtime_open_plan).unwrap_or_default();
    let session_text = read_optional_existing_report(runtime_session_plan).unwrap_or_default();
    let open_plan_ready = !require_open_plan
        || status_json_string_field(&open_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_top_level_bool_field_has_value(&open_plan_text, "open_plan_ready", true);
    let open_plan_mount_index_ready = !require_open_plan
        || status_json_string_field(&open_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_bool_field_has_value(&open_plan_text, "mount_index_ready", true);
    let runner_ready = runner_error.is_none()
        && status_json_string_field(&runner_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_runner.v1")
        && status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true);
    let runner_executed =
        status_json_top_level_bool_field_has_value(&runner_text, "executed", true);
    let process_started =
        status_json_top_level_bool_field_has_value(&runner_text, "process_started", true);
    let execution_ready = !require_executed || runner_executed && process_started;
    let window_probe_ready = window_error.is_none()
        && status_json_string_field(&window_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_window_probe.v1")
        && status_json_top_level_bool_field_has_value(&window_text, "window_probe_ready", true);
    let log_probe_ready = log_error.is_none()
        && status_json_string_field(&log_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_log_probe.v1")
        && status_json_top_level_bool_field_has_value(&log_text, "log_probe_ready", true);
    let screenshot_ready = screenshot_error.is_none()
        && status_json_string_field(&screenshot_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_screenshot.v1")
        && status_json_top_level_bool_field_has_value(&screenshot_text, "screenshot_ready", true);
    let before_screenshot_hash = gui_file_hash_hex(before_screenshot_output);
    let after_screenshot_hash = gui_file_hash_hex(after_screenshot_output);
    let screenshot_pair_ready = before_screenshot_hash.is_some() && after_screenshot_hash.is_some();
    let screenshot_changed =
        screenshot_pair_ready && before_screenshot_hash != after_screenshot_hash;
    let screenshot_delta_ready = !require_screenshot_delta || screenshot_changed;
    let layout_probe_ready = !click_chain_requested
        || layout_error.is_none()
            && status_json_string_field(&layout_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_layout_probe.v1")
            && status_json_top_level_bool_field_has_value(&layout_text, "layout_probe_ready", true);
    let click_plan_ready = !click_chain_requested
        || click_plan_error.is_none()
            && status_json_string_field(&click_plan_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_click_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &click_plan_text,
                "click_plan_ready",
                true,
            );
    let click_probe_ready = !click_chain_requested
        || click_probe_error.is_none()
            && status_json_string_field(&click_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_click_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &click_probe_text,
                "click_probe_ready",
                true,
            );
    let state_probe_ready = !click_chain_requested
        || state_probe_error.is_none()
            && status_json_string_field(&state_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_state_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &state_probe_text,
                "state_probe_ready",
                true,
            );
    let evidence_bundle_ready = !click_chain_requested
        || evidence_bundle_error.is_none()
            && status_json_string_field(&evidence_bundle_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_evidence_bundle.v1")
            && status_json_top_level_bool_field_has_value(
                &evidence_bundle_text,
                "bundle_ready",
                true,
            );
    let expected_window_name = window_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| top_level_json_string_field(&open_plan_text, "window_name"))
        .or_else(|| top_level_json_string_field(&session_text, "window_name"))
        .or_else(|| top_level_json_string_field(&runner_text, "window_name"));
    let report_window_matches = |text: &str, field: &str, expected: &str| {
        top_level_json_string_field(text, field)
            .map(|value| {
                let value = value.trim().to_ascii_lowercase();
                let expected = expected.trim().to_ascii_lowercase();
                !value.is_empty()
                    && !expected.is_empty()
                    && (value == expected || value.contains(&expected))
            })
            .unwrap_or(true)
    };
    let session_window_consistent = expected_window_name
        .as_deref()
        .map(|expected| report_window_matches(&session_text, "window_name", expected))
        .unwrap_or(true);
    let open_plan_window_consistent = !require_open_plan
        || expected_window_name
            .as_deref()
            .map(|expected| report_window_matches(&open_plan_text, "window_name", expected))
            .unwrap_or(false);
    let runner_window_consistent = expected_window_name
        .as_deref()
        .map(|expected| report_window_matches(&runner_text, "window_name", expected))
        .unwrap_or(true);
    let window_probe_consistent = !require_window
        || expected_window_name
            .as_deref()
            .map(|expected| {
                report_window_matches(&window_text, "window_name", expected)
                    && report_window_matches(&window_text, "matched_window_title", expected)
            })
            .unwrap_or(false);
    let log_window_consistent = !require_log_window
        || expected_window_name
            .as_deref()
            .map(|expected| report_window_matches(&log_text, "window_name", expected))
            .unwrap_or(false);
    let window_consistency_ready = session_window_consistent
        && open_plan_window_consistent
        && runner_window_consistent
        && window_probe_consistent
        && log_window_consistent;
    let expected_target_widget = target_widget
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| top_level_json_string_field(&open_plan_text, "click_target"))
        .or_else(|| top_level_json_string_field(&session_text, "click_target"));
    let report_target_matches = |text: &str, field: &str, expected: &str| {
        top_level_json_string_field(text, field)
            .map(|value| value.trim() == expected.trim())
            .unwrap_or(true)
    };
    let session_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&session_text, "click_target", expected))
            .unwrap_or(true);
    let open_plan_target_consistent = !require_open_plan
        || !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&open_plan_text, "click_target", expected))
            .unwrap_or(false);
    let layout_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| {
                report_target_matches(&layout_text, "target_widget", expected)
                    && report_target_matches(&layout_text, "expected_widget", expected)
            })
            .unwrap_or(true);
    let click_plan_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&click_plan_text, "target_widget", expected))
            .unwrap_or(true);
    let click_probe_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&click_probe_text, "target_widget", expected))
            .unwrap_or(true);
    let state_probe_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&state_probe_text, "target_widget", expected))
            .unwrap_or(true);
    let bundle_target_consistent = !click_chain_requested
        || expected_target_widget
            .as_deref()
            .map(|expected| report_target_matches(&evidence_bundle_text, "target_widget", expected))
            .unwrap_or(true);
    let target_consistency_ready = session_target_consistent
        && open_plan_target_consistent
        && layout_target_consistent
        && click_plan_target_consistent
        && click_probe_target_consistent
        && state_probe_target_consistent
        && bundle_target_consistent;
    let evidence_consistency_ready =
        !require_evidence_consistency || window_consistency_ready && target_consistency_ready;
    let click_chain_ready = !click_chain_requested
        || layout_probe_ready
            && click_plan_ready
            && click_probe_ready
            && state_probe_ready
            && evidence_bundle_ready;
    let capture_ready = !capture
        || status_json_top_level_bool_field_has_value(&screenshot_text, "capture_requested", true)
            && status_json_string_field(&screenshot_text, "capture_error").is_none();
    let required_window_ready = !require_window || window_probe_ready;
    let required_log_ready = !require_log_window || log_probe_ready;
    let required_screenshot_ready = !require_screenshot || screenshot_ready;
    let executor_ready = runner_ready
        && open_plan_ready
        && open_plan_mount_index_ready
        && execution_ready
        && required_window_ready
        && required_log_ready
        && required_screenshot_ready
        && screenshot_delta_ready
        && capture_ready
        && evidence_consistency_ready;
    let executor_ready = executor_ready && (!require_click_chain || click_chain_ready);
    let status = if executor_ready && execute {
        "runtime_smoke_executed"
    } else if executor_ready {
        "runtime_smoke_evidence_ready"
    } else if !runner_ready {
        "blocked_runner"
    } else if !open_plan_ready {
        "blocked_open_plan"
    } else if !open_plan_mount_index_ready {
        "blocked_open_plan_mount_index"
    } else if !execution_ready {
        "blocked_execution_required"
    } else if !required_window_ready {
        "blocked_window_probe"
    } else if !required_log_ready {
        "blocked_log_probe"
    } else if !required_screenshot_ready {
        "blocked_screenshot"
    } else if !screenshot_delta_ready {
        "blocked_screenshot_delta"
    } else if !evidence_consistency_ready {
        "blocked_evidence_consistency"
    } else if require_click_chain && !click_chain_ready {
        "blocked_click_chain"
    } else {
        "blocked_capture"
    };
    let mut blockers = Vec::new();
    if !runner_ready {
        blockers.push("gui_runtime_runner.runner_ready=true".to_string());
    }
    if !open_plan_ready {
        blockers.push("gui_runtime_open_plan.open_plan_ready=true".to_string());
    }
    if !open_plan_mount_index_ready {
        blockers.push("gui_runtime_open_plan.mount_index_ready=true".to_string());
    }
    if !execution_ready {
        blockers.push("gui_runtime_runner.executed_and_process_started_required".to_string());
    }
    if !required_window_ready {
        blockers.push("gui_runtime_window_probe.window_probe_ready=true".to_string());
    }
    if !required_log_ready {
        blockers.push("gui_runtime_log_probe.log_probe_ready=true".to_string());
    }
    if !required_screenshot_ready {
        blockers.push("gui_runtime_screenshot.screenshot_ready=true".to_string());
    }
    if !screenshot_delta_ready {
        blockers.push("runtime_before_after_screenshot_delta_required".to_string());
    }
    if !capture_ready {
        blockers.push("gui_runtime_screenshot.capture_without_error_required".to_string());
    }
    if require_evidence_consistency && !window_consistency_ready {
        blockers.push("runtime_window_evidence_consistency_required".to_string());
    }
    if require_evidence_consistency && !target_consistency_ready {
        blockers.push("runtime_target_widget_consistency_required".to_string());
    }
    if require_click_chain && !layout_probe_ready {
        blockers.push("gui_runtime_layout_probe.layout_probe_ready=true".to_string());
    }
    if require_click_chain && !click_plan_ready {
        blockers.push("gui_runtime_click_plan.click_plan_ready=true".to_string());
    }
    if require_click_chain && !click_probe_ready {
        blockers.push("gui_runtime_click_probe.click_probe_ready=true".to_string());
    }
    if require_click_chain && !state_probe_ready {
        blockers.push("gui_runtime_state_probe.state_probe_ready=true".to_string());
    }
    if require_click_chain && !evidence_bundle_ready {
        blockers.push("gui_runtime_evidence_bundle.bundle_ready=true".to_string());
    }
    for (id, error) in [
        ("runner", runner_error),
        ("window_probe", window_error),
        ("log_probe", log_error),
        ("screenshot", screenshot_error),
        ("layout_probe", layout_error),
        ("click_plan", click_plan_error),
        ("click_probe", click_probe_error),
        ("state_probe", state_probe_error),
        ("evidence_bundle", evidence_bundle_error),
    ] {
        if let Some(error) = error {
            blockers.push(format!("{id}_error:{error}"));
        }
    }
    blockers.sort();
    blockers.dedup();
    let next_commands = vec![
        format!(
            "hoi4skill gui-runtime-evidence-collect --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --runtime-runner {} --error-log {} --baseline {} --screenshot {} --window-name {} --require-open-plan --require-runtime-smoke-executor --require-passed --output .hoi4skill/gui_runtime_evidence_collect.json",
            mod_root.display(),
            game_root.display(),
            apply_report.display(),
            runtime_launch_plan.display(),
            runner_report.display(),
            error_log.display(),
            baseline_output.display(),
            screenshot_output.display(),
            window_name.unwrap_or("<window_name>"),
        ),
        format!(
            "hoi4skill gui-runtime-smoke-executor --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --runtime-open-plan .hoi4skill/gui_runtime_open_plan.json --runtime-session-plan .hoi4skill/gui_runtime_session_plan.json --error-log {} --screenshot {} --window-name {} --target-widget <widget id> --require-open-plan --require-log-window --require-screenshot --require-click-chain --require-passed --output .hoi4skill/gui_runtime_smoke_executor.json",
            mod_root.display(),
            game_root.display(),
            apply_report.display(),
            runtime_launch_plan.display(),
            error_log.display(),
            screenshot_output.display(),
            window_name.unwrap_or("<window_name>"),
        ),
        format!(
            "hoi4skill gui-runtime-evidence-bundle --mod-root {} --click-plan {} --click-probe {} --state-probe {} --target-widget {} --before-log {} --after-log {} --before-screenshot {} --after-screenshot {} --require-click-plan --require-click-probe --require-state-probe --require-passed --output {}",
            mod_root.display(),
            click_plan_report.display(),
            click_probe_report.display(),
            state_probe_report.display(),
            target_widget.unwrap_or("<target_widget>"),
            baseline_output.display(),
            error_log.display(),
            before_screenshot_output.display(),
            after_screenshot_output.display(),
            evidence_bundle_report.display(),
        ),
    ];
    let objective = vec![
        gui_request_acceptance_item_json(
            "runner",
            "Executor produced or consumed a ready runtime runner report.",
            runner_ready,
            "gui_runtime_runner.runner_ready",
        ),
        gui_request_acceptance_item_json(
            "open_plan",
            "When required, executor consumes the CLI-derived runtime open plan instead of prose.",
            open_plan_ready && open_plan_mount_index_ready,
            "gui_runtime_open_plan.open_plan_ready + mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "open_plan_mount_index",
            "When required, executor proves the GUI window and mount route were indexed before collecting machine evidence.",
            open_plan_mount_index_ready,
            "gui_runtime_open_plan.mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "execution",
            "When required, executor proves HOI4 process launch occurred.",
            execution_ready,
            "executed + process_started",
        ),
        gui_request_acceptance_item_json(
            "window_probe",
            "When required, executor proves the HOI4/window title is present.",
            required_window_ready,
            "gui_runtime_window_probe.window_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "log_probe",
            "When required, executor proves runtime logs are present and window-aware.",
            required_log_ready,
            "gui_runtime_log_probe.log_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_probe",
            "When required, executor proves screenshot evidence exists and is readable.",
            required_screenshot_ready,
            "gui_runtime_screenshot.screenshot_ready",
        ),
        gui_request_acceptance_item_json(
            "evidence_consistency",
            "When runtime evidence is strict, runner/session/window/click reports must refer to the same GUI window and target widget.",
            evidence_consistency_ready,
            "window_consistency_ready + target_consistency_ready",
        ),
        gui_request_acceptance_item_json(
            "post_click_chain",
            "When requested, executor builds click plan, click probe, state probe, and evidence bundle.",
            !require_click_chain || click_chain_ready,
            "layout/click/state/evidence_bundle reports",
        ),
        gui_request_acceptance_item_json(
            "before_after_screenshots",
            "Executor records separate before/after screenshot evidence for click-chain review.",
            !click_chain_requested || screenshot_pair_ready,
            "before_screenshot_hash + after_screenshot_hash",
        ),
        gui_request_acceptance_item_json(
            "screenshot_delta",
            "When required, executor proves the post-click screenshot differs from the baseline screenshot.",
            screenshot_delta_ready,
            "screenshot_changed",
        ),
        gui_request_acceptance_item_json(
            "anti_hallucination_boundary",
            "Executor blocks missing machine evidence instead of claiming playability from prose.",
            !executor_ready || blockers.is_empty(),
            "blockers",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"executor_ready\": {},\n  \"execute_requested\": {},\n  \"capture_requested\": {},\n  \"wait_window\": {},\n  \"window_attempts\": {},\n  \"wait_timeout_ms\": {},\n  \"require_open_plan\": {},\n  \"require_executed\": {},\n  \"require_window\": {},\n  \"require_log_window\": {},\n  \"require_screenshot\": {},\n  \"require_screenshot_delta\": {},\n  \"require_evidence_consistency\": {},\n  \"click_chain_requested\": {},\n  \"require_click_chain\": {},\n  \"runner_ready\": {},\n  \"open_plan_ready\": {},\n  \"open_plan_mount_index_ready\": {},\n  \"runner_executed\": {},\n  \"process_started\": {},\n  \"execution_ready\": {},\n  \"window_probe_ready\": {},\n  \"log_probe_ready\": {},\n  \"screenshot_ready\": {},\n  \"screenshot_delta_ready\": {},\n  \"capture_ready\": {},\n  \"open_plan_window_consistent\": {},\n  \"open_plan_target_consistent\": {},\n  \"window_consistency_ready\": {},\n  \"target_consistency_ready\": {},\n  \"evidence_consistency_ready\": {},\n  \"layout_probe_ready\": {},\n  \"click_plan_ready\": {},\n  \"click_probe_ready\": {},\n  \"state_probe_ready\": {},\n  \"evidence_bundle_ready\": {},\n  \"click_chain_ready\": {},\n  \"screenshot_pair_ready\": {},\n  \"screenshot_changed\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"output_dir\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_session_plan\": {},\n  \"error_log\": {},\n  \"baseline_output\": {},\n  \"screenshot_output\": {},\n  \"before_screenshot_output\": {},\n  \"after_screenshot_output\": {},\n  \"before_screenshot_hash\": {},\n  \"after_screenshot_hash\": {},\n  \"window_name\": {},\n  \"target_widget\": {},\n  \"runner_report\": {},\n  \"window_probe_report\": {},\n  \"log_probe_report\": {},\n  \"screenshot_report\": {},\n  \"layout_probe_report\": {},\n  \"click_plan_report\": {},\n  \"click_probe_report\": {},\n  \"state_probe_report\": {},\n  \"evidence_bundle_report\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(executor_ready),
        json_bool(executor_ready),
        json_bool(execute),
        json_bool(capture),
        json_bool(wait_window),
        window_attempts,
        wait_timeout_ms,
        json_bool(require_open_plan),
        json_bool(require_executed),
        json_bool(require_window),
        json_bool(require_log_window),
        json_bool(require_screenshot),
        json_bool(require_screenshot_delta),
        json_bool(require_evidence_consistency),
        json_bool(click_chain_requested),
        json_bool(require_click_chain),
        json_bool(runner_ready),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(runner_executed),
        json_bool(process_started),
        json_bool(execution_ready),
        json_bool(window_probe_ready),
        json_bool(log_probe_ready),
        json_bool(screenshot_ready),
        json_bool(screenshot_delta_ready),
        json_bool(capture_ready),
        json_bool(open_plan_window_consistent),
        json_bool(open_plan_target_consistent),
        json_bool(window_consistency_ready),
        json_bool(target_consistency_ready),
        json_bool(evidence_consistency_ready),
        json_bool(layout_probe_ready),
        json_bool(click_plan_ready),
        json_bool(click_probe_ready),
        json_bool(state_probe_ready),
        json_bool(evidence_bundle_ready),
        json_bool(click_chain_ready),
        json_bool(screenshot_pair_ready),
        json_bool(screenshot_changed),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_str(&runtime_launch_plan.display().to_string()),
        json_optional_str(runtime_open_plan.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&error_log.display().to_string()),
        json_str(&baseline_output.display().to_string()),
        json_str(&screenshot_output.display().to_string()),
        json_str(&before_screenshot_output.display().to_string()),
        json_str(&after_screenshot_output.display().to_string()),
        json_optional_str(before_screenshot_hash.as_deref()),
        json_optional_str(after_screenshot_hash.as_deref()),
        json_optional_str(window_name),
        json_optional_str(target_widget),
        json_str(&runner_report.display().to_string()),
        json_str(&window_probe_report.display().to_string()),
        json_str(&log_probe_report.display().to_string()),
        json_str(&screenshot_report.display().to_string()),
        json_str(&layout_probe_report.display().to_string()),
        json_str(&click_plan_report.display().to_string()),
        json_str(&click_probe_report.display().to_string()),
        json_str(&state_probe_report.display().to_string()),
        json_str(&evidence_bundle_report.display().to_string()),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "This executor is machine-evidence orchestration, not final playable acceptance.".to_string(),
            "Do not claim playable GUI until gui-runtime-evidence-collect, gui-runtime-evidence-bundle, and gui-playability-gate pass.".to_string(),
            "When executor_ready=false, a weak AI may only answer missing evidence questions or revise runtime intent.".to_string(),
        ]),
    )
}

pub(super) fn probe_windows_process_list_json(
    process_name: &str,
    window_name: Option<&str>,
) -> Result<String, String> {
    let process_s = process_name.replace('\'', "''");
    let window_s = window_name.unwrap_or("").replace('\'', "''");
    let script = format!(
        "$processName='{process_s}'; $windowName='{window_s}'; \
$items=Get-Process | Where-Object {{ $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle }} | \
Where-Object {{ ($processName -eq '' -or $_.ProcessName -like \"*$processName*\") -or ($windowName -ne '' -and $_.MainWindowTitle -like \"*$windowName*\") }} | \
Select-Object @{{Name='process_id';Expression={{$_.Id}}}},@{{Name='process_name';Expression={{$_.ProcessName}}}},@{{Name='window_title';Expression={{$_.MainWindowTitle}}}},@{{Name='hwnd';Expression={{[int64]$_.MainWindowHandle}}}}; \
if ($items) {{ $items | ConvertTo-Json -Compress }} else {{ '[]' }}"
    );
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .output()
        .map_err(|e| format!("start powershell window probe: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(format!(
            "powershell window probe exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub(super) fn gui_runtime_window_probe_report_json(
    mod_root: &Path,
    window_name: Option<&str>,
    process_name: &str,
    source: &str,
    candidates_text: &str,
    probe_error: Option<&str>,
    require_window: bool,
) -> String {
    let candidates_trimmed = candidates_text.trim();
    let candidates_present = !candidates_trimmed.is_empty() && candidates_trimmed != "[]";
    let lower = candidates_trimmed.to_lowercase();
    let title_match = window_name
        .map(|window| {
            let needle = window.trim().to_lowercase();
            !needle.is_empty() && lower.contains(&needle)
        })
        .unwrap_or(candidates_present);
    let process_match = if process_name.trim().is_empty() {
        candidates_present
    } else {
        lower.contains(&process_name.trim().to_lowercase())
    };
    let matched_window_title =
        gui_window_probe_first_string_field(candidates_trimmed, "window_title");
    let matched_process_name =
        gui_window_probe_first_string_field(candidates_trimmed, "process_name");
    let matched_process_id = status_json_i64_field(candidates_trimmed, "process_id");
    let matched_hwnd = status_json_i64_field(candidates_trimmed, "hwnd");
    let window_probe_ready = probe_error.is_none()
        && candidates_present
        && process_match
        && (!require_window || title_match);
    let mut blockers = Vec::new();
    if probe_error.is_some() {
        blockers.push("window_probe_command_failed".to_string());
    }
    if !candidates_present {
        blockers.push("no_window_candidates".to_string());
    }
    if !process_match {
        blockers.push(format!("process_not_found:{process_name}"));
    }
    if require_window && !title_match {
        blockers.push(format!(
            "window_title_not_found:{}",
            window_name.unwrap_or("<missing>")
        ));
    }
    let status = if window_probe_ready {
        "window_probe_ready"
    } else if probe_error.is_some() {
        "window_probe_failed"
    } else if !candidates_present {
        "blocked_no_window_candidates"
    } else {
        "blocked_window_not_found"
    };
    let objective = [
        gui_request_acceptance_item_json(
            "window_candidates",
            "Windows process/window candidates were enumerated before screenshot capture.",
            candidates_present,
            "process main window list",
        ),
        gui_request_acceptance_item_json(
            "process_match",
            "At least one candidate matches the expected HOI4 process name.",
            process_match,
            "process_name",
        ),
        gui_request_acceptance_item_json(
            "window_title_match",
            "When requested, at least one candidate matches the generated GUI/window title.",
            !require_window || title_match,
            "window_title",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_window_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"window_probe_ready\": {},\n  \"mod_root\": {},\n  \"window_name\": {},\n  \"process_name\": {},\n  \"source\": {},\n  \"probe_error\": {},\n  \"candidate_count_hint\": {},\n  \"matched_process_id\": {},\n  \"matched_process_name\": {},\n  \"matched_window_title\": {},\n  \"matched_hwnd\": {},\n  \"checks\": {{\"candidates_present\": {}, \"process_match\": {}, \"title_match\": {}, \"require_window\": {}}},\n  \"blockers\": {},\n  \"candidates_raw\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(window_probe_ready),
        json_bool(window_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(window_name),
        json_str(process_name),
        json_str(source),
        json_optional_str(probe_error),
        if candidates_present { 1 } else { 0 },
        matched_process_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(matched_process_name.as_deref()),
        json_optional_str(matched_window_title.as_deref()),
        matched_hwnd
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_bool(candidates_present),
        json_bool(process_match),
        json_bool(title_match),
        json_bool(require_window),
        json_array(&blockers),
        json_str(candidates_trimmed),
        objective.join(",\n"),
        json_array(&[
            "Do not claim window-bound screenshot capture while window_probe_ready=false.".to_string(),
            "If no matching window is found, launch HOI4 and open the generated GUI before capture.".to_string(),
            "A process/window probe is evidence for capture targeting, not visual acceptance by itself.".to_string(),
        ]),
    )
}

pub(super) fn gui_window_probe_first_string_field(text: &str, key: &str) -> Option<String> {
    status_json_string_field(text, key).or_else(|| {
        status_json_string_field_values(text, key)
            .into_iter()
            .next()
    })
}

pub(super) fn gui_runtime_window_capture_plan_json(
    mod_root: &Path,
    runner_report: Option<&Path>,
    window_probe: Option<&Path>,
    log_probe: Option<&Path>,
    screenshot: Option<&Path>,
    window_name: Option<&str>,
    require_runner: bool,
    require_window_probe: bool,
    require_window_log: bool,
) -> Result<String, String> {
    let runner_text = read_optional_existing_report(runner_report)?;
    let window_probe_text = read_optional_existing_report(window_probe)?;
    let log_text = read_optional_existing_report(log_probe)?;
    let runner_ready = !require_runner
        || (!runner_text.is_empty()
            && status_json_string_field(&runner_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_runner.v1")
            && status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true));
    let resolved_window_name = window_name
        .map(str::to_string)
        .or_else(|| status_json_string_field(&runner_text, "window_name"))
        .or_else(|| status_json_string_field(&window_probe_text, "matched_window_title"))
        .or_else(|| status_json_string_field(&window_probe_text, "window_name"))
        .or_else(|| status_json_string_field(&log_text, "window_name"))
        .filter(|value| !value.trim().is_empty());
    let resolved_screenshot = screenshot
        .map(Path::to_path_buf)
        .or_else(|| status_json_string_field(&runner_text, "screenshot_output").map(PathBuf::from));
    let window_probe_ready = !require_window_probe
        || (!window_probe_text.is_empty()
            && status_json_string_field(&window_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_window_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &window_probe_text,
                "window_probe_ready",
                true,
            ));
    let window_name_ready = resolved_window_name.is_some();
    let screenshot_target_ready = resolved_screenshot.is_some();
    let log_probe_window_ready = !require_window_log
        || (!log_text.is_empty()
            && status_json_string_field(&log_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_log_probe.v1")
            && status_json_top_level_bool_field_has_value(&log_text, "window_evidence", true));
    let capture_plan_ready = runner_ready
        && window_probe_ready
        && window_name_ready
        && screenshot_target_ready
        && log_probe_window_ready;
    let mut blockers = Vec::new();
    if !runner_ready {
        blockers.push("gui_runtime_runner.runner_ready=true".to_string());
    }
    if !window_name_ready {
        blockers.push("window_name_required_for_capture".to_string());
    }
    if !window_probe_ready {
        blockers.push("gui_runtime_window_probe.window_probe_ready=true".to_string());
    }
    if !screenshot_target_ready {
        blockers.push("screenshot_output_required_for_capture".to_string());
    }
    if !log_probe_window_ready {
        blockers.push("gui_runtime_log_probe.window_evidence=true".to_string());
    }
    let status = if capture_plan_ready {
        "capture_plan_ready"
    } else if !runner_ready {
        "blocked_until_runner_ready"
    } else if !window_name_ready {
        "blocked_until_window_name"
    } else if !window_probe_ready {
        "blocked_until_window_probe"
    } else if !screenshot_target_ready {
        "blocked_until_screenshot_target"
    } else {
        "blocked_until_window_log_evidence"
    };
    let screenshot_display = resolved_screenshot
        .as_ref()
        .map(|path| path.display().to_string());
    let capture_command = format!(
        "hoi4skill gui-runtime-screenshot --mod-root {} --screenshot {}{} --capture --capture-window --strict-image --require-passed --output .hoi4skill/gui_runtime_screenshot.json",
        mod_root.display(),
        screenshot_display
            .as_deref()
            .unwrap_or("<screenshot.png>"),
        window_probe
            .map(|path| format!(" --runtime-window-probe {}", path.display()))
            .unwrap_or_default(),
    );
    let objective = [
        gui_request_acceptance_item_json(
            "runner_evidence",
            "When requested, capture planning is tied to a ready runtime runner report.",
            runner_ready,
            "gui_runtime_runner.runner_ready",
        ),
        gui_request_acceptance_item_json(
            "window_target",
            "The HOI4 GUI window name to capture is known before screenshot acceptance.",
            window_name_ready,
            "window_name",
        ),
        gui_request_acceptance_item_json(
            "window_probe",
            "When requested, Windows process/window probing found the target window.",
            window_probe_ready,
            "gui_runtime_window_probe.window_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_target",
            "The screenshot output path is known before capture.",
            screenshot_target_ready,
            "screenshot_output",
        ),
        gui_request_acceptance_item_json(
            "window_log_evidence",
            "When requested, post-run logs prove the target window opened before capture.",
            log_probe_window_ready,
            "gui_runtime_log_probe.window_evidence",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_window_capture_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"capture_plan_ready\": {},\n  \"mod_root\": {},\n  \"runtime_runner\": {},\n  \"runtime_window_probe\": {},\n  \"runtime_log_probe\": {},\n  \"window_name\": {},\n  \"screenshot_output\": {},\n  \"require_runner\": {},\n  \"require_window_probe\": {},\n  \"require_window_log\": {},\n  \"checks\": {{\"runner_ready\": {}, \"window_probe_ready\": {}, \"window_name_ready\": {}, \"screenshot_target_ready\": {}, \"log_probe_window_ready\": {}}},\n  \"blockers\": {},\n  \"capture_command\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(capture_plan_ready),
        json_bool(capture_plan_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(runner_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(window_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(log_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(resolved_window_name.as_deref()),
        json_optional_str(screenshot_display.as_deref()),
        json_bool(require_runner),
        json_bool(require_window_probe),
        json_bool(require_window_log),
        json_bool(runner_ready),
        json_bool(window_probe_ready),
        json_bool(window_name_ready),
        json_bool(screenshot_target_ready),
        json_bool(log_probe_window_ready),
        json_array(&blockers),
        json_str(&capture_command),
        objective.join(",\n"),
        json_array(&[
            "Do not accept a runtime screenshot unless capture_plan_ready=true when capture planning is required.".to_string(),
            "Primary-screen capture is allowed only as a capture step; visual/game smoke still need strict screenshot and hash checks.".to_string(),
            "If window_name is missing, ask for the generated scripted_gui window_name instead of guessing.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_log_probe_report_json(
    mod_root: &Path,
    error_log: &Path,
    game_log: Option<&Path>,
    window_name: Option<&str>,
    require_window: bool,
) -> String {
    let error_log_exists = error_log.is_file();
    let error_text = read_utf8_lossy(error_log).unwrap_or_default();
    let game_log_exists = game_log.is_some_and(|path| path.is_file());
    let game_text = game_log
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let combined_lower = format!("{error_text}\n{game_text}").to_lowercase();
    let window_evidence = window_name
        .map(|window| {
            let needle = window.to_lowercase();
            !needle.trim().is_empty() && combined_lower.contains(needle.trim())
        })
        .unwrap_or(!require_window);
    let gui_error_keywords = [
        "could not find spritetype",
        "unknown window type",
        "failed to create window",
        "could not find gui",
        "invalid scripted gui",
        "unknown trigger",
        "unknown effect",
        "missing localisation",
    ];
    let mut matched_errors = Vec::new();
    for keyword in gui_error_keywords {
        if combined_lower.contains(keyword) {
            matched_errors.push(keyword.to_string());
        }
    }
    let gui_error_free = matched_errors.is_empty();
    let log_probe_ready = error_log_exists && window_evidence && gui_error_free;
    let status = if log_probe_ready {
        "log_probe_ready"
    } else if !error_log_exists {
        "blocked_missing_error_log"
    } else if !window_evidence {
        "blocked_missing_window_log_evidence"
    } else {
        "blocked_gui_runtime_log_errors"
    };
    let objective = [
        gui_request_acceptance_item_json(
            "error_log_exists",
            "Post-run HOI4 error.log exists for GUI runtime probing.",
            error_log_exists,
            "error_log",
        ),
        gui_request_acceptance_item_json(
            "window_log_evidence",
            "The expected GUI window name is present in runtime logs when required.",
            window_evidence,
            "window_name in error/game log",
        ),
        gui_request_acceptance_item_json(
            "gui_error_free",
            "Runtime logs do not contain known GUI error keywords.",
            gui_error_free,
            "error.log + optional game.log keyword probe",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"log_probe_ready\": {},\n  \"mod_root\": {},\n  \"error_log\": {},\n  \"error_log_exists\": {},\n  \"game_log\": {},\n  \"game_log_exists\": {},\n  \"window_name\": {},\n  \"require_window\": {},\n  \"window_evidence\": {},\n  \"gui_error_free\": {},\n  \"matched_gui_error_keywords\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(log_probe_ready),
        json_bool(log_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&error_log.display().to_string()),
        json_bool(error_log_exists),
        json_optional_str(game_log.map(|path| path.display().to_string()).as_deref()),
        json_bool(game_log_exists),
        json_optional_str(window_name),
        json_bool(require_window),
        json_bool(window_evidence),
        json_bool(gui_error_free),
        json_array(&matched_errors),
        objective.join(",\n"),
        json_array(&[
            "Do not treat a log probe as visual acceptance without a screenshot report.".to_string(),
            "If a window name is expected but absent from logs, collect stronger window or click evidence before passing runtime smoke.".to_string(),
            "Known GUI runtime errors must be fixed before playable acceptance.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_screenshot_report_json(
    mod_root: &Path,
    screenshot: &Path,
    capture: bool,
    capture_error: Option<String>,
    capture_mode: &str,
    window_probe: Option<&Path>,
    window_probe_text: &str,
    window_name: Option<&str>,
    process_name: &str,
    require_window_probe: bool,
    strict_image: bool,
    min_byte_len: u64,
    min_dimensions: (u32, u32),
) -> String {
    let screenshot_exists = screenshot.is_file();
    let byte_len = fs::metadata(screenshot)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    let screenshot_nonempty = screenshot_exists && byte_len > 0;
    let image_probe = if screenshot_exists {
        probe_gui_image_asset(screenshot).ok()
    } else {
        None
    };
    let screenshot_hash = if screenshot_exists {
        gui_file_hash_hex(screenshot)
    } else {
        None
    };
    let image_header_ready = image_probe.is_some();
    let byte_len_ready = byte_len >= min_byte_len;
    let dimensions_ready = image_probe
        .as_ref()
        .map(|probe| probe.width >= min_dimensions.0 && probe.height >= min_dimensions.1)
        .unwrap_or(false);
    let window_probe_ready = !require_window_probe
        || (!window_probe_text.is_empty()
            && status_json_string_field(window_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_window_probe.v1")
            && status_json_top_level_bool_field_has_value(
                window_probe_text,
                "window_probe_ready",
                true,
            ));
    let strict_image_ready = image_header_ready && byte_len_ready && dimensions_ready;
    let screenshot_ready = screenshot_nonempty
        && capture_error.is_none()
        && window_probe_ready
        && (!strict_image || strict_image_ready);
    let mut blockers = Vec::new();
    if !screenshot_exists {
        blockers.push("screenshot_missing".to_string());
    }
    if screenshot_exists && !screenshot_nonempty {
        blockers.push("screenshot_empty".to_string());
    }
    if capture_error.is_some() {
        blockers.push("screenshot_capture_failed".to_string());
    }
    if !window_probe_ready {
        blockers.push("gui_runtime_window_probe.window_probe_ready=true".to_string());
    }
    if strict_image && !image_header_ready {
        blockers.push("screenshot_image_header_unreadable".to_string());
    }
    if strict_image && !byte_len_ready {
        blockers.push(format!("screenshot_below_min_bytes:{min_byte_len}"));
    }
    if strict_image && !dimensions_ready {
        blockers.push(format!(
            "screenshot_below_min_dimensions:{}x{}",
            min_dimensions.0, min_dimensions.1
        ));
    }
    let status = if screenshot_ready {
        "screenshot_ready"
    } else if capture_error.is_some() {
        "blocked_screenshot_capture_failed"
    } else if !window_probe_ready {
        "blocked_window_probe_not_ready"
    } else if strict_image && !image_header_ready {
        "blocked_screenshot_image_header"
    } else if strict_image && !byte_len_ready {
        "blocked_screenshot_min_bytes"
    } else if strict_image && !dimensions_ready {
        "blocked_screenshot_dimensions"
    } else if !screenshot_exists {
        "blocked_missing_screenshot"
    } else {
        "blocked_empty_screenshot"
    };
    let objective = [
        gui_request_acceptance_item_json(
            "screenshot_exists",
            "Runtime GUI screenshot file exists.",
            screenshot_exists,
            "screenshot",
        ),
        gui_request_acceptance_item_json(
            "screenshot_nonempty",
            "Runtime GUI screenshot file is non-empty.",
            screenshot_nonempty,
            "screenshot byte length",
        ),
        gui_request_acceptance_item_json(
            "capture_status",
            "If capture was requested, the Windows screenshot command completed.",
            capture_error.is_none(),
            "capture_error",
        ),
        gui_request_acceptance_item_json(
            "window_probe",
            "When requested, screenshot capture is tied to a ready Windows window probe.",
            window_probe_ready,
            "gui_runtime_window_probe.window_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "image_header",
            "When strict image proof is required, the screenshot has a readable GUI image header.",
            !strict_image || image_header_ready,
            "png/dds/tga image header",
        ),
        gui_request_acceptance_item_json(
            "image_dimensions",
            "When strict image proof is required, the screenshot dimensions meet the minimum.",
            !strict_image || dimensions_ready,
            "screenshot width/height",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"screenshot_ready\": {},\n  \"strict_image_required\": {},\n  \"strict_image_ready\": {},\n  \"require_window_probe\": {},\n  \"window_probe_ready\": {},\n  \"mod_root\": {},\n  \"screenshot\": {},\n  \"screenshot_hash\": {},\n  \"capture_requested\": {},\n  \"capture_mode\": {},\n  \"capture_error\": {},\n  \"runtime_window_probe\": {},\n  \"window_name\": {},\n  \"process_name\": {},\n  \"screenshot_exists\": {},\n  \"screenshot_nonempty\": {},\n  \"byte_len\": {},\n  \"min_byte_len\": {},\n  \"byte_len_ready\": {},\n  \"min_width\": {},\n  \"min_height\": {},\n  \"image_header_ready\": {},\n  \"image_probe\": {},\n  \"dimensions_ready\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(screenshot_ready),
        json_bool(screenshot_ready),
        json_bool(strict_image),
        json_bool(strict_image_ready),
        json_bool(require_window_probe),
        json_bool(window_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&screenshot.display().to_string()),
        json_optional_str(screenshot_hash.as_deref()),
        json_bool(capture),
        json_str(capture_mode),
        json_optional_str(capture_error.as_deref()),
        json_optional_str(window_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(window_name),
        json_str(process_name),
        json_bool(screenshot_exists),
        json_bool(screenshot_nonempty),
        byte_len,
        min_byte_len,
        json_bool(byte_len_ready),
        min_dimensions.0,
        min_dimensions.1,
        json_bool(image_header_ready),
        gui_runtime_image_probe_json(image_probe.as_ref()),
        json_bool(dimensions_ready),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim visual smoke without a non-empty screenshot report.".to_string(),
            "Use --strict-image when screenshot evidence must reject text files, corrupt images, or undersized placeholders.".to_string(),
            "A screenshot proves only captured pixels; text-fit and click evidence still need gui-visual-smoke/game-smoke.".to_string(),
            "Use --capture only when desktop screenshot capture is intentionally allowed.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_visual_probe_report_json(
    mod_root: &Path,
    apply_report: Option<&Path>,
    screenshot_report: Option<&Path>,
    layout_probe: Option<&Path>,
    screenshot: Option<&Path>,
    window_name: Option<&str>,
    expected_widgets: &[String],
    resolution: (u32, u32),
) -> String {
    let screenshot_report_text =
        read_optional_existing_report(screenshot_report).unwrap_or_default();
    let screenshot_report_ready = !screenshot_report_text.is_empty()
        && status_json_string_field(&screenshot_report_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_screenshot.v1")
        && status_json_top_level_bool_field_has_value(
            &screenshot_report_text,
            "screenshot_ready",
            true,
        );
    let layout_probe_text = read_optional_existing_report(layout_probe).unwrap_or_default();
    let layout_probe_ready = layout_probe.is_none()
        || (!layout_probe_text.is_empty()
            && status_json_string_field(&layout_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_layout_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &layout_probe_text,
                "layout_probe_ready",
                true,
            ));
    let image_probe = screenshot.and_then(|path| probe_gui_image_asset(path).ok());
    let screenshot_dimensions_ready = image_probe
        .as_ref()
        .map(|probe| probe.width >= resolution.0 && probe.height >= resolution.1)
        .unwrap_or(screenshot_report_ready);
    let window_name_ready = window_name.is_some_and(|value| !value.trim().is_empty());
    let widget_targets_ready =
        !expected_widgets.is_empty() && expected_widgets.iter().all(|item| !item.trim().is_empty());
    let visual_probe_ready = screenshot_report_ready
        && layout_probe_ready
        && screenshot_dimensions_ready
        && window_name_ready
        && widget_targets_ready;
    let status = if visual_probe_ready {
        "visual_probe_ready"
    } else if !screenshot_report_ready {
        "blocked_missing_screenshot_report"
    } else if !screenshot_dimensions_ready {
        "blocked_screenshot_dimensions"
    } else if !window_name_ready {
        "blocked_missing_window_target"
    } else {
        "blocked_missing_widget_targets"
    };
    let mut blockers = Vec::new();
    if !screenshot_report_ready {
        blockers.push("gui_runtime_screenshot.screenshot_ready=false".to_string());
    }
    if !layout_probe_ready {
        blockers.push("gui_runtime_layout_probe.layout_probe_ready=false".to_string());
    }
    if !screenshot_dimensions_ready {
        blockers.push(format!(
            "screenshot_dimensions_below_expected:{}x{}",
            resolution.0, resolution.1
        ));
    }
    if !window_name_ready {
        blockers.push("missing_expected_window_name".to_string());
    }
    if !widget_targets_ready {
        blockers.push("missing_expected_widget_targets".to_string());
    }
    let objective = [gui_request_acceptance_item_json(
            "screenshot_report",
            "A runtime screenshot report is present and ready.",
            screenshot_report_ready,
            "gui_runtime_screenshot.screenshot_ready",
        ),
        gui_request_acceptance_item_json(
            "layout_probe",
            "When supplied, runtime layout probe is ready before screenshot target acceptance.",
            layout_probe_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_dimensions",
            "Screenshot dimensions meet the requested visual smoke resolution when image headers are readable.",
            screenshot_dimensions_ready,
            "screenshot width/height",
        ),
        gui_request_acceptance_item_json(
            "window_target",
            "The generated GUI window target is known before visual acceptance.",
            window_name_ready,
            "window_name",
        ),
        gui_request_acceptance_item_json(
            "widget_targets",
            "At least one expected widget/control target is listed for visual acceptance.",
            widget_targets_ready,
            "expected_widget",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"visual_probe_ready\": {},\n  \"mod_root\": {},\n  \"apply_report\": {},\n  \"runtime_screenshot\": {},\n  \"runtime_layout_probe\": {},\n  \"screenshot\": {},\n  \"window_name\": {},\n  \"expected_widgets\": {},\n  \"resolution\": {},\n  \"screenshot_report_ready\": {},\n  \"layout_probe_ready\": {},\n  \"screenshot_probe\": {},\n  \"screenshot_dimensions_ready\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(visual_probe_ready),
        json_bool(visual_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(screenshot_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(layout_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(screenshot.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(window_name),
        json_array(expected_widgets),
        json_str(&format!("{}x{}", resolution.0, resolution.1)),
        json_bool(screenshot_report_ready),
        json_bool(layout_probe_ready),
        gui_runtime_image_probe_json(image_probe.as_ref()),
        json_bool(screenshot_dimensions_ready),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim pixel/visual acceptance unless window and widget targets are explicit.".to_string(),
            "A screenshot report without target widgets is not enough for complex GUI acceptance.".to_string(),
            "If image dimensions cannot be read, use gui-runtime-screenshot plus explicit resolution evidence before final acceptance.".to_string(),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_style_match_report_json(
    mod_root: &Path,
    style_template_package: &Path,
    runtime_layout_probe: Option<&Path>,
    runtime_visual_probe: Option<&Path>,
    runtime_pixel_probe: Option<&Path>,
    expected_components: &[String],
    expected_visual_roles: &[String],
    expected_visual_tokens: &[String],
    expected_fonts: &[String],
    expected_structures: &[String],
    require_layout_probe: bool,
    require_visual_probe: bool,
    require_pixel_probe: bool,
    require_visual_tokens: bool,
    require_fonts: bool,
    require_structure: bool,
    require_visual_template: bool,
) -> Result<String, String> {
    let package = read_gui_style_template_package(style_template_package)?;
    let style_tokens_text = read_utf8_lossy(&package.style_tokens)?;
    let visual_template_text = package
        .visual_template_examples
        .as_ref()
        .map(|path| read_utf8_lossy(path))
        .transpose()?
        .unwrap_or_default();
    let style_visual_tokens = gui_runtime_style_token_union(
        &style_tokens_text,
        &[
            "sprites",
            "button_sprites",
            "close_sprites",
            "panel_sprites",
            "tab_sprites",
            "map_sprites",
        ],
    );
    let style_fonts = gui_runtime_style_token_union(&style_tokens_text, &["fonts"]);
    let style_structures =
        gui_runtime_style_token_union(&style_tokens_text, &["structure_signatures"]);
    let parent_visual_template_roles =
        status_json_string_array_values(&visual_template_text, "visual_roles")
            .into_iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>();
    let parent_visual_role_set = parent_visual_template_roles
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let mut expected_roles = expected_visual_roles
        .iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    expected_roles.sort();
    expected_roles.dedup();
    let visual_role_missing = expected_roles
        .iter()
        .filter(|role| !parent_visual_role_set.contains(role.as_str()))
        .take(48)
        .cloned()
        .collect::<Vec<_>>();
    let visual_template_evidence_count =
        status_json_string_array_values(&visual_template_text, "evidence").len();
    let visual_template_ready = !require_visual_template
        || (!parent_visual_template_roles.is_empty() && visual_template_evidence_count > 0);
    let visual_role_match_ready = expected_roles.is_empty()
        || visual_template_evidence_count > 0 && visual_role_missing.is_empty();
    let mut style_components =
        status_json_string_array_values(&style_tokens_text, "component_templates")
            .into_iter()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>();
    style_components.sort();
    style_components.dedup();
    let generated_style = gui_runtime_generated_style_evidence(mod_root)?;
    let generated_components = generated_style.component_templates;
    let generated_sprites = generated_style.sprites;
    let generated_fonts = generated_style.fonts;
    let generated_structures = generated_style.structure_signatures;
    let generated_set = generated_components
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>();
    let style_set = style_components.iter().cloned().collect::<BTreeSet<_>>();
    let mut expected = expected_components
        .iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    expected.sort();
    expected.dedup();
    let required_components = if expected.is_empty() {
        style_components.clone()
    } else {
        expected.clone()
    };
    let mut component_matches = required_components
        .iter()
        .filter(|component| {
            style_set.contains(component.as_str()) && generated_set.contains(component.as_str())
        })
        .cloned()
        .collect::<Vec<_>>();
    component_matches.sort();
    component_matches.dedup();
    let mut component_missing = required_components
        .iter()
        .filter(|component| {
            !style_set.contains(component.as_str()) || !generated_set.contains(component.as_str())
        })
        .take(48)
        .cloned()
        .collect::<Vec<_>>();
    component_missing.sort();
    component_missing.dedup();
    let (visual_token_match_ready, visual_token_matches, visual_token_missing) =
        gui_runtime_style_optional_token_match(
            &style_visual_tokens,
            &generated_sprites,
            require_visual_tokens,
            24,
        );
    let (font_match_ready, font_matches, font_missing) =
        gui_runtime_style_optional_token_match(&style_fonts, &generated_fonts, require_fonts, 12);
    let (structure_match_ready, structure_matches, structure_missing) =
        gui_runtime_style_optional_token_match(
            &style_structures,
            &generated_structures,
            require_structure,
            24,
        );
    let expected_visual_token_check = gui_runtime_style_expected_token_match(
        &style_visual_tokens,
        &generated_sprites,
        expected_visual_tokens,
        48,
    );
    let expected_font_check =
        gui_runtime_style_expected_token_match(&style_fonts, &generated_fonts, expected_fonts, 24);
    let expected_structure_check = gui_runtime_style_expected_token_match(
        &style_structures,
        &generated_structures,
        expected_structures,
        48,
    );
    let layout_text = read_optional_existing_report(runtime_layout_probe)?;
    let visual_text = read_optional_existing_report(runtime_visual_probe)?;
    let pixel_text = read_optional_existing_report(runtime_pixel_probe)?;
    let layout_probe_ready = !require_layout_probe
        || (!layout_text.is_empty()
            && status_json_string_field(&layout_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_layout_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &layout_text,
                "layout_probe_ready",
                true,
            ));
    let visual_probe_ready = !require_visual_probe
        || (!visual_text.is_empty()
            && status_json_string_field(&visual_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_visual_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &visual_text,
                "visual_probe_ready",
                true,
            ));
    let pixel_probe_ready = !require_pixel_probe
        || (!pixel_text.is_empty()
            && status_json_string_field(&pixel_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_pixel_probe.v1")
            && status_json_top_level_bool_field_has_value(&pixel_text, "pixel_probe_ready", true));
    let component_match_ready = !style_components.is_empty()
        && !generated_components.is_empty()
        && if expected.is_empty() {
            !component_matches.is_empty()
        } else {
            component_missing.is_empty()
        };
    let style_match_ready = layout_probe_ready
        && visual_probe_ready
        && pixel_probe_ready
        && component_match_ready
        && visual_token_match_ready
        && font_match_ready
        && structure_match_ready
        && visual_template_ready
        && visual_role_match_ready
        && expected_visual_token_check.ready
        && expected_font_check.ready
        && expected_structure_check.ready;
    let status = if style_match_ready {
        "style_match_ready"
    } else if style_components.is_empty() {
        "blocked_parent_component_templates"
    } else if generated_components.is_empty() {
        "blocked_target_component_templates"
    } else if !layout_probe_ready {
        "blocked_layout_probe"
    } else if !visual_probe_ready {
        "blocked_visual_probe"
    } else if !pixel_probe_ready {
        "blocked_pixel_probe"
    } else if !visual_token_match_ready {
        "blocked_visual_token_reuse"
    } else if !font_match_ready {
        "blocked_font_reuse"
    } else if !structure_match_ready {
        "blocked_structure_reuse"
    } else if !visual_template_ready {
        "blocked_visual_template_examples"
    } else if !visual_role_match_ready {
        "blocked_visual_role_reuse"
    } else if !expected_visual_token_check.ready {
        "blocked_expected_visual_sprite_reuse"
    } else if !expected_font_check.ready {
        "blocked_expected_font_reuse"
    } else if !expected_structure_check.ready {
        "blocked_expected_structure_reuse"
    } else {
        "blocked_component_template_mismatch"
    };
    let mut blockers = Vec::new();
    if style_components.is_empty() {
        blockers.push("style_template_package.component_templates_required".to_string());
    }
    if generated_components.is_empty() {
        blockers.push("target_interface.component_templates_required".to_string());
    }
    if !layout_probe_ready {
        blockers.push("gui_runtime_layout_probe.layout_probe_ready=true".to_string());
    }
    if !visual_probe_ready {
        blockers.push("gui_runtime_visual_probe.visual_probe_ready=true".to_string());
    }
    if !pixel_probe_ready {
        blockers.push("gui_runtime_pixel_probe.pixel_probe_ready=true".to_string());
    }
    if !visual_token_match_ready {
        if style_visual_tokens.is_empty() {
            blockers.push("style_template_package.visual_sprite_tokens_required".to_string());
        } else {
            blockers.push("target_gui_parent_visual_sprite_reuse_required".to_string());
        }
    }
    if !font_match_ready {
        if style_fonts.is_empty() {
            blockers.push("style_template_package.font_tokens_required".to_string());
        } else {
            blockers.push("target_gui_parent_font_reuse_required".to_string());
        }
    }
    if !structure_match_ready {
        if style_structures.is_empty() {
            blockers.push("style_template_package.structure_signatures_required".to_string());
        } else {
            blockers.push("target_gui_parent_structure_reuse_required".to_string());
        }
    }
    if !visual_template_ready {
        blockers.push("style_template_package.visual_template_examples_required".to_string());
    }
    if !visual_role_match_ready {
        if visual_template_evidence_count == 0 {
            blockers.push("style_template_package.visual_template_evidence_required".to_string());
        }
        for role in &visual_role_missing {
            blockers.push(format!("parent_visual_role_missing:{role}"));
        }
    }
    for component in &component_missing {
        if !style_set.contains(component.as_str()) {
            blockers.push(format!("parent_style_component_missing:{component}"));
        } else {
            blockers.push(format!("target_gui_component_not_observed:{component}"));
        }
    }
    if !visual_token_match_ready {
        for token in &visual_token_missing {
            blockers.push(format!("visual_sprite_token_missing:{token}"));
        }
    }
    if !font_match_ready {
        for token in &font_missing {
            blockers.push(format!("font_token_missing:{token}"));
        }
    }
    if !structure_match_ready {
        for token in &structure_missing {
            blockers.push(format!("structure_signature_missing:{token}"));
        }
    }
    for token in &expected_visual_token_check.parent_missing {
        blockers.push(format!("parent_expected_visual_sprite_missing:{token}"));
    }
    for token in &expected_visual_token_check.target_missing {
        blockers.push(format!("target_expected_visual_sprite_missing:{token}"));
    }
    for token in &expected_font_check.parent_missing {
        blockers.push(format!("parent_expected_font_missing:{token}"));
    }
    for token in &expected_font_check.target_missing {
        blockers.push(format!("target_expected_font_missing:{token}"));
    }
    for token in &expected_structure_check.parent_missing {
        blockers.push(format!("parent_expected_structure_missing:{token}"));
    }
    for token in &expected_structure_check.target_missing {
        blockers.push(format!("target_expected_structure_missing:{token}"));
    }
    blockers.sort();
    blockers.dedup();
    let mut questions = Vec::new();
    if style_components.is_empty() {
        questions.push(
            "Which parent mod GUI component template should this GUI reuse? Rerun gui-style-template on a parent mod with matching controls."
                .to_string(),
        );
    }
    if !component_missing.is_empty() {
        questions.push(
            "Should the AI revise gui_intent to use the missing parent component template, or should the user choose a different parent GUI style?"
                .to_string(),
        );
    }
    if !visual_token_match_ready {
        questions.push(
            "Which indexed parent sprite should the target GUI reuse, or should the user approve a new GUI asset?".to_string(),
        );
    }
    if !font_match_ready {
        questions.push(
            "Which indexed parent font should the target GUI use for this style family?"
                .to_string(),
        );
    }
    if !structure_match_ready {
        questions.push(
            "Which parent layout structure should the target GUI mirror before runtime style acceptance?".to_string(),
        );
    }
    if !visual_template_ready {
        questions.push(
            "Which parent visual template role should this GUI reuse, or should the user choose a parent GUI with matching visual examples?".to_string(),
        );
    }
    if !visual_role_match_ready {
        questions.push(
            "Which indexed parent visual template role should be used for this GUI surface?"
                .to_string(),
        );
    }
    if !expected_visual_token_check.ready {
        questions.push(
            "Should the target GUI reuse the requested parent sprite, or should the user choose/approve a different indexed sprite?".to_string(),
        );
    }
    if !expected_font_check.ready {
        questions.push(
            "Should the target GUI reuse the requested parent font, or should the user choose another indexed font?".to_string(),
        );
    }
    if !expected_structure_check.ready {
        questions.push(
            "Should the GUI intent be revised to match the requested parent structure signature?"
                .to_string(),
        );
    }
    let objective = vec![
        gui_request_acceptance_item_json(
            "parent_component_templates",
            "Parent GUI style package exposes component_templates instead of only loose sprite/font tokens.",
            !style_components.is_empty(),
            "style_tokens.component_templates",
        ),
        gui_request_acceptance_item_json(
            "target_component_templates",
            "Target interface .gui files contain recognizable control component templates.",
            !generated_components.is_empty(),
            "interface/*.gui component scan",
        ),
        gui_request_acceptance_item_json(
            "component_template_match",
            "Target GUI reuses at least one required parent component template, or all requested templates when specified.",
            component_match_ready,
            "component_matches",
        ),
        gui_request_acceptance_item_json(
            "visual_sprite_reuse",
            "When requested, target GUI sprite references overlap indexed parent visual style tokens.",
            visual_token_match_ready,
            "visual_token_matches",
        ),
        gui_request_acceptance_item_json(
            "font_reuse",
            "When requested, target GUI font references overlap indexed parent font tokens.",
            font_match_ready,
            "font_matches",
        ),
        gui_request_acceptance_item_json(
            "structure_reuse",
            "When requested, target GUI structure signatures overlap indexed parent layout structures.",
            structure_match_ready,
            "structure_matches",
        ),
        gui_request_acceptance_item_json(
            "visual_template_examples",
            "When requested, parent GUI style package exposes visual template roles with evidence.",
            visual_template_ready,
            "visual_template_examples.visual_roles + evidence",
        ),
        gui_request_acceptance_item_json(
            "expected_visual_roles",
            "Requested parent visual roles are present in visual_template_examples with evidence.",
            visual_role_match_ready,
            "expected_visual_roles",
        ),
        gui_request_acceptance_item_json(
            "expected_visual_sprites",
            "Requested parent sprite tokens exist in the parent style package and target GUI output.",
            expected_visual_token_check.ready,
            "expected_visual_tokens",
        ),
        gui_request_acceptance_item_json(
            "expected_fonts",
            "Requested parent font tokens exist in the parent style package and target GUI output.",
            expected_font_check.ready,
            "expected_fonts",
        ),
        gui_request_acceptance_item_json(
            "expected_structures",
            "Requested parent structure signatures exist in the parent style package and target GUI output.",
            expected_structure_check.ready,
            "expected_structures",
        ),
        gui_request_acceptance_item_json(
            "runtime_layout_evidence",
            "When required, runtime layout probe proves the target GUI window/control geometry is available.",
            layout_probe_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_pixel_evidence",
            "When required, visual and pixel probes are ready before accepting runtime style reuse.",
            visual_probe_ready && pixel_probe_ready,
            "gui_runtime_visual_probe + gui_runtime_pixel_probe",
        ),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill gui-runtime-layout-probe --mod-root {} --window-name <generated window> --expected-widget <widget id> --require-passed --output .hoi4skill/gui_runtime_layout_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-style-match --mod-root {} --style-template-package {} --runtime-layout-probe .hoi4skill/gui_runtime_layout_probe.json --expected-component <component:...> --require-visual-tokens --require-fonts --require-structure --require-visual-template --require-passed --output .hoi4skill/gui_runtime_style_match.json",
            mod_root.display(),
            style_template_package.display(),
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"style_match_ready\": {},\n  \"mod_root\": {},\n  \"style_template_package\": {},\n  \"style_tokens\": {},\n  \"visual_template_examples\": {},\n  \"runtime_layout_probe\": {},\n  \"runtime_visual_probe\": {},\n  \"runtime_pixel_probe\": {},\n  \"require_layout_probe\": {},\n  \"require_visual_probe\": {},\n  \"require_pixel_probe\": {},\n  \"require_visual_tokens\": {},\n  \"require_fonts\": {},\n  \"require_structure\": {},\n  \"require_visual_template\": {},\n  \"layout_probe_ready\": {},\n  \"visual_probe_ready\": {},\n  \"pixel_probe_ready\": {},\n  \"visual_template_ready\": {},\n  \"parent_style_components\": {},\n  \"target_generated_components\": {},\n  \"expected_components\": {},\n  \"component_matches\": {},\n  \"component_missing\": {},\n  \"component_match_ready\": {},\n  \"parent_visual_template_roles\": {},\n  \"expected_visual_roles\": {},\n  \"visual_role_missing\": {},\n  \"visual_role_match_ready\": {},\n  \"parent_visual_tokens\": {},\n  \"target_visual_tokens\": {},\n  \"expected_visual_tokens\": {},\n  \"expected_visual_token_parent_missing\": {},\n  \"expected_visual_token_target_missing\": {},\n  \"expected_visual_token_match_ready\": {},\n  \"visual_token_matches\": {},\n  \"visual_token_missing\": {},\n  \"visual_token_match_ready\": {},\n  \"parent_fonts\": {},\n  \"target_fonts\": {},\n  \"expected_fonts\": {},\n  \"expected_font_parent_missing\": {},\n  \"expected_font_target_missing\": {},\n  \"expected_font_match_ready\": {},\n  \"font_matches\": {},\n  \"font_missing\": {},\n  \"font_match_ready\": {},\n  \"parent_structure_signatures\": {},\n  \"target_structure_signatures\": {},\n  \"expected_structures\": {},\n  \"expected_structure_parent_missing\": {},\n  \"expected_structure_target_missing\": {},\n  \"expected_structure_match_ready\": {},\n  \"structure_matches\": {},\n  \"structure_missing\": {},\n  \"structure_match_ready\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(style_match_ready),
        json_bool(style_match_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&style_template_package.display().to_string()),
        json_str(&package.style_tokens.display().to_string()),
        json_optional_str(
            package
                .visual_template_examples
                .as_ref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_layout_probe
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_visual_probe
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_pixel_probe
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(require_layout_probe),
        json_bool(require_visual_probe),
        json_bool(require_pixel_probe),
        json_bool(require_visual_tokens),
        json_bool(require_fonts),
        json_bool(require_structure),
        json_bool(require_visual_template),
        json_bool(layout_probe_ready),
        json_bool(visual_probe_ready),
        json_bool(pixel_probe_ready),
        json_bool(visual_template_ready),
        json_array(&style_components),
        json_array(&generated_components),
        json_array(&expected),
        json_array(&component_matches),
        json_array(&component_missing),
        json_bool(component_match_ready),
        json_array(&parent_visual_template_roles),
        json_array(&expected_roles),
        json_array(&visual_role_missing),
        json_bool(visual_role_match_ready),
        json_array(&style_visual_tokens),
        json_array(&generated_sprites),
        json_array(&expected_visual_token_check.expected),
        json_array(&expected_visual_token_check.parent_missing),
        json_array(&expected_visual_token_check.target_missing),
        json_bool(expected_visual_token_check.ready),
        json_array(&visual_token_matches),
        json_array(&visual_token_missing),
        json_bool(visual_token_match_ready),
        json_array(&style_fonts),
        json_array(&generated_fonts),
        json_array(&expected_font_check.expected),
        json_array(&expected_font_check.parent_missing),
        json_array(&expected_font_check.target_missing),
        json_bool(expected_font_check.ready),
        json_array(&font_matches),
        json_array(&font_missing),
        json_bool(font_match_ready),
        json_array(&style_structures),
        json_array(&generated_structures),
        json_array(&expected_structure_check.expected),
        json_array(&expected_structure_check.parent_missing),
        json_array(&expected_structure_check.target_missing),
        json_bool(expected_structure_check.ready),
        json_array(&structure_matches),
        json_array(&structure_missing),
        json_bool(structure_match_ready),
        json_array(&blockers),
        json_array(&questions),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not claim parent GUI style reuse from sprite/font token overlap alone; component_templates must match target interface output.".to_string(),
            "If expected components, sprites, fonts, or structures are missing, weak AI may revise structured gui_intent but must not handwrite .gui code.".to_string(),
            "Runtime style acceptance can require layout, visual, pixel, visual-token, font, and structure probes before playable delivery.".to_string(),
        ]),
    ))
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiRuntimeGeneratedStyleEvidence {
    pub(super) component_templates: Vec<String>,
    pub(super) sprites: Vec<String>,
    pub(super) fonts: Vec<String>,
    pub(super) structure_signatures: Vec<String>,
}

pub(super) fn gui_runtime_generated_style_evidence(
    mod_root: &Path,
) -> Result<GuiRuntimeGeneratedStyleEvidence, String> {
    let mut component_templates = BTreeSet::new();
    let mut sprites = BTreeSet::new();
    let mut fonts = BTreeSet::new();
    let mut structure_signatures = BTreeSet::new();
    for relative in
        collect_profile_files_relative(mod_root, &mod_root.join("interface"), &["gui"], 5000)?
    {
        let path = mod_root.join(slash_path_to_native(&relative));
        let text = read_utf8_lossy(&path)?;
        for component in gui_style_component_templates_from_text(&text) {
            component_templates.insert(component);
        }
        for sprite in parse_gui_sprite_refs(&text) {
            sprites.insert(sprite);
        }
        for font in parse_gui_font_refs(&text) {
            fonts.insert(font);
        }
        for signature in gui_style_structure_signatures_from_text(&text) {
            structure_signatures.insert(signature);
        }
    }
    Ok(GuiRuntimeGeneratedStyleEvidence {
        component_templates: component_templates.into_iter().collect(),
        sprites: sprites.into_iter().collect(),
        fonts: fonts.into_iter().collect(),
        structure_signatures: structure_signatures.into_iter().collect(),
    })
}

pub(super) fn gui_runtime_style_token_union(text: &str, keys: &[&str]) -> Vec<String> {
    let mut values = BTreeSet::new();
    for key in keys {
        for value in status_json_string_array_values(text, key) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                values.insert(trimmed.to_string());
            }
        }
    }
    values.into_iter().collect()
}

pub(super) fn gui_runtime_style_optional_token_match(
    parent_tokens: &[String],
    target_tokens: &[String],
    required: bool,
    cap: usize,
) -> (bool, Vec<String>, Vec<String>) {
    let parent = parent_tokens.iter().cloned().collect::<BTreeSet<_>>();
    let target = target_tokens.iter().cloned().collect::<BTreeSet<_>>();
    let mut matches = parent
        .iter()
        .filter(|token| target.contains(*token))
        .take(cap)
        .cloned()
        .collect::<Vec<_>>();
    matches.sort();
    matches.dedup();
    let mut missing = if required {
        parent
            .iter()
            .filter(|token| !target.contains(*token))
            .take(cap)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    missing.sort();
    missing.dedup();
    let ready = !required || (!parent.is_empty() && !target.is_empty() && !matches.is_empty());
    (ready, matches, missing)
}

#[derive(Clone, Debug, Default)]
pub(super) struct GuiRuntimeExpectedTokenMatch {
    pub(super) expected: Vec<String>,
    pub(super) parent_missing: Vec<String>,
    pub(super) target_missing: Vec<String>,
    pub(super) ready: bool,
}

pub(super) fn gui_runtime_style_expected_token_match(
    parent_tokens: &[String],
    target_tokens: &[String],
    expected_tokens: &[String],
    cap: usize,
) -> GuiRuntimeExpectedTokenMatch {
    let mut expected = expected_tokens
        .iter()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    expected.sort();
    expected.dedup();
    let parent = parent_tokens.iter().cloned().collect::<BTreeSet<_>>();
    let target = target_tokens.iter().cloned().collect::<BTreeSet<_>>();
    let mut parent_missing = expected
        .iter()
        .filter(|token| !parent.contains(token.as_str()))
        .take(cap)
        .cloned()
        .collect::<Vec<_>>();
    parent_missing.sort();
    parent_missing.dedup();
    let mut target_missing = expected
        .iter()
        .filter(|token| !target.contains(token.as_str()))
        .take(cap)
        .cloned()
        .collect::<Vec<_>>();
    target_missing.sort();
    target_missing.dedup();
    let ready = expected.is_empty() || parent_missing.is_empty() && target_missing.is_empty();
    GuiRuntimeExpectedTokenMatch {
        expected,
        parent_missing,
        target_missing,
        ready,
    }
}

pub(super) fn gui_runtime_missing_style_match_report_json(
    mod_root: &Path,
    output: &Path,
    workflow_dir: Option<&Path>,
) -> String {
    let questions = vec![
        "Provide --style-template-package <gui_style_template_package.json> or --workflow-dir containing gui_style_template_package/gui_style_template_package.json before runtime style acceptance.".to_string(),
    ];
    let blockers = vec!["style_template_package_required_for_runtime_style_match".to_string()];
    let next_commands = vec![
        format!(
            "hoi4skill gui-style-template --parent-mod <parent mod> --output-dir <workflow>/gui_style_template --output <workflow>/gui_style_template.json"
        ),
        format!(
            "hoi4skill gui-runtime-evidence-collect --mod-root {} --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --runtime-launch-plan <launch.json> --runtime-runner <runner.json> --style-template-package <gui_style_template_package.json> --require-style-match --require-passed --output {}",
            mod_root.display(),
            output.display(),
        ),
    ];
    let objective = [gui_request_acceptance_item_json(
            "style_template_package",
            "Runtime style match requires a validated parent GUI style template package.",
            false,
            "gui_style_template_package.json",
        ),
        gui_request_acceptance_item_json(
            "no_guessed_style",
            "CLI blocks instead of guessing parent GUI sprites, fonts, structures, or component templates.",
            true,
            "safe_blocked",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"status\": \"blocked_style_template_package\",\n  \"ok\": false,\n  \"style_match_ready\": false,\n  \"mod_root\": {},\n  \"workflow_dir\": {},\n  \"style_template_package\": null,\n  \"output\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&mod_root.display().to_string()),
        json_optional_str(workflow_dir.map(|path| path.display().to_string()).as_deref()),
        json_str(&output.display().to_string()),
        json_array(&blockers),
        json_array(&questions),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not let weak AI claim runtime GUI style reuse without a parent style template package.".to_string(),
            "Do not invent parent sprites, fonts, structures, or component templates when the style package is missing.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_layout_probe_report_json(
    mod_root: &Path,
    interface_files: &[PathBuf],
    window_name: Option<&str>,
    expected_widgets: &[String],
) -> Result<String, String> {
    let mut widgets = Vec::new();
    for path in interface_files {
        let text = read_utf8_lossy(path)?;
        let relative = if path.starts_with(mod_root) {
            relative_slash_path(mod_root, path)
        } else {
            path.display().to_string().replace('\\', "/")
        };
        widgets.extend(parse_gui_layout_widgets(&text, &relative));
    }
    let window_found = window_name
        .map(|name| {
            widgets.iter().any(|widget| {
                widget.control_type == "containerWindowType" && widget.name.as_deref() == Some(name)
            })
        })
        .unwrap_or(true);
    let missing_widgets = expected_widgets
        .iter()
        .filter(|expected| {
            !widgets
                .iter()
                .any(|widget| widget.name.as_deref() == Some(expected.as_str()))
        })
        .cloned()
        .collect::<Vec<_>>();
    let target_widgets = widgets
        .iter()
        .filter(|widget| {
            widget
                .name
                .as_ref()
                .is_some_and(|name| expected_widgets.iter().any(|expected| expected == name))
        })
        .cloned()
        .collect::<Vec<_>>();
    let layout_issues = gui_output_layout_issues(&widgets);
    let target_rects_ready = expected_widgets.is_empty()
        || (missing_widgets.is_empty()
            && target_widgets.iter().all(gui_layout_widget_has_click_point));
    let layout_probe_ready = window_found
        && missing_widgets.is_empty()
        && layout_issues.is_empty()
        && target_rects_ready;
    let status = if layout_probe_ready {
        "layout_probe_ready"
    } else if !window_found {
        "blocked_missing_window_layout"
    } else if !missing_widgets.is_empty() {
        "blocked_missing_widget_layout"
    } else if !target_rects_ready {
        "blocked_missing_widget_rect"
    } else {
        "blocked_layout_issues"
    };
    let mut blockers = Vec::new();
    if !window_found {
        blockers.push("missing_window_layout".to_string());
    }
    for missing in &missing_widgets {
        blockers.push(format!("missing_widget_layout:{missing}"));
    }
    if !target_rects_ready {
        blockers.push("expected_widget_missing_click_point".to_string());
    }
    blockers.extend(layout_issues.iter().cloned());
    let objective = [gui_request_acceptance_item_json(
            "window_layout",
            "Generated GUI window exists in interface layout when a window name is supplied.",
            window_found,
            "containerWindowType.name",
        ),
        gui_request_acceptance_item_json(
            "target_widget_layout",
            "Every expected widget has a matching interface control name.",
            missing_widgets.is_empty(),
            "expected_widget names",
        ),
        gui_request_acceptance_item_json(
            "target_click_rect",
            "Expected widgets have position and size so click coordinates can be planned.",
            target_rects_ready,
            "position + size",
        ),
        gui_request_acceptance_item_json(
            "layout_static_audit",
            "Interface layout has no duplicate names, invalid sizes, negative positions, or obvious overlap.",
            layout_issues.is_empty(),
            "gui_output_layout_issues",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"layout_probe_ready\": {},\n  \"mod_root\": {},\n  \"window_name\": {},\n  \"interface_files\": {},\n  \"expected_widgets\": {},\n  \"widget_count\": {},\n  \"target_widget_count\": {},\n  \"window_found\": {},\n  \"missing_widgets\": {},\n  \"target_rects_ready\": {},\n  \"layout_issues\": {},\n  \"widgets\": {},\n  \"click_targets\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(layout_probe_ready),
        json_bool(layout_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(window_name),
        json_array(
            &interface_files
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
        ),
        json_array(expected_widgets),
        widgets.len(),
        target_widgets.len(),
        json_bool(window_found),
        json_array(&missing_widgets),
        json_bool(target_rects_ready),
        json_array(&layout_issues),
        gui_layout_widgets_json(&widgets),
        gui_layout_widgets_json(&target_widgets),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not plan or execute clicks for widgets without position and size.".to_string(),
            "Repair layout issues before runtime visual or click acceptance.".to_string(),
            "If a target widget is absent from interface/*.gui, rerun apply-gui-intent rather than guessing coordinates.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_click_plan_report_json(
    mod_root: &Path,
    layout_probe: &Path,
    runtime_session_plan: Option<&Path>,
    target_widget: Option<&str>,
    after_log: Option<&Path>,
    after_screenshot: Option<&Path>,
    capture_after_screenshot: bool,
    require_session_plan: bool,
    execute: bool,
) -> Result<String, String> {
    let session_text = read_optional_existing_report(runtime_session_plan)?;
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let layout_text = read_utf8_lossy(layout_probe)?;
    let layout_ready = status_json_string_field(&layout_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_layout_probe.v1")
        && status_json_top_level_bool_field_has_value(&layout_text, "layout_probe_ready", true);
    let resolved_target_widget = target_widget
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&session_text, "click_target"));
    let target = json_objects_in_array_field(&layout_text, "click_targets")
        .into_iter()
        .find(|object| {
            status_json_string_field(object, "name").as_deref() == resolved_target_widget.as_deref()
        });
    let click_x = target
        .as_deref()
        .and_then(|object| status_json_i64_field(object, "click_x"));
    let click_y = target
        .as_deref()
        .and_then(|object| status_json_i64_field(object, "click_y"));
    let target_found = target.is_some();
    let coordinate_ready = click_x.is_some() && click_y.is_some();
    let mut execute_error = None;
    let mut after_screenshot_error = None;
    let mut executed = false;
    let post_click_evidence_planned = after_log.is_some() || after_screenshot.is_some();
    if execute && layout_ready && coordinate_ready {
        if let (Some(x), Some(y)) = (click_x, click_y) {
            match execute_windows_mouse_click(x, y) {
                Ok(()) => {
                    executed = true;
                    if capture_after_screenshot {
                        if let Some(path) = after_screenshot {
                            after_screenshot_error = capture_primary_screen_to_png(path).err();
                        }
                    }
                }
                Err(error) => execute_error = Some(error),
            }
        }
    }
    if execute && after_screenshot_error.is_some() {
        executed = false;
    }
    let target_named = resolved_target_widget
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let click_plan_ready = session_plan_ready
        && layout_ready
        && target_named
        && target_found
        && coordinate_ready
        && (!execute || executed && post_click_evidence_planned);
    let status = if click_plan_ready && execute {
        "click_executed"
    } else if click_plan_ready {
        "click_plan_ready"
    } else if !session_plan_ready {
        "blocked_session_plan_not_ready"
    } else if !layout_ready {
        "blocked_layout_probe_not_ready"
    } else if !target_named || !target_found {
        "blocked_target_widget_missing"
    } else {
        "blocked_target_coordinate_missing"
    };
    let mut blockers = Vec::new();
    if !layout_ready {
        blockers.push("layout_probe_ready=false".to_string());
    }
    if !session_plan_ready {
        blockers.push("gui_runtime_session_plan.session_plan_ready=true".to_string());
    }
    if !target_named {
        blockers.push("target_widget_required_for_click_plan".to_string());
    }
    if !target_found {
        blockers.push(format!(
            "target_widget_missing:{}",
            resolved_target_widget.as_deref().unwrap_or("<missing>")
        ));
    }
    if !coordinate_ready {
        blockers.push(format!(
            "target_widget_missing_click_coordinate:{}",
            resolved_target_widget.as_deref().unwrap_or("<missing>")
        ));
    }
    if let Some(error) = &execute_error {
        blockers.push(format!("click_execute_failed:{error}"));
    }
    if execute && !post_click_evidence_planned {
        blockers.push("post_click_evidence_destination_missing".to_string());
    }
    if let Some(error) = &after_screenshot_error {
        blockers.push(format!("post_click_screenshot_capture_failed:{error}"));
    }
    let objective = [gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, click planning is tied to a ready runtime session plan.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "layout_probe",
            "Layout probe is ready before click planning.",
            layout_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "target_widget",
            "Target widget is present in click_targets.",
            target_named && target_found,
            "click_targets.name",
        ),
        gui_request_acceptance_item_json(
            "click_coordinate",
            "Target widget has computed center click coordinates.",
            coordinate_ready,
            "click_x + click_y",
        ),
        gui_request_acceptance_item_json(
            "execute_status",
            "If execution was requested, Windows click command completed.",
            !execute || executed,
            "execute + executed",
        ),
        gui_request_acceptance_item_json(
            "post_click_evidence_contract",
            "Executed clicks declare where post-click log or screenshot evidence will be collected.",
            !execute || post_click_evidence_planned,
            "after_log or after_screenshot",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"click_plan_ready\": {},\n  \"require_session_plan\": {},\n  \"session_plan_ready\": {},\n  \"executed\": {},\n  \"execute_error\": {},\n  \"post_click_evidence_planned\": {},\n  \"after_log\": {},\n  \"after_screenshot\": {},\n  \"capture_after_screenshot\": {},\n  \"after_screenshot_capture_error\": {},\n  \"mod_root\": {},\n  \"runtime_session_plan\": {},\n  \"layout_probe\": {},\n  \"target_widget\": {},\n  \"target_found\": {},\n  \"coordinate_ready\": {},\n  \"click_x\": {},\n  \"click_y\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(click_plan_ready),
        json_bool(click_plan_ready),
        json_bool(require_session_plan),
        json_bool(session_plan_ready),
        json_bool(executed),
        json_optional_str(execute_error.as_deref()),
        json_bool(post_click_evidence_planned),
        json_optional_str(after_log.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(after_screenshot.map(|path| path.display().to_string()).as_deref()),
        json_bool(capture_after_screenshot),
        json_optional_str(after_screenshot_error.as_deref()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&layout_probe.display().to_string()),
        json_optional_str(resolved_target_widget.as_deref()),
        json_bool(target_found),
        json_bool(coordinate_ready),
        click_x
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        click_y
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not execute clicks unless layout_probe_ready=true and the target widget has a computed center point.".to_string(),
            "Use dry-run click plans by default; --execute is reserved for intentional local playtest automation.".to_string(),
            "After executing, rerun gui-runtime-click-probe with post-click logs before accepting runtime evidence.".to_string(),
        ]),
    ))
}

#[derive(Clone, Debug)]
pub(super) struct GuiDecodedPng {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
}

#[derive(Clone, Debug)]
pub(super) struct GuiPixelTarget {
    pub(super) name: String,
    pub(super) x: i64,
    pub(super) y: i64,
    pub(super) width: i64,
    pub(super) height: i64,
}

#[derive(Clone, Debug)]
pub(super) struct GuiPixelRegionProbe {
    pub(super) target: GuiPixelTarget,
    pub(super) within_screenshot: bool,
    pub(super) sample_count: usize,
    pub(super) opaque_pixels: usize,
    pub(super) nonblank_pixels: usize,
    pub(super) opaque_ratio: f64,
    pub(super) nonblank_ratio: f64,
    pub(super) color_range: u8,
    pub(super) ready: bool,
    pub(super) blockers: Vec<String>,
}

pub(super) fn gui_runtime_pixel_probe_report_json(
    mod_root: &Path,
    screenshot: &Path,
    layout_probe: &Path,
    target_widgets: &[String],
    min_opaque_ratio: f64,
    min_color_range: u8,
) -> Result<String, String> {
    let layout_text = read_utf8_lossy(layout_probe)?;
    let layout_ready = status_json_string_field(&layout_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_layout_probe.v1")
        && status_json_top_level_bool_field_has_value(&layout_text, "layout_probe_ready", true);
    let mut targets = gui_pixel_targets_from_layout_probe(&layout_text, target_widgets);
    targets.sort_by(|left, right| left.name.cmp(&right.name));
    targets.dedup_by(|left, right| left.name == right.name);
    let screenshot_exists = screenshot.is_file();
    let decoded = if screenshot_exists {
        decode_gui_runtime_png(screenshot).ok()
    } else {
        None
    };
    let decode_ready = decoded.is_some();
    let region_probes = decoded
        .as_ref()
        .map(|image| {
            targets
                .iter()
                .map(|target| {
                    gui_pixel_probe_region(image, target.clone(), min_opaque_ratio, min_color_range)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let target_ready = !targets.is_empty();
    let regions_ready = target_ready && region_probes.iter().all(|probe| probe.ready);
    let pixel_probe_ready = layout_ready && screenshot_exists && decode_ready && regions_ready;
    let mut blockers = Vec::new();
    if !layout_ready {
        blockers.push("layout_probe_ready=false".to_string());
    }
    if !screenshot_exists {
        blockers.push("screenshot_missing".to_string());
    }
    if screenshot_exists && !decode_ready {
        blockers.push("screenshot_png_decode_failed".to_string());
    }
    if !target_ready {
        blockers.push("pixel_probe_target_missing".to_string());
    }
    for probe in &region_probes {
        blockers.extend(probe.blockers.iter().cloned());
    }
    blockers.sort();
    blockers.dedup();
    let status = if pixel_probe_ready {
        "pixel_probe_ready"
    } else if !layout_ready {
        "blocked_layout_probe_not_ready"
    } else if !screenshot_exists {
        "blocked_missing_screenshot"
    } else if !decode_ready {
        "blocked_screenshot_decode_failed"
    } else if !target_ready {
        "blocked_missing_pixel_targets"
    } else {
        "blocked_target_pixels_not_visible"
    };
    let objective = [gui_request_acceptance_item_json(
            "layout_probe",
            "Layout probe is ready before pixel probing.",
            layout_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_decode",
            "Runtime screenshot is a readable PNG image.",
            screenshot_exists && decode_ready,
            "screenshot png decode",
        ),
        gui_request_acceptance_item_json(
            "target_regions",
            "At least one target widget rectangle is available for pixel probing.",
            target_ready,
            "layout_probe.click_targets",
        ),
        gui_request_acceptance_item_json(
            "visible_pixels",
            "Every target region is inside the screenshot and has non-empty/non-flat pixel evidence.",
            regions_ready,
            "region opaque ratio + color range",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"pixel_probe_ready\": {},\n  \"mod_root\": {},\n  \"screenshot\": {},\n  \"layout_probe\": {},\n  \"layout_probe_ready\": {},\n  \"screenshot_exists\": {},\n  \"decode_ready\": {},\n  \"image\": {},\n  \"target_widgets\": {},\n  \"min_opaque_ratio\": {},\n  \"min_color_range\": {},\n  \"regions\": [\n{}\n  ],\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(pixel_probe_ready),
        json_bool(pixel_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&screenshot.display().to_string()),
        json_str(&layout_probe.display().to_string()),
        json_bool(layout_ready),
        json_bool(screenshot_exists),
        json_bool(decode_ready),
        decoded
            .as_ref()
            .map(|image| format!(
                "{{\"format\": \"png\", \"width\": {}, \"height\": {}}}",
                image.width, image.height
            ))
            .unwrap_or_else(|| "null".to_string()),
        json_array(target_widgets),
        min_opaque_ratio,
        min_color_range,
        gui_pixel_region_probes_json(&region_probes),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim pixel-level GUI visibility while pixel_probe_ready=false.".to_string(),
            "A target region outside the screenshot means the GUI is not correctly framed for runtime acceptance.".to_string(),
            "Flat or blank target regions need a new screenshot, corrected layout, or a visible widget style before passing.".to_string(),
        ]),
    ))
}

pub(super) fn gui_pixel_targets_from_layout_probe(
    layout_text: &str,
    requested_targets: &[String],
) -> Vec<GuiPixelTarget> {
    json_objects_in_array_field(layout_text, "click_targets")
        .into_iter()
        .filter_map(|object| {
            let name = status_json_string_field(&object, "name")?;
            if !requested_targets.is_empty() && !requested_targets.iter().any(|item| item == &name)
            {
                return None;
            }
            Some(GuiPixelTarget {
                name,
                x: status_json_i64_field(&object, "x")?,
                y: status_json_i64_field(&object, "y")?,
                width: status_json_i64_field(&object, "width")?,
                height: status_json_i64_field(&object, "height")?,
            })
        })
        .collect()
}

pub(super) fn gui_pixel_probe_region(
    image: &GuiDecodedPng,
    target: GuiPixelTarget,
    min_opaque_ratio: f64,
    min_color_range: u8,
) -> GuiPixelRegionProbe {
    let within_screenshot = target.x >= 0
        && target.y >= 0
        && target.width > 0
        && target.height > 0
        && target.x + target.width <= image.width as i64
        && target.y + target.height <= image.height as i64;
    let x0 = target.x.max(0).min(image.width as i64) as u32;
    let y0 = target.y.max(0).min(image.height as i64) as u32;
    let x1 = (target.x + target.width).max(0).min(image.width as i64) as u32;
    let y1 = (target.y + target.height).max(0).min(image.height as i64) as u32;
    let mut sample_count = 0usize;
    let mut opaque_pixels = 0usize;
    let mut nonblank_pixels = 0usize;
    let mut min_channel = u8::MAX;
    let mut max_channel = 0u8;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y as usize * image.width as usize) + x as usize) * 4;
            let r = image.rgba[idx];
            let g = image.rgba[idx + 1];
            let b = image.rgba[idx + 2];
            let a = image.rgba[idx + 3];
            sample_count += 1;
            if a > 0 {
                opaque_pixels += 1;
            }
            if a > 0 && (r > 8 || g > 8 || b > 8) {
                nonblank_pixels += 1;
            }
            min_channel = min_channel.min(r).min(g).min(b);
            max_channel = max_channel.max(r).max(g).max(b);
        }
    }
    let opaque_ratio = if sample_count == 0 {
        0.0
    } else {
        opaque_pixels as f64 / sample_count as f64
    };
    let nonblank_ratio = if sample_count == 0 {
        0.0
    } else {
        nonblank_pixels as f64 / sample_count as f64
    };
    let color_range = max_channel.saturating_sub(min_channel);
    let mut blockers = Vec::new();
    if !within_screenshot {
        blockers.push(format!("pixel_target_outside_screenshot:{}", target.name));
    }
    if sample_count == 0 {
        blockers.push(format!("pixel_target_empty_sample:{}", target.name));
    }
    if opaque_ratio < min_opaque_ratio {
        blockers.push(format!(
            "pixel_target_opaque_ratio_low:{}:{:.4}",
            target.name, opaque_ratio
        ));
    }
    if color_range < min_color_range {
        blockers.push(format!(
            "pixel_target_color_range_low:{}:{}",
            target.name, color_range
        ));
    }
    let ready = blockers.is_empty();
    GuiPixelRegionProbe {
        target,
        within_screenshot,
        sample_count,
        opaque_pixels,
        nonblank_pixels,
        opaque_ratio,
        nonblank_ratio,
        color_range,
        ready,
        blockers,
    }
}

pub(super) fn gui_pixel_region_probes_json(probes: &[GuiPixelRegionProbe]) -> String {
    probes
        .iter()
        .map(|probe| {
            format!(
                "    {{\"target_widget\": {}, \"x\": {}, \"y\": {}, \"width\": {}, \"height\": {}, \"within_screenshot\": {}, \"sample_count\": {}, \"opaque_pixels\": {}, \"nonblank_pixels\": {}, \"opaque_ratio\": {:.6}, \"nonblank_ratio\": {:.6}, \"color_range\": {}, \"ready\": {}, \"blockers\": {}}}",
                json_str(&probe.target.name),
                probe.target.x,
                probe.target.y,
                probe.target.width,
                probe.target.height,
                json_bool(probe.within_screenshot),
                probe.sample_count,
                probe.opaque_pixels,
                probe.nonblank_pixels,
                probe.opaque_ratio,
                probe.nonblank_ratio,
                probe.color_range,
                json_bool(probe.ready),
                json_array(&probe.blockers),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n")
}

pub(super) fn decode_gui_runtime_png(path: &Path) -> Result<GuiDecodedPng, String> {
    let file = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let reader = std::io::BufReader::new(file);
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("decode png {}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("read png frame {}: {e}", path.display()))?;
    let data = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in data.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for value in data {
                out.extend_from_slice(&[*value, *value, *value, 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in data.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Indexed => {
            return Err("indexed png was not expanded by decoder".to_string());
        }
    };
    Ok(GuiDecodedPng {
        width: info.width,
        height: info.height,
        rgba,
    })
}

pub(super) fn gui_layout_widget_has_click_point(widget: &GuiLayoutWidget) -> bool {
    matches!(
        (widget.x, widget.y, widget.width, widget.height),
        (Some(_), Some(_), Some(width), Some(height)) if width > 0 && height > 0
    )
}

pub(super) fn gui_layout_widget_click_point(widget: &GuiLayoutWidget) -> Option<(i32, i32)> {
    let (Some(x), Some(y), Some(width), Some(height)) =
        (widget.x, widget.y, widget.width, widget.height)
    else {
        return None;
    };
    if width <= 0 || height <= 0 {
        return None;
    }
    Some((x + width / 2, y + height / 2))
}

pub(super) fn gui_layout_widgets_json(widgets: &[GuiLayoutWidget]) -> String {
    let entries = widgets
        .iter()
        .take(200)
        .map(|widget| {
            let (click_x, click_y) = gui_layout_widget_click_point(widget)
                .map(|(x, y)| (x.to_string(), y.to_string()))
                .unwrap_or_else(|| ("null".to_string(), "null".to_string()));
            format!(
                "    {{\"relative_path\": {}, \"control_type\": {}, \"name\": {}, \"line\": {}, \"x\": {}, \"y\": {}, \"width\": {}, \"height\": {}, \"click_x\": {}, \"click_y\": {}}}",
                json_str(&widget.relative_path),
                json_str(&widget.control_type),
                json_optional_str(widget.name.as_deref()),
                widget.line,
                gui_optional_i32_json(widget.x),
                gui_optional_i32_json(widget.y),
                gui_optional_i32_json(widget.width),
                gui_optional_i32_json(widget.height),
                click_x,
                click_y,
            )
        })
        .collect::<Vec<_>>();
    if entries.is_empty() {
        "[]".to_string()
    } else {
        format!("[\n{}\n  ]", entries.join(",\n"))
    }
}

pub(super) fn gui_optional_i32_json(value: Option<i32>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

pub(super) fn execute_windows_mouse_click(x: i64, y: i64) -> Result<(), String> {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class M {{ [DllImport(\"user32.dll\")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, UIntPtr dwExtraInfo); }}'; \
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point({x},{y}); \
[M]::mouse_event(0x0002,0,0,0,[UIntPtr]::Zero); \
Start-Sleep -Milliseconds 60; \
[M]::mouse_event(0x0004,0,0,0,[UIntPtr]::Zero);"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell click: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("powershell click exited with {status}"))
    }
}

pub(super) fn gui_runtime_click_probe_report_json(
    mod_root: &Path,
    target_widget: Option<&str>,
    click_plan: Option<&Path>,
    require_executed_click: bool,
    click_evidence: &str,
    before_log: Option<&Path>,
    after_log: Option<&Path>,
    require_log_change: bool,
) -> String {
    let target_ready = target_widget.is_some_and(|value| !value.trim().is_empty());
    let evidence_ready = !click_evidence.trim().is_empty()
        && target_widget
            .map(|target| {
                click_evidence
                    .to_lowercase()
                    .contains(&target.to_lowercase())
            })
            .unwrap_or(false);
    let click_plan_text = click_plan
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let click_plan_schema_ok = click_plan_text.is_empty()
        || status_json_string_field(&click_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_click_plan.v1");
    let click_plan_ready = !click_plan_text.is_empty()
        && status_json_top_level_bool_field_has_value(&click_plan_text, "click_plan_ready", true);
    let click_plan_executed = !click_plan_text.is_empty()
        && status_json_top_level_bool_field_has_value(&click_plan_text, "executed", true);
    let click_plan_target = if click_plan_text.is_empty() {
        None
    } else {
        top_level_json_string_field(&click_plan_text, "target_widget")
    };
    let click_plan_target_matches = !require_executed_click
        || target_widget
            .zip(click_plan_target.as_deref())
            .is_some_and(|(target, planned)| target == planned);
    let executed_click_ready = !require_executed_click
        || click_plan_schema_ok
            && click_plan_ready
            && click_plan_executed
            && click_plan_target_matches;
    let before_text = before_log
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let after_text = after_log
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let after_log_exists = after_log.is_some_and(|path| path.is_file());
    let log_change_ok = if require_log_change {
        after_log_exists && before_text != after_text
    } else {
        after_log.map(|path| path.is_file()).unwrap_or(true)
    };
    let after_lower = after_text.to_lowercase();
    let after_log_gui_error_free =
        after_text.is_empty() || !gui_runtime_text_contains_gui_error_keyword(&after_lower);
    let click_probe_ready = target_ready
        && evidence_ready
        && executed_click_ready
        && log_change_ok
        && after_log_gui_error_free;
    let status = if click_probe_ready {
        "click_probe_ready"
    } else if !executed_click_ready {
        "blocked_click_plan_not_executed"
    } else if !target_ready {
        "blocked_missing_click_target"
    } else if !evidence_ready {
        "blocked_click_evidence_not_targeted"
    } else if !log_change_ok {
        "blocked_missing_click_log_change"
    } else {
        "blocked_click_added_gui_error"
    };
    let mut blockers = Vec::new();
    if !target_ready {
        blockers.push("missing_target_widget".to_string());
    }
    if !evidence_ready {
        blockers.push("click_evidence_must_name_target_widget".to_string());
    }
    if require_executed_click && !click_plan_schema_ok {
        blockers.push("click_plan_schema_invalid".to_string());
    }
    if require_executed_click && !click_plan_ready {
        blockers.push("click_plan_ready_required".to_string());
    }
    if require_executed_click && !click_plan_executed {
        blockers.push("click_plan_executed_required".to_string());
    }
    if require_executed_click && !click_plan_target_matches {
        blockers.push("click_plan_target_mismatch".to_string());
    }
    if !log_change_ok {
        blockers.push("required_click_log_change_missing".to_string());
    }
    if !after_log_gui_error_free {
        blockers.push("post_click_log_contains_gui_error".to_string());
    }
    let objective = [gui_request_acceptance_item_json(
            "click_target",
            "A concrete widget/button target is named for runtime click acceptance.",
            target_ready,
            "target_widget",
        ),
        gui_request_acceptance_item_json(
            "targeted_click_evidence",
            "Click evidence text names the target widget so generic prose cannot pass.",
            evidence_ready,
            "click_evidence contains target_widget",
        ),
        gui_request_acceptance_item_json(
            "executed_click_plan",
            "When required, click evidence is tied to an executed click plan for the same target widget.",
            executed_click_ready,
            "gui_runtime_click_plan.executed + target_widget",
        ),
        gui_request_acceptance_item_json(
            "post_click_log",
            "Post-click log evidence exists when requested and does not add known GUI errors.",
            log_change_ok && after_log_gui_error_free,
            "before_log/after_log",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_click_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"click_probe_ready\": {},\n  \"mod_root\": {},\n  \"target_widget\": {},\n  \"click_plan\": {},\n  \"require_executed_click\": {},\n  \"click_plan_ready\": {},\n  \"click_plan_executed\": {},\n  \"click_plan_target\": {},\n  \"click_plan_target_matches\": {},\n  \"executed_click_ready\": {},\n  \"click_evidence\": {},\n  \"before_log\": {},\n  \"after_log\": {},\n  \"require_log_change\": {},\n  \"target_ready\": {},\n  \"evidence_ready\": {},\n  \"after_log_exists\": {},\n  \"log_change_ok\": {},\n  \"after_log_gui_error_free\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(click_probe_ready),
        json_bool(click_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(target_widget),
        json_optional_str(click_plan.map(|path| path.display().to_string()).as_deref()),
        json_bool(require_executed_click),
        json_bool(click_plan_ready),
        json_bool(click_plan_executed),
        json_optional_str(click_plan_target.as_deref()),
        json_bool(click_plan_target_matches),
        json_bool(executed_click_ready),
        json_str(click_evidence),
        json_optional_str(before_log.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(after_log.map(|path| path.display().to_string()).as_deref()),
        json_bool(require_log_change),
        json_bool(target_ready),
        json_bool(evidence_ready),
        json_bool(after_log_exists),
        json_bool(log_change_ok),
        json_bool(after_log_gui_error_free),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not accept generic click prose; the clicked widget id must be named.".to_string(),
            "If clicking should change logs or state, provide before/after evidence and require log change.".to_string(),
            "Post-click GUI errors must be fixed before runtime acceptance.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_state_probe_report_json(
    mod_root: &Path,
    runtime_session_plan: Option<&Path>,
    target_widget: Option<&str>,
    before_log: Option<&Path>,
    after_log: Option<&Path>,
    before_screenshot: Option<&Path>,
    after_screenshot: Option<&Path>,
    expected_tokens: &[String],
    require_session_plan: bool,
) -> String {
    let session_text = read_optional_existing_report(runtime_session_plan).unwrap_or_default();
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let before_log_text = before_log
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let after_log_text = after_log
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let before_log_exists = before_log.is_some_and(|path| path.is_file());
    let after_log_exists = after_log.is_some_and(|path| path.is_file());
    let log_pair_ready = before_log_exists && after_log_exists;
    let log_changed = log_pair_ready && before_log_text != after_log_text;
    let after_lower = after_log_text.to_ascii_lowercase();
    let after_log_gui_error_free = !gui_runtime_text_contains_gui_error_keyword(&after_lower);
    let expected_token_hits = expected_tokens
        .iter()
        .filter(|token| !token.trim().is_empty() && after_log_text.contains(token.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let expected_tokens_ready =
        expected_tokens.is_empty() || expected_token_hits.len() == expected_tokens.len();
    let before_screenshot_hash = before_screenshot.and_then(gui_file_hash_hex);
    let after_screenshot_hash = after_screenshot.and_then(gui_file_hash_hex);
    let screenshot_pair_ready = before_screenshot_hash.is_some() && after_screenshot_hash.is_some();
    let screenshot_changed =
        screenshot_pair_ready && before_screenshot_hash != after_screenshot_hash;
    let machine_change_observed =
        log_changed || screenshot_changed || !expected_token_hits.is_empty();
    let target_ready = target_widget.is_some_and(|value| !value.trim().is_empty());
    let state_probe_ready = session_plan_ready
        && target_ready
        && machine_change_observed
        && expected_tokens_ready
        && after_log_gui_error_free;
    let mut blockers = Vec::new();
    if !session_plan_ready {
        blockers.push("gui_runtime_session_plan.session_plan_ready=true".to_string());
    }
    if !target_ready {
        blockers.push("missing_target_widget".to_string());
    }
    if !machine_change_observed {
        blockers.push("post_click_state_change_not_observed".to_string());
    }
    if !expected_tokens_ready {
        for token in expected_tokens {
            if !expected_token_hits.iter().any(|hit| hit == token) {
                blockers.push(format!("expected_state_token_missing:{token}"));
            }
        }
    }
    if !after_log_gui_error_free {
        blockers.push("after_log_contains_gui_runtime_error".to_string());
    }
    blockers.sort();
    blockers.dedup();
    let status = if state_probe_ready {
        "state_probe_ready"
    } else if !session_plan_ready {
        "blocked_session_plan_not_ready"
    } else if !target_ready {
        "blocked_missing_target_widget"
    } else if !machine_change_observed {
        "blocked_no_post_click_state_change"
    } else if !expected_tokens_ready {
        "blocked_missing_expected_state_token"
    } else {
        "blocked_after_click_gui_errors"
    };
    let objective = [
        gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, state probing is tied to a ready runtime session plan.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "target_widget",
            "Post-click state evidence is tied to a concrete widget id.",
            target_ready,
            "target_widget",
        ),
        gui_request_acceptance_item_json(
            "log_delta",
            "Before/after logs differ when both are supplied.",
            !log_pair_ready || log_changed,
            "before_log + after_log",
        ),
        gui_request_acceptance_item_json(
            "screenshot_delta",
            "Before/after screenshots differ when both are supplied.",
            !screenshot_pair_ready || screenshot_changed,
            "before_screenshot + after_screenshot",
        ),
        gui_request_acceptance_item_json(
            "expected_state_tokens",
            "Every expected state/log token is present after the click.",
            expected_tokens_ready,
            "expect_log_token",
        ),
        gui_request_acceptance_item_json(
            "machine_change_observed",
            "At least one machine-readable post-click state change was observed.",
            machine_change_observed,
            "log_delta or screenshot_delta or expected_state_token",
        ),
        gui_request_acceptance_item_json(
            "after_log_gui_error_free",
            "Post-click log contains no known GUI runtime errors.",
            after_log_gui_error_free,
            "after_log keyword probe",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_state_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"state_probe_ready\": {},\n  \"require_session_plan\": {},\n  \"session_plan_ready\": {},\n  \"mod_root\": {},\n  \"runtime_session_plan\": {},\n  \"target_widget\": {},\n  \"before_log\": {},\n  \"after_log\": {},\n  \"before_log_exists\": {},\n  \"after_log_exists\": {},\n  \"log_pair_ready\": {},\n  \"log_changed\": {},\n  \"before_screenshot\": {},\n  \"after_screenshot\": {},\n  \"before_screenshot_hash\": {},\n  \"after_screenshot_hash\": {},\n  \"screenshot_pair_ready\": {},\n  \"screenshot_changed\": {},\n  \"expected_tokens\": {},\n  \"expected_token_hits\": {},\n  \"expected_tokens_ready\": {},\n  \"machine_change_observed\": {},\n  \"after_log_gui_error_free\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(state_probe_ready),
        json_bool(state_probe_ready),
        json_bool(require_session_plan),
        json_bool(session_plan_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(target_widget),
        json_optional_str(before_log.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(after_log.map(|path| path.display().to_string()).as_deref()),
        json_bool(before_log_exists),
        json_bool(after_log_exists),
        json_bool(log_pair_ready),
        json_bool(log_changed),
        json_optional_str(
            before_screenshot
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            after_screenshot
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(before_screenshot_hash.as_deref()),
        json_optional_str(after_screenshot_hash.as_deref()),
        json_bool(screenshot_pair_ready),
        json_bool(screenshot_changed),
        json_array(expected_tokens),
        json_array(&expected_token_hits),
        json_bool(expected_tokens_ready),
        json_bool(machine_change_observed),
        json_bool(after_log_gui_error_free),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not accept post-click state evidence that is only prose; provide before/after logs, screenshots, or expected state tokens.".to_string(),
            "The clicked target widget must be named so AI cannot claim generic UI interaction.".to_string(),
            "Post-click GUI runtime errors block playable acceptance even when a state delta is observed.".to_string(),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_evidence_bundle_report_json(
    mod_root: &Path,
    runtime_session_plan: Option<&Path>,
    click_plan: Option<&Path>,
    click_probe: Option<&Path>,
    state_probe: Option<&Path>,
    runtime_style_match: Option<&Path>,
    target_widget: Option<&str>,
    before_log: Option<&Path>,
    after_log: Option<&Path>,
    before_screenshot: Option<&Path>,
    after_screenshot: Option<&Path>,
    expected_tokens: &[String],
    require_session_plan: bool,
    require_click_plan: bool,
    require_click_probe: bool,
    require_state_probe: bool,
    require_style_match: bool,
) -> String {
    let session_text = read_optional_existing_report(runtime_session_plan).unwrap_or_default();
    let click_plan_text = read_optional_existing_report(click_plan).unwrap_or_default();
    let click_probe_text = read_optional_existing_report(click_probe).unwrap_or_default();
    let state_probe_text = read_optional_existing_report(state_probe).unwrap_or_default();
    let style_match_text = read_optional_existing_report(runtime_style_match).unwrap_or_default();
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let click_plan_ready = click_plan
        .map(|_| {
            status_json_string_field(&click_plan_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_click_plan.v1")
                && status_json_top_level_bool_field_has_value(
                    &click_plan_text,
                    "click_plan_ready",
                    true,
                )
        })
        .unwrap_or(!require_click_plan);
    let click_probe_ready = click_probe
        .map(|_| {
            status_json_string_field(&click_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_click_probe.v1")
                && status_json_top_level_bool_field_has_value(
                    &click_probe_text,
                    "click_probe_ready",
                    true,
                )
        })
        .unwrap_or(!require_click_probe);
    let state_probe_ready = state_probe
        .map(|_| {
            status_json_string_field(&state_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_state_probe.v1")
                && status_json_top_level_bool_field_has_value(
                    &state_probe_text,
                    "state_probe_ready",
                    true,
                )
        })
        .unwrap_or(!require_state_probe);
    let style_match_ready = runtime_style_match
        .map(|_| {
            status_json_string_field(&style_match_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_style_match.v1")
                && status_json_top_level_bool_field_has_value(
                    &style_match_text,
                    "style_match_ready",
                    true,
                )
        })
        .unwrap_or(!require_style_match);
    let resolved_target_widget = target_widget
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| top_level_json_string_field(&state_probe_text, "target_widget"))
        .or_else(|| top_level_json_string_field(&click_probe_text, "target_widget"))
        .or_else(|| top_level_json_string_field(&click_plan_text, "target_widget"))
        .or_else(|| top_level_json_string_field(&session_text, "click_target"));
    let resolved_before_log = before_log
        .map(Path::to_path_buf)
        .or_else(|| status_json_string_field(&state_probe_text, "before_log").map(PathBuf::from))
        .or_else(|| status_json_string_field(&click_probe_text, "before_log").map(PathBuf::from))
        .or_else(|| status_json_string_field(&session_text, "baseline").map(PathBuf::from));
    let resolved_after_log = after_log
        .map(Path::to_path_buf)
        .or_else(|| status_json_string_field(&state_probe_text, "after_log").map(PathBuf::from))
        .or_else(|| status_json_string_field(&click_probe_text, "after_log").map(PathBuf::from))
        .or_else(|| status_json_string_field(&click_plan_text, "after_log").map(PathBuf::from))
        .or_else(|| status_json_string_field(&session_text, "error_log").map(PathBuf::from));
    let resolved_before_screenshot = before_screenshot.map(Path::to_path_buf).or_else(|| {
        status_json_string_field(&state_probe_text, "before_screenshot").map(PathBuf::from)
    });
    let resolved_after_screenshot = after_screenshot
        .map(Path::to_path_buf)
        .or_else(|| {
            status_json_string_field(&state_probe_text, "after_screenshot").map(PathBuf::from)
        })
        .or_else(|| {
            status_json_string_field(&click_plan_text, "after_screenshot").map(PathBuf::from)
        })
        .or_else(|| status_json_string_field(&session_text, "screenshot").map(PathBuf::from));
    let mut resolved_tokens = expected_tokens
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    for token in parse_json_string_array_field(&session_text, "expected_runtime_tokens") {
        push_capped_unique(&mut resolved_tokens, token, 24);
    }
    for token in parse_json_string_array_field(&state_probe_text, "expected_tokens") {
        push_capped_unique(&mut resolved_tokens, token, 24);
    }
    let before_log_text = resolved_before_log
        .as_deref()
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let after_log_text = resolved_after_log
        .as_deref()
        .map(read_utf8_lossy)
        .transpose()
        .unwrap_or_default()
        .unwrap_or_default();
    let before_log_exists = resolved_before_log.as_deref().is_some_and(Path::is_file);
    let after_log_exists = resolved_after_log.as_deref().is_some_and(Path::is_file);
    let log_pair_ready = before_log_exists && after_log_exists;
    let log_changed = log_pair_ready && before_log_text != after_log_text;
    let before_screenshot_hash = resolved_before_screenshot
        .as_deref()
        .and_then(gui_file_hash_hex);
    let after_screenshot_hash = resolved_after_screenshot
        .as_deref()
        .and_then(gui_file_hash_hex);
    let screenshot_pair_ready = before_screenshot_hash.is_some() && after_screenshot_hash.is_some();
    let screenshot_changed =
        screenshot_pair_ready && before_screenshot_hash != after_screenshot_hash;
    let expected_token_hits = resolved_tokens
        .iter()
        .filter(|token| !token.trim().is_empty() && after_log_text.contains(token.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    let expected_tokens_ready =
        resolved_tokens.is_empty() || expected_token_hits.len() == resolved_tokens.len();
    let state_probe_machine_change = status_json_top_level_bool_field_has_value(
        &state_probe_text,
        "machine_change_observed",
        true,
    );
    let click_probe_no_gui_errors = click_probe_text.is_empty()
        || status_json_top_level_bool_field_has_value(
            &click_probe_text,
            "after_log_gui_error_free",
            true,
        );
    let state_probe_no_gui_errors = state_probe_text.is_empty()
        || status_json_top_level_bool_field_has_value(
            &state_probe_text,
            "after_log_gui_error_free",
            true,
        );
    let after_lower = after_log_text.to_ascii_lowercase();
    let after_log_gui_error_free =
        after_log_text.is_empty() || !gui_runtime_text_contains_gui_error_keyword(&after_lower);
    let machine_change_observed = log_changed
        || screenshot_changed
        || !expected_token_hits.is_empty()
        || state_probe_machine_change;
    let target_ready = resolved_target_widget
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty() && !gui_intent_identifier_unsafe(value));
    let post_click_after_evidence_ready = after_log_exists
        || resolved_after_screenshot
            .as_deref()
            .is_some_and(Path::is_file);
    let bundle_ready = session_plan_ready
        && click_plan_ready
        && click_probe_ready
        && state_probe_ready
        && style_match_ready
        && target_ready
        && post_click_after_evidence_ready
        && machine_change_observed
        && expected_tokens_ready
        && after_log_gui_error_free
        && click_probe_no_gui_errors
        && state_probe_no_gui_errors;
    let status = if bundle_ready {
        "bundle_ready"
    } else if !session_plan_ready {
        "blocked_session_plan"
    } else if !click_plan_ready {
        "blocked_click_plan"
    } else if !click_probe_ready {
        "blocked_click_probe"
    } else if !state_probe_ready {
        "blocked_state_probe"
    } else if !style_match_ready {
        "blocked_style_match"
    } else if !target_ready {
        "blocked_target_widget"
    } else if !post_click_after_evidence_ready {
        "blocked_after_evidence"
    } else if !machine_change_observed {
        "blocked_machine_change"
    } else if !expected_tokens_ready {
        "blocked_expected_token"
    } else {
        "blocked_gui_runtime_error"
    };
    let mut blockers = Vec::new();
    if !session_plan_ready {
        blockers.push("gui_runtime_session_plan.session_plan_ready=true".to_string());
    }
    if !click_plan_ready {
        blockers.push("gui_runtime_click_plan.click_plan_ready=true".to_string());
    }
    if !click_probe_ready {
        blockers.push("gui_runtime_click_probe.click_probe_ready=true".to_string());
    }
    if !state_probe_ready {
        blockers.push("gui_runtime_state_probe.state_probe_ready=true".to_string());
    }
    if !style_match_ready {
        blockers.push("gui_runtime_style_match.style_match_ready=true".to_string());
    }
    if !target_ready {
        blockers.push("target_widget_required_for_bundle".to_string());
    }
    if !post_click_after_evidence_ready {
        blockers.push("post_click_after_evidence_required".to_string());
    }
    if !machine_change_observed {
        blockers.push("post_click_state_change_not_observed".to_string());
    }
    if !expected_tokens_ready {
        for token in resolved_tokens
            .iter()
            .filter(|token| !expected_token_hits.contains(token))
        {
            blockers.push(format!("expected_state_token_missing:{token}"));
        }
    }
    if !after_log_gui_error_free || !click_probe_no_gui_errors || !state_probe_no_gui_errors {
        blockers.push("after_log_contains_gui_runtime_error".to_string());
    }
    blockers.sort();
    blockers.dedup();
    let mut questions = Vec::new();
    if !target_ready {
        questions
            .push("Which concrete generated widget should the runtime bundle prove?".to_string());
    }
    if !post_click_after_evidence_ready {
        questions.push(
            "Where are the post-click error.log or screenshot files from the HOI4 run?".to_string(),
        );
    }
    if !machine_change_observed {
        questions.push(
            "Which before/after log, screenshot, or state token proves the clicked GUI control changed state?"
                .to_string(),
        );
    }
    if !style_match_ready {
        questions.push(
            "Which parent GUI component template should the generated runtime evidence prove?"
                .to_string(),
        );
    }
    let next_commands = vec![
        format!(
            "hoi4skill gui-runtime-state-probe --mod-root {} --target-widget {} --before-log {} --after-log {} --expect-log-token <state_token> --require-passed --output .hoi4skill/gui_runtime_state_probe.json",
            mod_root.display(),
            resolved_target_widget.as_deref().unwrap_or("<target_widget>"),
            resolved_before_log
                .as_deref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<before.log>".to_string()),
            resolved_after_log
                .as_deref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<after.log>".to_string()),
        ),
        format!(
            "hoi4skill gui-runtime-evidence-bundle --mod-root {} --runtime-session-plan <session.json> --click-plan <click_plan.json> --click-probe <click_probe.json> --state-probe <state_probe.json> --require-click-plan --require-click-probe --require-state-probe --require-passed --output .hoi4skill/gui_runtime_evidence_bundle.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-style-match --mod-root {} --style-template-package <gui_style_template_package.json> --runtime-layout-probe <layout_probe.json> --runtime-visual-probe <visual_probe.json> --runtime-pixel-probe <pixel_probe.json> --require-visual-probe --require-pixel-probe --require-visual-tokens --require-fonts --require-structure --require-passed --output .hoi4skill/gui_runtime_style_match.json",
            mod_root.display(),
        ),
    ];
    let objective = [gui_request_acceptance_item_json(
            "target_widget",
            "Runtime bundle names the exact GUI widget whose post-click behavior is being proven.",
            target_ready,
            "target_widget",
        ),
        gui_request_acceptance_item_json(
            "after_evidence",
            "Runtime bundle has post-click machine evidence from error.log or screenshot.",
            post_click_after_evidence_ready,
            "after_log or after_screenshot",
        ),
        gui_request_acceptance_item_json(
            "machine_change",
            "Runtime bundle proves a before/after state delta or expected token hit.",
            machine_change_observed,
            "log_changed + screenshot_changed + expected_token_hits + state_probe",
        ),
        gui_request_acceptance_item_json(
            "probe_reports",
            "Required session/click/state/style probe reports are ready before playable acceptance.",
            session_plan_ready
                && click_plan_ready
                && click_probe_ready
                && state_probe_ready
                && style_match_ready,
            "gui_runtime_*_probe reports + gui_runtime_style_match",
        ),
        gui_request_acceptance_item_json(
            "runtime_style_match",
            "When requested, runtime evidence proves the target GUI reuses parent component templates.",
            style_match_ready,
            "gui_runtime_style_match.style_match_ready",
        ),
        gui_request_acceptance_item_json(
            "no_gui_runtime_errors",
            "Post-click runtime evidence does not contain known GUI error keywords.",
            after_log_gui_error_free && click_probe_no_gui_errors && state_probe_no_gui_errors,
            "after_log_gui_error_free",
        )];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"bundle_ready\": {},\n  \"mod_root\": {},\n  \"runtime_session_plan\": {},\n  \"click_plan\": {},\n  \"click_probe\": {},\n  \"state_probe\": {},\n  \"runtime_style_match\": {},\n  \"require_session_plan\": {},\n  \"require_click_plan\": {},\n  \"require_click_probe\": {},\n  \"require_state_probe\": {},\n  \"require_style_match\": {},\n  \"session_plan_ready\": {},\n  \"click_plan_ready\": {},\n  \"click_probe_ready\": {},\n  \"state_probe_ready\": {},\n  \"style_match_ready\": {},\n  \"target_widget\": {},\n  \"before_log\": {},\n  \"after_log\": {},\n  \"before_log_exists\": {},\n  \"after_log_exists\": {},\n  \"log_pair_ready\": {},\n  \"log_changed\": {},\n  \"before_screenshot\": {},\n  \"after_screenshot\": {},\n  \"before_screenshot_hash\": {},\n  \"after_screenshot_hash\": {},\n  \"screenshot_pair_ready\": {},\n  \"screenshot_changed\": {},\n  \"post_click_after_evidence_ready\": {},\n  \"expected_tokens\": {},\n  \"expected_token_hits\": {},\n  \"expected_tokens_ready\": {},\n  \"machine_change_observed\": {},\n  \"after_log_gui_error_free\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(bundle_ready),
        json_bool(bundle_ready),
        json_str(&mod_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(click_plan.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(click_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(state_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_style_match
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(require_session_plan),
        json_bool(require_click_plan),
        json_bool(require_click_probe),
        json_bool(require_state_probe),
        json_bool(require_style_match),
        json_bool(session_plan_ready),
        json_bool(click_plan_ready),
        json_bool(click_probe_ready),
        json_bool(state_probe_ready),
        json_bool(style_match_ready),
        json_optional_str(resolved_target_widget.as_deref()),
        json_optional_str(
            resolved_before_log
                .as_deref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            resolved_after_log
                .as_deref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(before_log_exists),
        json_bool(after_log_exists),
        json_bool(log_pair_ready),
        json_bool(log_changed),
        json_optional_str(
            resolved_before_screenshot
                .as_deref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            resolved_after_screenshot
                .as_deref()
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(before_screenshot_hash.as_deref()),
        json_optional_str(after_screenshot_hash.as_deref()),
        json_bool(screenshot_pair_ready),
        json_bool(screenshot_changed),
        json_bool(post_click_after_evidence_ready),
        json_array(&resolved_tokens),
        json_array(&expected_token_hits),
        json_bool(expected_tokens_ready),
        json_bool(machine_change_observed),
        json_bool(after_log_gui_error_free && click_probe_no_gui_errors && state_probe_no_gui_errors),
        json_array(&blockers),
        json_array(&questions),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not claim GUI playability from prose-only click evidence; bundle_ready requires machine-observable after evidence and state change.".to_string(),
            "Missing target widgets, logs, screenshots, or expected tokens must remain questions/blockers for the user or AI intent repair.".to_string(),
            "A weak AI may consume this report only to answer evidence questions or revise structured runtime intent.".to_string(),
        ]),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_evidence_manifest_json(
    mod_root: &Path,
    output_dir: &Path,
    collect_report: &Path,
    contract_report: &Path,
    bundle_report: &Path,
    playability_report: &Path,
    timeline_report: &Path,
    screenshot_report: &Path,
    click_probe: &Path,
    state_probe: &Path,
    log_probe: &Path,
    text_fit_matrix: &Path,
    visual_smoke: &Path,
    game_smoke: &Path,
) -> Result<String, String> {
    let collect_text = read_optional_existing_report(Some(collect_report))?;
    let contract_text = read_optional_existing_report(Some(contract_report))?;
    let bundle_text = read_optional_existing_report(Some(bundle_report))?;
    let playability_text = read_optional_existing_report(Some(playability_report))?;
    let timeline_text = read_optional_existing_report(Some(timeline_report))?;
    let screenshot_text = read_optional_existing_report(Some(screenshot_report))?;
    let click_text = read_optional_existing_report(Some(click_probe))?;
    let state_text = read_optional_existing_report(Some(state_probe))?;
    let log_text = read_optional_existing_report(Some(log_probe))?;
    let text_fit_text = read_optional_existing_report(Some(text_fit_matrix))?;
    let visual_text = read_optional_existing_report(Some(visual_smoke))?;
    let game_text = read_optional_existing_report(Some(game_smoke))?;

    let runtime_evidence_ready =
        status_json_top_level_bool_field_has_value(&collect_text, "runtime_evidence_ready", true)
            || status_json_top_level_bool_field_has_value(
                &contract_text,
                "runtime_evidence_ready",
                true,
            );
    let bundle_ready =
        status_json_top_level_bool_field_has_value(&bundle_text, "bundle_ready", true);
    let playable_ready =
        status_json_top_level_bool_field_has_value(&collect_text, "playable_ready", true)
            || status_json_top_level_bool_field_has_value(
                &playability_text,
                "playable_ready",
                true,
            );
    let timeline_ready =
        status_json_top_level_bool_field_has_value(&timeline_text, "timeline_ready", true);
    let screenshot_ready =
        status_json_top_level_bool_field_has_value(&screenshot_text, "screenshot_ready", true)
            || status_json_top_level_bool_field_has_value(&visual_text, "screenshot_ok", true)
            || status_json_top_level_bool_field_has_value(&game_text, "screenshot_ok", true);
    let click_ready =
        status_json_top_level_bool_field_has_value(&click_text, "click_probe_ready", true)
            || status_json_top_level_bool_field_has_value(&bundle_text, "click_probe_ready", true);
    let state_ready =
        status_json_top_level_bool_field_has_value(&state_text, "state_probe_ready", true)
            || status_json_top_level_bool_field_has_value(&bundle_text, "state_probe_ready", true);
    let log_ready = status_json_top_level_bool_field_has_value(&log_text, "log_probe_ready", true)
        || status_json_top_level_bool_field_has_value(&contract_text, "log_probe_ready", true);
    let text_fit_ready =
        status_json_top_level_bool_field_has_value(&text_fit_text, "text_fit_matrix_ready", true)
            || status_json_top_level_bool_field_has_value(
                &collect_text,
                "text_fit_matrix_ready",
                true,
            )
            || status_json_top_level_bool_field_has_value(
                &playability_text,
                "text_fit_matrix_ready",
                true,
            );
    let visual_ready =
        status_json_top_level_bool_field_has_value(&visual_text, "visual_passed", true)
            || status_json_top_level_bool_field_has_value(&contract_text, "visual_passed", true);
    let game_ready =
        status_json_top_level_bool_field_has_value(&game_text, "game_smoke_passed", true)
            || status_json_top_level_bool_field_has_value(
                &contract_text,
                "game_smoke_passed",
                true,
            );
    let machine_runtime_ready = (runtime_evidence_ready || playable_ready)
        && (bundle_ready || click_ready || state_ready)
        && (screenshot_ready || visual_ready || game_ready)
        && log_ready;
    let runtime_manifest_ready = machine_runtime_ready && playable_ready;
    let status = if runtime_manifest_ready {
        "runtime_manifest_ready"
    } else if !machine_runtime_ready {
        "runtime_manifest_machine_evidence_incomplete"
    } else {
        "runtime_manifest_playability_incomplete"
    };
    let mut blockers = Vec::new();
    if !runtime_evidence_ready {
        blockers.push("runtime_evidence_ready_required".to_string());
    }
    if !playable_ready {
        blockers.push("playable_ready_required".to_string());
    }
    if !(bundle_ready || click_ready || state_ready) {
        blockers.push("click_or_state_machine_evidence_required".to_string());
    }
    if !(screenshot_ready || visual_ready || game_ready) {
        blockers.push("screenshot_or_visual_game_evidence_required".to_string());
    }
    if !log_ready {
        blockers.push("runtime_log_probe_required".to_string());
    }
    blockers.sort();
    blockers.dedup();
    let artifacts = vec![
        gui_runtime_manifest_artifact_json(
            "collect",
            collect_report,
            &collect_text,
            "runtime_evidence_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "contract",
            contract_report,
            &contract_text,
            "runtime_evidence_ready",
        ),
        gui_runtime_manifest_artifact_json("bundle", bundle_report, &bundle_text, "bundle_ready"),
        gui_runtime_manifest_artifact_json(
            "playability",
            playability_report,
            &playability_text,
            "playable_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "timeline",
            timeline_report,
            &timeline_text,
            "timeline_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "screenshot",
            screenshot_report,
            &screenshot_text,
            "screenshot_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "click_probe",
            click_probe,
            &click_text,
            "click_probe_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "state_probe",
            state_probe,
            &state_text,
            "state_probe_ready",
        ),
        gui_runtime_manifest_artifact_json("log_probe", log_probe, &log_text, "log_probe_ready"),
        gui_runtime_manifest_artifact_json(
            "text_fit_matrix",
            text_fit_matrix,
            &text_fit_text,
            "text_fit_matrix_ready",
        ),
        gui_runtime_manifest_artifact_json(
            "visual_smoke",
            visual_smoke,
            &visual_text,
            "visual_passed",
        ),
        gui_runtime_manifest_artifact_json(
            "game_smoke",
            game_smoke,
            &game_text,
            "game_smoke_passed",
        ),
    ];
    let objective = [gui_request_acceptance_item_json(
            "runtime_evidence_contract",
            "Runtime manifest sees machine-readable runtime evidence from collect or contract.",
            runtime_evidence_ready,
            "collect/contract.runtime_evidence_ready",
        ),
        gui_request_acceptance_item_json(
            "click_or_state_evidence",
            "Runtime manifest has a click probe, state probe, or bundle proving machine interaction.",
            bundle_ready || click_ready || state_ready,
            "bundle/click/state reports",
        ),
        gui_request_acceptance_item_json(
            "visual_machine_evidence",
            "Runtime manifest has screenshot, visual smoke, or game smoke evidence.",
            screenshot_ready || visual_ready || game_ready,
            "screenshot/visual/game reports",
        ),
        gui_request_acceptance_item_json(
            "playability_claim_guard",
            "Playable claim is allowed only when playability gate reports playable_ready=true.",
            playable_ready,
            "gui_playability_gate.playable_ready",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"runtime_manifest_ready\": {},\n  \"machine_runtime_evidence_ready\": {},\n  \"runtime_evidence_ready\": {},\n  \"bundle_ready\": {},\n  \"playable_ready\": {},\n  \"timeline_ready\": {},\n  \"screenshot_ready\": {},\n  \"click_ready\": {},\n  \"state_ready\": {},\n  \"log_ready\": {},\n  \"text_fit_ready\": {},\n  \"visual_ready\": {},\n  \"game_ready\": {},\n  \"mod_root\": {},\n  \"output_dir\": {},\n  \"blockers\": {},\n  \"artifacts\": [\n{}\n  ],\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(runtime_manifest_ready),
        json_bool(runtime_manifest_ready),
        json_bool(machine_runtime_ready),
        json_bool(runtime_evidence_ready),
        json_bool(bundle_ready),
        json_bool(playable_ready),
        json_bool(timeline_ready),
        json_bool(screenshot_ready),
        json_bool(click_ready),
        json_bool(state_ready),
        json_bool(log_ready),
        json_bool(text_fit_ready),
        json_bool(visual_ready),
        json_bool(game_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_array(&blockers),
        artifacts.join(",\n"),
        objective.join(",\n"),
        json_array(&[
            "Do not claim playable GUI delivery from this manifest unless runtime_manifest_ready=true.".to_string(),
            "Manifest summarizes machine-readable reports only; prose or AI guesses are not runtime evidence.".to_string(),
            "Missing artifacts should be answered by running runtime probe commands, not by editing final GUI code.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_manifest_artifact_json(
    name: &str,
    path: &Path,
    text: &str,
    ready_field: &str,
) -> String {
    let schema = status_json_string_field(text, "schema").unwrap_or_else(|| "missing".to_string());
    let status =
        top_level_json_string_field(text, "status").unwrap_or_else(|| "missing".to_string());
    let ready = status_json_top_level_bool_field_has_value(text, ready_field, true);
    format!(
        "    {{\"name\": {}, \"path\": {}, \"exists\": {}, \"schema\": {}, \"status\": {}, \"ready_field\": {}, \"ready\": {}}}",
        json_str(name),
        json_str(&path.display().to_string()),
        json_bool(path.is_file()),
        json_str(&schema),
        json_str(&status),
        json_str(ready_field),
        json_bool(ready),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_session_plan_json(
    mod_root: &Path,
    game_root: Option<&Path>,
    apply_report: Option<&Path>,
    launch_plan: Option<&Path>,
    open_plan: Option<&Path>,
    runner: Option<&Path>,
    baseline: Option<&Path>,
    error_log: &Path,
    screenshot: Option<&Path>,
    country_tag: Option<&str>,
    window_name: Option<&str>,
    open_flag: Option<&str>,
    open_effect: Option<&str>,
    click_target: Option<&str>,
    expected_tokens: &[String],
    require_open_plan: bool,
    require_country: bool,
) -> Result<String, String> {
    let apply_text = read_optional_existing_report(apply_report)?;
    let launch_text = read_optional_existing_report(launch_plan)?;
    let open_text = read_optional_existing_report(open_plan)?;
    let runner_text = read_optional_existing_report(runner)?;
    let code_passed = apply_text.is_empty()
        || status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
            && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
            && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let game_root_ready = game_root
        .map(|path| path.join("hoi4.exe").is_file())
        .unwrap_or_else(|| {
            !launch_text.is_empty()
                && status_json_top_level_bool_field_has_value(&launch_text, "hoi4_exe_exists", true)
        });
    let descriptor_ready = mod_root.join("descriptor.mod").is_file()
        || (!launch_text.is_empty()
            && status_json_top_level_bool_field_has_value(&launch_text, "descriptor_exists", true));
    let launch_plan_ready = !launch_text.is_empty()
        && status_json_string_field(&launch_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_launch_plan.v1")
        && status_json_top_level_bool_field_has_value(&launch_text, "launch_plan_ready", true);
    let open_plan_ready = !open_text.is_empty()
        && status_json_string_field(&open_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_open_plan.v1")
        && status_json_top_level_bool_field_has_value(&open_text, "open_plan_ready", true);
    let open_plan_mount_index_ready = !require_open_plan
        || (!open_text.is_empty()
            && status_json_string_field(&open_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_bool_field_has_value(&open_text, "mount_index_ready", true));
    let runner_ready = runner
        .map(|_| {
            !runner_text.is_empty()
                && status_json_string_field(&runner_text, "schema").as_deref()
                    == Some("hoi4skill.gui_runtime_runner.v1")
                && status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true)
        })
        .unwrap_or(true);
    let resolved_window_name = window_name
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&open_text, "window_name"))
        .or_else(|| status_json_string_field(&launch_text, "window_name"))
        .or_else(|| status_json_string_field(&apply_text, "window_name"));
    let resolved_country_tag = country_tag
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&open_text, "country_tag"));
    let resolved_open_flag = open_flag
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&open_text, "open_flag"));
    let resolved_open_effect = open_effect
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&open_text, "open_effect"));
    let resolved_click_target = click_target
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&open_text, "click_target"));
    let mut runtime_tokens = expected_tokens
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect::<Vec<_>>();
    if !open_text.is_empty() {
        for token in parse_json_string_array_field(&open_text, "expected_runtime_tokens") {
            push_capped_unique(&mut runtime_tokens, token, 24);
        }
    }
    if let Some(window) = &resolved_window_name {
        push_capped_unique(&mut runtime_tokens, window.clone(), 24);
    }
    if let Some(flag) = &resolved_open_flag {
        push_capped_unique(&mut runtime_tokens, flag.clone(), 24);
    }
    let window_ready = resolved_window_name
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let country_ready = resolved_country_tag
        .as_deref()
        .is_some_and(gui_request_token_looks_country_tag);
    let country_check_ready = !require_country || country_ready;
    let open_trigger_ready = resolved_open_flag
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value))
        || resolved_open_effect
            .as_deref()
            .is_some_and(|value| !gui_intent_identifier_unsafe(value))
        || resolved_click_target
            .as_deref()
            .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let expected_tokens_ready = !runtime_tokens.is_empty()
        && runtime_tokens
            .iter()
            .all(|value| !gui_intent_identifier_unsafe(value));
    let baseline_ready = baseline.map(Path::is_file).unwrap_or(true);
    let screenshot_target_ready = screenshot.is_some()
        || status_json_string_field(&runner_text, "screenshot_output")
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
    let session_plan_ready = code_passed
        && game_root_ready
        && descriptor_ready
        && launch_plan_ready
        && (!require_open_plan || open_plan_ready)
        && open_plan_mount_index_ready
        && runner_ready
        && window_ready
        && country_check_ready
        && open_trigger_ready
        && expected_tokens_ready
        && baseline_ready
        && screenshot_target_ready;
    let mut blockers = Vec::new();
    if !code_passed {
        blockers.push("apply_report_not_final_checked".to_string());
    }
    if !game_root_ready {
        blockers.push("hoi4_exe_missing".to_string());
    }
    if !descriptor_ready {
        blockers.push("target_mod_descriptor_missing".to_string());
    }
    if !launch_plan_ready {
        blockers.push("gui_runtime_launch_plan.launch_plan_ready=true".to_string());
    }
    if require_open_plan && !open_plan_ready {
        blockers.push("gui_runtime_open_plan.open_plan_ready=true".to_string());
    }
    if require_open_plan && !open_plan_mount_index_ready {
        blockers.push("gui_runtime_open_plan.mount_index_ready=true".to_string());
    }
    if !runner_ready {
        blockers.push("gui_runtime_runner.runner_ready=true".to_string());
    }
    if !window_ready {
        blockers.push("runtime_window_name_required".to_string());
    }
    if !country_check_ready {
        blockers.push("runtime_country_tag_required".to_string());
    }
    if !open_trigger_ready {
        blockers.push("runtime_open_trigger_required".to_string());
    }
    if !expected_tokens_ready {
        blockers.push("runtime_expected_token_required".to_string());
    }
    if !baseline_ready {
        blockers.push("baseline_error_log_missing".to_string());
    }
    if !screenshot_target_ready {
        blockers.push("runtime_screenshot_target_required".to_string());
    }
    let mut questions = Vec::new();
    if !window_ready {
        questions.push("Which generated GUI window should the runtime session open?".to_string());
    }
    if !country_check_ready {
        questions.push(
            "Which indexed country tag should be selected for this runtime GUI test?".to_string(),
        );
    }
    if !open_trigger_ready {
        questions.push("How should the session open the GUI: open flag, scripted effect, or concrete click target?".to_string());
    }
    if !expected_tokens_ready {
        questions.push(
            "Which log/state token proves the GUI opened or the clicked control changed state?"
                .to_string(),
        );
    }
    if !screenshot_target_ready {
        questions.push(
            "Where should the runtime session write the before/after GUI screenshot?".to_string(),
        );
    }
    let status = if session_plan_ready {
        "session_plan_ready"
    } else if !launch_plan_ready {
        "blocked_until_launch_plan"
    } else if require_open_plan && !open_plan_ready {
        "blocked_until_open_plan"
    } else if require_open_plan && !open_plan_mount_index_ready {
        "blocked_until_open_plan_mount_index"
    } else if !window_ready || !country_check_ready || !open_trigger_ready {
        "blocked_until_runtime_route"
    } else {
        "blocked_until_runtime_evidence_targets"
    };
    let action_sequence = vec![
        "copy_baseline_error_log".to_string(),
        "launch_hoi4_with_target_mod".to_string(),
        format!(
            "select_country:{}",
            resolved_country_tag.as_deref().unwrap_or("<country_tag>")
        ),
        format!(
            "open_window:{}",
            resolved_window_name.as_deref().unwrap_or("<window_name>")
        ),
        format!(
            "exercise_target:{}",
            resolved_click_target
                .as_deref()
                .or(resolved_open_effect.as_deref())
                .or(resolved_open_flag.as_deref())
                .unwrap_or("<open_or_click_target>")
        ),
        "collect_error_log_screenshot_state".to_string(),
    ];
    let mut next_commands = Vec::new();
    next_commands.push(format!(
        "hoi4skill gui-runtime-runner --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --baseline-output {} --screenshot-output {} --require-passed --output .hoi4skill/gui_runtime_runner.json",
        mod_root.display(),
        game_root
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "<HOI4 root>".to_string()),
        apply_report
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
        launch_plan
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_launch_plan.json".to_string()),
        baseline
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_error_baseline.log".to_string()),
        screenshot
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_screenshot.png".to_string()),
    ));
    next_commands.push(format!(
        "hoi4skill gui-runtime-evidence-collect --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --runtime-open-plan {} --runtime-runner .hoi4skill/gui_runtime_runner.json --error-log {} --baseline {} --screenshot {} --window-name {} --country-tag {} --expect-log-token {} --require-open-plan --require-passed --output .hoi4skill/gui_runtime_evidence_collect.json",
        mod_root.display(),
        game_root
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "<HOI4 root>".to_string()),
        apply_report
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
        launch_plan
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_launch_plan.json".to_string()),
        open_plan
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_open_plan.json".to_string()),
        error_log.display(),
        baseline
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_error_baseline.log".to_string()),
        screenshot
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| ".hoi4skill/gui_runtime_screenshot.png".to_string()),
        resolved_window_name.as_deref().unwrap_or("<window_name>"),
        resolved_country_tag.as_deref().unwrap_or("<country_tag>"),
        runtime_tokens
            .first()
            .map(String::as_str)
            .unwrap_or("<opened_token>"),
    ));
    let objective = [gui_request_acceptance_item_json(
            "launch_preconditions",
            "Session has a ready HOI4 launch plan and target mod descriptor.",
            game_root_ready && descriptor_ready && launch_plan_ready,
            "game_root + descriptor.mod + gui_runtime_launch_plan",
        ),
        gui_request_acceptance_item_json(
            "runtime_route",
            "Session names the country/window/open trigger needed to reach the generated GUI.",
            window_ready && country_check_ready && open_trigger_ready,
            "country_tag + window_name + open_flag/open_effect/click_target",
        ),
        gui_request_acceptance_item_json(
            "open_plan_gate",
            "When requested, session consumes a ready open plan instead of relying on prose.",
            !require_open_plan || open_plan_ready && open_plan_mount_index_ready,
            "gui_runtime_open_plan.open_plan_ready + mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "open_plan_mount_index",
            "When requested, session proves the open-plan window and GUI mount route were indexed before runtime actions.",
            open_plan_mount_index_ready,
            "gui_runtime_open_plan.mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "evidence_targets",
            "Session defines baseline, error log, screenshot, and expected runtime token targets.",
            baseline_ready && screenshot_target_ready && expected_tokens_ready,
            "baseline + error_log + screenshot + expected_runtime_tokens",
        ),
        gui_request_acceptance_item_json(
            "anti_hallucination_boundary",
            "Missing runtime route details remain blockers/questions, not guessed game actions.",
            !session_plan_ready || blockers.is_empty(),
            "blockers + questions",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_session_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"session_plan_ready\": {},\n  \"require_open_plan\": {},\n  \"require_country\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"baseline\": {},\n  \"error_log\": {},\n  \"screenshot\": {},\n  \"country_tag\": {},\n  \"window_name\": {},\n  \"open_flag\": {},\n  \"open_effect\": {},\n  \"click_target\": {},\n  \"expected_runtime_tokens\": {},\n  \"action_sequence\": {},\n  \"checks\": {{\"code_passed\": {}, \"game_root_ready\": {}, \"descriptor_ready\": {}, \"launch_plan_ready\": {}, \"open_plan_ready\": {}, \"open_plan_mount_index_ready\": {}, \"runner_ready\": {}, \"window_ready\": {}, \"country_ready\": {}, \"country_check_ready\": {}, \"open_trigger_ready\": {}, \"expected_tokens_ready\": {}, \"baseline_ready\": {}, \"screenshot_target_ready\": {}}},\n  \"blockers\": {},\n  \"questions\": {},\n  \"next_commands\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(session_plan_ready),
        json_bool(session_plan_ready),
        json_bool(require_open_plan),
        json_bool(require_country),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(launch_plan.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(open_plan.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runner.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(baseline.map(|path| path.display().to_string()).as_deref()),
        json_str(&error_log.display().to_string()),
        json_optional_str(screenshot.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(resolved_country_tag.as_deref()),
        json_optional_str(resolved_window_name.as_deref()),
        json_optional_str(resolved_open_flag.as_deref()),
        json_optional_str(resolved_open_effect.as_deref()),
        json_optional_str(resolved_click_target.as_deref()),
        json_array(&runtime_tokens),
        json_array(&action_sequence),
        json_bool(code_passed),
        json_bool(game_root_ready),
        json_bool(descriptor_ready),
        json_bool(launch_plan_ready),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(runner_ready),
        json_bool(window_ready),
        json_bool(country_ready),
        json_bool(country_check_ready),
        json_bool(open_trigger_ready),
        json_bool(expected_tokens_ready),
        json_bool(baseline_ready),
        json_bool(screenshot_target_ready),
        json_array(&blockers),
        json_array(&questions),
        json_array(&next_commands),
        objective.join(",\n"),
        json_array(&[
            "Do not claim GUI playability from a session plan alone; collect runtime evidence and pass gui-playability-gate.".to_string(),
            "Do not invent country tags, window names, open triggers, screenshots, or expected tokens when session_plan_ready=false.".to_string(),
            "If a weak AI receives this report, it may only answer questions or revise structured runtime intent.".to_string(),
        ]),
    ))
}

pub(super) fn gui_file_hash_hex(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Some(format!("{hash:016x}"))
}

pub(super) fn gui_runtime_image_probe_json(probe: Option<&GuiImageProbe>) -> String {
    match probe {
        Some(probe) => format!(
            "{{\"format\": {}, \"width\": {}, \"height\": {}, \"alpha_capable\": {}}}",
            json_str(&probe.format),
            probe.width,
            probe.height,
            json_bool(probe.alpha_capable),
        ),
        None => "null".to_string(),
    }
}

pub(super) fn parse_gui_resolution(value: &str) -> Option<(u32, u32)> {
    let (width, height) = value.split_once(['x', 'X'])?;
    let width = width.trim().parse::<u32>().ok()?;
    let height = height.trim().parse::<u32>().ok()?;
    Some((width, height))
}

pub(super) fn parse_gui_f64_option(map: &ArgMap, key: &str, default: f64) -> Result<f64, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<f64>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn parse_gui_u8_option(map: &ArgMap, key: &str, default: u8) -> Result<u8, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<u8>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn parse_gui_u64_option(map: &ArgMap, key: &str, default: u64) -> Result<u64, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<u64>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn gui_runtime_min_screenshot_dimensions(
    map: &ArgMap,
    resolution: Option<&str>,
) -> Result<(u32, u32), String> {
    let default = resolution.and_then(parse_gui_resolution).unwrap_or((1, 1));
    let width = value(map, "min-screenshot-width")
        .or_else(|| value(map, "min-width"))
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --min-screenshot-width `{raw}`"))
        })
        .unwrap_or(Ok(default.0))?;
    let height = value(map, "min-screenshot-height")
        .or_else(|| value(map, "min-height"))
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --min-screenshot-height `{raw}`"))
        })
        .unwrap_or(Ok(default.1))?;
    Ok((width, height))
}

pub(super) fn gui_runtime_text_contains_gui_error_keyword(lower_text: &str) -> bool {
    [
        "could not find spritetype",
        "unknown window type",
        "failed to create window",
        "could not find gui",
        "invalid scripted gui",
        "unknown trigger",
        "unknown effect",
        "missing localisation",
    ]
    .iter()
    .any(|keyword| lower_text.contains(keyword))
}

pub(super) fn capture_primary_screen_to_png(output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let output_s = output.display().to_string().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
$bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \
$bmp=New-Object System.Drawing.Bitmap $bounds.Width,$bounds.Height; \
$graphics=[System.Drawing.Graphics]::FromImage($bmp); \
$graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size); \
$bmp.Save('{output_s}',[System.Drawing.Imaging.ImageFormat]::Png); \
$graphics.Dispose(); $bmp.Dispose();"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell screenshot capture: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "powershell screenshot capture exited with {status}"
        ))
    }
}

pub(super) fn capture_window_to_png(
    output: &Path,
    window_name: Option<&str>,
    process_name: &str,
) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let output_s = output.display().to_string().replace('\'', "''");
    let window_s = window_name.unwrap_or("").replace('\'', "''");
    let process_s = process_name.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Drawing; \
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public struct RECT {{ public int Left; public int Top; public int Right; public int Bottom; }} public class User32 {{ [DllImport(\"user32.dll\")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect); }}'; \
$windowName='{window_s}'; $processName='{process_s}'; \
$proc=Get-Process | Where-Object {{ $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -and (($windowName -ne '' -and $_.MainWindowTitle -like \"*$windowName*\") -or ($processName -ne '' -and $_.ProcessName -like \"*$processName*\")) }} | Select-Object -First 1; \
if (-not $proc) {{ throw 'No matching window for capture' }}; \
$rect=New-Object RECT; [void][User32]::GetWindowRect([IntPtr]$proc.MainWindowHandle,[ref]$rect); \
$w=$rect.Right-$rect.Left; $h=$rect.Bottom-$rect.Top; if ($w -le 0 -or $h -le 0) {{ throw 'Invalid window bounds' }}; \
$bmp=New-Object System.Drawing.Bitmap $w,$h; \
$graphics=[System.Drawing.Graphics]::FromImage($bmp); \
$graphics.CopyFromScreen($rect.Left,$rect.Top,0,0,$bmp.Size); \
$bmp.Save('{output_s}',[System.Drawing.Imaging.ImageFormat]::Png); \
$graphics.Dispose(); $bmp.Dispose();"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell window screenshot capture: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "powershell window screenshot capture exited with {status}"
        ))
    }
}

pub(super) fn gui_runtime_evidence_contract_json(
    mod_root: &Path,
    apply_report: Option<&Path>,
    runtime_launch_plan: Option<&Path>,
    runtime_open_plan: Option<&Path>,
    runtime_runner: Option<&Path>,
    runtime_log_probe: Option<&Path>,
    runtime_screenshot: Option<&Path>,
    runtime_layout_probe: Option<&Path>,
    runtime_click_plan: Option<&Path>,
    runtime_visual_probe: Option<&Path>,
    runtime_pixel_probe: Option<&Path>,
    runtime_style_match: Option<&Path>,
    runtime_visual_matrix: Option<&Path>,
    runtime_text_fit_matrix: Option<&Path>,
    runtime_smoke_executor: Option<&Path>,
    runtime_click_probe: Option<&Path>,
    runtime_state_probe: Option<&Path>,
    error_report: Option<&Path>,
    visual_report: Option<&Path>,
    game_smoke_report: Option<&Path>,
    require_open_plan: bool,
    require_executed_click: bool,
    require_strict_screenshot: bool,
    require_screenshot_consistency: bool,
    require_style_match: bool,
    require_visual_matrix: bool,
    require_text_fit_matrix: bool,
    require_runtime_smoke_executor: bool,
    require_smoke_consistency: bool,
    require_screenshot_delta: bool,
) -> Result<String, String> {
    let apply_text = read_optional_existing_report(apply_report)?;
    let launch_text = read_optional_existing_report(runtime_launch_plan)?;
    let open_plan_text = read_optional_existing_report(runtime_open_plan)?;
    let runner_text = read_optional_existing_report(runtime_runner)?;
    let log_probe_text = read_optional_existing_report(runtime_log_probe)?;
    let screenshot_text = read_optional_existing_report(runtime_screenshot)?;
    let layout_probe_text = read_optional_existing_report(runtime_layout_probe)?;
    let click_plan_text = read_optional_existing_report(runtime_click_plan)?;
    let visual_probe_text = read_optional_existing_report(runtime_visual_probe)?;
    let pixel_probe_text = read_optional_existing_report(runtime_pixel_probe)?;
    let style_match_text = read_optional_existing_report(runtime_style_match)?;
    let visual_matrix_text = read_optional_existing_report(runtime_visual_matrix)?;
    let text_fit_matrix_text = read_optional_existing_report(runtime_text_fit_matrix)?;
    let smoke_executor_text = read_optional_existing_report(runtime_smoke_executor)?;
    let click_probe_text = read_optional_existing_report(runtime_click_probe)?;
    let state_probe_text = read_optional_existing_report(runtime_state_probe)?;
    let error_text = read_optional_existing_report(error_report)?;
    let visual_text = read_optional_existing_report(visual_report)?;
    let game_smoke_text = read_optional_existing_report(game_smoke_report)?;
    let code_passed = !apply_text.is_empty()
        && status_json_top_level_bool_field_has_value(&apply_text, "ok", true)
        && status_json_top_level_bool_field_has_value(&apply_text, "final_check_ok", true)
        && status_json_bool_field_has_value(&apply_text, "strict_validation_ok", true);
    let launch_plan_ready = !launch_text.is_empty()
        && status_json_string_field(&launch_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_launch_plan.v1")
        && status_json_top_level_bool_field_has_value(&launch_text, "launch_plan_ready", true);
    let open_plan_ready = !require_open_plan
        || !open_plan_text.is_empty()
            && status_json_string_field(&open_plan_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_top_level_bool_field_has_value(&open_plan_text, "open_plan_ready", true);
    let open_plan_mount_index_ready = !require_open_plan
        || !open_plan_text.is_empty()
            && status_json_string_field(&open_plan_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_bool_field_has_value(&open_plan_text, "mount_index_ready", true);
    let runner_ready = !runner_text.is_empty()
        && status_json_string_field(&runner_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_runner.v1")
        && status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true);
    let log_probe_ready = !log_probe_text.is_empty()
        && status_json_string_field(&log_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_log_probe.v1")
        && status_json_top_level_bool_field_has_value(&log_probe_text, "log_probe_ready", true);
    let screenshot_ready = !screenshot_text.is_empty()
        && status_json_string_field(&screenshot_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_screenshot.v1")
        && status_json_top_level_bool_field_has_value(&screenshot_text, "screenshot_ready", true);
    let strict_screenshot_ready = !require_strict_screenshot
        || (screenshot_ready
            && status_json_top_level_bool_field_has_value(
                &screenshot_text,
                "strict_image_ready",
                true,
            ));
    let screenshot_hash = status_json_string_field(&screenshot_text, "screenshot_hash");
    let layout_probe_ready = !layout_probe_text.is_empty()
        && status_json_string_field(&layout_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_layout_probe.v1")
        && status_json_top_level_bool_field_has_value(
            &layout_probe_text,
            "layout_probe_ready",
            true,
        );
    let click_plan_ready = !click_plan_text.is_empty()
        && status_json_string_field(&click_plan_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_click_plan.v1")
        && status_json_top_level_bool_field_has_value(&click_plan_text, "click_plan_ready", true);
    let click_plan_executed = !click_plan_text.is_empty()
        && status_json_top_level_bool_field_has_value(&click_plan_text, "executed", true);
    let executed_click_ready = !require_executed_click || click_plan_ready && click_plan_executed;
    let visual_probe_ready = !visual_probe_text.is_empty()
        && status_json_string_field(&visual_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_visual_probe.v1")
        && status_json_top_level_bool_field_has_value(
            &visual_probe_text,
            "visual_probe_ready",
            true,
        );
    let pixel_probe_ready = !pixel_probe_text.is_empty()
        && status_json_string_field(&pixel_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_pixel_probe.v1")
        && status_json_top_level_bool_field_has_value(&pixel_probe_text, "pixel_probe_ready", true);
    let style_match_ready = !require_style_match
        || (!style_match_text.is_empty()
            && status_json_string_field(&style_match_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_style_match.v1")
            && status_json_top_level_bool_field_has_value(
                &style_match_text,
                "style_match_ready",
                true,
            ));
    let visual_matrix_ready = !require_visual_matrix
        || (!visual_matrix_text.is_empty()
            && status_json_string_field(&visual_matrix_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_visual_matrix.v1")
            && status_json_top_level_bool_field_has_value(
                &visual_matrix_text,
                "visual_matrix_ready",
                true,
            ));
    let text_fit_matrix_ready = !require_text_fit_matrix
        || (!text_fit_matrix_text.is_empty()
            && status_json_string_field(&text_fit_matrix_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_text_fit_matrix.v1")
            && status_json_top_level_bool_field_has_value(
                &text_fit_matrix_text,
                "text_fit_matrix_ready",
                true,
            ));
    let runtime_smoke_executor_ready = !require_runtime_smoke_executor
        || (!smoke_executor_text.is_empty()
            && status_json_string_field(&smoke_executor_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_smoke_executor.v1")
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "executor_ready",
                true,
            ));
    let smoke_consistency_ready = !require_smoke_consistency
        || (!smoke_executor_text.is_empty()
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "evidence_consistency_ready",
                true,
            )
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "window_consistency_ready",
                true,
            )
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "target_consistency_ready",
                true,
            ));
    let smoke_screenshot_delta_ready = !require_screenshot_delta
        || (!smoke_executor_text.is_empty()
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "screenshot_delta_ready",
                true,
            )
            && status_json_top_level_bool_field_has_value(
                &smoke_executor_text,
                "screenshot_changed",
                true,
            ));
    let click_probe_ready = !click_probe_text.is_empty()
        && status_json_string_field(&click_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_click_probe.v1")
        && status_json_top_level_bool_field_has_value(&click_probe_text, "click_probe_ready", true);
    let state_probe_ready = !state_probe_text.is_empty()
        && status_json_string_field(&state_probe_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_state_probe.v1")
        && status_json_top_level_bool_field_has_value(&state_probe_text, "state_probe_ready", true);
    let error_regression_passed = !error_text.is_empty()
        && status_json_top_level_bool_field_has_value(&error_text, "ok", true);
    let visual_passed = !visual_text.is_empty()
        && status_json_top_level_bool_field_has_value(&visual_text, "visual_passed", true);
    let game_smoke_passed = !game_smoke_text.is_empty()
        && status_json_string_field(&game_smoke_text, "schema").as_deref()
            == Some("hoi4skill.gui_game_smoke.v1")
        && status_json_top_level_bool_field_has_value(&game_smoke_text, "game_smoke_passed", true);
    let game_smoke_launch_plan_passed = !game_smoke_text.is_empty()
        && status_json_top_level_bool_field_has_value(&game_smoke_text, "launch_plan_passed", true);
    let visual_screenshot_hash = status_json_string_field(&visual_text, "screenshot_hash");
    let game_screenshot_hash = status_json_string_field(&game_smoke_text, "screenshot_hash");
    let screenshot_consistency_ready = !require_screenshot_consistency
        || screenshot_hash.as_ref().is_some_and(|hash| {
            !hash.trim().is_empty()
                && visual_screenshot_hash.as_deref() == Some(hash.as_str())
                && game_screenshot_hash.as_deref() == Some(hash.as_str())
        });
    let runtime_evidence_ready = code_passed
        && launch_plan_ready
        && open_plan_ready
        && open_plan_mount_index_ready
        && runner_ready
        && log_probe_ready
        && screenshot_ready
        && strict_screenshot_ready
        && screenshot_consistency_ready
        && layout_probe_ready
        && click_plan_ready
        && executed_click_ready
        && visual_probe_ready
        && pixel_probe_ready
        && style_match_ready
        && visual_matrix_ready
        && text_fit_matrix_ready
        && runtime_smoke_executor_ready
        && smoke_consistency_ready
        && smoke_screenshot_delta_ready
        && click_probe_ready
        && state_probe_ready
        && error_regression_passed
        && visual_passed
        && game_smoke_passed
        && game_smoke_launch_plan_passed;
    let mut missing = Vec::new();
    if !code_passed {
        missing.push("apply_report final-check + strict-code-index evidence".to_string());
    }
    if !launch_plan_ready {
        missing.push("gui_runtime_launch_plan.launch_plan_ready=true".to_string());
    }
    if !open_plan_ready {
        missing.push("gui_runtime_open_plan.open_plan_ready=true".to_string());
    }
    if !open_plan_mount_index_ready {
        missing.push("gui_runtime_open_plan.mount_index_ready=true".to_string());
    }
    if !runner_ready {
        missing.push("gui_runtime_runner.runner_ready=true".to_string());
    }
    if !log_probe_ready {
        missing.push("gui_runtime_log_probe.log_probe_ready=true".to_string());
    }
    if !screenshot_ready {
        missing.push("gui_runtime_screenshot.screenshot_ready=true".to_string());
    }
    if !strict_screenshot_ready {
        missing.push("gui_runtime_screenshot.strict_image_ready=true".to_string());
    }
    if !screenshot_consistency_ready {
        missing.push(
            "matching screenshot_hash across gui_runtime_screenshot/gui_visual_smoke/gui_game_smoke"
                .to_string(),
        );
    }
    if !layout_probe_ready {
        missing.push("gui_runtime_layout_probe.layout_probe_ready=true".to_string());
    }
    if !click_plan_ready {
        missing.push("gui_runtime_click_plan.click_plan_ready=true".to_string());
    }
    if !executed_click_ready {
        missing.push("gui_runtime_click_plan.executed=true".to_string());
    }
    if !visual_probe_ready {
        missing.push("gui_runtime_visual_probe.visual_probe_ready=true".to_string());
    }
    if !pixel_probe_ready {
        missing.push("gui_runtime_pixel_probe.pixel_probe_ready=true".to_string());
    }
    if !style_match_ready {
        missing.push("gui_runtime_style_match.style_match_ready=true".to_string());
    }
    if !visual_matrix_ready {
        missing.push("gui_runtime_visual_matrix.visual_matrix_ready=true".to_string());
    }
    if !text_fit_matrix_ready {
        missing.push("gui_runtime_text_fit_matrix.text_fit_matrix_ready=true".to_string());
    }
    if !runtime_smoke_executor_ready {
        missing.push("gui_runtime_smoke_executor.executor_ready=true".to_string());
    }
    if !smoke_consistency_ready {
        missing.push(
            "gui_runtime_smoke_executor evidence/window/target consistency ready".to_string(),
        );
    }
    if !smoke_screenshot_delta_ready {
        missing.push("gui_runtime_smoke_executor.screenshot_delta_ready=true".to_string());
    }
    if !click_probe_ready {
        missing.push("gui_runtime_click_probe.click_probe_ready=true".to_string());
    }
    if !state_probe_ready {
        missing.push("gui_runtime_state_probe.state_probe_ready=true".to_string());
    }
    if !error_regression_passed {
        missing.push("gui_error_regression.ok=true".to_string());
    }
    if !visual_passed {
        missing.push("gui_visual_smoke.visual_passed=true".to_string());
    }
    if !game_smoke_passed {
        missing.push("gui_game_smoke.game_smoke_passed=true".to_string());
    }
    if !game_smoke_launch_plan_passed {
        missing.push("gui_game_smoke.launch_plan_passed=true".to_string());
    }
    let status = if runtime_evidence_ready {
        "runtime_evidence_ready"
    } else if !code_passed {
        "blocked_until_code_passes"
    } else if !launch_plan_ready {
        "blocked_until_launch_plan_ready"
    } else if !open_plan_ready {
        "blocked_until_open_plan_ready"
    } else if !open_plan_mount_index_ready {
        "blocked_until_open_plan_mount_index"
    } else if !runner_ready {
        "blocked_until_runner_ready"
    } else if !log_probe_ready {
        "blocked_until_log_probe_ready"
    } else if !screenshot_ready {
        "blocked_until_screenshot_ready"
    } else if !strict_screenshot_ready {
        "blocked_until_strict_screenshot_ready"
    } else if !screenshot_consistency_ready {
        "blocked_until_screenshot_consistency_ready"
    } else if !layout_probe_ready {
        "blocked_until_layout_probe_ready"
    } else if !click_plan_ready {
        "blocked_until_click_plan_ready"
    } else if !executed_click_ready {
        "blocked_until_click_execution_evidence"
    } else if !visual_probe_ready {
        "blocked_until_visual_probe_ready"
    } else if !pixel_probe_ready {
        "blocked_until_pixel_probe_ready"
    } else if !style_match_ready {
        "blocked_until_style_match_ready"
    } else if !visual_matrix_ready {
        "blocked_until_visual_matrix_ready"
    } else if !text_fit_matrix_ready {
        "blocked_until_text_fit_matrix_ready"
    } else if !runtime_smoke_executor_ready {
        "blocked_until_runtime_smoke_executor_ready"
    } else if !smoke_consistency_ready {
        "blocked_until_smoke_consistency_ready"
    } else if !smoke_screenshot_delta_ready {
        "blocked_until_smoke_screenshot_delta_ready"
    } else if !click_probe_ready {
        "blocked_until_click_probe_ready"
    } else if !state_probe_ready {
        "blocked_until_state_probe_ready"
    } else {
        "needs_runtime_evidence"
    };
    let next_commands = vec![
        format!(
            "hoi4skill gui-runtime-launch-plan --mod-root {} --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --require-passed --output .hoi4skill/gui_runtime_launch_plan.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-runner --mod-root {} --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --output .hoi4skill/gui_runtime_runner.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-open-plan --mod-root {} --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --country-tag <TAG> --window-name <generated window> --open-flag <flag or state> --expect-log-token <opened token> --require-country --require-passed --output .hoi4skill/gui_runtime_open_plan.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-log-probe --mod-root {} --error-log <post-run error.log> --game-log <post-run game.log> --window-name <generated window> --require-passed --output .hoi4skill/gui_runtime_log_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-screenshot --mod-root {} --screenshot <screenshot.png> --strict-image --min-width 1920 --min-height 1080 --require-passed --output .hoi4skill/gui_runtime_screenshot.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-layout-probe --mod-root {} --window-name <generated window> --expected-widget <widget id> --require-passed --output .hoi4skill/gui_runtime_layout_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-click-plan --mod-root {} --layout-probe .hoi4skill/gui_runtime_layout_probe.json --target-widget <widget id> --execute --after-log <post-run error.log> --after-screenshot <post-click.png> --require-passed --output .hoi4skill/gui_runtime_click_plan.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-visual-probe --mod-root {} --apply-report <apply_gui_intent.json> --runtime-screenshot .hoi4skill/gui_runtime_screenshot.json --screenshot <screenshot.png> --window-name <generated window> --expected-widget <widget id> --require-passed --output .hoi4skill/gui_runtime_visual_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-pixel-probe --mod-root {} --screenshot <screenshot.png> --layout-probe .hoi4skill/gui_runtime_layout_probe.json --target-widget <widget id> --require-passed --output .hoi4skill/gui_runtime_pixel_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-style-match --mod-root {} --style-template-package <gui_style_template_package.json> --runtime-layout-probe .hoi4skill/gui_runtime_layout_probe.json --runtime-visual-probe .hoi4skill/gui_runtime_visual_probe.json --runtime-pixel-probe .hoi4skill/gui_runtime_pixel_probe.json --require-visual-probe --require-pixel-probe --require-visual-tokens --require-fonts --require-structure --require-passed --output .hoi4skill/gui_runtime_style_match.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-visual-matrix --mod-root {} --visual-smoke .hoi4skill/gui_visual_smoke.json --runtime-visual-probe .hoi4skill/gui_runtime_visual_probe.json --runtime-screenshot .hoi4skill/gui_runtime_screenshot.json --require-visual-probe --require-runtime-screenshot --require-screenshot-hash --require-passed --output .hoi4skill/gui_runtime_visual_matrix.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-text-fit-matrix --mod-root {} --visual-smoke .hoi4skill/gui_visual_smoke.json --text-fit-report .hoi4skill/gui_text_fit_report.json --require-resolution 1920x1080 --require-ui-scale 1.0 --require-text-fit-report --require-passed --output .hoi4skill/gui_runtime_text_fit_matrix.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-smoke-executor --mod-root {} --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --runtime-open-plan .hoi4skill/gui_runtime_open_plan.json --runtime-session-plan .hoi4skill/gui_runtime_session_plan.json --error-log <post-run error.log> --screenshot <screenshot.png> --window-name <generated window> --target-widget <widget id> --require-open-plan --require-screenshot --require-click-chain --require-evidence-consistency --require-passed --output .hoi4skill/gui_runtime_smoke_executor.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-click-probe --mod-root {} --target-widget <widget id> --click-plan .hoi4skill/gui_runtime_click_plan.json --require-executed-click --click-evidence \"<widget id> clicked\" --after-log <post-run error.log> --require-passed --output .hoi4skill/gui_runtime_click_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-runtime-state-probe --mod-root {} --target-widget <widget id> --before-log <baseline error.log> --after-log <post-run error.log> --require-passed --output .hoi4skill/gui_runtime_state_probe.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-error-regression --mod-root {} --input <post-run error.log> --baseline <baseline> --require-passed --output .hoi4skill/gui_error_regression.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-visual-smoke --mod-root {} --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --window-name <generated window> --window-opened --screenshot <screenshot.png> --resolution 1920x1080 --ui-scale 1.0 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
            mod_root.display(),
        ),
        format!(
            "hoi4skill gui-game-smoke-report --mod-root {} --apply-report <apply_gui_intent.json> --runtime-launch-plan .hoi4skill/gui_runtime_launch_plan.json --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-launched --mod-enabled --window-opened --screenshot <screenshot.png> --text-fit-ok --click-evidence <button/log evidence> --require-launch-plan --require-passed --output .hoi4skill/gui_game_smoke.json",
            mod_root.display(),
        ),
    ];
    let objective = vec![
        gui_request_acceptance_item_json(
            "code_final_check",
            "GUI code passed apply final-check and strict-code-index before runtime evidence.",
            code_passed,
            "apply_report.ok + final_check_ok + strict_validation_ok",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "HOI4 executable, descriptor, and code readiness were checked before runtime smoke.",
            launch_plan_ready,
            "gui_runtime_launch_plan.launch_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "A concrete country/window/open-trigger path is ready before accepting runtime evidence.",
            open_plan_ready && open_plan_mount_index_ready,
            "gui_runtime_open_plan.open_plan_ready + mount_index_ready when --require-open-plan is used",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan_mount_index",
            "When requested, runtime evidence requires indexed GUI window, parent token, and map-window mount evidence before playability.",
            open_plan_mount_index_ready,
            "gui_runtime_open_plan.mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_runner",
            "CLI runtime runner prepared or executed the HOI4 launch command without treating it as visual acceptance.",
            runner_ready,
            "gui_runtime_runner.runner_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_log_probe",
            "Post-run logs were probed for target window evidence and GUI runtime errors.",
            log_probe_ready,
            "gui_runtime_log_probe.log_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_screenshot",
            "A non-empty runtime screenshot report exists before visual acceptance.",
            screenshot_ready,
            "gui_runtime_screenshot.screenshot_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_strict_screenshot",
            "When requested, screenshot evidence is a readable image with acceptable bytes and dimensions.",
            strict_screenshot_ready,
            "gui_runtime_screenshot.strict_image_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_consistency",
            "When requested, screenshot hash matches across runtime screenshot, visual smoke, and game smoke reports.",
            screenshot_consistency_ready,
            "screenshot_hash equality",
        ),
        gui_request_acceptance_item_json(
            "runtime_layout_probe",
            "Interface layout provides target widget rectangles before runtime click planning.",
            layout_probe_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_click_plan",
            "A dry-run or executed click plan has coordinates for the target widget.",
            click_plan_ready,
            "gui_runtime_click_plan.click_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_click_execution",
            "When requested, the click plan proves a local mouse click was executed for the target widget.",
            executed_click_ready,
            "gui_runtime_click_plan.executed",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_probe",
            "Screenshot evidence names expected window and widget targets before visual acceptance.",
            visual_probe_ready,
            "gui_runtime_visual_probe.visual_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_pixel_probe",
            "Target widget screenshot rectangles contain visible non-flat pixels before runtime acceptance.",
            pixel_probe_ready,
            "gui_runtime_pixel_probe.pixel_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_style_match",
            "When requested, runtime evidence proves the generated GUI reuses parent component templates.",
            style_match_ready,
            "gui_runtime_style_match.style_match_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_matrix",
            "When requested, runtime visual evidence covers the required resolution/UI-scale matrix.",
            visual_matrix_ready,
            "gui_runtime_visual_matrix.visual_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_text_fit_matrix",
            "When requested, runtime text evidence proves required resolution/UI-scale coverage has no overflow.",
            text_fit_matrix_ready,
            "gui_runtime_text_fit_matrix.text_fit_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_smoke_executor",
            "When requested, runner/window/log/screenshot/click evidence is tied to one executor report.",
            runtime_smoke_executor_ready,
            "gui_runtime_smoke_executor.executor_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_smoke_consistency",
            "When requested, smoke executor proves open-plan, window, and target-widget evidence are consistent.",
            smoke_consistency_ready,
            "gui_runtime_smoke_executor.evidence_consistency_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_smoke_screenshot_delta",
            "When requested, smoke executor proves post-click screenshot differs from baseline screenshot.",
            smoke_screenshot_delta_ready,
            "gui_runtime_smoke_executor.screenshot_delta_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_click_probe",
            "Runtime click evidence names a concrete widget target and has no post-click GUI errors.",
            click_probe_ready,
            "gui_runtime_click_probe.click_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_state_probe",
            "Post-click machine evidence shows a log, screenshot, or expected state-token change.",
            state_probe_ready,
            "gui_runtime_state_probe.state_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "error_regression",
            "No new GUI-related error.log diagnostics remain.",
            error_regression_passed,
            "gui_error_regression.ok",
        ),
        gui_request_acceptance_item_json(
            "visual_smoke",
            "Window, screenshot, text-fit, and click evidence are present.",
            visual_passed,
            "gui_visual_smoke.visual_passed",
        ),
        gui_request_acceptance_item_json(
            "game_smoke",
            "Runtime game smoke proves the generated GUI opened with launch-plan evidence.",
            game_smoke_passed && game_smoke_launch_plan_passed,
            "gui_game_smoke.game_smoke_passed + launch_plan_passed",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"runtime_evidence_ready\": {},\n  \"require_open_plan\": {},\n  \"require_executed_click\": {},\n  \"require_strict_screenshot\": {},\n  \"require_screenshot_consistency\": {},\n  \"require_style_match\": {},\n  \"require_visual_matrix\": {},\n  \"require_text_fit_matrix\": {},\n  \"require_runtime_smoke_executor\": {},\n  \"require_smoke_consistency\": {},\n  \"require_screenshot_delta\": {},\n  \"screenshot_hash\": {},\n  \"visual_screenshot_hash\": {},\n  \"game_screenshot_hash\": {},\n  \"mod_root\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"runtime_log_probe\": {},\n  \"runtime_screenshot\": {},\n  \"runtime_layout_probe\": {},\n  \"runtime_click_plan\": {},\n  \"runtime_visual_probe\": {},\n  \"runtime_pixel_probe\": {},\n  \"runtime_style_match\": {},\n  \"runtime_visual_matrix\": {},\n  \"runtime_text_fit_matrix\": {},\n  \"runtime_smoke_executor\": {},\n  \"runtime_click_probe\": {},\n  \"runtime_state_probe\": {},\n  \"gui_error_regression\": {},\n  \"gui_visual_smoke\": {},\n  \"gui_game_smoke\": {},\n  \"checks\": {{\"code_passed\": {}, \"launch_plan_ready\": {}, \"open_plan_ready\": {}, \"open_plan_mount_index_ready\": {}, \"runner_ready\": {}, \"log_probe_ready\": {}, \"screenshot_ready\": {}, \"strict_screenshot_ready\": {}, \"screenshot_consistency_ready\": {}, \"layout_probe_ready\": {}, \"click_plan_ready\": {}, \"click_plan_executed\": {}, \"executed_click_ready\": {}, \"visual_probe_ready\": {}, \"pixel_probe_ready\": {}, \"style_match_ready\": {}, \"visual_matrix_ready\": {}, \"text_fit_matrix_ready\": {}, \"runtime_smoke_executor_ready\": {}, \"smoke_consistency_ready\": {}, \"smoke_screenshot_delta_ready\": {}, \"click_probe_ready\": {}, \"state_probe_ready\": {}, \"error_regression_passed\": {}, \"visual_passed\": {}, \"game_smoke_passed\": {}, \"game_smoke_launch_plan_passed\": {}}},\n  \"missing_evidence\": {},\n  \"allowed_ai_output\": {},\n  \"forbidden_ai_output\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(runtime_evidence_ready),
        json_bool(runtime_evidence_ready),
        json_bool(require_open_plan),
        json_bool(require_executed_click),
        json_bool(require_strict_screenshot),
        json_bool(require_screenshot_consistency),
        json_bool(require_style_match),
        json_bool(require_visual_matrix),
        json_bool(require_text_fit_matrix),
        json_bool(require_runtime_smoke_executor),
        json_bool(require_smoke_consistency),
        json_bool(require_screenshot_delta),
        json_optional_str(screenshot_hash.as_deref()),
        json_optional_str(visual_screenshot_hash.as_deref()),
        json_optional_str(game_screenshot_hash.as_deref()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_open_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(runtime_runner.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_log_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_screenshot.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_layout_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_click_plan.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_visual_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_pixel_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_style_match
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_visual_matrix
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_text_fit_matrix
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(
            runtime_smoke_executor
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(runtime_click_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(runtime_state_probe.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(error_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(visual_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            game_smoke_report
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(code_passed),
        json_bool(launch_plan_ready),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(runner_ready),
        json_bool(log_probe_ready),
        json_bool(screenshot_ready),
        json_bool(strict_screenshot_ready),
        json_bool(screenshot_consistency_ready),
        json_bool(layout_probe_ready),
        json_bool(click_plan_ready),
        json_bool(click_plan_executed),
        json_bool(executed_click_ready),
        json_bool(visual_probe_ready),
        json_bool(pixel_probe_ready),
        json_bool(style_match_ready),
        json_bool(visual_matrix_ready),
        json_bool(text_fit_matrix_ready),
        json_bool(runtime_smoke_executor_ready),
        json_bool(smoke_consistency_ready),
        json_bool(smoke_screenshot_delta_ready),
        json_bool(click_probe_ready),
        json_bool(state_probe_ready),
        json_bool(error_regression_passed),
        json_bool(visual_passed),
        json_bool(game_smoke_passed),
        json_bool(game_smoke_launch_plan_passed),
        json_array(&missing),
        json_array(&[
            "evidence paths and user answers for missing runtime checks".to_string(),
            "rerun commands that produce machine-readable reports".to_string(),
        ]),
        json_array(&[
            "raw Clausewitz GUI code".to_string(),
            "claims that generated GUI is playable while runtime_evidence_ready=false".to_string(),
            "handwritten gui_game_smoke.json without launch_plan_passed=true".to_string(),
        ]),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "Do not claim playable GUI acceptance unless runtime_evidence_ready=true or gui-playability-gate.playable_ready=true.".to_string(),
            "A weak AI may answer missing evidence questions, but Rust commands must write final reports.".to_string(),
            "Do not accept gui_game_smoke reports that omit launch_plan_passed=true.".to_string(),
        ]),
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_evidence_timeline_json(
    mod_root: &Path,
    launch_plan: &Path,
    open_plan: &Path,
    session_plan: &Path,
    runner: &Path,
    window_probe: &Path,
    capture_plan: &Path,
    log_probe: &Path,
    screenshot_report: &Path,
    layout_probe: &Path,
    click_plan: &Path,
    visual_probe: &Path,
    pixel_probe: &Path,
    style_match: &Path,
    visual_matrix: &Path,
    smoke_executor: &Path,
    click_probe: &Path,
    state_probe: &Path,
    error_report: &Path,
    visual_report: &Path,
    game_smoke: &Path,
    contract_report: &Path,
    playability_gate: &Path,
    require_open_plan: bool,
    require_executed_click: bool,
    require_strict_screenshot: bool,
    require_screenshot_consistency: bool,
    require_capture_plan: bool,
    require_session_plan: bool,
    require_style_match: bool,
    require_visual_matrix: bool,
    require_runtime_smoke_executor: bool,
) -> Result<String, String> {
    let launch_text = read_optional_existing_report(Some(launch_plan))?;
    let open_text = read_optional_existing_report(Some(open_plan))?;
    let session_text = read_optional_existing_report(Some(session_plan))?;
    let runner_text = read_optional_existing_report(Some(runner))?;
    let window_probe_text = read_optional_existing_report(Some(window_probe))?;
    let capture_text = read_optional_existing_report(Some(capture_plan))?;
    let log_text = read_optional_existing_report(Some(log_probe))?;
    let screenshot_text = read_optional_existing_report(Some(screenshot_report))?;
    let layout_text = read_optional_existing_report(Some(layout_probe))?;
    let click_plan_text = read_optional_existing_report(Some(click_plan))?;
    let visual_probe_text = read_optional_existing_report(Some(visual_probe))?;
    let pixel_text = read_optional_existing_report(Some(pixel_probe))?;
    let style_match_text = read_optional_existing_report(Some(style_match))?;
    let visual_matrix_text = read_optional_existing_report(Some(visual_matrix))?;
    let smoke_executor_text = read_optional_existing_report(Some(smoke_executor))?;
    let click_probe_text = read_optional_existing_report(Some(click_probe))?;
    let state_text = read_optional_existing_report(Some(state_probe))?;
    let error_text = read_optional_existing_report(Some(error_report))?;
    let visual_text = read_optional_existing_report(Some(visual_report))?;
    let game_text = read_optional_existing_report(Some(game_smoke))?;
    let contract_text = read_optional_existing_report(Some(contract_report))?;
    let gate_text = read_optional_existing_report(Some(playability_gate))?;

    let click_executed =
        status_json_top_level_bool_field_has_value(&click_plan_text, "executed", true);
    let strict_screenshot_ready = !require_strict_screenshot
        || status_json_top_level_bool_field_has_value(&screenshot_text, "strict_image_ready", true);
    let screenshot_hash = status_json_string_field(&screenshot_text, "screenshot_hash");
    let visual_hash = status_json_string_field(&visual_text, "screenshot_hash");
    let game_hash = status_json_string_field(&game_text, "screenshot_hash");
    let screenshot_hash_consistent = screenshot_hash.as_ref().is_some_and(|hash| {
        !hash.trim().is_empty()
            && visual_hash.as_deref() == Some(hash.as_str())
            && game_hash.as_deref() == Some(hash.as_str())
    });
    let screenshot_consistency_ready =
        !require_screenshot_consistency || screenshot_hash_consistent;
    let capture_plan_ready = !require_capture_plan
        || (!capture_text.is_empty()
            && status_json_string_field(&capture_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_window_capture_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &capture_text,
                "capture_plan_ready",
                true,
            ));
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let window_probe_required = require_capture_plan && !capture_text.is_empty();
    let window_probe_ready = !window_probe_required
        || (!window_probe_text.is_empty()
            && status_json_string_field(&window_probe_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_window_probe.v1")
            && status_json_top_level_bool_field_has_value(
                &window_probe_text,
                "window_probe_ready",
                true,
            ));
    let style_match_report_ready = !style_match_text.is_empty()
        && status_json_string_field(&style_match_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_style_match.v1")
        && status_json_top_level_bool_field_has_value(&style_match_text, "style_match_ready", true);
    let style_match_ready = !require_style_match || style_match_report_ready;
    let visual_matrix_report_ready = !visual_matrix_text.is_empty()
        && status_json_string_field(&visual_matrix_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_visual_matrix.v1")
        && status_json_top_level_bool_field_has_value(
            &visual_matrix_text,
            "visual_matrix_ready",
            true,
        );
    let visual_matrix_ready = !require_visual_matrix || visual_matrix_report_ready;
    let smoke_executor_report_ready = !smoke_executor_text.is_empty()
        && status_json_string_field(&smoke_executor_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_smoke_executor.v1")
        && status_json_top_level_bool_field_has_value(&smoke_executor_text, "executor_ready", true);
    let runtime_smoke_executor_ready =
        !require_runtime_smoke_executor || smoke_executor_report_ready;
    let open_plan_ready = !require_open_plan
        || (!open_text.is_empty()
            && status_json_string_field(&open_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_top_level_bool_field_has_value(&open_text, "open_plan_ready", true));
    let open_plan_mount_index_ready = !require_open_plan
        || (!open_text.is_empty()
            && status_json_string_field(&open_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_open_plan.v1")
            && status_json_bool_field_has_value(&open_text, "mount_index_ready", true));

    let mut events = vec![
        gui_runtime_timeline_event_json(
            "launch_plan",
            launch_plan,
            !launch_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &launch_text,
                    "launch_plan_ready",
                    true,
                ),
            "gui_runtime_launch_plan.launch_plan_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "open_plan",
            open_plan,
            open_plan_ready,
            "gui_runtime_open_plan.open_plan_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "open_plan_mount_index",
            open_plan,
            open_plan_mount_index_ready,
            "gui_runtime_open_plan.checks.mount_index_ready=true when open-plan is required",
        ),
        gui_runtime_timeline_event_json(
            "runtime_session",
            session_plan,
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "runner",
            runner,
            !runner_text.is_empty()
                && status_json_top_level_bool_field_has_value(&runner_text, "runner_ready", true),
            "gui_runtime_runner.runner_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "window_probe",
            window_probe,
            window_probe_ready,
            "gui_runtime_window_probe.window_probe_ready=true when window capture is required",
        ),
        gui_runtime_timeline_event_json(
            "window_capture_plan",
            capture_plan,
            capture_plan_ready,
            "gui_runtime_window_capture_plan.capture_plan_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "log_probe",
            log_probe,
            !log_text.is_empty()
                && status_json_top_level_bool_field_has_value(&log_text, "log_probe_ready", true),
            "gui_runtime_log_probe.log_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "screenshot",
            screenshot_report,
            !screenshot_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &screenshot_text,
                    "screenshot_ready",
                    true,
                )
                && strict_screenshot_ready,
            "gui_runtime_screenshot.screenshot_ready=true and strict_image_ready when required",
        ),
        gui_runtime_timeline_event_json(
            "layout_probe",
            layout_probe,
            !layout_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &layout_text,
                    "layout_probe_ready",
                    true,
                ),
            "gui_runtime_layout_probe.layout_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "click_plan",
            click_plan,
            !click_plan_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &click_plan_text,
                    "click_plan_ready",
                    true,
                )
                && (!require_executed_click || click_executed),
            "gui_runtime_click_plan.click_plan_ready=true and executed=true when required",
        ),
        gui_runtime_timeline_event_json(
            "visual_probe",
            visual_probe,
            !visual_probe_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &visual_probe_text,
                    "visual_probe_ready",
                    true,
                ),
            "gui_runtime_visual_probe.visual_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "pixel_probe",
            pixel_probe,
            !pixel_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &pixel_text,
                    "pixel_probe_ready",
                    true,
                ),
            "gui_runtime_pixel_probe.pixel_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "runtime_style_match",
            style_match,
            style_match_ready,
            "gui_runtime_style_match.style_match_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "runtime_visual_matrix",
            visual_matrix,
            visual_matrix_ready,
            "gui_runtime_visual_matrix.visual_matrix_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "runtime_smoke_executor",
            smoke_executor,
            runtime_smoke_executor_ready,
            "gui_runtime_smoke_executor.executor_ready=true when required",
        ),
        gui_runtime_timeline_event_json(
            "click_probe",
            click_probe,
            !click_probe_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &click_probe_text,
                    "click_probe_ready",
                    true,
                ),
            "gui_runtime_click_probe.click_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "state_probe",
            state_probe,
            !state_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &state_text,
                    "state_probe_ready",
                    true,
                ),
            "gui_runtime_state_probe.state_probe_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "error_regression",
            error_report,
            !error_text.is_empty()
                && status_json_top_level_bool_field_has_value(&error_text, "ok", true),
            "gui_error_regression.ok=true",
        ),
        gui_runtime_timeline_event_json(
            "visual_smoke",
            visual_report,
            !visual_text.is_empty()
                && status_json_top_level_bool_field_has_value(&visual_text, "visual_passed", true),
            "gui_visual_smoke.visual_passed=true",
        ),
        gui_runtime_timeline_event_json(
            "game_smoke",
            game_smoke,
            !game_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &game_text,
                    "game_smoke_passed",
                    true,
                )
                && status_json_top_level_bool_field_has_value(
                    &game_text,
                    "launch_plan_passed",
                    true,
                ),
            "gui_game_smoke.game_smoke_passed=true + launch_plan_passed=true",
        ),
        gui_runtime_timeline_event_json(
            "runtime_contract",
            contract_report,
            !contract_text.is_empty()
                && status_json_top_level_bool_field_has_value(
                    &contract_text,
                    "runtime_evidence_ready",
                    true,
                ),
            "gui_runtime_evidence_contract.runtime_evidence_ready=true",
        ),
        gui_runtime_timeline_event_json(
            "playability_gate",
            playability_gate,
            !gate_text.is_empty()
                && status_json_top_level_bool_field_has_value(&gate_text, "playable_ready", true),
            "gui_playability_gate.playable_ready=true",
        ),
    ];
    if require_screenshot_consistency {
        events.insert(
            5,
            gui_runtime_timeline_event_json(
                "screenshot_hash_consistency",
                screenshot_report,
                screenshot_consistency_ready,
                "matching screenshot_hash across screenshot/visual/game smoke reports",
            ),
        );
    }
    let first_blocker = events
        .iter()
        .find(|event| !status_json_top_level_bool_field_has_value(event, "ready", true))
        .and_then(|event| status_json_string_field(event, "id"));
    let timeline_ready = first_blocker.is_none();
    let status = if timeline_ready {
        "timeline_ready"
    } else {
        "blocked_runtime_timeline"
    };
    let objective = vec![
        gui_request_acceptance_item_json(
            "ordered_runtime_evidence",
            "Runtime evidence is represented as ordered machine-readable events.",
            !events.is_empty(),
            "timeline.events",
        ),
        gui_request_acceptance_item_json(
            "screenshot_consistency",
            "When requested, visual reports are tied to the same screenshot hash.",
            screenshot_consistency_ready,
            "screenshot_hash consistency",
        ),
        gui_request_acceptance_item_json(
            "window_capture_plan",
            "When requested, screenshot capture is tied to a ready window capture plan.",
            capture_plan_ready,
            "gui_runtime_window_capture_plan.capture_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, runtime evidence is tied to a concrete game session plan.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan_mount_index",
            "When requested, runtime open-plan evidence proves GUI mount/window symbols exist in indexed code.",
            open_plan_mount_index_ready,
            "gui_runtime_open_plan.checks.mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_style_match",
            "When requested, runtime evidence proves generated GUI components match the parent style template.",
            style_match_ready,
            "gui_runtime_style_match.style_match_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_matrix",
            "When requested, runtime timeline includes multi-resolution/UI-scale visual matrix evidence.",
            visual_matrix_ready,
            "gui_runtime_visual_matrix.visual_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_smoke_executor",
            "When requested, runtime evidence has one executor report tying runner/window/log/screenshot/click reports together.",
            runtime_smoke_executor_ready,
            "gui_runtime_smoke_executor.executor_ready",
        ),
        gui_request_acceptance_item_json(
            "window_probe",
            "When a window capture plan exists, timeline requires a matching OS window probe.",
            window_probe_ready,
            "gui_runtime_window_probe.window_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "first_blocker",
            "Weak-AI repair receives the first failing runtime evidence step instead of raw code guesses.",
            timeline_ready || first_blocker.is_some(),
            "first_blocker",
        ),
        gui_request_acceptance_item_json(
            "playable_runtime_chain",
            "Timeline reaches contract and playability gate readiness.",
            timeline_ready,
            "runtime_contract + playability_gate",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_timeline.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"timeline_ready\": {},\n  \"require_open_plan\": {},\n  \"require_executed_click\": {},\n  \"require_strict_screenshot\": {},\n  \"require_screenshot_consistency\": {},\n  \"require_capture_plan\": {},\n  \"require_session_plan\": {},\n  \"require_style_match\": {},\n  \"require_visual_matrix\": {},\n  \"require_runtime_smoke_executor\": {},\n  \"open_plan_ready\": {},\n  \"open_plan_mount_index_ready\": {},\n  \"session_plan_ready\": {},\n  \"window_probe_ready\": {},\n  \"capture_plan_ready\": {},\n  \"style_match_ready\": {},\n  \"visual_matrix_ready\": {},\n  \"runtime_smoke_executor_ready\": {},\n  \"screenshot_hash\": {},\n  \"visual_screenshot_hash\": {},\n  \"game_screenshot_hash\": {},\n  \"screenshot_hash_consistent\": {},\n  \"first_blocker\": {},\n  \"mod_root\": {},\n  \"events\": [\n{}\n  ],\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(timeline_ready),
        json_bool(timeline_ready),
        json_bool(require_open_plan),
        json_bool(require_executed_click),
        json_bool(require_strict_screenshot),
        json_bool(require_screenshot_consistency),
        json_bool(require_capture_plan),
        json_bool(require_session_plan),
        json_bool(require_style_match),
        json_bool(require_visual_matrix),
        json_bool(require_runtime_smoke_executor),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(session_plan_ready),
        json_bool(window_probe_ready),
        json_bool(capture_plan_ready),
        json_bool(style_match_ready),
        json_bool(visual_matrix_ready),
        json_bool(runtime_smoke_executor_ready),
        json_optional_str(screenshot_hash.as_deref()),
        json_optional_str(visual_hash.as_deref()),
        json_optional_str(game_hash.as_deref()),
        json_bool(screenshot_hash_consistent),
        json_optional_str(first_blocker.as_deref()),
        json_str(&mod_root.display().to_string()),
        events.join(",\n"),
        objective.join(",\n"),
        json_array(&[
            "Do not claim runtime GUI playability while timeline_ready=false.".to_string(),
            "If open_plan_mount_index_ready=false, repair the indexed GUI mount/window route before collecting later runtime proof.".to_string(),
            "If first_blocker is present, repair that report before changing generated GUI code.".to_string(),
            "Screenshot hash mismatches mean the visual/game evidence is not the same runtime observation.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_timeline_event_json(
    id: &str,
    path: &Path,
    ready: bool,
    requirement: &str,
) -> String {
    let text = read_optional_existing_report(Some(path)).unwrap_or_default();
    let status = top_level_json_string_field(&text, "status").unwrap_or_else(|| {
        if path.is_file() {
            "present".to_string()
        } else {
            "missing".to_string()
        }
    });
    format!(
        "    {{\"id\": {}, \"ready\": {}, \"path\": {}, \"status\": {}, \"requirement\": {}}}",
        json_str(id),
        json_bool(ready),
        json_str(&path.display().to_string()),
        json_str(&status),
        json_str(requirement),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_evidence_collect_report_json(
    mod_root: &Path,
    game_root: &Path,
    output_dir: &Path,
    apply_report: &Path,
    runtime_launch_plan: &Path,
    runtime_open_plan: &Path,
    runtime_runner: &Path,
    error_log: &Path,
    baseline: Option<&Path>,
    screenshot: Option<&Path>,
    session_plan_report: &Path,
    log_probe_report: &Path,
    window_probe_report: &Path,
    capture_plan_report: &Path,
    screenshot_report: &Path,
    layout_probe_report: &Path,
    click_plan_report: &Path,
    visual_probe_report: &Path,
    pixel_probe_report: &Path,
    style_match_report: &Path,
    visual_matrix_report: &Path,
    text_fit_matrix_report: &Path,
    click_probe_report: &Path,
    state_probe_report: &Path,
    error_report: &Path,
    visual_report: &Path,
    game_smoke_report: &Path,
    contract_report: &Path,
    evidence_bundle_report: &Path,
    evidence_manifest_report: &Path,
    runtime_smoke_executor: Option<&Path>,
    playability_report: &Path,
    timeline_report: &Path,
    runtime_evidence_ready: bool,
    evidence_bundle_ready: bool,
    style_match_ready: bool,
    require_style_match: bool,
    visual_matrix_ready: bool,
    require_visual_matrix: bool,
    text_fit_matrix_ready: bool,
    require_text_fit_matrix: bool,
    runtime_smoke_executor_ready: bool,
    require_runtime_smoke_executor: bool,
    manifest_ready: bool,
    manifest_machine_ready: bool,
    playable_ready: bool,
    timeline_ready: bool,
    steps: &[String],
) -> String {
    let ok = runtime_evidence_ready
        && playable_ready
        && timeline_ready
        && (!require_visual_matrix || visual_matrix_ready)
        && (!require_text_fit_matrix || text_fit_matrix_ready)
        && (!require_runtime_smoke_executor || runtime_smoke_executor_ready);
    let status = if ok {
        "runtime_evidence_collected"
    } else if require_visual_matrix && !visual_matrix_ready {
        "blocked_runtime_visual_matrix"
    } else if require_text_fit_matrix && !text_fit_matrix_ready {
        "blocked_runtime_text_fit_matrix"
    } else if require_runtime_smoke_executor && !runtime_smoke_executor_ready {
        "blocked_runtime_smoke_executor"
    } else if !runtime_evidence_ready {
        "blocked_runtime_evidence"
    } else if !timeline_ready {
        "blocked_runtime_timeline"
    } else {
        "blocked_playability_gate"
    };
    let objective = vec![
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "Runtime country/window/open-trigger plan was converted into a machine-readable report.",
            runtime_open_plan.is_file(),
            "gui_runtime_open_plan.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_session_plan",
            "Runtime launch/open/evidence targets were merged into a concrete in-game session plan.",
            session_plan_report.is_file(),
            "gui_runtime_session_plan.json",
        ),
        gui_request_acceptance_item_json(
            "log_probe",
            "Post-run logs were converted into a runtime log probe report.",
            log_probe_report.is_file(),
            "gui_runtime_log_probe.json",
        ),
        gui_request_acceptance_item_json(
            "window_probe",
            "Windows process/window title probing was converted into a runtime window probe report.",
            window_probe_report.is_file(),
            "gui_runtime_window_probe.json",
        ),
        gui_request_acceptance_item_json(
            "window_capture_plan",
            "Window name, runner evidence, and screenshot target were converted into a capture plan.",
            capture_plan_report.is_file(),
            "gui_runtime_window_capture_plan.json",
        ),
        gui_request_acceptance_item_json(
            "screenshot_probe",
            "Runtime screenshot evidence was converted into a screenshot report.",
            screenshot_report.is_file(),
            "gui_runtime_screenshot.json",
        ),
        gui_request_acceptance_item_json(
            "layout_probe",
            "Interface GUI files were converted into runtime layout rectangles.",
            layout_probe_report.is_file(),
            "gui_runtime_layout_probe.json",
        ),
        gui_request_acceptance_item_json(
            "click_plan",
            "Runtime target widget layout was converted into a click coordinate plan.",
            click_plan_report.is_file(),
            "gui_runtime_click_plan.json",
        ),
        gui_request_acceptance_item_json(
            "visual_probe",
            "Runtime screenshot evidence was converted into a target-aware visual probe.",
            visual_probe_report.is_file(),
            "gui_runtime_visual_probe.json",
        ),
        gui_request_acceptance_item_json(
            "pixel_probe",
            "Runtime screenshot target rectangles were checked for visible pixel evidence.",
            pixel_probe_report.is_file(),
            "gui_runtime_pixel_probe.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_style_match",
            "When requested, parent GUI component/sprite/font/structure reuse was converted into runtime style evidence.",
            !require_style_match || style_match_ready,
            "gui_runtime_style_match.style_match_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_visual_matrix",
            "When requested, visual evidence was checked as a resolution/UI-scale matrix.",
            !require_visual_matrix || visual_matrix_ready,
            "gui_runtime_visual_matrix.visual_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_text_fit_matrix",
            "When requested, runtime text evidence was checked for overflow across required resolution/UI-scale coverage.",
            !require_text_fit_matrix || text_fit_matrix_ready,
            "gui_runtime_text_fit_matrix.text_fit_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "click_probe",
            "Runtime click evidence was converted into a target-aware click probe.",
            click_probe_report.is_file(),
            "gui_runtime_click_probe.json",
        ),
        gui_request_acceptance_item_json(
            "state_probe",
            "Post-click before/after evidence was converted into a state-delta probe.",
            state_probe_report.is_file(),
            "gui_runtime_state_probe.json",
        ),
        gui_request_acceptance_item_json(
            "error_regression",
            "Post-run error.log was converted into a GUI regression report.",
            error_report.is_file(),
            "gui_error_regression.json",
        ),
        gui_request_acceptance_item_json(
            "visual_smoke",
            "Runtime screenshot/window/text/click evidence was converted into visual smoke.",
            visual_report.is_file(),
            "gui_visual_smoke.json",
        ),
        gui_request_acceptance_item_json(
            "game_smoke",
            "Runtime evidence was converted into game smoke with launch-plan proof.",
            game_smoke_report.is_file(),
            "gui_game_smoke.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_contract",
            "All runtime evidence reports were merged into a machine-readable contract.",
            runtime_evidence_ready,
            "gui_runtime_evidence_contract.runtime_evidence_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_bundle",
            "Before/after logs, screenshots, target click, and state evidence were merged into a bundle.",
            evidence_bundle_ready,
            "gui_runtime_evidence_bundle.bundle_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_manifest",
            "Runtime evidence artifacts were summarized into a manifest that separates machine evidence from playable claims.",
            manifest_machine_ready,
            "gui_runtime_evidence_manifest.machine_runtime_evidence_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_smoke_executor",
            "When required, automatic runtime smoke executor produced runner/window/log/screenshot evidence.",
            !require_runtime_smoke_executor || runtime_smoke_executor_ready,
            "gui_runtime_smoke_executor.executor_ready",
        ),
        gui_request_acceptance_item_json(
            "playability_gate",
            "Final playable gate consumed code, error, visual, and game smoke reports.",
            playable_ready,
            "gui_playability_gate.playable_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_timeline",
            "Runtime evidence reports were ordered into a timeline with first-blocker and screenshot hash checks.",
            timeline_ready,
            "gui_runtime_evidence_timeline.timeline_ready",
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"runtime_evidence_ready\": {},\n  \"runtime_evidence_bundle_ready\": {},\n  \"runtime_evidence_manifest_ready\": {},\n  \"machine_runtime_evidence_ready\": {},\n  \"require_style_match\": {},\n  \"style_match_ready\": {},\n  \"require_visual_matrix\": {},\n  \"visual_matrix_ready\": {},\n  \"require_text_fit_matrix\": {},\n  \"text_fit_matrix_ready\": {},\n  \"require_runtime_smoke_executor\": {},\n  \"runtime_smoke_executor_ready\": {},\n  \"playable_ready\": {},\n  \"timeline_ready\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"output_dir\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"error_log\": {},\n  \"baseline\": {},\n  \"screenshot\": {},\n  \"gui_runtime_session_plan\": {},\n  \"gui_runtime_log_probe\": {},\n  \"gui_runtime_window_probe\": {},\n  \"gui_runtime_window_capture_plan\": {},\n  \"gui_runtime_screenshot\": {},\n  \"gui_runtime_layout_probe\": {},\n  \"gui_runtime_click_plan\": {},\n  \"gui_runtime_visual_probe\": {},\n  \"gui_runtime_pixel_probe\": {},\n  \"gui_runtime_style_match\": {},\n  \"gui_runtime_visual_matrix\": {},\n  \"gui_runtime_text_fit_matrix\": {},\n  \"gui_runtime_click_probe\": {},\n  \"gui_runtime_state_probe\": {},\n  \"gui_error_regression\": {},\n  \"gui_visual_smoke\": {},\n  \"gui_game_smoke\": {},\n  \"runtime_evidence_contract\": {},\n  \"runtime_evidence_bundle\": {},\n  \"runtime_evidence_manifest\": {},\n  \"runtime_smoke_executor\": {},\n  \"playability_gate\": {},\n  \"runtime_evidence_timeline\": {},\n  \"steps\": [\n{}\n  ],\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(runtime_evidence_ready),
        json_bool(evidence_bundle_ready),
        json_bool(manifest_ready),
        json_bool(manifest_machine_ready),
        json_bool(require_style_match),
        json_bool(style_match_ready),
        json_bool(require_visual_matrix),
        json_bool(visual_matrix_ready),
        json_bool(require_text_fit_matrix),
        json_bool(text_fit_matrix_ready),
        json_bool(require_runtime_smoke_executor),
        json_bool(runtime_smoke_executor_ready),
        json_bool(playable_ready),
        json_bool(timeline_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_str(&runtime_launch_plan.display().to_string()),
        json_str(&runtime_open_plan.display().to_string()),
        json_str(&runtime_runner.display().to_string()),
        json_str(&error_log.display().to_string()),
        json_optional_str(baseline.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(screenshot.map(|path| path.display().to_string()).as_deref()),
        json_str(&session_plan_report.display().to_string()),
        json_str(&log_probe_report.display().to_string()),
        json_str(&window_probe_report.display().to_string()),
        json_str(&capture_plan_report.display().to_string()),
        json_str(&screenshot_report.display().to_string()),
        json_str(&layout_probe_report.display().to_string()),
        json_str(&click_plan_report.display().to_string()),
        json_str(&visual_probe_report.display().to_string()),
        json_str(&pixel_probe_report.display().to_string()),
        json_str(&style_match_report.display().to_string()),
        json_str(&visual_matrix_report.display().to_string()),
        json_str(&text_fit_matrix_report.display().to_string()),
        json_str(&click_probe_report.display().to_string()),
        json_str(&state_probe_report.display().to_string()),
        json_str(&error_report.display().to_string()),
        json_str(&visual_report.display().to_string()),
        json_str(&game_smoke_report.display().to_string()),
        json_str(&contract_report.display().to_string()),
        json_str(&evidence_bundle_report.display().to_string()),
        json_str(&evidence_manifest_report.display().to_string()),
        json_optional_str(
            runtime_smoke_executor
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&playability_report.display().to_string()),
        json_str(&timeline_report.display().to_string()),
        steps.join(",\n"),
        objective.join(",\n"),
        json_array(&[
            "Do not accept collected evidence unless runtime_evidence_ready=true and playable_ready=true.".to_string(),
            "This command aggregates machine reports; it does not authorize raw AI Clausewitz GUI edits.".to_string(),
            "If a step failed, inspect that step report before rerunning collect.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_one_shot_report_path(
    map: &ArgMap,
    output_dir: &Path,
    keys: &[&str],
    default_relative: &str,
) -> Result<PathBuf, String> {
    for key in keys {
        if let Some(value) = value(map, key) {
            return normalize_path(value);
        }
    }
    Ok(output_dir.join(default_relative))
}

pub(super) fn gui_runtime_one_shot_workflow_paths(
    map: &ArgMap,
) -> Result<Option<(PathBuf, PathBuf)>, String> {
    if let Some(path) = value(map, "workflow-report")
        .or_else(|| value(map, "gui-workflow-report"))
        .or_else(|| value(map, "request-workflow-report"))
    {
        let workflow_report = normalize_path(path)?;
        let workflow_dir = value(map, "workflow-dir")
            .or_else(|| value(map, "gui-workflow-dir"))
            .map(normalize_path)
            .transpose()?
            .unwrap_or_else(|| {
                workflow_report
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("."))
            });
        return Ok(Some((workflow_report, workflow_dir)));
    }
    if let Some(dir) = value(map, "workflow-dir").or_else(|| value(map, "gui-workflow-dir")) {
        let workflow_dir = normalize_path(dir)?;
        return Ok(Some((
            workflow_dir.join("gui_request_workflow.json"),
            workflow_dir,
        )));
    }
    Ok(None)
}

pub(super) fn gui_runtime_one_shot_gate_report_json(
    mod_root: &Path,
    output_dir: &Path,
    collect_report: &Path,
    contract_report: &Path,
    playability_report: &Path,
    timeline_report: &Path,
    manifest_report: &Path,
    repair_context: Option<&Path>,
    repair_markdown: Option<&Path>,
    repair_report: &str,
    require_playable: bool,
    require_open_plan: bool,
    require_timeline: bool,
    require_text_fit_matrix: bool,
) -> Result<String, String> {
    let collect_text = read_utf8_lossy(collect_report).unwrap_or_default();
    let contract_text = read_utf8_lossy(contract_report).unwrap_or_default();
    let gate_text = read_utf8_lossy(playability_report).unwrap_or_default();
    let timeline_text = read_utf8_lossy(timeline_report).unwrap_or_default();
    let manifest_text = read_utf8_lossy(manifest_report).unwrap_or_default();
    let collect_exists = !collect_text.is_empty();
    let contract_exists = !contract_text.is_empty();
    let gate_exists = !gate_text.is_empty();
    let timeline_exists = !timeline_text.is_empty();
    let manifest_exists = !manifest_text.is_empty();
    let runtime_evidence_ready =
        status_json_top_level_bool_field_has_value(&collect_text, "runtime_evidence_ready", true)
            || status_json_top_level_bool_field_has_value(
                &contract_text,
                "runtime_evidence_ready",
                true,
            );
    let contract_requires_open_plan =
        status_json_top_level_bool_field_has_value(&contract_text, "require_open_plan", true);
    let open_plan_ready = status_json_bool_field_has_value(&contract_text, "open_plan_ready", true)
        || status_json_top_level_bool_field_has_value(&collect_text, "open_plan_ready", true);
    let open_plan_mount_index_ready =
        status_json_bool_field_has_value(&contract_text, "open_plan_mount_index_ready", true)
            || status_json_top_level_bool_field_has_value(
                &collect_text,
                "open_plan_mount_index_ready",
                true,
            );
    let open_plan_gate_ready = !require_open_plan
        || contract_requires_open_plan && open_plan_ready && open_plan_mount_index_ready;
    let timeline_ready = !require_timeline
        || (timeline_exists
            && status_json_top_level_bool_field_has_value(&timeline_text, "timeline_ready", true));
    let runtime_manifest_ready =
        status_json_top_level_bool_field_has_value(&manifest_text, "runtime_manifest_ready", true);
    let machine_runtime_evidence_ready = status_json_top_level_bool_field_has_value(
        &manifest_text,
        "machine_runtime_evidence_ready",
        true,
    );
    let playable_ready =
        status_json_top_level_bool_field_has_value(&collect_text, "playable_ready", true)
            || status_json_top_level_bool_field_has_value(&gate_text, "playable_ready", true);
    let text_fit_matrix_ready = !require_text_fit_matrix
        || status_json_top_level_bool_field_has_value(&collect_text, "text_fit_matrix_ready", true)
        || status_json_top_level_bool_field_has_value(&gate_text, "text_fit_matrix_ready", true);
    let ok = if require_playable {
        runtime_evidence_ready
            && playable_ready
            && runtime_manifest_ready
            && open_plan_gate_ready
            && timeline_ready
            && text_fit_matrix_ready
    } else {
        (runtime_evidence_ready || playable_ready || machine_runtime_evidence_ready)
            && open_plan_gate_ready
            && timeline_ready
            && text_fit_matrix_ready
    };
    let status = if !contract_exists {
        "missing_runtime_evidence_contract"
    } else if !gate_exists {
        "missing_playability_gate"
    } else if !timeline_ready {
        "missing_runtime_timeline"
    } else if !manifest_exists {
        "missing_runtime_evidence_manifest"
    } else if require_playable && !runtime_manifest_ready {
        "runtime_manifest_incomplete"
    } else if !text_fit_matrix_ready {
        "missing_runtime_text_fit_matrix"
    } else if playable_ready && runtime_evidence_ready {
        "playable_ready"
    } else if runtime_evidence_ready {
        "runtime_evidence_ready"
    } else {
        "runtime_evidence_incomplete"
    };
    let runtime_checks = gui_one_shot_top_level_object_json(&contract_text, "checks");
    let timeline_checks =
        gui_runtime_one_shot_timeline_summary_json(&timeline_text, timeline_exists);
    let manifest_summary =
        gui_runtime_one_shot_manifest_summary_json(&manifest_text, manifest_exists);
    let playability_checks = gui_one_shot_top_level_object_json(&gate_text, "checks");
    let repair_context_ready =
        status_json_top_level_bool_field_has_value(repair_report, "repair_context_ready", true);
    let repair_needed =
        status_json_top_level_bool_field_has_value(repair_report, "repair_needed", true);
    let repair_status = top_level_json_string_field(repair_report, "status")
        .unwrap_or_else(|| "not_requested".to_string());
    let missing_evidence = gui_runtime_one_shot_missing_evidence_json(
        &contract_text,
        &gate_text,
        collect_exists,
        contract_exists,
        gate_exists,
        require_open_plan,
        contract_requires_open_plan,
        open_plan_ready,
        timeline_exists,
        require_timeline,
        timeline_ready,
        require_text_fit_matrix,
        text_fit_matrix_ready,
        manifest_exists,
        runtime_manifest_ready,
        machine_runtime_evidence_ready,
    );
    let evidence_summary = gui_runtime_one_shot_evidence_summary_json(
        &collect_text,
        &contract_text,
        &gate_text,
        collect_exists,
        contract_exists,
        gate_exists,
    );
    let final_runtime_acceptance = gui_runtime_one_shot_final_acceptance_json(
        &contract_text,
        &gate_text,
        runtime_evidence_ready,
        playable_ready,
        require_playable,
        require_open_plan,
        contract_requires_open_plan,
        open_plan_ready,
        open_plan_mount_index_ready,
        require_text_fit_matrix,
        text_fit_matrix_ready,
        runtime_manifest_ready,
        machine_runtime_evidence_ready,
    );
    let boundary = gui_runtime_one_shot_boundary_json(
        runtime_evidence_ready,
        playable_ready,
        require_open_plan,
        open_plan_gate_ready,
        require_text_fit_matrix,
        text_fit_matrix_ready,
        runtime_manifest_ready,
        machine_runtime_evidence_ready,
    );
    let next_commands = gui_runtime_one_shot_next_commands_json(&contract_text, &gate_text);
    let blockers = gui_runtime_one_shot_blockers(
        collect_exists,
        contract_exists,
        gate_exists,
        runtime_evidence_ready,
        playable_ready,
        require_playable,
        require_open_plan,
        open_plan_gate_ready,
        open_plan_mount_index_ready,
        require_timeline,
        timeline_ready,
        manifest_exists,
        runtime_manifest_ready,
        machine_runtime_evidence_ready,
        require_text_fit_matrix,
        text_fit_matrix_ready,
    );
    let objective = vec![
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "When requested, runtime acceptance proves the GUI open path and indexed mount route through a required open-plan contract.",
            open_plan_gate_ready,
            "gui_runtime_evidence_contract.require_open_plan + checks.open_plan_ready + checks.open_plan_mount_index_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_contract",
            "Runtime evidence contract exists and reports every required runtime probe check.",
            contract_exists,
            "gui_runtime_evidence_contract.json",
        ),
        gui_request_acceptance_item_json(
            "playability_gate",
            "Playability gate exists and distinguishes code, error, visual, and game-smoke evidence.",
            gate_exists,
            "gui_playability_gate.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_ready",
            "Runtime probes, error regression, visual smoke, and game smoke are all machine-ready.",
            runtime_evidence_ready,
            "runtime_evidence_contract.runtime_evidence_ready",
        ),
        gui_request_acceptance_item_json(
            "playable_ready",
            "Generated GUI is accepted as playable only after runtime evidence and playability gate pass.",
            playable_ready,
            "gui_playability_gate.playable_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_text_fit_matrix",
            "When requested, runtime acceptance requires text-fit matrix evidence across required resolution/UI-scale coverage.",
            text_fit_matrix_ready,
            "gui_runtime_evidence_collect.text_fit_matrix_ready || gui_playability_gate.text_fit_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_timeline",
            "When requested, runtime evidence timeline proves ordered steps and first-blocker safety.",
            timeline_ready,
            "gui_runtime_evidence_timeline.timeline_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_manifest",
            "Runtime one-shot consumes a manifest that separates machine evidence from playable claims.",
            manifest_exists && (!require_playable || runtime_manifest_ready),
            "gui_runtime_evidence_manifest.runtime_manifest_ready",
        ),
        gui_request_acceptance_item_json(
            "anti_hallucination_boundary",
            "AI is blocked from claiming playability while runtime evidence is incomplete.",
            !(!runtime_evidence_ready || !playable_ready) || !ok,
            "anti_hallucination_boundary",
        ),
        gui_request_acceptance_item_json(
            "runtime_repair_context",
            "Runtime/playability failure can be fed back to AI only as evidence questions or intent repair.",
            repair_context.is_none() || repair_context_ready,
            "gui_runtime_repair_context.json",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"require_playable\": {},\n  \"require_open_plan\": {},\n  \"require_timeline\": {},\n  \"require_text_fit_matrix\": {},\n  \"contract_requires_open_plan\": {},\n  \"open_plan_ready\": {},\n  \"open_plan_mount_index_ready\": {},\n  \"open_plan_gate_ready\": {},\n  \"runtime_evidence_ready\": {},\n  \"playable_ready\": {},\n  \"runtime_manifest_ready\": {},\n  \"machine_runtime_evidence_ready\": {},\n  \"text_fit_matrix_ready\": {},\n  \"timeline_ready\": {},\n  \"repair_context_ready\": {},\n  \"repair_needed\": {},\n  \"repair_status\": {},\n  \"mod_root\": {},\n  \"output_dir\": {},\n  \"collect_report\": {},\n  \"runtime_evidence_contract\": {},\n  \"playability_gate\": {},\n  \"runtime_evidence_timeline\": {},\n  \"runtime_evidence_manifest\": {},\n  \"repair_context\": {},\n  \"repair_context_markdown\": {},\n  \"runtime_checks\": {},\n  \"timeline_checks\": {},\n  \"manifest_summary\": {},\n  \"playability_checks\": {},\n  \"runtime_evidence_summary\": {},\n  \"final_runtime_acceptance\": {},\n  \"anti_hallucination_boundary\": {},\n  \"missing_evidence\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(require_playable),
        json_bool(require_open_plan),
        json_bool(require_timeline),
        json_bool(require_text_fit_matrix),
        json_bool(contract_requires_open_plan),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(open_plan_gate_ready),
        json_bool(runtime_evidence_ready),
        json_bool(playable_ready),
        json_bool(runtime_manifest_ready),
        json_bool(machine_runtime_evidence_ready),
        json_bool(text_fit_matrix_ready),
        json_bool(timeline_ready),
        json_bool(repair_context_ready),
        json_bool(repair_needed),
        json_str(&repair_status),
        json_str(&mod_root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&collect_report.display().to_string()),
        json_str(&contract_report.display().to_string()),
        json_str(&playability_report.display().to_string()),
        json_str(&timeline_report.display().to_string()),
        json_str(&manifest_report.display().to_string()),
        json_optional_str(repair_context.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(repair_markdown.map(|path| path.display().to_string()).as_deref()),
        runtime_checks,
        timeline_checks,
        manifest_summary,
        playability_checks,
        evidence_summary,
        final_runtime_acceptance,
        boundary,
        missing_evidence,
        json_array(&blockers),
        next_commands,
        objective.join(",\n"),
        json_array(&[
            "Do not claim GUI playability unless gui_runtime_one_shot_gate.playable_ready=true.".to_string(),
            "Runtime one-shot consumes machine-readable reports; it does not accept prose claims as evidence.".to_string(),
            "If runtime evidence is missing, run gui-runtime-evidence-collect or the listed probe commands before release.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_one_shot_evidence_summary_json(
    collect_text: &str,
    contract_text: &str,
    gate_text: &str,
    collect_exists: bool,
    contract_exists: bool,
    gate_exists: bool,
) -> String {
    let contract_status =
        top_level_json_string_field(contract_text, "status").unwrap_or_else(|| "missing".into());
    let gate_status =
        top_level_json_string_field(gate_text, "status").unwrap_or_else(|| "missing".into());
    let collect_status =
        top_level_json_string_field(collect_text, "status").unwrap_or_else(|| "missing".into());
    let missing_count = status_json_string_array_values(contract_text, "missing_evidence").len();
    format!(
        "{{\"collect_exists\": {}, \"collect_status\": {}, \"contract_exists\": {}, \"contract_status\": {}, \"playability_gate_exists\": {}, \"playability_gate_status\": {}, \"missing_evidence_count\": {}}}",
        json_bool(collect_exists),
        json_str(&collect_status),
        json_bool(contract_exists),
        json_str(&contract_status),
        json_bool(gate_exists),
        json_str(&gate_status),
        missing_count,
    )
}

pub(super) fn gui_runtime_one_shot_final_acceptance_json(
    contract_text: &str,
    gate_text: &str,
    runtime_evidence_ready: bool,
    playable_ready: bool,
    require_playable: bool,
    require_open_plan: bool,
    contract_requires_open_plan: bool,
    open_plan_ready: bool,
    open_plan_mount_index_ready: bool,
    require_text_fit_matrix: bool,
    text_fit_matrix_ready: bool,
    runtime_manifest_ready: bool,
    machine_runtime_evidence_ready: bool,
) -> String {
    let code_passed = status_json_bool_field_has_value(contract_text, "code_passed", true)
        || status_json_bool_field_has_value(gate_text, "code_passed", true);
    let launch_plan_ready =
        status_json_bool_field_has_value(contract_text, "launch_plan_ready", true);
    let open_plan_gate_ready = !require_open_plan
        || contract_requires_open_plan && open_plan_ready && open_plan_mount_index_ready;
    let runner_ready = status_json_bool_field_has_value(contract_text, "runner_ready", true);
    let log_probe_ready = status_json_bool_field_has_value(contract_text, "log_probe_ready", true);
    let screenshot_ready =
        status_json_bool_field_has_value(contract_text, "screenshot_ready", true);
    let layout_probe_ready =
        status_json_bool_field_has_value(contract_text, "layout_probe_ready", true);
    let click_plan_ready =
        status_json_bool_field_has_value(contract_text, "click_plan_ready", true);
    let visual_probe_ready =
        status_json_bool_field_has_value(contract_text, "visual_probe_ready", true);
    let pixel_probe_ready =
        status_json_bool_field_has_value(contract_text, "pixel_probe_ready", true);
    let click_probe_ready =
        status_json_bool_field_has_value(contract_text, "click_probe_ready", true);
    let state_probe_ready =
        status_json_bool_field_has_value(contract_text, "state_probe_ready", true);
    let error_regression_passed =
        status_json_bool_field_has_value(contract_text, "error_regression_passed", true)
            || status_json_bool_field_has_value(gate_text, "error_regression_passed", true);
    let visual_passed = status_json_bool_field_has_value(contract_text, "visual_passed", true)
        || status_json_bool_field_has_value(gate_text, "visual_passed", true);
    let game_smoke_passed =
        status_json_bool_field_has_value(contract_text, "game_smoke_passed", true)
            || status_json_bool_field_has_value(gate_text, "game_smoke_passed", true);
    let acceptable = if require_playable {
        runtime_evidence_ready
            && playable_ready
            && runtime_manifest_ready
            && open_plan_gate_ready
            && text_fit_matrix_ready
    } else {
        (runtime_evidence_ready || playable_ready || machine_runtime_evidence_ready)
            && open_plan_gate_ready
            && text_fit_matrix_ready
    };
    format!(
        "{{\"acceptable\": {}, \"code_passed\": {}, \"runtime_evidence_ready\": {}, \"playable_ready\": {}, \"runtime_manifest_ready\": {}, \"machine_runtime_evidence_ready\": {}, \"require_open_plan\": {}, \"contract_requires_open_plan\": {}, \"open_plan_ready\": {}, \"open_plan_mount_index_ready\": {}, \"open_plan_gate_ready\": {}, \"require_text_fit_matrix\": {}, \"text_fit_matrix_ready\": {}, \"launch_plan_ready\": {}, \"runner_ready\": {}, \"log_probe_ready\": {}, \"screenshot_ready\": {}, \"layout_probe_ready\": {}, \"click_plan_ready\": {}, \"visual_probe_ready\": {}, \"pixel_probe_ready\": {}, \"click_probe_ready\": {}, \"state_probe_ready\": {}, \"error_regression_passed\": {}, \"visual_passed\": {}, \"game_smoke_passed\": {}}}",
        json_bool(acceptable),
        json_bool(code_passed),
        json_bool(runtime_evidence_ready),
        json_bool(playable_ready),
        json_bool(runtime_manifest_ready),
        json_bool(machine_runtime_evidence_ready),
        json_bool(require_open_plan),
        json_bool(contract_requires_open_plan),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(open_plan_gate_ready),
        json_bool(require_text_fit_matrix),
        json_bool(text_fit_matrix_ready),
        json_bool(launch_plan_ready),
        json_bool(runner_ready),
        json_bool(log_probe_ready),
        json_bool(screenshot_ready),
        json_bool(layout_probe_ready),
        json_bool(click_plan_ready),
        json_bool(visual_probe_ready),
        json_bool(pixel_probe_ready),
        json_bool(click_probe_ready),
        json_bool(state_probe_ready),
        json_bool(error_regression_passed),
        json_bool(visual_passed),
        json_bool(game_smoke_passed),
    )
}

pub(super) fn gui_runtime_one_shot_boundary_json(
    runtime_evidence_ready: bool,
    playable_ready: bool,
    require_open_plan: bool,
    open_plan_gate_ready: bool,
    require_text_fit_matrix: bool,
    text_fit_matrix_ready: bool,
    runtime_manifest_ready: bool,
    machine_runtime_evidence_ready: bool,
) -> String {
    let can_claim_playable = runtime_evidence_ready
        && playable_ready
        && runtime_manifest_ready
        && open_plan_gate_ready
        && text_fit_matrix_ready;
    format!(
        "{{\"must_not_claim_playable_without_runtime_evidence\": {}, \"runtime_manifest_ready\": {}, \"machine_runtime_evidence_ready\": {}, \"require_open_plan\": {}, \"open_plan_gate_ready\": {}, \"require_text_fit_matrix\": {}, \"text_fit_matrix_ready\": {}, \"allowed_claim\": {}, \"forbidden_claim\": {}}}",
        json_bool(!can_claim_playable),
        json_bool(runtime_manifest_ready),
        json_bool(machine_runtime_evidence_ready),
        json_bool(require_open_plan),
        json_bool(open_plan_gate_ready),
        json_bool(require_text_fit_matrix),
        json_bool(text_fit_matrix_ready),
        json_str(if can_claim_playable {
            "GUI runtime/playability evidence passed."
        } else if require_open_plan && !open_plan_gate_ready {
            "Runtime open-plan evidence is missing or was not required by the contract."
        } else if require_text_fit_matrix && !text_fit_matrix_ready {
            "Runtime text-fit matrix evidence is missing or failed required resolution/UI-scale coverage."
        } else if !runtime_manifest_ready {
            "Runtime evidence manifest is missing or does not prove playable machine evidence."
        } else {
            "Only code generation or partial runtime evidence may be claimed."
        }),
        json_str("Generated GUI is playable in HOI4 without runtime_evidence_ready=true and playable_ready=true."),
    )
}

pub(super) fn gui_delivery_report_json(
    workflow_dir: &Path,
    one_shot: &Path,
    goal_gate: &Path,
    repair_context: &Path,
    runtime_one_shot: Option<&Path>,
    runtime_repair_context: &Path,
    require_generated: bool,
    require_playable: bool,
    require_open_plan: bool,
    require_text_fit_matrix: bool,
) -> Result<String, String> {
    let one_text = read_utf8_lossy(one_shot)?;
    let goal_text = read_utf8_lossy(goal_gate).unwrap_or_default();
    let repair_text = read_utf8_lossy(repair_context).unwrap_or_default();
    let runtime_text = runtime_one_shot
        .map(|path| read_utf8_lossy(path).unwrap_or_default())
        .unwrap_or_default();
    let runtime_repair_text = read_utf8_lossy(runtime_repair_context).unwrap_or_default();
    let one_schema_ok = status_json_string_field(&one_text, "schema").as_deref()
        == Some("hoi4skill.gui_one_shot_gate.v1");
    let goal_schema_ok = status_json_string_field(&goal_text, "schema").as_deref()
        == Some("hoi4skill.gui_goal_gate.v1");
    let runtime_schema_ok = runtime_one_shot.is_none()
        || status_json_string_field(&runtime_text, "schema").as_deref()
            == Some("hoi4skill.gui_runtime_one_shot_gate.v1");
    let generated_ready =
        status_json_top_level_bool_field_has_value(&one_text, "generated_ready", true);
    let safe_blocked = status_json_top_level_bool_field_has_value(&one_text, "safe_blocked", true);
    let generation_ok = status_json_top_level_bool_field_has_value(&one_text, "ok", true);
    let static_gate = gui_delivery_static_gate_status(&goal_text, goal_schema_ok);
    let repair_ready =
        status_json_top_level_bool_field_has_value(&one_text, "repair_context_ready", true)
            || status_json_top_level_bool_field_has_value(
                &repair_text,
                "repair_context_ready",
                true,
            );
    let repair_needed =
        status_json_top_level_bool_field_has_value(&one_text, "repair_needed", true)
            || status_json_top_level_bool_field_has_value(&repair_text, "repair_needed", true);
    let runtime_evidence_ready =
        status_json_top_level_bool_field_has_value(&runtime_text, "runtime_evidence_ready", true);
    let playable_ready =
        status_json_top_level_bool_field_has_value(&runtime_text, "playable_ready", true);
    let runtime_open_plan_gate_ready = !require_open_plan
        || status_json_top_level_bool_field_has_value(&runtime_text, "open_plan_gate_ready", true);
    let runtime_text_fit_matrix_ready = !require_text_fit_matrix
        || status_json_top_level_bool_field_has_value(&runtime_text, "text_fit_matrix_ready", true);
    let runtime_repair_ready =
        status_json_top_level_bool_field_has_value(&runtime_text, "repair_context_ready", true)
            || status_json_top_level_bool_field_has_value(
                &runtime_repair_text,
                "repair_context_ready",
                true,
            );
    let runtime_repair_needed =
        status_json_top_level_bool_field_has_value(&runtime_text, "repair_needed", true)
            || status_json_top_level_bool_field_has_value(
                &runtime_repair_text,
                "repair_needed",
                true,
            );
    let code_delivery_ready =
        generated_ready && generation_ok && one_schema_ok && static_gate.ready;
    let safe_blocked_ready =
        safe_blocked && repair_ready && !generated_ready && !require_generated && one_schema_ok;
    let playable_delivery_ready = code_delivery_ready
        && runtime_evidence_ready
        && playable_ready
        && runtime_open_plan_gate_ready
        && runtime_text_fit_matrix_ready;
    let delivery_ready = if require_playable {
        playable_delivery_ready
    } else if require_generated {
        code_delivery_ready
    } else {
        code_delivery_ready || safe_blocked_ready
    };
    let status = if playable_delivery_ready {
        "playable_delivery_ready"
    } else if code_delivery_ready && require_playable {
        "code_ready_runtime_missing"
    } else if code_delivery_ready {
        "code_delivery_ready"
    } else if safe_blocked_ready {
        "safe_blocked_repair_ready"
    } else if safe_blocked && require_generated {
        "safe_blocked_but_generation_required"
    } else {
        "delivery_blocked"
    };
    let blockers = gui_delivery_report_blockers(
        one_schema_ok,
        goal_schema_ok,
        static_gate.ready,
        generated_ready || require_generated,
        runtime_schema_ok,
        require_generated,
        require_playable,
        code_delivery_ready,
        safe_blocked_ready,
        runtime_one_shot.is_some(),
        runtime_evidence_ready,
        playable_ready,
        runtime_open_plan_gate_ready,
        runtime_text_fit_matrix_ready,
        repair_ready,
        runtime_repair_ready,
    );
    let mut blockers = if generated_ready || require_generated {
        blockers
            .into_iter()
            .chain(static_gate.blockers.iter().cloned())
            .collect::<Vec<_>>()
    } else {
        blockers
    };
    blockers.sort();
    blockers.dedup();
    let objective = vec![
        gui_request_acceptance_item_json(
            "one_shot_gate",
            "GUI generation one-shot report exists and uses the expected schema.",
            one_schema_ok,
            "gui_one_shot_gate.json",
        ),
        gui_request_acceptance_item_json(
            "code_delivery_ready",
            "Generated GUI files are deliverable only when generated_ready, one-shot ok, and static hard gates are true.",
            code_delivery_ready,
            "gui_one_shot_gate.generated_ready + gui_goal_gate static checks",
        ),
        gui_request_acceptance_item_json(
            "static_hard_gates",
            "Delivery report verifies style reuse, resource resolution, text alignment, syntax safety, output audit, and strict final-check.",
            !(generated_ready || require_generated) || static_gate.ready,
            "gui_goal_gate.checks",
        ),
        gui_request_acceptance_item_json(
            "safe_blocked_ready",
            "Unknown GUI requests are acceptable only as safe blocked with repair context and no guessed writes.",
            safe_blocked_ready,
            "safe_blocked + gui_repair_context.repair_context_ready",
        ),
        gui_request_acceptance_item_json(
            "repair_context_ready",
            "Weak AI receives a bounded repair context instead of permission to write final Clausewitz code.",
            repair_ready,
            "gui_repair_context.json",
        ),
        gui_request_acceptance_item_json(
            "runtime_open_plan",
            "When requested, playable delivery requires runtime-one-shot open-plan evidence.",
            runtime_open_plan_gate_ready,
            "gui_runtime_one_shot_gate.open_plan_gate_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_text_fit_matrix",
            "When requested, playable delivery requires runtime-one-shot text-fit matrix evidence.",
            runtime_text_fit_matrix_ready,
            "gui_runtime_one_shot_gate.text_fit_matrix_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_evidence_ready",
            "Runtime evidence is separated from code generation acceptance.",
            runtime_evidence_ready,
            "gui_runtime_one_shot_gate.runtime_evidence_ready",
        ),
        gui_request_acceptance_item_json(
            "playable_ready",
            "Playable delivery is claimed only when runtime evidence and playability pass.",
            playable_ready,
            "gui_runtime_one_shot_gate.playable_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_repair_context_ready",
            "Missing runtime/playability evidence has a repair context when runtime evidence is supplied or requested.",
            runtime_one_shot.is_none() || runtime_repair_ready || playable_ready,
            "gui_runtime_repair_context.json",
        ),
        gui_request_acceptance_item_json(
            "delivery_ready",
            "Final delivery state satisfies the requested generated/playable strictness.",
            delivery_ready,
            "delivery_ready",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_delivery_report.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"delivery_ready\": {},\n  \"require_generated\": {},\n  \"require_playable\": {},\n  \"require_open_plan\": {},\n  \"require_text_fit_matrix\": {},\n  \"code_delivery_ready\": {},\n  \"safe_blocked_ready\": {},\n  \"playable_delivery_ready\": {},\n  \"repair_needed\": {},\n  \"runtime_repair_needed\": {},\n  \"workflow_dir\": {},\n  \"one_shot\": {},\n  \"goal_gate\": {},\n  \"repair_context\": {},\n  \"runtime_one_shot\": {},\n  \"runtime_repair_context\": {},\n  \"checks\": {{\"one_shot_schema_ok\": {}, \"goal_gate_schema_ok\": {}, \"static_hard_gates_ready\": {}, \"runtime_schema_ok\": {}, \"generation_ok\": {}, \"generated_ready\": {}, \"safe_blocked\": {}, \"repair_ready\": {}, \"runtime_evidence_ready\": {}, \"playable_ready\": {}, \"runtime_open_plan_gate_ready\": {}, \"runtime_text_fit_matrix_ready\": {}, \"runtime_repair_ready\": {}}},\n  \"static_hard_gates\": {},\n  \"delivery_summary\": {},\n  \"anti_hallucination_boundary\": {},\n  \"delivery_artifacts\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(delivery_ready),
        json_bool(delivery_ready),
        json_bool(require_generated),
        json_bool(require_playable),
        json_bool(require_open_plan),
        json_bool(require_text_fit_matrix),
        json_bool(code_delivery_ready),
        json_bool(safe_blocked_ready),
        json_bool(playable_delivery_ready),
        json_bool(repair_needed),
        json_bool(runtime_repair_needed),
        json_str(&workflow_dir.display().to_string()),
        json_str(&one_shot.display().to_string()),
        json_str(&goal_gate.display().to_string()),
        json_str(&repair_context.display().to_string()),
        json_optional_str(runtime_one_shot.map(|path| path.display().to_string()).as_deref()),
        json_str(&runtime_repair_context.display().to_string()),
        json_bool(one_schema_ok),
        json_bool(goal_schema_ok),
        json_bool(static_gate.ready),
        json_bool(runtime_schema_ok),
        json_bool(generation_ok),
        json_bool(generated_ready),
        json_bool(safe_blocked),
        json_bool(repair_ready),
        json_bool(runtime_evidence_ready),
        json_bool(playable_ready),
        json_bool(runtime_open_plan_gate_ready),
        json_bool(runtime_text_fit_matrix_ready),
        json_bool(runtime_repair_ready),
        gui_delivery_static_gate_json(&static_gate),
        gui_delivery_summary_json(
            status,
            code_delivery_ready,
            safe_blocked_ready,
            playable_delivery_ready,
        ),
        gui_delivery_boundary_json(
            require_playable,
            runtime_evidence_ready,
            playable_ready,
            require_open_plan,
            runtime_open_plan_gate_ready,
            require_text_fit_matrix,
            runtime_text_fit_matrix_ready,
        ),
        gui_delivery_artifacts_json(
            one_shot,
            goal_gate,
            repair_context,
            runtime_one_shot,
            runtime_repair_context,
        ),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&gui_delivery_next_commands(
            workflow_dir,
            require_playable,
            require_text_fit_matrix,
        )),
        json_array(&[
            "Do not claim GUI code delivery unless code_delivery_ready=true or safe_blocked_ready=true.".to_string(),
            "Do not claim playable delivery unless playable_delivery_ready=true.".to_string(),
            "Safe-blocked is a valid anti-hallucination result, not generated code.".to_string(),
        ]),
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_delivery_report_blockers(
    one_schema_ok: bool,
    goal_schema_ok: bool,
    static_hard_gates_ready: bool,
    static_hard_gates_required: bool,
    runtime_schema_ok: bool,
    require_generated: bool,
    require_playable: bool,
    code_delivery_ready: bool,
    safe_blocked_ready: bool,
    runtime_supplied: bool,
    runtime_evidence_ready: bool,
    playable_ready: bool,
    runtime_open_plan_gate_ready: bool,
    runtime_text_fit_matrix_ready: bool,
    repair_ready: bool,
    runtime_repair_ready: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if !one_schema_ok {
        blockers.push("gui_one_shot_gate_missing_or_invalid".to_string());
    }
    if static_hard_gates_required && !goal_schema_ok {
        blockers.push("gui_goal_gate_missing_or_invalid".to_string());
    }
    if static_hard_gates_required && !static_hard_gates_ready {
        blockers.push("static_hard_gates_ready_required".to_string());
    }
    if runtime_supplied && !runtime_schema_ok {
        blockers.push("gui_runtime_one_shot_gate_invalid".to_string());
    }
    if require_generated && !code_delivery_ready {
        blockers.push("generated_ready_required".to_string());
    }
    if !require_generated && !code_delivery_ready && !safe_blocked_ready {
        blockers.push("neither_code_delivery_nor_safe_blocked_ready".to_string());
    }
    if require_playable && !runtime_supplied {
        blockers.push("runtime_one_shot_required_for_playable_delivery".to_string());
    }
    if require_playable && !runtime_evidence_ready {
        blockers.push("runtime_evidence_ready_required".to_string());
    }
    if require_playable && !playable_ready {
        blockers.push("playable_ready_required".to_string());
    }
    if require_playable && !runtime_open_plan_gate_ready {
        blockers.push("runtime_open_plan_required".to_string());
    }
    if require_playable && !runtime_text_fit_matrix_ready {
        blockers.push("runtime_text_fit_matrix_required".to_string());
    }
    if !repair_ready && !code_delivery_ready {
        blockers.push("repair_context_ready_required_for_blocked_delivery".to_string());
    }
    if runtime_supplied && !playable_ready && !runtime_repair_ready {
        blockers.push("runtime_repair_context_ready_required".to_string());
    }
    blockers
}

#[derive(Clone, Debug)]
pub(super) struct GuiDeliveryStaticGateStatus {
    pub(super) ready: bool,
    pub(super) goal_gate_ok: bool,
    pub(super) style_reuse_ready: bool,
    pub(super) resource_resolution_ready: bool,
    pub(super) text_alignment_ready: bool,
    pub(super) syntax_safety_ready: bool,
    pub(super) output_audit_ready: bool,
    pub(super) output_plan_audit_ready: bool,
    pub(super) strict_code_index_ready: bool,
    pub(super) mount_audit_ready: bool,
    pub(super) no_guessed_code_saved_when_blocked: bool,
    pub(super) blockers: Vec<String>,
}

pub(super) fn gui_delivery_static_gate_status(
    goal_text: &str,
    goal_schema_ok: bool,
) -> GuiDeliveryStaticGateStatus {
    let goal_gate_ok =
        goal_schema_ok && status_json_top_level_bool_field_has_value(goal_text, "ok", true);
    let style_reuse_ready = status_json_bool_field_has_value(goal_text, "style_reuse_ready", true);
    let resource_resolution_ready =
        status_json_bool_field_has_value(goal_text, "resource_resolution_ready", true);
    let text_alignment_ready =
        status_json_bool_field_has_value(goal_text, "text_alignment_ready", true);
    let syntax_safety_ready =
        status_json_bool_field_has_value(goal_text, "syntax_safety_ready", true);
    let output_audit_ready =
        status_json_bool_field_has_value(goal_text, "apply_output_audit_ok", true);
    let output_plan_audit_ready =
        status_json_bool_field_has_value(goal_text, "apply_output_plan_audit_ready", true);
    let strict_code_index_ready =
        status_json_bool_field_has_value(goal_text, "apply_final_check_ok", true)
            && status_json_bool_field_has_value(goal_text, "apply_written_after_final_check", true);
    let mount_audit_ready = status_json_bool_field_has_value(goal_text, "mount_audit_ok", true)
        && status_json_bool_field_has_value(goal_text, "mount_catalog_ready", true);
    let no_guessed_code_saved_when_blocked =
        status_json_bool_field_has_value(goal_text, "no_guessed_code_saved_when_blocked", true);
    let checks = [
        (goal_schema_ok, "goal_gate_schema_ok"),
        (goal_gate_ok, "goal_gate_ok"),
        (style_reuse_ready, "style_reuse_ready"),
        (resource_resolution_ready, "resource_resolution_ready"),
        (text_alignment_ready, "text_alignment_ready"),
        (syntax_safety_ready, "syntax_safety_ready"),
        (output_audit_ready, "apply_output_audit_ok"),
        (output_plan_audit_ready, "apply_output_plan_audit_ready"),
        (strict_code_index_ready, "strict_code_index_ready"),
        (mount_audit_ready, "mount_audit_ready"),
        (
            no_guessed_code_saved_when_blocked,
            "no_guessed_code_saved_when_blocked",
        ),
    ];
    let blockers = checks
        .iter()
        .filter_map(|(ok, name)| {
            if *ok {
                None
            } else {
                Some(format!("gui_goal_gate.{name}=true"))
            }
        })
        .collect::<Vec<_>>();
    GuiDeliveryStaticGateStatus {
        ready: blockers.is_empty(),
        goal_gate_ok,
        style_reuse_ready,
        resource_resolution_ready,
        text_alignment_ready,
        syntax_safety_ready,
        output_audit_ready,
        output_plan_audit_ready,
        strict_code_index_ready,
        mount_audit_ready,
        no_guessed_code_saved_when_blocked,
        blockers,
    }
}

pub(super) fn gui_delivery_static_gate_json(status: &GuiDeliveryStaticGateStatus) -> String {
    format!(
        "{{\"ready\": {}, \"goal_gate_ok\": {}, \"style_reuse_ready\": {}, \"resource_resolution_ready\": {}, \"text_alignment_ready\": {}, \"syntax_safety_ready\": {}, \"output_audit_ready\": {}, \"output_plan_audit_ready\": {}, \"strict_code_index_ready\": {}, \"mount_audit_ready\": {}, \"no_guessed_code_saved_when_blocked\": {}, \"blockers\": {}}}",
        json_bool(status.ready),
        json_bool(status.goal_gate_ok),
        json_bool(status.style_reuse_ready),
        json_bool(status.resource_resolution_ready),
        json_bool(status.text_alignment_ready),
        json_bool(status.syntax_safety_ready),
        json_bool(status.output_audit_ready),
        json_bool(status.output_plan_audit_ready),
        json_bool(status.strict_code_index_ready),
        json_bool(status.mount_audit_ready),
        json_bool(status.no_guessed_code_saved_when_blocked),
        json_array(&status.blockers),
    )
}

pub(super) fn gui_delivery_summary_json(
    status: &str,
    code_delivery_ready: bool,
    safe_blocked_ready: bool,
    playable_delivery_ready: bool,
) -> String {
    let user_facing = if playable_delivery_ready {
        "GUI code is generated and playable evidence passed."
    } else if code_delivery_ready {
        "GUI code is generated and static gates passed; playable evidence is not proven."
    } else if safe_blocked_ready {
        "GUI request is safely blocked with repair context; no guessed code was written."
    } else {
        "GUI delivery is blocked; inspect blockers and repair context."
    };
    format!(
        "{{\"decision\": {}, \"user_facing\": {}, \"code_claim_allowed\": {}, \"playable_claim_allowed\": {}, \"safe_blocked_claim_allowed\": {}}}",
        json_str(status),
        json_str(user_facing),
        json_bool(code_delivery_ready),
        json_bool(playable_delivery_ready),
        json_bool(safe_blocked_ready),
    )
}

pub(super) fn gui_delivery_boundary_json(
    require_playable: bool,
    runtime_evidence_ready: bool,
    playable_ready: bool,
    require_open_plan: bool,
    runtime_open_plan_gate_ready: bool,
    require_text_fit_matrix: bool,
    runtime_text_fit_matrix_ready: bool,
) -> String {
    let can_claim_playable = runtime_evidence_ready
        && playable_ready
        && runtime_open_plan_gate_ready
        && runtime_text_fit_matrix_ready;
    format!(
        "{{\"require_playable\": {}, \"require_open_plan\": {}, \"runtime_open_plan_gate_ready\": {}, \"require_text_fit_matrix\": {}, \"runtime_text_fit_matrix_ready\": {}, \"must_not_claim_playable\": {}, \"reason\": {}}}",
        json_bool(require_playable),
        json_bool(require_open_plan),
        json_bool(runtime_open_plan_gate_ready),
        json_bool(require_text_fit_matrix),
        json_bool(runtime_text_fit_matrix_ready),
        json_bool(!can_claim_playable),
        json_str(if can_claim_playable {
            "runtime and playability evidence passed"
        } else if require_open_plan && !runtime_open_plan_gate_ready {
            "runtime open-plan evidence is missing or failed"
        } else if require_text_fit_matrix && !runtime_text_fit_matrix_ready {
            "runtime text-fit matrix evidence is missing or failed"
        } else {
            "runtime/playability evidence is missing or failed"
        }),
    )
}

pub(super) fn gui_delivery_artifacts_json(
    one_shot: &Path,
    goal_gate: &Path,
    repair_context: &Path,
    runtime_one_shot: Option<&Path>,
    runtime_repair_context: &Path,
) -> String {
    let runtime = runtime_one_shot
        .map(|path| json_str(&path.display().to_string()))
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"one_shot\": {}, \"goal_gate\": {}, \"repair_context\": {}, \"runtime_one_shot\": {}, \"runtime_repair_context\": {}}}",
        json_str(&one_shot.display().to_string()),
        json_str(&goal_gate.display().to_string()),
        json_str(&repair_context.display().to_string()),
        runtime,
        json_str(&runtime_repair_context.display().to_string()),
    )
}

pub(super) fn gui_delivery_next_commands(
    workflow_dir: &Path,
    require_playable: bool,
    require_text_fit_matrix: bool,
) -> Vec<String> {
    let mut commands = vec![format!(
        "hoi4skill gui-delivery-report --workflow-dir {} --output {}/gui_delivery_report.json --markdown-output {}/gui_delivery_report.md",
        workflow_dir.display(),
        workflow_dir.display(),
        workflow_dir.display(),
    )];
    commands.push(format!(
        "hoi4skill gui-repair-loop --workflow-dir {} --require-passed --output {}/gui_repair_context.json --markdown-output {}/gui_repair_context.md",
        workflow_dir.display(),
        workflow_dir.display(),
        workflow_dir.display(),
    ));
    if require_playable {
        commands.push(
            "hoi4skill gui-runtime-evidence-collect --mod-root <target mod> --game-root <HOI4 root> --apply-report <apply_gui_intent.json> --runtime-launch-plan <gui_runtime_launch_plan.json> --runtime-runner <gui_runtime_runner.json> --error-log <error.log> --baseline <baseline.log> --screenshot <gui.png> --window-name <window> --game-launched --mod-enabled --window-opened --text-fit-ok --click-evidence <evidence> --require-runtime-smoke-executor --require-passed".to_string(),
        );
    }
    if require_text_fit_matrix {
        commands.push(
            "hoi4skill gui-runtime-text-fit-matrix --mod-root <target mod> --visual-smoke <gui_visual_smoke.json> --text-fit-report <gui_text_fit_report.json> --require-resolution 1920x1080 --require-ui-scale 1.0 --require-text-fit-report --require-passed --output <gui_runtime_text_fit_matrix.json>".to_string(),
        );
    }
    commands
}

pub(super) fn gui_delivery_report_markdown(report: &str) -> String {
    let status = top_level_json_string_field(report, "status").unwrap_or_else(|| "unknown".into());
    let delivery_ready = status_json_top_level_bool_field_has_value(report, "delivery_ready", true);
    let code_ready =
        status_json_top_level_bool_field_has_value(report, "code_delivery_ready", true);
    let playable_ready =
        status_json_top_level_bool_field_has_value(report, "playable_delivery_ready", true);
    let static_ready = status_json_bool_field_has_value(report, "static_hard_gates_ready", true);
    let output_plan_audit_ready =
        status_json_bool_field_has_value(report, "output_plan_audit_ready", true);
    let blockers = status_json_string_array_values(report, "blockers");
    let mut out = String::new();
    out.push_str("# hoi4skill.gui_delivery_report.v1\n\n");
    out.push_str(&format!("- status: `{status}`\n"));
    out.push_str(&format!("- delivery_ready: `{delivery_ready}`\n"));
    out.push_str(&format!("- code_delivery_ready: `{code_ready}`\n"));
    out.push_str(&format!("- static_hard_gates_ready: `{static_ready}`\n"));
    out.push_str(&format!(
        "- output_plan_audit_ready: `{output_plan_audit_ready}`\n"
    ));
    out.push_str(&format!(
        "- playable_delivery_ready: `{playable_ready}`\n\n"
    ));
    out.push_str("## Blockers\n\n");
    if blockers.is_empty() {
        out.push_str("- none\n");
    } else {
        for blocker in blockers {
            out.push_str(&format!("- {blocker}\n"));
        }
    }
    out.push_str("\n## Rule\n\nDo not call the GUI playable unless `playable_delivery_ready=true`. Safe-blocked means the CLI prevented guessed code and produced repair context.\n");
    out
}

pub(super) fn gui_runtime_one_shot_missing_evidence_json(
    contract_text: &str,
    gate_text: &str,
    collect_exists: bool,
    contract_exists: bool,
    gate_exists: bool,
    require_open_plan: bool,
    contract_requires_open_plan: bool,
    open_plan_ready: bool,
    timeline_exists: bool,
    require_timeline: bool,
    timeline_ready: bool,
    require_text_fit_matrix: bool,
    text_fit_matrix_ready: bool,
    manifest_exists: bool,
    runtime_manifest_ready: bool,
    machine_runtime_evidence_ready: bool,
) -> String {
    let mut missing = Vec::new();
    if !collect_exists {
        missing.push("gui_runtime_evidence_collect.json".to_string());
    }
    if !contract_exists {
        missing.push("gui_runtime_evidence_contract.json".to_string());
    }
    if !gate_exists {
        missing.push("gui_playability_gate.json".to_string());
    }
    if require_timeline && !timeline_exists {
        missing.push("gui_runtime_evidence_timeline.json".to_string());
    }
    missing.extend(status_json_string_array_values(
        contract_text,
        "missing_evidence",
    ));
    if require_open_plan && !contract_requires_open_plan {
        missing.push("gui_runtime_evidence_contract.require_open_plan=true".to_string());
    }
    if require_open_plan && !open_plan_ready {
        missing.push("gui_runtime_evidence_contract.open_plan_ready=true".to_string());
    }
    if require_timeline && !timeline_ready {
        missing.push("gui_runtime_evidence_timeline.timeline_ready=true".to_string());
    }
    if require_text_fit_matrix && !text_fit_matrix_ready {
        missing.push("gui_runtime_text_fit_matrix.text_fit_matrix_ready=true".to_string());
    }
    if !manifest_exists {
        missing.push("gui_runtime_evidence_manifest.json".to_string());
    }
    if !runtime_manifest_ready {
        missing.push("gui_runtime_evidence_manifest.runtime_manifest_ready=true".to_string());
    }
    if !machine_runtime_evidence_ready {
        missing
            .push("gui_runtime_evidence_manifest.machine_runtime_evidence_ready=true".to_string());
    }
    if !status_json_top_level_bool_field_has_value(gate_text, "playable_ready", true) {
        missing.push("gui_playability_gate.playable_ready=true".to_string());
    }
    missing.sort();
    missing.dedup();
    json_array(&missing)
}

pub(super) fn gui_runtime_one_shot_next_commands_json(
    contract_text: &str,
    gate_text: &str,
) -> String {
    let mut commands = status_json_string_array_values(contract_text, "next_commands");
    commands.extend(status_json_string_array_values(gate_text, "next_commands"));
    commands.sort();
    commands.dedup();
    json_array(&commands)
}

pub(super) fn gui_runtime_one_shot_blockers(
    collect_exists: bool,
    contract_exists: bool,
    gate_exists: bool,
    runtime_evidence_ready: bool,
    playable_ready: bool,
    require_playable: bool,
    require_open_plan: bool,
    open_plan_gate_ready: bool,
    open_plan_mount_index_ready: bool,
    require_timeline: bool,
    timeline_ready: bool,
    manifest_exists: bool,
    runtime_manifest_ready: bool,
    machine_runtime_evidence_ready: bool,
    require_text_fit_matrix: bool,
    text_fit_matrix_ready: bool,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if !collect_exists {
        blockers.push("missing_runtime_evidence_collect_report".to_string());
    }
    if !contract_exists {
        blockers.push("missing_runtime_evidence_contract".to_string());
    }
    if !gate_exists {
        blockers.push("missing_playability_gate".to_string());
    }
    if !runtime_evidence_ready {
        blockers.push("runtime_evidence_not_ready".to_string());
    }
    if require_playable && !playable_ready {
        blockers.push("playable_ready_required".to_string());
    }
    if require_open_plan && !open_plan_gate_ready {
        blockers.push("runtime_open_plan_required".to_string());
    }
    if require_open_plan && !open_plan_mount_index_ready {
        blockers.push("runtime_open_plan_mount_index_required".to_string());
    }
    if require_timeline && !timeline_ready {
        blockers.push("runtime_timeline_required".to_string());
    }
    if !manifest_exists {
        blockers.push("missing_runtime_evidence_manifest".to_string());
    }
    if require_playable && !runtime_manifest_ready {
        blockers.push("runtime_evidence_manifest_required".to_string());
    }
    if !machine_runtime_evidence_ready {
        blockers.push("machine_runtime_evidence_required".to_string());
    }
    if require_text_fit_matrix && !text_fit_matrix_ready {
        blockers.push("runtime_text_fit_matrix_required".to_string());
    }
    blockers
}

pub(super) fn gui_runtime_one_shot_timeline_summary_json(
    timeline_text: &str,
    timeline_exists: bool,
) -> String {
    let status =
        top_level_json_string_field(timeline_text, "status").unwrap_or_else(|| "missing".into());
    let timeline_ready =
        status_json_top_level_bool_field_has_value(timeline_text, "timeline_ready", true);
    let first_blocker = status_json_string_field(timeline_text, "first_blocker");
    let screenshot_hash_consistent = status_json_top_level_bool_field_has_value(
        timeline_text,
        "screenshot_hash_consistent",
        true,
    );
    let open_plan_ready =
        status_json_top_level_bool_field_has_value(timeline_text, "open_plan_ready", true);
    let open_plan_mount_index_ready = status_json_top_level_bool_field_has_value(
        timeline_text,
        "open_plan_mount_index_ready",
        true,
    );
    format!(
        "{{\"timeline_exists\": {}, \"timeline_status\": {}, \"timeline_ready\": {}, \"first_blocker\": {}, \"open_plan_ready\": {}, \"open_plan_mount_index_ready\": {}, \"screenshot_hash_consistent\": {}}}",
        json_bool(timeline_exists),
        json_str(&status),
        json_bool(timeline_ready),
        json_optional_str(first_blocker.as_deref()),
        json_bool(open_plan_ready),
        json_bool(open_plan_mount_index_ready),
        json_bool(screenshot_hash_consistent),
    )
}

pub(super) fn gui_runtime_one_shot_manifest_summary_json(
    manifest_text: &str,
    manifest_exists: bool,
) -> String {
    let status =
        top_level_json_string_field(manifest_text, "status").unwrap_or_else(|| "missing".into());
    let runtime_manifest_ready =
        status_json_top_level_bool_field_has_value(manifest_text, "runtime_manifest_ready", true);
    let machine_runtime_evidence_ready = status_json_top_level_bool_field_has_value(
        manifest_text,
        "machine_runtime_evidence_ready",
        true,
    );
    let blockers = status_json_string_array_values(manifest_text, "blockers");
    format!(
        "{{\"exists\": {}, \"status\": {}, \"runtime_manifest_ready\": {}, \"machine_runtime_evidence_ready\": {}, \"blocker_count\": {}, \"blockers\": {}}}",
        json_bool(manifest_exists),
        json_str(&status),
        json_bool(runtime_manifest_ready),
        json_bool(machine_runtime_evidence_ready),
        blockers.len(),
        json_array(&blockers),
    )
}

pub(super) fn gui_runtime_evidence_collect_plan_json(
    mod_root: &Path,
    game_root: &Path,
    apply_report: &Path,
    runtime_launch_plan: &Path,
    runtime_open_plan: &Path,
    runtime_runner: &Path,
    style_template_package: Option<&Path>,
    window_name: Option<&str>,
) -> String {
    let style_match_args = style_template_package
        .map(|path| {
            format!(
                " --style-template-package {} --require-style-match --require-visual-tokens --require-fonts --require-structure --require-visual-template",
                path.display()
            )
        })
        .unwrap_or_default();
    let command = format!(
        "hoi4skill gui-runtime-evidence-collect --mod-root {} --game-root {} --apply-report {} --runtime-launch-plan {} --runtime-open-plan {} --runtime-runner {} --error-log {} --baseline <baseline error log> --screenshot <screenshot.png> --window-name {}{} --country-tag <TAG> --open-flag <opened flag> --expect-log-token <opened token> --require-open-plan --game-launched --mod-enabled --window-opened --text-fit-ok --click-evidence <button/log evidence> --require-runtime-smoke-executor --require-passed --output .hoi4skill/gui_runtime_evidence_collect.json",
        mod_root.display(),
        game_root.display(),
        apply_report.display(),
        runtime_launch_plan.display(),
        runtime_open_plan.display(),
        runtime_runner.display(),
        user_documents_hoi4_error_log_path().display(),
        window_name.unwrap_or("<generated window>"),
        style_match_args,
    );
    format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect_plan.v1\",\n  \"status\": \"needs_post_run_evidence\",\n  \"ok\": false,\n  \"runtime_evidence_collected\": false,\n  \"require_style_match\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"runtime_open_plan\": {},\n  \"runtime_runner\": {},\n  \"style_template_package\": {},\n  \"window_name\": {},\n  \"required_evidence\": {},\n  \"next_command\": {},\n  \"produces\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(style_template_package.is_some()),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_str(&apply_report.display().to_string()),
        json_str(&runtime_launch_plan.display().to_string()),
        json_str(&runtime_open_plan.display().to_string()),
        json_str(&runtime_runner.display().to_string()),
        json_optional_str(style_template_package.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(window_name),
        json_array(&[
            "post-run Hearts of Iron IV error.log".to_string(),
            "baseline error.log captured before opening the generated GUI".to_string(),
            "screenshot of the generated GUI window".to_string(),
            "window-opened evidence for the generated window".to_string(),
            "runtime open-plan evidence with country tag, open trigger, and expected token"
                .to_string(),
            "runtime style-match evidence proving generated components reuse parent GUI style"
                .to_string(),
            "text-fit matrix evidence across required resolution/UI scale and key button click evidence"
                .to_string(),
        ]),
        json_str(&command),
        json_array(&[
            "gui_runtime_log_probe.json".to_string(),
            "gui_runtime_open_plan.json".to_string(),
            "gui_runtime_screenshot.json".to_string(),
            "gui_runtime_layout_probe.json".to_string(),
            "gui_runtime_click_plan.json".to_string(),
            "gui_runtime_visual_probe.json".to_string(),
            "gui_runtime_pixel_probe.json".to_string(),
            "gui_runtime_style_match.json".to_string(),
            "gui_runtime_click_probe.json".to_string(),
            "gui_runtime_state_probe.json".to_string(),
            "gui_error_regression.json".to_string(),
            "gui_visual_smoke.json".to_string(),
            "gui_runtime_text_fit_matrix.json".to_string(),
            "gui_game_smoke.json".to_string(),
            "gui_runtime_evidence_contract.json".to_string(),
            "gui_runtime_evidence_bundle.json".to_string(),
            "gui_playability_gate.json".to_string(),
            "gui_runtime_evidence_timeline.json".to_string(),
        ]),
        json_array(&[
            "Do not claim runtime_evidence_collected from this plan alone.".to_string(),
            "Run gui-runtime-evidence-collect after the game window has been opened and evidence exists.".to_string(),
        ]),
    )
}

pub(super) fn gui_runtime_collect_step_json(
    id: &str,
    report: &Path,
    error: Option<&str>,
) -> String {
    format!(
        "    {{\"id\": {}, \"ok\": {}, \"report\": {}, \"error\": {}}}",
        json_str(id),
        json_bool(error.is_none() && report.is_file()),
        json_str(&report.display().to_string()),
        json_optional_str(error),
    )
}
