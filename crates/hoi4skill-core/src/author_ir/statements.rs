use super::*;

pub(super) fn check_ir_modifier_key(
    context: &str,
    key: &str,
    script: &ScriptContext<'_>,
    options: ValidationOptions,
    errors: &mut Vec<String>,
) {
    if !options.strict_code_index || script.definition(key).is_some() {
        return;
    }
    let index = script.index;
    let lower = key.to_ascii_lowercase();
    if index.modifiers.is_empty() && index.observed_modifiers.is_empty() {
        errors.push(format!(
            "modifier context `{context}` uses `{key}`, but GameIndex has no indexed modifiers"
        ));
    } else if !index.modifiers.contains(key)
        && !index.modifiers.contains(&lower)
        && !index.observed_modifiers.contains(key)
        && !index.observed_modifiers.contains(&lower)
    {
        errors.push(format!(
            "modifier context `{context}` uses unindexed modifier `{key}`{}",
            related_code_symbols_text(index, key, Some("modifier"))
        ));
    }
}

pub(super) fn check_ir_stmts_effect(
    path: &Path,
    context: &str,
    stmts: &[ClausewitzStmt],
    script: &ScriptContext,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if stmts.is_empty() {
        return;
    }
    let rendered = render_clausewitz_stmts(stmts, "");
    crate::validate::check_effects_with_locals(
        path,
        context,
        &rendered,
        Some(script.index),
        options,
        reporter,
        &script.plan.effects,
    );
    check_ir_stmt_semantic_refs(context, stmts, script, options, reporter);
}

pub(super) fn check_ir_stmts_trigger(
    path: &Path,
    context: &str,
    stmts: &[ClausewitzStmt],
    script: &ScriptContext,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if stmts.is_empty() {
        return;
    }
    let rendered = render_clausewitz_stmts(stmts, "");
    check_unknown_trigger_keys(
        path,
        context,
        &rendered,
        Some(script.index),
        options,
        reporter,
    );
    check_ir_stmt_semantic_refs(context, stmts, script, options, reporter);
}

fn check_ir_stmt_semantic_refs(
    context: &str,
    stmts: &[ClausewitzStmt],
    script: &ScriptContext,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    let index = script.index;
    for stmt in stmts {
        script.check_opinion(context, stmt, reporter);
        match stmt {
            ClausewitzStmt::Assign { key, value, .. } => {
                let val_str = value.as_str().unwrap_or("");
                if matches!(key.as_str(), "add_ideas" | "remove_ideas" | "has_idea")
                    && script.dynamic(val_str)
                {
                    reporter.error(format!(
                        "`{context}` passes dynamic modifier `{val_str}` to `{key}`; use `add_dynamic_modifier`/`remove_dynamic_modifier` or the scripted-effect protocol instead"
                    ));
                }
                if options.strict_code_index
                    && key == "add_technology"
                    && !index.technologies.is_empty()
                    && !index.technologies.contains(val_str)
                {
                    reporter.error(format!(
                        "`{context}` references unindexed technology `{val_str}`"
                    ));
                }
            }
            ClausewitzStmt::Block { key, body } => {
                if options.strict_code_index {
                    if let Ok(state_id) = key.parse::<i64>() {
                        if !index.state_ids.is_empty() && !index.state_ids.contains(&state_id) {
                            reporter.error(format!(
                                "`{context}` opens scope for non-existent state_id `{state_id}`"
                            ));
                        }
                    } else if key == "swap_ideas" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                let s = cv.as_str().unwrap_or("");
                                if matches!(ck.as_str(), "remove_idea" | "add_idea")
                                    && script.dynamic(s)
                                {
                                    reporter.error(format!(
                                        "`{context}` passes dynamic modifier `{s}` inside `swap_ideas`; use `add_dynamic_modifier`/`remove_dynamic_modifier`"
                                    ));
                                }
                            }
                        }
                    } else if key == "add_building_construction" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                if ck == "type" {
                                    let b = cv.as_str().unwrap_or("");
                                    if !index.buildings.is_empty() && !index.buildings.contains(b) {
                                        reporter.error(format!(
                                            "`{context}` references unindexed building `{b}`"
                                        ));
                                    }
                                }
                            }
                        }
                    } else if key == "add_resource" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                if ck == "type" {
                                    let r = cv.as_str().unwrap_or("");
                                    if !index.resources.is_empty() && !index.resources.contains(r) {
                                        reporter.error(format!(
                                            "`{context}` references unindexed resource `{r}`"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                check_ir_stmt_semantic_refs(context, body, script, options, reporter);
            }
        }
    }
}
