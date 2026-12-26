use crate::*;
mod reports;

pub(crate) fn cmd_compile_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input_text = intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&input_text);
    let requested_context =
        normalize_intent_context(value(&map, "kind").or_else(|| value(&map, "context")))?;
    let mut context = if requested_context == "auto" {
        infer_intent_context(&intent)
    } else {
        requested_context
    };
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(
        &map,
        mod_root.as_deref(),
        game_root.is_some(),
    )?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during intent compilation".to_string(),
        ));
    }
    let options = validation_options_from_args(&map);
    if options.strict_code_index && game_index.is_none() {
        return Err(EngineError::Analysis(
            "strict intent compilation requires --game-root before accepting compiled code"
                .to_string(),
        ));
    }
    if game_index
        .as_ref()
        .and_then(|index| dynamic_modifier_id_from_intent(&intent, index))
        .is_some()
        && matches!(context, "auto" | "idea")
    {
        context = "effect";
    }
    if game_index
        .as_ref()
        .is_some_and(|index| idea_replacement_intent(intent.as_str(), index).is_some())
        && matches!(context, "auto" | "idea")
    {
        context = "effect";
    }
    if model_normalized_intent(&intent).is_some() && matches!(context, "auto" | "idea") {
        context = "effect";
    }
    if add_idea_intent(&intent).is_some() && matches!(context, "auto" | "idea") {
        context = "effect";
    }

    let generation_prefix = value(&map, "prefix").unwrap_or("mod");
    let generation_tag = value(&map, "tag");
    let suggestions =
        compile_intent_suggestions(&intent, context, game_index.as_ref(), generation_prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("intent", &suggestions, game_index.as_ref());
    errors.extend(context_suggestion_errors("intent", context, &suggestions));
    if let Some(index) = game_index.as_ref() {
        if options.strict_code_index {
            errors.extend(missing_code_index_category_errors(
                "intent",
                &suggestions,
                index,
            ));
        }
        errors.extend(unindexed_suggestion_errors("intent", &suggestions, index));
    }
    let final_blockers =
        compile_intent_final_blockers(options.strict_code_index, game_index.as_ref(), &errors);
    let json = compile_intent_json(
        &input_text,
        &intent,
        context,
        options.strict_code_index,
        game_index.as_ref(),
        &suggestions,
        &errors,
        generation_prefix,
        generation_tag,
    );
    write_or_print(&json, value(&map, "output"))?;
    if !errors.is_empty() {
        Err(EngineError::Analysis(
            "intent compilation blocked unresolved or unindexed HOI4 code".to_string(),
        ))
    } else if compile_intent_requires_final_code(&map) && !final_blockers.is_empty() {
        Err(EngineError::Analysis("intent compilation produced draft-only code; rerun with --game-root and --strict-code-index before final use".to_string()))
    } else {
        Ok(())
    }
}

pub(crate) fn cmd_author_intent_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input_text = intent_text_from_args(&map)?;
    let systems_for_text = author_intent_systems_from_text(&input_text);
    let intent =
        normalize_llm_intent_text(&author_intent_effect_text(&input_text, &systems_for_text));
    let requested_context = normalize_intent_context(
        value(&map, "kind")
            .or_else(|| value(&map, "context"))
            .or(Some("auto")),
    )?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(
        &map,
        mod_root.as_deref(),
        game_root.is_some(),
    )?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during author intent planning".to_string(),
        ));
    }
    let options = validation_options_from_args(&map);
    let context = effective_compile_intent_context(&intent, requested_context, game_index.as_ref());
    let generation_prefix = value(&map, "prefix").unwrap_or("mod");
    let generation_tag = value(&map, "tag");
    let suggestions =
        compile_intent_suggestions(&intent, context, game_index.as_ref(), generation_prefix)?;
    let mut errors = unresolved_suggestion_errors_with_index(
        "author intent plan",
        &suggestions,
        game_index.as_ref(),
    );
    errors.extend(context_suggestion_errors(
        "author intent plan",
        context,
        &suggestions,
    ));
    if let Some(index) = game_index.as_ref() {
        if options.strict_code_index {
            errors.extend(missing_code_index_category_errors(
                "author intent plan",
                &suggestions,
                index,
            ));
        }
        errors.extend(unindexed_suggestion_errors(
            "author intent plan",
            &suggestions,
            index,
        ));
    }
    let mut blockers =
        compile_intent_final_blockers(options.strict_code_index, game_index.as_ref(), &errors);
    let systems = author_intent_systems(&input_text, &intent, &suggestions, game_index.as_ref());
    blockers.extend(author_intent_missing_context_blockers(&map, &systems));
    blockers.sort();
    blockers.dedup();
    let plan = author_intent_plan_json(
        &input_text,
        &intent,
        context,
        generation_prefix,
        generation_tag,
        &systems,
        &suggestions,
        &errors,
        &blockers,
        &map,
        options.strict_code_index,
        game_index.as_ref(),
    );
    write_or_print(&plan, value(&map, "output"))?;
    if blockers.is_empty() {
        Ok(())
    } else if map.flags.contains("fail-on-blocker") || map.flags.contains("require-ready") {
        Err(EngineError::Analysis(
            "author intent plan blocked missing context or unsafe code".to_string(),
        ))
    } else {
        Ok(())
    }
}

