use crate::*;

pub struct GenerateModRequest<'a> {
    pub text: &'a str,
    pub mod_root: &'a Path,
    pub name: &'a str,
    pub tag: &'a str,
    pub prefix: &'a str,
    pub tags: &'a str,
    pub version: &'a str,
    pub supported_version: &'a str,
    pub launcher_file: bool,
    pub dry_run: bool,
    pub country_source: Option<&'a str>,
    pub game_index: Option<&'a GameIndex>,
    pub validation_options: ValidationOptions,
}

pub fn generate_mod_json(request: &GenerateModRequest<'_>) -> Result<String, String> {
    let synthesized = synthesize_one_sentence_workflow(request.text, request.tag, request.prefix);
    let created = if request.dry_run {
        Vec::new()
    } else {
        scaffold_mod(
            request.mod_root,
            request.name,
            request.version,
            request.supported_version,
            request.tags,
            request.launcher_file,
        )?
    };
    let workflow = run_workflow_json_with_focus_layout_options(
        &synthesized,
        None,
        (!request.dry_run).then_some(request.mod_root),
        request.tag,
        request.prefix,
        None,
        request.dry_run,
        request.game_index,
        request.validation_options,
    )?;
    let created_files = created
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();

    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"schema\": \"hoi4skill.one_sentence_mod.v1\",\n");
    out.push_str(&format!("  \"name\": {},\n", json_str(request.name)));
    out.push_str(&format!("  \"tag\": {},\n", json_str(request.tag)));
    out.push_str(&format!("  \"prefix\": {},\n", json_str(request.prefix)));
    out.push_str(&format!(
        "  \"country_source\": {},\n",
        request
            .country_source
            .map(json_str)
            .unwrap_or_else(|| "null".to_string())
    ));
    out.push_str(&format!(
        "  \"mod_root\": {},\n",
        json_str(&request.mod_root.display().to_string())
    ));
    out.push_str(&format!("  \"dry_run\": {},\n", json_bool(request.dry_run)));
    out.push_str(&format!("  \"source_text\": {},\n", json_str(request.text)));
    out.push_str(&format!(
        "  \"synthesized_input\": {},\n",
        json_str(&synthesized)
    ));
    out.push_str(&format!(
        "  \"scaffold_created\": {},\n",
        json_array(&created_files)
    ));
    out.push_str(&format!("  \"workflow\": {}\n", workflow.trim()));
    out.push_str("}\n");
    Ok(out)
}

