use super::*;

pub(super) fn check_trigger_contexts_in(
    path: &Path,
    text: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    let norm = slash_path(path);
    for name in [
        "trigger",
        "triggers",
        "available",
        "visible",
        "allowed",
        "limit",
        "target_root_trigger",
        "target_trigger",
        "state_trigger",
    ] {
        for block in blocks_named(text, name) {
            if name == "triggers" && norm.contains("/common/scripted_guis/") {
                let Some(index) = game_index else {
                    continue;
                };
                let callback_names = direct_child_blocks(&block)
                    .into_iter()
                    .map(|(callback, _)| callback)
                    .collect::<BTreeSet<_>>();
                for key in direct_assignment_keys(&block) {
                    if !callback_names.contains(&key) {
                        report_unknown_trigger_key_in(
                            path,
                            "scripted_gui triggers",
                            &key,
                            index,
                            reporter,
                        );
                    }
                }
                for (callback, callback_block) in direct_child_blocks(&block) {
                    check_unknown_trigger_keys_in_block_in(
                        path,
                        &format!("scripted_gui trigger `{callback}`"),
                        &callback_block,
                        index,
                        options,
                        reporter,
                    );
                }
                continue;
            }
            for effect in [
                "add_political_power",
                "add_stability",
                "add_war_support",
                "set_country_flag",
                "add_building_construction",
                "add_ideas",
                "remove_ideas",
            ] {
                if direct_assignment_value(&block, effect).is_some() {
                    reporter.emit("warning", "trigger", Site::symbol(path, effect), format!(
                        "{}: effect-like command `{effect}` appears directly inside a trigger context",
                        path.display()
                    ));
                }
            }
            check_unknown_trigger_keys_in(path, name, &block, game_index, options, reporter);
        }
    }
}

pub(super) fn check_unknown_trigger_keys_in(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    let Some(index) = game_index else {
        return;
    };
    check_unknown_trigger_keys_in_block_in(path, context, block, index, options, reporter);
}

pub(super) fn check_unknown_trigger_keys_in_block_in(
    path: &Path,
    context: &str,
    block: &str,
    index: &ValidationIndex<'_>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    for key in direct_assignment_keys(block) {
        if index.triggers.is_empty() {
            if options.strict_code_index {
                report_unverifiable_trigger_key(path, context, &key, reporter);
            }
        } else {
            report_unknown_trigger_key_in(path, context, &key, index, reporter);
        }
    }
    for (scope, scoped_block) in direct_child_blocks(block) {
        if is_trigger_child_context_in(&scope, index) || is_trigger_control_block(&scope) {
            check_unknown_trigger_keys_in_block_in(
                path,
                context,
                &scoped_block,
                index,
                options,
                reporter,
            );
        }
    }
}

pub fn report_unverifiable_trigger_key(
    path: &Path,
    context: &str,
    key: &str,
    reporter: &mut Reporter,
) {
    report_unverifiable_trigger_key_at(path, context, key, reporter, None);
}

pub(super) fn report_unverifiable_trigger_key_at(
    path: &Path,
    context: &str,
    key: &str,
    reporter: &mut Reporter,
    field: Option<crate::clausewitz_ast::Field<'_>>,
) {
    if !is_trigger_key_candidate(key) {
        return;
    }
    let detail=format!(
        "trigger context `{context}` uses trigger-like key `{key}`, but strict code index has no indexed triggers; rebuild the index from `documentation/triggers_documentation.md` or load the required game/dependency code before final output"
    );
    if let Some(field) = field {
        reporter.script(
            "error",
            "trigger",
            "confirmed_error",
            path,
            field,
            detail,
            format!("缺少索引，无法核对触发条件「{key}」"),
            Vec::new(),
        );
    } else {
        reporter.emit(
            "error",
            "trigger",
            Site::symbol(path, key),
            format!("{}: {detail}", path.display()),
        );
    }
}

pub(super) fn report_unknown_trigger_key_in(
    path: &Path,
    context: &str,
    key: &str,
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
) {
    report_unknown_trigger_key_at(path, context, key, index, reporter, None);
}

pub(super) fn report_unknown_trigger_key_at(
    path: &Path,
    context: &str,
    key: &str,
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
    field: Option<crate::clausewitz_ast::Field<'_>>,
) {
    if !is_trigger_key_candidate(key) {
        return;
    }
    if is_trigger_child_context_in(key, index) || is_trigger_control_block(key) {
        return;
    }
    if index.triggers.contains(key) || index.triggers.contains(&key.to_ascii_lowercase()) {
        return;
    }
    let related = index.related(key, Some("trigger"));
    let detail=format!(
        "trigger context `{context}` uses unknown trigger `{key}`; use a real trigger from `documentation/triggers_documentation.md` or a verified scripted trigger{}",
        related
    );
    if let Some(field) = field {
        reporter.script(
            "error",
            "trigger",
            "unresolved_reference",
            path,
            field,
            detail,
            format!("未找到触发条件「{key}」"),
            Vec::new(),
        );
    } else {
        reporter.emit(
            "error",
            "trigger",
            Site::symbol(path, key),
            format!("{}: {detail}", path.display()),
        );
    }
}

pub(super) fn is_trigger_child_context_in(key: &str, index: &ValidationIndex<'_>) -> bool {
    matches_ascii_case_insensitive(key, &["NOT", "OR", "AND", "NOR"])
        || is_builtin_scope_key(key)
        || is_variable_scope_key(key)
        || index.characters.contains_ascii(key)
        || index.documented_dynamic_variables.contains(key)
        || index.country_tags.contains(key)
        || looks_like_tag(key)
        || parse_plain_i64(key).is_some()
}