pub(crate) fn cmd_author_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("execute") {
        return cmd_author_intent_plan(args);
    }
    if !map.flags.contains("final-check") {
        return Err(EngineError::Analysis(
            "author-intent --execute writes mod files and requires --final-check".to_string(),
        ));
    }
    let input_text = intent_text_from_args(&map)?;
    let systems_for_text = author_intent_systems_from_text(&input_text);
    let intent =
        normalize_llm_intent_text(&author_intent_effect_text(&input_text, &systems_for_text));
    let requested_context = normalize_intent_context(
        value(&map, "kind")
            .or_else(|| value(&map, "context"))
            .or(Some("auto")),
    )?;
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "author-intent --execute requires --game-root".to_string())?,
    )?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_mods =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let context = effective_compile_intent_context(&intent, requested_context, Some(&game_index));
    let generation_prefix = value(&map, "prefix").unwrap_or("mod");
    let generation_tag = value(&map, "tag");
    let suggestions =
        compile_intent_suggestions(&intent, context, Some(&game_index), generation_prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("author intent", &suggestions, Some(&game_index));
    errors.extend(context_suggestion_errors(
        "author intent",
        context,
        &suggestions,
    ));
    errors.extend(missing_code_index_category_errors(
        "author intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(unindexed_suggestion_errors(
        "author intent",
        &suggestions,
        &game_index,
    ));
    errors.sort();
    errors.dedup();
    let systems = author_intent_systems(&input_text, &intent, &suggestions, Some(&game_index));
    let writer = author_intent_primary_writer(&systems);
    let mut blockers = errors.clone();
    blockers.extend(author_intent_execute_blockers(&map, &systems, writer));
    blockers.sort();
    blockers.dedup();
    if !blockers.is_empty() {
        let plan = author_intent_plan_json(
            &input_text,
            &intent,
            context,
            generation_prefix,
            generation_tag,
            &systems,
            &suggestions,
            &errors,
            &blockers,
            &map,
            true,
            Some(&game_index),
        );
        write_or_print(&plan, value(&map, "output"))?;
        return Err(EngineError::Analysis(
            "author-intent execution blocked missing context or unsafe code".to_string(),
        ));
    }
    let prepared = prepare_author_intent_execution_files(&map, &input_text, &intent, &systems)?;
    let mut delegated_args = author_intent_delegated_args_without_text(args);
    delegated_args.push("--intent-input".to_string());
    delegated_args.push(prepared.intent_path.display().to_string());
    match writer {
        "plan-dynamic-modifier-change" => {
            delegated_args.push("--input".to_string());
            delegated_args.push(prepared.intent_path.display().to_string());
            cmd_plan_dynamic_modifier_change(&delegated_args)
        }
        "apply-focus-intent" => {
            let parent = prepared.parent_path.as_ref().ok_or_else(|| {
                "author-intent execution could not prepare focus input".to_string()
            })?;
            author_intent_push_default_effect_kind(&map, &mut delegated_args);
            delegated_args.push("--input".to_string());
            delegated_args.push(parent.display().to_string());
            if value(&map, "focus-title").is_none() {
                if let Some(title) = author_intent_title(&input_text, "focus") {
                    delegated_args.push("--focus-title".to_string());
                    delegated_args.push(title);
                }
            }
            cmd_apply_focus_intent(&delegated_args)
        }
        "apply-event-intent" => {
            let parent = prepared.parent_path.as_ref().ok_or_else(|| {
                "author-intent execution could not prepare event input".to_string()
            })?;
            author_intent_push_default_effect_kind(&map, &mut delegated_args);
            delegated_args.push("--input".to_string());
            delegated_args.push(parent.display().to_string());
            if value(&map, "event-title").is_none() {
                if let Some(title) = author_intent_title(&input_text, "event") {
                    delegated_args.push("--event-title".to_string());
                    delegated_args.push(title);
                }
            }
            if value(&map, "option").is_none() {
                delegated_args.push("--option".to_string());
                delegated_args.push("A".to_string());
            }
            cmd_apply_event_intent(&delegated_args)
        }
        "apply-decision-intent" => {
            let parent = prepared.parent_path.as_ref().ok_or_else(|| {
                "author-intent execution could not prepare decision input".to_string()
            })?;
            author_intent_push_default_effect_kind(&map, &mut delegated_args);
            delegated_args.push("--input".to_string());
            delegated_args.push(parent.display().to_string());
            if value(&map, "decision-title").is_none() {
                if let Some(title) = author_intent_title(&input_text, "decision") {
                    delegated_args.push("--decision-title".to_string());
                    delegated_args.push(title);
                }
            }
            cmd_apply_decision_intent(&delegated_args)
        }
        _ => {
            author_intent_push_default_effect_kind(&map, &mut delegated_args);
            cmd_apply_intent_patch_plan(&delegated_args)
        }
    }
}

