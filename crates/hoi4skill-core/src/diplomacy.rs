//! Diplomacy, wargoal, and AI strategy planning gates.

use crate::*;

pub fn infer_diplomacy_condition(text: &str) -> &'static str {
    if text.contains("中国") {
        "is_chinese_tag"
    } else if text.contains("宣战") {
        "can_declare_war_on"
    } else {
        "always"
    }
}

pub fn validate_iterator(iterator: &str, blockers: &mut Vec<String>) {
    if !matches!(
        iterator,
        "every_country" | "every_other_country" | "every_enemy_country" | "every_ally_country"
    ) {
        blockers.push(format!(
            "iterator `{iterator}` is not in the diplomacy whitelist"
        ));
    }
}

pub fn validate_trigger(index: &GameIndex, trigger: &str, blockers: &mut Vec<String>) {
    if !index.triggers.contains(trigger) {
        blockers.push(format!("trigger `{trigger}` is not indexed"));
    }
}

pub fn validate_effect(index: &GameIndex, effect: &str, blockers: &mut Vec<String>) {
    if !index.effects.contains(effect) {
        blockers.push(format!("effect `{effect}` is not indexed"));
    }
}

pub fn validate_wargoal_type(index: &GameIndex, wargoal_type: &str, blockers: &mut Vec<String>) {
    if !index.wargoal_types.contains(wargoal_type) {
        blockers.push(format!("wargoal type `{wargoal_type}` is not indexed"));
    }
}

pub fn validate_ai_strategy_type(strategy_type: &str, blockers: &mut Vec<String>) {
    if !matches!(
        strategy_type,
        "declare_war" | "befriend" | "protect" | "conquer" | "antagonize" | "ignore"
    ) {
        blockers.push(format!(
            "AI strategy type `{strategy_type}` is not whitelisted"
        ));
    }
}

pub fn validate_scope_token(scope: &str, blockers: &mut Vec<String>) {
    if !matches!(scope, "ROOT" | "THIS" | "FROM" | "PREV") && !looks_like_tag(scope) {
        blockers.push(format!(
            "scope `{scope}` is not ROOT/THIS/FROM/PREV or a country tag"
        ));
    }
}

pub fn validate_target_token(index: &GameIndex, target: &str, blockers: &mut Vec<String>) {
    if matches!(target, "ROOT" | "THIS" | "FROM" | "PREV") {
        return;
    }
    if looks_like_tag(target) {
        if !index.country_tags.contains(target) {
            blockers.push(format!("target country tag `{target}` is not indexed"));
        }
        return;
    }
    blockers.push(format!(
        "target `{target}` is not ROOT/THIS/FROM/PREV or an indexed country tag"
    ));
}

pub fn diplomacy_clausewitz_shape(
    iterator: &str,
    condition: &str,
    scope: &str,
    target: &str,
    wargoal_type: &str,
    strategy_type: &str,
) -> String {
    format!(
        "{iterator} = {{ limit = {{ {condition} = yes can_declare_war_on = ROOT }} {scope} = {{ add_ai_strategy = {{ type = {strategy_type} id = {target} value = 500 }} create_wargoal = {{ target = {target} type = {wargoal_type} }} }} }}"
    )
}

pub fn iterator_clausewitz_shape(
    iterator: &str,
    condition: &str,
    effect: &str,
    scope: &str,
    target: &str,
    wargoal_type: &str,
) -> String {
    if effect == "create_wargoal" {
        format!(
            "{iterator} = {{ limit = {{ {condition} = yes }} {scope} = {{ create_wargoal = {{ target = {target} type = {wargoal_type} }} }} }}"
        )
    } else {
        format!("{iterator} = {{ limit = {{ {condition} = yes }} {scope} = {{ {effect} = {{ id = {target} }} }} }}")
    }
}