pub fn run_workflow_json(
    text: &str,
    mod_root: Option<&Path>,
    tag: &str,
    prefix: &str,
    tree_id: Option<&str>,
    dry_run: bool,
    game_index: Option<&GameIndex>,
) -> Result<String, String> {
    run_workflow_json_with_focus_layout_options(
        text,
        None,
        mod_root,
        tag,
        prefix,
        tree_id,
        dry_run,
        game_index,
        ValidationOptions::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_workflow_json_with_focus_layout(
    text: &str,
    supplied_focus_layout: Option<&FocusLayout>,
    mod_root: Option<&Path>,
    tag: &str,
    prefix: &str,
    tree_id: Option<&str>,
    dry_run: bool,
    game_index: Option<&GameIndex>,
) -> Result<String, String> {
    run_workflow_json_with_focus_layout_options(
        text,
        supplied_focus_layout,
        mod_root,
        tag,
        prefix,
        tree_id,
        dry_run,
        game_index,
        ValidationOptions::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_workflow_json_with_focus_layout_options(
    text: &str,
    supplied_focus_layout: Option<&FocusLayout>,
    mod_root: Option<&Path>,
    tag: &str,
    prefix: &str,
    tree_id: Option<&str>,
    dry_run: bool,
    game_index: Option<&GameIndex>,
    validation_options: ValidationOptions,
) -> Result<String, String> {
    let feature_text = extract_card_text(text, FEATURE_CARD_HEADERS);
    let event_text = extract_card_text(text, &["事件"]);
    let focus_text = extract_focus_layout_text(text);
    let feature_cards = parse_cards(&feature_text, FEATURE_CARD_HEADERS);
    let event_cards = parse_cards(&event_text, &["事件"]);
    let dynamic_modifier_intents = workflow_dynamic_modifier_intents(text);
    let localisation_entries = workflow_localisation_entries(text);
    let localisation_token_issues = workflow_localisation_token_issues(text);
    let mut focus_layout = supplied_focus_layout.cloned().or_else(|| {
        (!focus_text.trim().is_empty())
            .then(|| parse_focus_layout_with_rewards(&focus_text, tag, prefix))
    });
    if let Some(layout) = &mut focus_layout {
        if let Some(tree_id) = tree_id {
            layout.tree_id = tree_id.to_string();
        }
        if let Some(root) = mod_root {
            assign_indexed_focus_icons(layout, root, game_index, tag)?;
        } else if let Some(index) = game_index {
            for focus in &mut layout.focuses {
                if focus.icon.is_none() {
                    let semantic_title = focus_icon_semantic_title(tag, &focus.title);
                    focus.icon =
                        choose_focus_icon_from_catalog(&semantic_title, &index.focus_goal_sprites);
                }
            }
        }
    }
    let has_focus_layout = focus_layout.is_some();
    let scope_contract = requirement_scope_contract(text, has_focus_layout, tag, prefix);
    let focus_plan = focus_layout
        .as_ref()
        .map(|layout| focus_layout_json(layout, tag, prefix));
    let feature_plan = (!feature_cards.is_empty())
        .then(|| parse_decision_idea_cards_json(&feature_text, tag, prefix));
    let event_plan =
        (!event_cards.is_empty()).then(|| parse_event_cards_json(&event_text, tag, prefix));
    let mut safety_blockers = workflow_safety_blockers(
        focus_layout.as_ref(),
        &feature_cards,
        &event_cards,
        tag,
        prefix,
    );
    safety_blockers.extend(workflow_strict_gate_blockers(
        validation_options,
        mod_root,
        focus_layout.as_ref(),
        &feature_cards,
        &event_cards,
        tag,
        prefix,
        game_index,
    ));
    safety_blockers.extend(
        localisation_token_issues
            .iter()
            .map(|issue| format!("localisation token preflight: {issue}")),
    );
    let safety = workflow_safety_json_from_blockers(&safety_blockers);

    let mut changed = Vec::new();
    if let Some(root) = mod_root {
        if !dry_run {
            if let Some(layout) = &focus_layout {
                enforce_strict_focus_layout_gate_with_options(
                    validation_options,
                    root,
                    layout,
                    tag,
                    game_index,
                )?;
                changed.extend(apply_focus_layout_to_mod_with_index(
                    root, layout, tag, prefix, game_index,
                )?);
            }
            if !feature_cards.is_empty() {
                enforce_strict_feature_card_gate_with_options(
                    validation_options,
                    &feature_cards,
                    tag,
                    prefix,
                    game_index,
                )?;
                changed.extend(apply_feature_cards_to_mod_with_index(
                    root,
                    &feature_cards,
                    tag,
                    prefix,
                    game_index,
                )?);
            }
            if !event_cards.is_empty() {
                enforce_strict_event_card_gate_with_options(
                    validation_options,
                    &event_cards,
                    game_index,
                )?;
                changed.extend(apply_event_cards_to_mod_with_index(
                    root,
                    &event_cards,
                    tag,
                    prefix,
                    game_index,
                )?);
            }
        }
    }
    changed.sort();
    changed.dedup();
    let changed_files = changed
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();

    let validation = if let Some(root) = mod_root {
        Some(validate_mod_with_options(
            root,
            game_index,
            validation_options,
        )?)
    } else {
        None
    };
    let text_alignment = if let Some(root) = mod_root {
        Some(text_alignment_report(
            root,
            expected_texts_from_workflow_input(text, focus_layout.as_ref()),
        )?)
    } else {
        None
    };
    let next_steps = workflow_next_steps(
        mod_root.is_some(),
        dry_run,
        validation.as_ref(),
        feature_cards.len()
            + event_cards.len()
            + dynamic_modifier_intents.len()
            + localisation_entries.len()
            + usize::from(has_focus_layout),
        !safety_blockers.is_empty(),
    );

    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"schema\": \"hoi4skill.copy_to_code_workflow.v1\",\n");
    out.push_str(&format!("  \"tag\": {},\n", json_str(tag)));
    out.push_str(&format!("  \"prefix\": {},\n", json_str(prefix)));
    out.push_str(&format!("  \"dry_run\": {},\n", json_bool(dry_run)));
    out.push_str(&format!(
        "  \"mod_root\": {},\n",
        json_optional_str(mod_root.map(|path| path.to_string_lossy()).as_deref())
    ));
    out.push_str(&format!(
        "  \"detected\": {{\"focus_layout\": {}, \"feature_cards\": {}, \"event_cards\": {}, \"dynamic_modifier_intents\": {}, \"localisation_entries\": {}, \"localisation_token_issues\": {}}},\n",
        json_bool(has_focus_layout),
        feature_cards.len(),
        event_cards.len(),
        dynamic_modifier_intents.len(),
        localisation_entries.len(),
        localisation_token_issues.len()
    ));
    out.push_str(&format!(
        "  \"scope_contract\": {},\n",
        requirement_scope_contract_json(&scope_contract)
    ));
    out.push_str(&format!("  \"safety\": {},\n", safety));
    out.push_str(&format!(
        "  \"plans\": {{\"focus_layout\": {}, \"feature_cards\": {}, \"event_cards\": {}}},\n",
        json_optional_raw(focus_plan.as_deref()),
        json_optional_raw(feature_plan.as_deref()),
        json_optional_raw(event_plan.as_deref())
    ));
    out.push_str(&format!(
        "  \"auxiliary_inputs\": {{\"dynamic_modifier_intents\": {}, \"localisation_entries\": {}, \"localisation_token_issues\": {}}},\n",
        json_array(&dynamic_modifier_intents),
        json_array(&localisation_entries),
        json_array(&localisation_token_issues)
    ));
    out.push_str(&format!(
        "  \"changed_files\": {},\n",
        json_array(&changed_files)
    ));
    out.push_str(&format!(
        "  \"validation\": {},\n",
        workflow_validation_json(validation.as_ref())
    ));
    out.push_str(&format!(
        "  \"text_alignment\": {},\n",
        workflow_text_alignment_json(text_alignment.as_ref())
    ));
    out.push_str(&format!("  \"next_steps\": {}\n", json_array(&next_steps)));
    out.push_str("}\n");
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub fn workflow_strict_gate_blockers(
    validation_options: ValidationOptions,
    mod_root: Option<&Path>,
    focus_layout: Option<&FocusLayout>,
    feature_cards: &[Card],
    event_cards: &[Card],
    tag: &str,
    prefix: &str,
    game_index: Option<&GameIndex>,
) -> Vec<String> {
    if !validation_options.strict_code_index {
        return Vec::new();
    }
    let mut blockers = Vec::new();
    let Some(root) = mod_root else {
        blockers.push(
            "strict dry-run gate requires --mod-root so focus icons and local references can be checked"
                .to_string(),
        );
        return blockers;
    };
    if game_index.is_none() {
        blockers.push(
            "strict dry-run gate requires --game-root so generated code can be checked against the code index"
                .to_string(),
        );
        return blockers;
    }
    if let Some(layout) = focus_layout {
        if let Err(err) = enforce_strict_focus_layout_gate_with_options(
            validation_options,
            root,
            layout,
            tag,
            game_index,
        ) {
            blockers.push(format!("focus_layout strict gate: {err}"));
        }
    }
    if !feature_cards.is_empty() {
        if let Err(err) = enforce_strict_feature_card_gate_with_options(
            validation_options,
            feature_cards,
            tag,
            prefix,
            game_index,
        ) {
            blockers.push(format!("feature_cards strict gate: {err}"));
        }
    }
    if !event_cards.is_empty() {
        if let Err(err) =
            enforce_strict_event_card_gate_with_options(validation_options, event_cards, game_index)
        {
            blockers.push(format!("event_cards strict gate: {err}"));
        }
    }
    blockers
}

pub fn workflow_safety_blockers(
    focus_layout: Option<&FocusLayout>,
    feature_cards: &[Card],
    event_cards: &[Card],
    tag: &str,
    prefix: &str,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if let Some(layout) = focus_layout {
        blockers.extend(
            focus_node_safety_blockers_for_layout(layout)
                .into_iter()
                .map(|blocker| format!("focus_layout: {blocker}")),
        );
    }
    blockers.extend(
        suggestions_safety_blockers(&feature_cards_safety_suggestions(
            feature_cards,
            tag,
            prefix,
        ))
        .into_iter()
        .map(|blocker| format!("feature_cards: {blocker}")),
    );
    blockers.extend(
        suggestions_safety_blockers(&event_cards_safety_suggestions(event_cards))
            .into_iter()
            .map(|blocker| format!("event_cards: {blocker}")),
    );
    blockers
}

pub fn workflow_safety_json_from_blockers(blockers: &[String]) -> String {
    let status = if blockers.is_empty() {
        "verified_shape"
    } else {
        "blocked"
    };
    format!(
        "{{\"status\": {}, \"final_code_allowed\": {}, \"blockers\": {}}}",
        json_str(status),
        json_bool(blockers.is_empty()),
        json_array(blockers)
    )
}

pub fn workflow_validation_json(reporter: Option<&Reporter>) -> String {
    if let Some(reporter) = reporter {
        let ok = reporter.errors.is_empty() && reporter.warnings.is_empty();
        let status = if reporter.errors.is_empty() {
            if reporter.warnings.is_empty() {
                json_str("ok")
            } else {
                json_str("warnings")
            }
        } else {
            json_str("errors")
        };
        format!(
            "{{\"ran\": true, \"ok\": {}, \"status\": {}, \"errors\": {}, \"warnings\": {}}}",
            json_bool(ok),
            status,
            json_array(&reporter.errors),
            json_array(&reporter.warnings)
        )
    } else {
        "{\"ran\": false, \"ok\": null, \"status\": null, \"errors\": [], \"warnings\": []}"
            .to_string()
    }
}

pub fn workflow_text_alignment_json(report: Option<&TextAlignmentReport>) -> String {
    if let Some(report) = report {
        text_alignment_report_json(report).trim().to_string()
    } else {
        "{\"ran\": false}".to_string()
    }
}

pub fn workflow_next_steps(
    has_mod_root: bool,
    dry_run: bool,
    reporter: Option<&Reporter>,
    detected_sections: usize,
    safety_blocked: bool,
) -> Vec<String> {
    let mut steps = Vec::new();
    if safety_blocked {
        steps.push(
            "先解决 safety.blockers：把 raw/placeholder 意图映射到 code-catalog 中已验证的 effect、trigger、modifier 或资源。"
                .to_string(),
        );
    }
    if detected_sections == 0 {
        steps.push(
            "未识别到国策树、决议/民族精神卡片或事件卡片；请把文案改成带中文字段的 Feature Plan。"
                .to_string(),
        );
    }
    if !has_mod_root {
        steps.push("确认计划后带上 --mod-root 重新运行以写入 MOD 文件。".to_string());
    } else if dry_run {
        steps.push("去掉 --dry-run 后重新运行以写入 MOD 文件。".to_string());
    }
    if let Some(reporter) = reporter {
        if !reporter.errors.is_empty() {
            steps.push("先修复 validation.errors 中的静态错误，再进游戏测试。".to_string());
        } else if !reporter.warnings.is_empty() {
            steps.push("先逐条核对 validation.warnings，不要把它当成通过；确认可接受后再用 -debug 启动游戏测试。".to_string());
        } else if has_mod_root && !dry_run {
            steps.push("静态校验通过；用 -debug 启动 HOI4 并检查 error.log。".to_string());
        }
    }
    if steps.is_empty() {
        steps.push("计划已生成，可以继续补效果、图标和本地化细节。".to_string());
    }
    steps
}

pub fn workflow_input_from_text(text: &str) -> WorkflowInput {
    WorkflowInput {
        text: normalise_single_work_package_request_text(text, None),
        focus_layout: None,
    }
}