fn compile_intent_requires_final_code(map: &ArgMap) -> bool {
    map.flags.contains("require-final-code")
        || map.flags.contains("fail-on-draft")
        || map.flags.contains("no-draft")
}

pub(crate) fn cmd_plan_dynamic_modifier_change(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input_text = intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&input_text);
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "plan-dynamic-modifier-change requires --game-root".to_string())?,
    )?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_mods =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let dynamic_modifier = dynamic_modifier_id_from_intent(&intent, &game_index)
        .or_else(|| dynamic_modifier_id_from_explicit_protocol(&intent))
        .or_else(|| dynamic_modifier_id_from_author_label(&intent, prefix));
    let generated_spec = if dynamic_modifier
        .as_ref()
        .is_some_and(|id| !game_index.dynamic_modifiers.contains(id))
    {
        dynamic_modifier
            .as_deref()
            .map(|id| generated_dynamic_modifier_spec_from_intent(&intent, id, &game_index))
            .transpose()?
    } else {
        None
    };
    let suggestions = if let Some(spec) = generated_spec.as_ref() {
        generated_dynamic_modifier_suggestions(spec)
    } else {
        dynamic_modifier_intent_suggestions(&intent, &game_index)
    };
    let mut errors = Vec::new();
    if dynamic_modifier.is_none() {
        errors.push(
            "dynamic modifier plan requires an indexed dynamic modifier name, explicit dynamic modifier ID, or `动态修正：<name>` in --text"
                .to_string(),
        );
    }
    if suggestions.is_empty() {
        errors.push(
            "dynamic modifier plan found no effect segments; provide a concrete numeric change"
                .to_string(),
        );
    }
    errors.extend(unresolved_suggestion_errors_with_index(
        "dynamic_modifier_change",
        &suggestions,
        Some(&game_index),
    ));
    errors.extend(context_suggestion_errors(
        "dynamic_modifier_change",
        "effect",
        &suggestions,
    ));
    errors.extend(missing_code_index_category_errors(
        "dynamic_modifier_change",
        &suggestions,
        &game_index,
    ));
    errors.extend(dynamic_modifier_generated_spec_errors(
        generated_spec.as_ref(),
        &game_index,
    ));
    let allowed_generated_effects = generated_spec
        .as_ref()
        .map(|spec| spec.allowed_scripted_effects())
        .unwrap_or_default();
    errors.extend(filter_allowed_generated_scripted_effect_errors(
        unindexed_suggestion_errors("dynamic_modifier_change", &suggestions, &game_index),
        &allowed_generated_effects,
    ));
    if suggestions
        .iter()
        .any(|suggestion| suggestion.kind != "country_effect")
    {
        errors.push(
            "dynamic modifier change must resolve to verified country_effect snippets; do not create a national spirit fallback"
                .to_string(),
        );
    }
    if map.flags.contains("execute") && !map.flags.contains("final-check") {
        errors.push(
            "plan-dynamic-modifier-change --execute writes mod files and requires --final-check"
                .to_string(),
        );
    }
    if map.flags.contains("execute") && value(&map, "mod-root").is_none() {
        errors.push("plan-dynamic-modifier-change --execute requires --mod-root".to_string());
    }
    if map.flags.contains("execute") && value(&map, "tag").is_none() {
        errors.push("plan-dynamic-modifier-change --execute requires --tag".to_string());
    }
    let mut apply_result = None;
    if errors.is_empty() && map.flags.contains("execute") {
        let mod_root = normalize_path(value(&map, "mod-root").ok_or_else(|| {
            "plan-dynamic-modifier-change --execute requires --mod-root".to_string()
        })?)?;
        let tag = value(&map, "tag").unwrap_or("TAG");
        let result = if let Some(spec) = generated_spec.as_ref() {
            apply_generated_dynamic_modifier_change(&mod_root, tag, prefix, spec)?
        } else {
            AppliedDynamicModifierChange {
                changed_files: Vec::new(),
                generated_symbols: Vec::new(),
            }
        };
        let mut check_mod_paths = dependency_mods.clone();
        check_mod_paths.push(mod_root.clone());
        let post_index = build_game_index_with_mod_paths(&game_root, &check_mod_paths)?;
        run_post_apply_checks(&mod_root, &map, Some(&post_index), None)?;
        apply_result = Some(result);
    }
    errors.sort();
    errors.dedup();
    let json = dynamic_modifier_change_plan_json(
        &input_text,
        &intent,
        dynamic_modifier.as_deref(),
        &suggestions,
        &errors,
        apply_result.as_ref(),
    );
    write_or_print(&json, value(&map, "output"))?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(EngineError::Analysis(
            "dynamic modifier change plan blocked unresolved or unindexed code".to_string(),
        ))
    }
}

