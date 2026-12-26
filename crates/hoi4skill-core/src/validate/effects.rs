use super::*;

#[cfg(feature = "cli-workflows")]
pub fn check_effect_contexts(
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_effect_contexts_for_purpose(
        path,
        text,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        ValidationPurpose::Authoring,
        reporter,
    );
}

pub(super) fn check_effect_contexts_for_purpose(
    path: &Path,
    text: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    let norm = slash_path(path);
    for name in [
        "complete_effect",
        "completion_reward",
        "hidden_effect",
        "effect_tooltip",
        "effect",
        "effects",
        "option",
        "select_effect",
    ] {
        if name == "option" && !norm.contains("/events/") {
            continue;
        }
        if name == "effect" && norm.contains("/common/aces/") {
            continue;
        }
        for block in blocks_named(text, name) {
            if name == "effects" && norm.contains("/common/scripted_guis/") {
                let callback_names = direct_child_blocks(&block)
                    .into_iter()
                    .map(|(callback, _)| callback)
                    .collect::<BTreeSet<_>>();
                if let Some(index) = game_index {
                    for key in direct_assignment_keys(&block) {
                        if !callback_names.contains(&key) {
                            report_unknown_effect_key_in(
                                path,
                                "scripted_gui effects",
                                &key,
                                index,
                                reporter,
                            );
                        }
                    }
                }
                for (callback, callback_block) in direct_child_blocks(&block) {
                    check_unknown_effect_keys_in(
                        path,
                        &format!("scripted_gui effect `{callback}`"),
                        &callback_block,
                        game_index,
                        options,
                        reporter,
                    );
                }
                continue;
            }
            for event_block in blocks_named(&block, "news_event") {
                if block_assignment(&event_block, "title").is_some()
                    || block_assignment(&event_block, "desc").is_some()
                    || block_assignment(&event_block, "picture").is_some()
                    || block_assignment(&event_block, "is_triggered_only").is_some()
                {
                    reporter.emit("warning", "effect", Site::symbol(path, "news_event"), format!(
                        "{}: news_event definition appears inside an effect context; trigger an existing event by id instead",
                        path.display()
                    ));
                }
            }
            if !purpose.is_project_check() && !blocks_named(&block, "modifier").is_empty() {
                reporter.emit("warning", "effect", Site::symbol(path, "modifier"), format!(
                    "{}: modifier = {{ ... }} appears inside an effect context; modifiers belong in national spirits (`common/ideas`) or valid modifier fields. A focus completion_reward cannot apply long-term modifiers directly; create an idea and use add_ideas, then remove_ideas at the ending boundary if it is temporary",
                    path.display()
                ));
            }
            for trigger in ["has_war", "has_completed_focus", "has_idea"] {
                if direct_assignment_value(&block, trigger).is_some() {
                    reporter.emit("warning", "effect", Site::symbol(path, trigger), format!(
                        "{}: trigger-like condition `{trigger}` appears directly inside an effect context",
                        path.display()
                    ));
                }
            }
            for state_effect in [
                "add_building_construction",
                "add_extra_state_shared_building_slots",
            ] {
                if direct_assignment_value(&block, state_effect).is_some() {
                    reporter.emit("warning", "effect", Site::symbol(path, state_effect), format!(
                        "{}: state effect `{state_effect}` appears directly inside an effect context; enter a state scope first",
                        path.display()
                    ));
                }
            }
            check_unknown_effect_keys_in(path, name, &block, game_index, options, reporter);
        }
    }
}

pub(super) fn check_unknown_effect_keys_in(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_effects_with_locals_in(
        path,
        context,
        block,
        game_index,
        options,
        reporter,
        &BTreeSet::new(),
    );
}

pub(super) fn check_effects_with_locals_in(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
    locals: &BTreeSet<String>,
) {
    let Some(index) = game_index else {
        return;
    };
    if index.effects.is_empty() {
        if options.strict_code_index {
            for key in direct_assignment_keys(block)
                .into_iter()
                .filter(|k| !locals.contains(k))
            {
                report_unverifiable_effect_key(path, context, &key, reporter);
            }
            for (scope, scoped_block) in direct_child_blocks(block) {
                if is_effect_scope_key_without_effect_docs_in(&scope, index) {
                    for key in direct_assignment_keys(&scoped_block)
                        .into_iter()
                        .filter(|k| !locals.contains(k))
                    {
                        report_unverifiable_effect_key(path, context, &key, reporter);
                    }
                }
            }
        }
        return;
    }
    for key in direct_assignment_keys(block)
        .into_iter()
        .filter(|k| !locals.contains(k))
    {
        report_unknown_effect_key_in(path, context, &key, index, reporter);
    }
    for (scope, scoped_block) in direct_child_blocks(block) {
        if is_effect_scope_key_in(&scope, index) || is_effect_control_block(&scope) {
            check_effects_with_locals_in(
                path,
                context,
                &scoped_block,
                game_index,
                options,
                reporter,
                locals,
            );
        }
    }
}

pub fn report_unverifiable_effect_key(
    path: &Path,
    context: &str,
    key: &str,
    reporter: &mut Reporter,
) {
    report_unverifiable_effect_key_at(path, context, key, reporter, None);
}