pub fn is_trigger_control_block(key: &str) -> bool {
    matches_ascii_case_insensitive(key, &["if", "else", "else_if"])
}

pub fn is_trigger_key_candidate(key: &str) -> bool {
    if !is_identifier_like(key) {
        return false;
    }
    if parse_plain_i64(key).is_some() {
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
            | "available"
            | "visible"
            | "allowed"
            | "limit"
            | "target_root_trigger"
            | "target_trigger"
            | "state_trigger"
            | "custom_trigger_tooltip"
            | "tooltip"
            | "prioritize"
            | "count"
            | "scope"
            | "array"
            | "var"
            | "global"
            | "factor"
            | "base"
            | "modifier"
            | "add"
            | "tag"
            | "value"
            | "days"
            | "always"
            | "original_tag"
            | "is_ai"
            | "less_than"
            | "greater_than"
            | "not_equals"
            | "not"
            | "or"
            | "and"
            | "nor"
            | "root"
            | "from"
            | "prev"
            | "this"
            | "overlord"
            | "owner"
            | "controller"
            | "if"
            | "else"
            | "else_if"
    )
}

fn matches_ascii_case_insensitive(key: &str, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|candidate| key.eq_ignore_ascii_case(candidate))
}

pub(super) fn is_builtin_scope_key(key: &str) -> bool {
    matches_ascii_case_insensitive(
        key,
        &[
            "ROOT",
            "FROM",
            "PREV",
            "THIS",
            "OVERLORD",
            "OWNER",
            "CONTROLLER",
            "OCCUPIED",
            "CAPITAL",
            "capital_scope",
            "FACTION_LEADER",
        ],
    )
}

pub(super) fn is_variable_scope_key(key: &str) -> bool {
    key.get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("var:"))
}

pub fn check_suspicious_assignments(
    path: &Path,
    text: &str,
    _game_index: Option<&GameIndex>,
    reporter: &mut Reporter,
) {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(value) = assignment_value(trimmed, "add_core_of") {
            if value.parse::<i64>().is_ok() {
                reporter.emit(
                    "warning",
                    "country_tag",
                    Site::symbol(path, value),
                    format!(
                    "{}: add_core_of usually expects a country tag, got numeric value `{value}`",
                    path.display()
                ),
                );
            }
        }
        if let Some(value) = assignment_value(trimmed, "add_core") {
            if looks_like_tag(value) {
                reporter.emit("warning", "country_tag", Site::symbol(path, value), format!(
                    "{}: add_core usually expects a state/province target, got tag-like value `{value}`; check add_core/add_core_of direction",
                    path.display()
                ));
            }
        }
    }
}

pub fn direct_assignment_value<'a>(block: &'a str, key: &str) -> Option<&'a str> {
    let mut depth: i32 = 0;
    for line in block.lines() {
        let trimmed = line.trim();
        if depth == 0 {
            if let Some(value) = assignment_value(trimmed, key) {
                return Some(value);
            }
        }
        depth += trimmed.chars().filter(|c| *c == '{').count() as i32;
        depth -= trimmed.chars().filter(|c| *c == '}').count() as i32;
        depth = depth.max(0);
    }
    None
}

pub fn looks_like_tag(value: &str) -> bool {
    value.len() == 3
        && value
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && value.chars().any(|c| c.is_ascii_uppercase())
}

pub fn assignment_key(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let (key, _) = trimmed.split_once('=')?;
    let key = key.trim();
    if key.is_empty()
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.'))
    {
        None
    } else {
        Some(key)
    }
}

pub fn is_identifier_like(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

pub fn assignment_values_in_text(text: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    visit_assignment_values(text, key, |v| values.push(v.to_owned()));
    values
}
pub(super) fn visit_assignment_values<'a>(
    text: &'a str,
    key: &str,
    mut visit: impl FnMut(&'a str),
) {
    let mut rest = text;
    while let Some(idx) = rest.find(key) {
        let before_ok = idx == 0
            || rest[..idx]
                .chars()
                .last()
                .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'));
        let after_key = &rest[idx + key.len()..];
        let after_ok = after_key
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace() || c == '=');
        if before_ok && after_ok {
            if let Some(value) = after_key.trim_start().strip_prefix('=') {
                let parsed = read_assignment_value(value.trim_start());
                if !parsed.is_empty() {
                    visit(parsed);
                }
            }
        }
        rest = after_key;
    }
}

pub fn assignment_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(key)?.trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    Some(
        rest.trim_matches('"')
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"'),
    )
    .filter(|s| !s.is_empty())
}

#[cfg(feature = "cli-workflows")]
pub fn check_trigger_contexts(
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_trigger_contexts_in(
        path,
        text,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
}

pub fn check_unknown_trigger_keys(
    path: &Path,
    context: &str,
    block: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_unknown_trigger_keys_in(
        path,
        context,
        block,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn check_unknown_trigger_keys_in_block(
    path: &Path,
    context: &str,
    block: &str,
    index: &GameIndex,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_unknown_trigger_keys_in_block_in(
        path,
        context,
        block,
        &ValidationIndex::single(index),
        options,
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn report_unknown_trigger_key(
    path: &Path,
    context: &str,
    key: &str,
    index: &GameIndex,
    reporter: &mut Reporter,
) {
    report_unknown_trigger_key_in(
        path,
        context,
        key,
        &ValidationIndex::single(index),
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn is_trigger_child_context(key: &str, index: &GameIndex) -> bool {
    is_trigger_child_context_in(key, &ValidationIndex::single(index))
}