pub(crate) fn cmd_apply_intent_patch_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("final-check") {
        return Err(EngineError::Analysis(
            "apply-intent-patch-plan writes mod files and requires --final-check".to_string(),
        ));
    }
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let input_text = intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&input_text);
    let requested_context =
        normalize_intent_context(value(&map, "kind").or_else(|| value(&map, "context")))?;
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "apply-intent-patch-plan requires --game-root".to_string())?,
    )?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &mod_root, true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let context = effective_compile_intent_context(&intent, requested_context, Some(&game_index));
    let generation_prefix = value(&map, "prefix").unwrap_or("mod");
    let generation_tag = value(&map, "tag").ok_or_else(|| {
        "apply-intent-patch-plan requires --tag for localisation routing".to_string()
    })?;
    let suggestions =
        compile_intent_suggestions(&intent, context, Some(&game_index), generation_prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("intent", &suggestions, Some(&game_index));
    errors.extend(context_suggestion_errors("intent", context, &suggestions));
    errors.extend(missing_code_index_category_errors(
        "intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(unindexed_suggestion_errors(
        "intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(apply_intent_patch_plan_errors(&suggestions));
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        let json = compile_intent_json(
            &input_text,
            &intent,
            context,
            true,
            Some(&game_index),
            &suggestions,
            &errors,
            generation_prefix,
            Some(generation_tag),
        );
        write_or_print(&json, value(&map, "output"))?;
        return Err(EngineError::Analysis(
            "intent patch apply blocked unresolved or unindexed HOI4 code".to_string(),
        ));
    }

    let result = apply_intent_suggestions_to_mod(
        &mod_root,
        &suggestions,
        generation_prefix,
        generation_tag,
    )?;
    run_post_apply_checks(&mod_root, &map, Some(&game_index), None)?;
    let json = apply_intent_patch_report_json(
        &input_text,
        &intent,
        context,
        generation_prefix,
        generation_tag,
        &suggestions,
        &result,
    );
    write_or_print(&json, value(&map, "output"))?;
    Ok(())
}

pub(crate) fn cmd_apply_focus_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("final-check") {
        return Err(EngineError::Analysis(
            "apply-focus-intent writes mod files and requires --final-check".to_string(),
        ));
    }
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "apply-focus-intent requires --game-root".to_string())?,
    )?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &mod_root, true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    enforce_tag_request_contract(&map, tag, Some(&game_index))?;

    let layout_text = try_read_utf8_lossy(&input)?;
    let mut layout = parse_focus_layout_with_rewards(&layout_text, tag, prefix);
    if let Some(tree_id) = value(&map, "tree-id") {
        layout.tree_id = tree_id.to_string();
    }
    let intent_text = focus_intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&intent_text);
    let requested_context =
        normalize_intent_context(value(&map, "kind").or_else(|| value(&map, "context")))?;
    let context = effective_compile_intent_context(&intent, requested_context, Some(&game_index));
    let suggestions = compile_intent_suggestions(&intent, context, Some(&game_index), prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("focus intent", &suggestions, Some(&game_index));
    errors.extend(context_suggestion_errors(
        "focus intent",
        context,
        &suggestions,
    ));
    errors.extend(missing_code_index_category_errors(
        "focus intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(unindexed_suggestion_errors(
        "focus intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(apply_intent_patch_plan_errors(&suggestions));
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        let json = compile_intent_json(
            &intent_text,
            &intent,
            context,
            true,
            Some(&game_index),
            &suggestions,
            &errors,
            prefix,
            Some(tag),
        );
        write_or_print(&json, value(&map, "output"))?;
        return Err(EngineError::Analysis(
            "focus intent apply blocked unresolved or unindexed HOI4 code".to_string(),
        ));
    }

    let target_focus_id = inject_intent_effects_into_focus_layout(
        &mut layout,
        &suggestions,
        value(&map, "focus-id"),
        value(&map, "focus-title"),
    )?;
    enforce_strict_focus_layout_gate(&map, &mod_root, &layout, tag, Some(&game_index))?;
    let mut changed_files =
        apply_intent_suggestions_to_mod(&mod_root, &suggestions, prefix, tag)?.changed_files;
    changed_files.extend(apply_focus_layout_to_mod_with_index(
        &mod_root,
        &layout,
        tag,
        prefix,
        Some(&game_index),
    )?);
    changed_files.sort();
    changed_files.dedup();
    run_post_apply_checks(&mod_root, &map, Some(&game_index), Some(&input))?;
    let report = apply_focus_intent_report_json(
        &layout_text,
        &intent_text,
        context,
        tag,
        prefix,
        &target_focus_id,
        &suggestions,
        &changed_files,
    );
    write_or_print(&report, value(&map, "output"))?;
    Ok(())
}

pub(crate) fn cmd_apply_decision_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("final-check") {
        return Err(EngineError::Analysis(
            "apply-decision-intent writes mod files and requires --final-check".to_string(),
        ));
    }
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("feature");
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "apply-decision-intent requires --game-root".to_string())?,
    )?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &mod_root, true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    enforce_tag_request_contract(&map, tag, Some(&game_index))?;

    let card_text = try_read_utf8_lossy(&input)?;
    let mut cards = parse_cards(&card_text, FEATURE_CARD_HEADERS);
    let intent_text = focus_intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&intent_text);
    let requested_context =
        normalize_intent_context(value(&map, "kind").or_else(|| value(&map, "context")))?;
    let context = effective_compile_intent_context(&intent, requested_context, Some(&game_index));
    let suggestions = compile_intent_suggestions(&intent, context, Some(&game_index), prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("decision intent", &suggestions, Some(&game_index));
    errors.extend(context_suggestion_errors(
        "decision intent",
        context,
        &suggestions,
    ));
    errors.extend(missing_code_index_category_errors(
        "decision intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(unindexed_suggestion_errors(
        "decision intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(apply_intent_patch_plan_errors(&suggestions));
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        let json = compile_intent_json(
            &intent_text,
            &intent,
            context,
            true,
            Some(&game_index),
            &suggestions,
            &errors,
            prefix,
            Some(tag),
        );
        write_or_print(&json, value(&map, "output"))?;
        return Err(EngineError::Analysis(
            "decision intent apply blocked unresolved or unindexed HOI4 code".to_string(),
        ));
    }

    let target_decision_title = inject_intent_effects_into_decision_cards(
        &mut cards,
        &suggestions,
        value(&map, "decision-title"),
    )?;
    let mut gate_index = game_index.clone();
    for idea in generated_idea_ids_from_suggestions(&suggestions) {
        gate_index.ideas.insert(idea);
    }
    enforce_strict_feature_card_gate(&map, &cards, tag, prefix, Some(&gate_index))?;
    let mut changed_files =
        apply_intent_suggestions_to_mod(&mod_root, &suggestions, prefix, tag)?.changed_files;
    changed_files.extend(apply_feature_cards_to_mod_with_index(
        &mod_root,
        &cards,
        tag,
        prefix,
        Some(&game_index),
    )?);
    changed_files.sort();
    changed_files.dedup();
    run_post_apply_checks(&mod_root, &map, Some(&game_index), Some(&input))?;
    let report = apply_decision_intent_report_json(
        &card_text,
        &intent_text,
        context,
        tag,
        prefix,
        &target_decision_title,
        &suggestions,
        &changed_files,
    );
    write_or_print(&report, value(&map, "output"))?;
    Ok(())
}

pub(crate) fn cmd_apply_event_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if !map.flags.contains("final-check") {
        return Err(EngineError::Analysis(
            "apply-event-intent writes mod files and requires --final-check".to_string(),
        ));
    }
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "apply-event-intent requires --game-root".to_string())?,
    )?;
    let dependency_mods = dependency_mod_roots_for_edited_mod(&map, &mod_root, true)?;
    let game_index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    enforce_tag_request_contract(&map, tag, Some(&game_index))?;

    let card_text = read_text_document(&input)?;
    let mut cards = parse_cards(&card_text, &["事件"]);
    let parse_errors = event_card_command_parse_errors(&card_text, &cards);
    if !parse_errors.is_empty() {
        return Err(EngineError::Analysis(format!(
            "event intent apply blocked malformed event cards:\n{}",
            parse_errors.join("\n")
        )));
    }
    let intent_text = focus_intent_text_from_args(&map)?;
    let intent = normalize_llm_intent_text(&intent_text);
    let requested_context =
        normalize_intent_context(value(&map, "kind").or_else(|| value(&map, "context")))?;
    let context = effective_compile_intent_context(&intent, requested_context, Some(&game_index));
    let suggestions = compile_intent_suggestions(&intent, context, Some(&game_index), prefix)?;
    let mut errors =
        unresolved_suggestion_errors_with_index("event intent", &suggestions, Some(&game_index));
    errors.extend(context_suggestion_errors(
        "event intent",
        context,
        &suggestions,
    ));
    errors.extend(missing_code_index_category_errors(
        "event intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(unindexed_suggestion_errors(
        "event intent",
        &suggestions,
        &game_index,
    ));
    errors.extend(apply_intent_patch_plan_errors(&suggestions));
    errors.sort();
    errors.dedup();
    if !errors.is_empty() {
        let json = compile_intent_json(
            &intent_text,
            &intent,
            context,
            true,
            Some(&game_index),
            &suggestions,
            &errors,
            prefix,
            Some(tag),
        );
        write_or_print(&json, value(&map, "output"))?;
        return Err(EngineError::Analysis(
            "event intent apply blocked unresolved or unindexed HOI4 code".to_string(),
        ));
    }

    let event_target = inject_intent_effects_into_event_cards(
        &mut cards,
        &suggestions,
        value(&map, "event-title"),
        value(&map, "option").unwrap_or("A"),
        map.flags.contains("hidden-effect") || map.flags.contains("hidden"),
    )?;
    let (chain_index, planned_ids) =
        build_event_chain_index_for_mod_with_ids(&mod_root, &cards, prefix)?;
    let mut gate_index = game_index.clone();
    for idea in generated_idea_ids_from_suggestions(&suggestions) {
        gate_index.ideas.insert(idea);
    }
    enforce_strict_event_card_gate_with_chain(
        &map,
        &cards,
        Some(&gate_index),
        Some(&chain_index),
        Some(&planned_ids),
    )?;
    let mut changed_files =
        apply_intent_suggestions_to_mod(&mod_root, &suggestions, prefix, tag)?.changed_files;
    changed_files.extend(apply_event_cards_to_mod_with_index(
        &mod_root,
        &cards,
        tag,
        prefix,
        Some(&game_index),
    )?);
    changed_files.sort();
    changed_files.dedup();
    run_post_apply_checks(&mod_root, &map, Some(&game_index), Some(&input))?;
    let report = apply_event_intent_report_json(
        &card_text,
        &intent_text,
        context,
        tag,
        prefix,
        &event_target,
        &suggestions,
        &changed_files,
    );
    write_or_print(&report, value(&map, "output"))?;
    Ok(())
}