pub(super) fn report_unverifiable_effect_key_at(
    path: &Path,
    context: &str,
    key: &str,
    reporter: &mut Reporter,
    field: Option<crate::clausewitz_ast::Field<'_>>,
) {
    if !is_effect_key_candidate(key) {
        return;
    }
    let detail=format!(
        "effect context `{context}` uses effect-like key `{key}`, but strict code index has no indexed effects; rebuild the index from `documentation/effects_documentation.md` or load the required game/dependency code before final output"
    );
    if let Some(field) = field {
        reporter.script(
            "error",
            "effect",
            "confirmed_error",
            path,
            field,
            detail,
            format!("缺少索引，无法核对效果「{key}」"),
            Vec::new(),
        );
    } else {
        reporter.emit(
            "error",
            "effect",
            Site::symbol(path, key),
            format!("{}: {detail}", path.display()),
        );
    }
}

pub(super) fn is_effect_scope_key_without_effect_docs_in(
    key: &str,
    index: &ValidationIndex<'_>,
) -> bool {
    is_builtin_scope_key(key)
        || is_variable_scope_key(key)
        || index.characters.contains_ascii(key)
        || index.documented_dynamic_variables.contains(key)
        || index.country_tags.contains(key)
        || looks_like_tag(key)
}

pub(super) fn report_unknown_effect_key_in(
    path: &Path,
    context: &str,
    key: &str,
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
) {
    report_unknown_effect_key_at(path, context, key, index, reporter, None);
}

pub(super) fn report_unknown_effect_key_at(
    path: &Path,
    context: &str,
    key: &str,
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
    field: Option<crate::clausewitz_ast::Field<'_>>,
) {
    if !is_effect_key_candidate(key) {
        return;
    }
    if is_effect_scope_key_in(key, index) {
        return;
    }
    if index.effects.contains(key) || index.effects.contains(&key.to_ascii_lowercase()) {
        return;
    }
    if index.documented_effect_parameters.contains(key)
        || index
            .documented_effect_parameters
            .contains(&key.to_ascii_lowercase())
    {
        return;
    }
    let related = index.related(key, Some("effect"));
    let detail=format!(
        "effect context `{context}` uses unknown effect `{key}`; use a real effect from `documentation/effects_documentation.md` or a verified scripted effect{}",
        related
    );
    if let Some(field) = field {
        reporter.script(
            "error",
            "effect",
            "unresolved_reference",
            path,
            field,
            detail,
            format!("未找到效果「{key}」"),
            Vec::new(),
        );
    } else {
        reporter.emit(
            "error",
            "effect",
            Site::symbol(path, key),
            format!("{}: {detail}", path.display()),
        );
    }
}

pub(super) fn is_effect_scope_key_in(key: &str, index: &ValidationIndex<'_>) -> bool {
    is_builtin_scope_key(key)
        || is_variable_scope_key(key)
        || index.characters.contains_ascii(key)
        || index.documented_dynamic_variables.contains(key)
        || index.country_tags.contains(key)
        || looks_like_tag(key)
        || parse_plain_i64(key).is_some()
}

pub fn is_effect_control_block(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    matches!(
        key.as_str(),
        "if" | "else"
            | "else_if"
            | "random"
            | "random_list"
            | "ordered_country"
            | "every_country"
            | "every_other_country"
            | "every_state"
            | "every_owned_state"
            | "every_controlled_state"
            | "random_state"
            | "random_owned_state"
            | "random_controlled_state"
            | "random_owned_controlled_state"
    )
}

pub fn is_effect_key_candidate(key: &str) -> bool {
    if !is_identifier_like(key) {
        return false;
    }
    let key = key.to_ascii_lowercase();
    !matches!(
        key.as_str(),
        "name"
            | "title"
            | "desc"
            | "picture"
            | "id"
            | "trigger"
            | "ai_chance"
            | "factor"
            | "base"
            | "modifier"
            | "limit"
            | "prioritize"
            | "tooltip"
            | "count"
            | "scope"
            | "array"
            | "var"
            | "global"
            | "days"
            | "random"
            | "is_triggered_only"
            | "fire_only_once"
            | "mean_time_to_happen"
            | "immediate"
            | "hidden_effect"
            | "option"
            | "if"
            | "else"
            | "else_if"
            | "random_list"
            | "chance"
            | "visible_when_empty"
    )
}

#[cfg(feature = "cli-workflows")]
pub fn check_unknown_effect_keys(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_unknown_effect_keys_in(
        path,
        context,
        block,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
}

pub(crate) fn check_effects_with_locals(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
    locals: &BTreeSet<String>,
) {
    check_effects_with_locals_in(
        path,
        context,
        block,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
        locals,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn is_effect_scope_key_without_effect_docs(key: &str, index: &GameIndex) -> bool {
    is_effect_scope_key_without_effect_docs_in(key, &ValidationIndex::single(index))
}

#[cfg(feature = "cli-workflows")]
pub fn report_unknown_effect_key(
    path: &Path,
    context: &str,
    key: &str,
    index: &GameIndex,
    reporter: &mut Reporter,
) {
    report_unknown_effect_key_in(
        path,
        context,
        key,
        &ValidationIndex::single(index),
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn is_effect_scope_key(key: &str, index: &GameIndex) -> bool {
    is_effect_scope_key_in(key, &ValidationIndex::single(index))
}