pub(crate) fn intent_text_from_args(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "intent")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    Err(EngineError::Analysis(
        "compile-intent requires --text or --input".to_string(),
    ))
}

pub(crate) fn focus_intent_text_from_args(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "intent")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "intent-input") {
        return try_read_utf8_lossy(&normalize_path(input)?);
    }
    Err(EngineError::Analysis(
        "apply-focus-intent requires --text, --intent, or --intent-input".to_string(),
    ))
}

pub(crate) fn author_intent_missing_context_blockers(
    map: &ArgMap,
    systems: &[String],
) -> Vec<String> {
    let mut blockers = Vec::new();
    let needs_writer = systems.iter().any(|system| {
        matches!(
            system.as_str(),
            "focus" | "event" | "decision" | "national_spirit" | "effect_intent"
        )
    });
    let parent_systems = systems
        .iter()
        .filter(|system| matches!(system.as_str(), "focus" | "event" | "decision"))
        .count();
    if value(map, "game-root").is_none() {
        blockers.push("game-root missing; run detect-hoi4-path and rerun with --game-root before accepting final code".to_string());
    }
    if !validation_options_from_args(map).strict_code_index {
        blockers.push(
            "strict code index not requested; rerun with --strict-code-index or --final-check"
                .to_string(),
        );
    }
    if needs_writer && value(map, "mod-root").is_none() {
        blockers.push("mod-root missing; writer commands need --mod-root".to_string());
    }
    if needs_writer && value(map, "tag").is_none() {
        blockers.push(
            "tag missing; writer commands need an existing or explicitly authorized country tag"
                .to_string(),
        );
    }
    if parent_systems > 1 {
        blockers.push(
            "request spans multiple parent systems; split into a work package or provide separate focus/event/decision card inputs"
                .to_string(),
        );
    }
    if systems.iter().any(|system| system == "focus")
        && value(map, "focus-input")
            .or_else(|| value(map, "parent-input"))
            .is_none()
    {
        blockers.push(
            "focus parent input missing; save the focus parent template and pass it as --input to apply-focus-intent"
                .to_string(),
        );
    }
    if systems.iter().any(|system| system == "event")
        && value(map, "event-input")
            .or_else(|| value(map, "parent-input"))
            .is_none()
    {
        blockers.push(
            "event parent input missing; save the event parent template and pass it as --input to apply-event-intent"
                .to_string(),
        );
    }
    if systems.iter().any(|system| system == "decision")
        && value(map, "decision-input")
            .or_else(|| value(map, "parent-input"))
            .is_none()
    {
        blockers.push(
            "decision parent input missing; save the decision parent template and pass it as --input to apply-decision-intent"
                .to_string(),
        );
    }
    blockers
}

pub(crate) fn author_intent_execute_blockers(
    map: &ArgMap,
    systems: &[String],
    writer: &str,
) -> Vec<String> {
    let mut blockers = Vec::new();
    if value(map, "game-root").is_none() {
        blockers
            .push("game-root missing; author-intent --execute requires --game-root".to_string());
    }
    if !validation_options_from_args(map).strict_code_index {
        blockers.push(
            "final-check missing; author-intent --execute requires --final-check".to_string(),
        );
    }
    if !matches!(writer, "plan-dynamic-modifier-change") && value(map, "mod-root").is_none() {
        blockers.push("mod-root missing; author-intent --execute needs --mod-root".to_string());
    }
    if matches!(
        writer,
        "apply-focus-intent"
            | "apply-event-intent"
            | "apply-decision-intent"
            | "apply-intent-patch-plan"
    ) && value(map, "tag").is_none()
    {
        blockers.push(
            "tag missing; author-intent --execute needs an existing or explicitly authorized country tag"
                .to_string(),
        );
    }
    let parent_systems = systems
        .iter()
        .filter(|system| matches!(system.as_str(), "focus" | "event" | "decision"))
        .count();
    if parent_systems > 1 {
        blockers.push(
            "request spans multiple parent systems; split it before author-intent --execute"
                .to_string(),
        );
    }
    blockers
}

pub(crate) fn prepare_author_intent_execution_files(
    map: &ArgMap,
    input_text: &str,
    intent_text: &str,
    systems: &[String],
) -> EngineResult<PreparedAuthorIntentFiles> {
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let output_dir = value(map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .or_else(|| {
            mod_root
                .as_ref()
                .map(|root| root.join(".hoi4skill").join("author_intent"))
        })
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("author_intent"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let intent_path = output_dir.join("intent.txt");
    fs::write(&intent_path, intent_text)
        .map_err(|e| format!("write {}: {e}", intent_path.display()))?;
    let parent_path = if let Some(parent) = author_intent_explicit_parent_input(map, systems) {
        Some(normalize_path(parent)?)
    } else if let Some(system) = author_intent_single_parent_system(systems) {
        let path = output_dir.join(format!("{system}_parent.txt"));
        let content = author_intent_parent_template_content(
            input_text,
            system,
            value(map, "prefix").unwrap_or("mod"),
            value(map, "tag"),
        );
        fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
        Some(path)
    } else {
        None
    };
    Ok(PreparedAuthorIntentFiles {
        intent_path,
        parent_path,
    })
}

pub(crate) fn author_intent_push_default_effect_kind(map: &ArgMap, args: &mut Vec<String>) {
    if value(map, "kind").is_none() && value(map, "context").is_none() {
        args.push("--kind".to_string());
        args.push("effect".to_string());
    }
}

pub(crate) fn author_intent_explicit_parent_input<'a>(
    map: &'a ArgMap,
    systems: &[String],
) -> Option<&'a str> {
    value(map, "parent-input").or_else(|| {
        if systems.iter().any(|system| system == "focus") {
            value(map, "focus-input")
        } else if systems.iter().any(|system| system == "event") {
            value(map, "event-input")
        } else if systems.iter().any(|system| system == "decision") {
            value(map, "decision-input")
        } else {
            None
        }
    })
}

pub(crate) fn author_intent_plan_json(
    input: &str,
    intent: &str,
    context: &str,
    generation_prefix: &str,
    generation_tag: Option<&str>,
    systems: &[String],
    suggestions: &[Suggestion],
    errors: &[String],
    blockers: &[String],
    map: &ArgMap,
    strict_code_index: bool,
    index: Option<&GameIndex>,
) -> String {
    let writer = author_intent_primary_writer(systems);
    let ready = blockers.is_empty() && errors.is_empty();
    let commands = author_intent_next_commands(
        writer,
        systems,
        generation_prefix,
        generation_tag,
        map,
        errors,
    );
    let questions = author_intent_questions(systems, map);
    let parent_templates =
        author_intent_parent_templates_json(input, generation_prefix, generation_tag);
    json::report_json(&reports::AuthorIntentPlan {
        schema: "hoi4skill.author_intent_plan.v1",
        input,
        intent,
        systems,
        primary_writer: writer,
        context,
        ok: errors.is_empty(),
        ready_to_execute: ready,
        strict_code_index,
        code_index_checked: index.is_some(),
        effect_strategies: &suggestion_effect_strategies(suggestions),
        intent_compile: json::embedded(&compile_intent_json(
            input,
            intent,
            context,
            strict_code_index,
            index,
            suggestions,
            errors,
            generation_prefix,
            generation_tag,
        )),
        writer_commands: &commands,
        parent_templates: json::embedded(&parent_templates),
        questions_for_user: &questions,
        blockers,
        anti_hallucination_rules: &author_intent_anti_hallucination_rules(),
    }) + "\n"
}

pub(crate) fn author_intent_next_commands(
    writer: &str,
    systems: &[String],
    generation_prefix: &str,
    generation_tag: Option<&str>,
    map: &ArgMap,
    errors: &[String],
) -> Vec<String> {
    let mod_root = value(map, "mod-root").unwrap_or("<mod-root>");
    let game_root = value(map, "game-root").unwrap_or("<game-root>");
    let tag = generation_tag.unwrap_or("<tag>");
    let prefix = sanitize_identifier_part(generation_prefix, "mod");
    let focus_title = author_intent_title(value(map, "text").unwrap_or(""), "focus")
        .unwrap_or_else(|| "<focus-title>".to_string());
    let decision_title = author_intent_title(value(map, "text").unwrap_or(""), "decision")
        .unwrap_or_else(|| "<decision-title>".to_string());
    let event_title = author_intent_title(value(map, "text").unwrap_or(""), "event")
        .unwrap_or_else(|| "<event-title>".to_string());
    let mut commands = Vec::new();
    commands.push(format!(
        "hoi4skill compile-intent --input <intent.txt> --kind auto --prefix {prefix} --tag {tag} --game-root {game_root} --strict-code-index --output .hoi4skill/intent_compile.json"
    ));
    if systems.iter().any(|system| system == "localisation") {
        commands.push(format!(
            "hoi4skill author-placeholder-plan --input <intent.txt> --game-root {game_root} --output .hoi4skill/placeholder_plan.json"
        ));
    }
    match writer {
        "plan-dynamic-modifier-change" => commands.push(format!(
            "hoi4skill plan-dynamic-modifier-change --input <intent.txt> --game-root {game_root} --output .hoi4skill/dynamic_modifier_plan.json"
        )),
        "apply-focus-intent" => commands.push(format!(
            "hoi4skill apply-focus-intent --input <focus_layout.txt> --intent-input <intent.txt> --mod-root {mod_root} --tag {tag} --prefix {prefix} --game-root {game_root} --final-check --focus-title {focus_title} --output .hoi4skill/applied_focus_intent.json"
        )),
        "apply-event-intent" => commands.push(format!(
            "hoi4skill apply-event-intent --input <event_cards.txt> --intent-input <intent.txt> --mod-root {mod_root} --tag {tag} --prefix {prefix} --game-root {game_root} --final-check --event-title {event_title} --option A --output .hoi4skill/applied_event_intent.json"
        )),
        "apply-decision-intent" => commands.push(format!(
            "hoi4skill apply-decision-intent --input <decision_cards.txt> --intent-input <intent.txt> --mod-root {mod_root} --tag {tag} --prefix {prefix} --game-root {game_root} --final-check --decision-title {decision_title} --output .hoi4skill/applied_decision_intent.json"
        )),
        "author-placeholder-plan" => {}
        _ => commands.push(format!(
            "hoi4skill apply-intent-patch-plan --input <intent.txt> --mod-root {mod_root} --tag {tag} --prefix {prefix} --game-root {game_root} --final-check --output .hoi4skill/applied_intent_patch.json"
        )),
    }
    if !errors.is_empty() {
        commands.push("hoi4skill query-clausewitz-library --query <failed intent or symbol> --library <clausewitz-library> --max-results 6".to_string());
        commands.push(format!(
            "hoi4skill ai-repair-bundle {mod_root} --game-root {game_root} --request <literal user request> --output-dir .hoi4skill/repair_bundle"
        ));
    }
    commands
}

pub(crate) fn author_intent_questions(systems: &[String], map: &ArgMap) -> Vec<String> {
    let mut questions = Vec::new();
    if value(map, "tag").is_none() {
        questions.push(
            "Which existing country tag or verified cosmetic tag should own this content?"
                .to_string(),
        );
    }
    if systems.iter().any(|system| system == "localisation") {
        questions.push("For every unresolved 【placeholder】, should hoi4skill use an existing localisation/sprite tag, create a new asset placeholder, or leave the copy blocked?".to_string());
    }
    if systems.iter().any(|system| system == "dynamic_modifier") {
        questions.push("If no indexed change_* helper exists, provide the scripted_effect mapping instead of allowing an idea fallback.".to_string());
    }
    questions
}
