use super::*;

pub(super) fn validate_authoring_ir_in(
    draft: &mut Draft<'_>,
    mod_root: &Path,
    ir: &AuthoringIr,
    tag: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    allow_new_tag: bool,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> EngineResult<SystemPlan> {
    if options.strict_code_index && game_index.is_none() {
        errors.push("strict AuthoringIr validation requires --game-root".to_string());
        return Ok(SystemPlan::default());
    }
    let local_sprites = scan_sprites_in(draft, mod_root)?
        .into_iter()
        .map(|s| s.name)
        .collect::<BTreeSet<_>>();

    let mut plan = SystemPlan::from_project(ir, draft, mod_root, game_index)?;
    plan.local_sprites = local_sprites;
    validate_ir_content(
        mod_root,
        ir,
        tag,
        game_index,
        options,
        allow_new_tag,
        &mut plan,
        errors,
        warnings,
        draft.cancel(),
    )?;
    Ok(plan)
}

pub(super) fn validate_ir_schema(ir: &AuthoringIr, errors: &mut Vec<String>) {
    if ir.schema != AUTHORING_IR_SCHEMA {
        errors.push(format!(
            "unsupported AuthoringIr schema `{}`; expected `{AUTHORING_IR_SCHEMA}`",
            ir.schema
        ));
    }
}

/// Validate the request against the effective index, without scanning a mod directory.
pub fn validate_authoring_ir_in_memory(
    ir: &AuthoringIr,
    index: &GameIndex,
    options: ValidationOptions,
    allow_new_tag: bool,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    validate_ir_schema(ir, &mut errors);
    let tag = sanitize_identifier_part(&ir.tag, "TAG").to_ascii_uppercase();
    validate_ir_content(
        Path::new("."),
        ir,
        &tag,
        Some(index),
        options,
        allow_new_tag,
        &mut SystemPlan::default(),
        &mut errors,
        &mut warnings,
        cancel,
    )?;
    let mut report = Reporter::default();
    for msg in errors {
        report.error(msg)
    }
    for msg in warnings {
        report.warn(msg)
    }
    Ok(report)
}

fn validate_ir_content(
    mod_root: &Path,
    ir: &AuthoringIr,
    tag: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    allow_new_tag: bool,
    plan: &mut SystemPlan,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    plan.compile(ir, game_index, options, errors, cancel)?;
    // Local references also need checking before an offline, non-strict preview.
    let fallback;
    let index = match game_index {
        Some(index) => index,
        None => {
            fallback = GameIndex::default();
            &fallback
        }
    };
    let local_sprites = &plan.local_sprites;
    let script = ScriptContext { index, plan };
    if !allow_new_tag
        && !index.country_tags.is_empty()
        && !index.country_tags.contains(tag)
        && !is_dynamic_tag_ref(tag)
    {
        errors.push(format!(
                "country tag `{tag}` is not in GameIndex; pass --allow-new-tag only if explicitly creating a new country"
            ));
    }

    let mut reporter = Reporter::default();
    let virtual_path = mod_root.join("author_ir.json");

    if let Some(tree) = &ir.focus_tree {
        for focus in &tree.focuses {
            cancel.check()?;
            if !is_reference_identifier(&focus.id) {
                errors.push(format!(
                    "focus id `{}` is not a valid ASCII identifier",
                    focus.id
                ));
            }
            let icon_known = index.focus_goal_sprites.contains(&focus.icon)
                || index.sprites.contains(&focus.icon)
                || local_sprites.contains(&focus.icon);
            if options.strict_code_index && !icon_known {
                errors.push(format!(
                    "focus `{}` references unindexed icon `{}`{}",
                    focus.id,
                    focus.icon,
                    related_code_symbols_text(index, &focus.icon, Some("sprite"))
                ));
            }
            check_ir_stmts_effect(
                &virtual_path,
                &focus.id,
                &focus.completion_reward,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &focus.id,
                &focus.select_effect,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &focus.id,
                &focus.available,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &focus.id,
                &focus.bypass,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &focus.id,
                &focus.allow_branch,
                &script,
                options,
                &mut reporter,
            );
        }
    }

    for idea in &ir.ideas {
        cancel.check()?;
        let bare_pic = idea
            .picture
            .strip_prefix("GFX_idea_")
            .unwrap_or(&idea.picture);
        let full_sprite = format!("GFX_idea_{bare_pic}");
        let pic_known = index.idea_pictures.contains(bare_pic)
            || index.sprites.contains(&full_sprite)
            || local_sprites.contains(&full_sprite);
        if options.strict_code_index && !pic_known {
            errors.push(format!(
                "idea `{}` references unindexed picture `{}` (expected sprite `{full_sprite}`){}",
                idea.id,
                idea.picture,
                related_code_symbols_text(index, &full_sprite, Some("sprite"))
            ));
        }
        for key in idea.modifier.keys() {
            cancel.check()?;
            check_ir_modifier_key(&idea.id, key, &script, options, errors);
            if let Some(definition) = script.definition(key).filter(|d| d.state_only()) {
                errors.push(format!(
                    "idea `{}`: modifier `{key}` only permits {} and cannot be used in a country idea",
                    idea.id, definition.categories.join(", ")
                ));
            }
        }
        for tm in &idea.targeted_modifier {
            cancel.check()?;
            if !index.country_tags.is_empty() && !index.country_tags.contains(&tm.tag) {
                errors.push(format!(
                    "idea `{}` targeted_modifier references unknown tag `{}`",
                    idea.id, tm.tag
                ));
            }
            for key in tm.modifiers.keys() {
                cancel.check()?;
                check_ir_modifier_key(&idea.id, key, &script, options, errors);
            }
        }
        check_ir_stmts_trigger(
            &virtual_path,
            &idea.id,
            &idea.allowed,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_trigger(
            &virtual_path,
            &idea.id,
            &idea.allowed_civil_war,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_trigger(
            &virtual_path,
            &idea.id,
            &idea.cancel,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_effect(
            &virtual_path,
            &idea.id,
            &idea.on_add,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_effect(
            &virtual_path,
            &idea.id,
            &idea.on_remove,
            &script,
            options,
            &mut reporter,
        );
    }

    for cat in &ir.decisions {
        cancel.check()?;
        check_ir_stmts_trigger(
            &virtual_path,
            &cat.id,
            &cat.allowed,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_trigger(
            &virtual_path,
            &cat.id,
            &cat.visible,
            &script,
            options,
            &mut reporter,
        );
        for dec in &cat.decisions {
            cancel.check()?;
            for key in dec.modifier.keys() {
                cancel.check()?;
                check_ir_modifier_key(&dec.id, key, &script, options, errors);
            }
            check_ir_stmts_trigger(
                &virtual_path,
                &dec.id,
                &dec.allowed,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &dec.id,
                &dec.visible,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &dec.id,
                &dec.available,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &dec.id,
                &dec.complete_effect,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &dec.id,
                &dec.remove_effect,
                &script,
                options,
                &mut reporter,
            );
        }
    }

    for ev in &ir.events {
        cancel.check()?;
        if let Some(pic) = &ev.picture {
            let pic_known = index.event_pictures.contains(pic)
                || index.sprites.contains(pic)
                || local_sprites.contains(pic);
            if options.strict_code_index && !pic_known {
                errors.push(format!(
                    "event `{}` references unindexed picture `{pic}`{}",
                    ev.id,
                    related_code_symbols_text(index, pic, Some("sprite"))
                ));
            }
        }
        check_ir_stmts_trigger(
            &virtual_path,
            &ev.id,
            &ev.trigger,
            &script,
            options,
            &mut reporter,
        );
        check_ir_stmts_effect(
            &virtual_path,
            &ev.id,
            &ev.immediate,
            &script,
            options,
            &mut reporter,
        );
        for opt in &ev.options {
            cancel.check()?;
            check_ir_stmts_trigger(
                &virtual_path,
                &ev.id,
                &opt.trigger,
                &script,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &ev.id,
                &opt.effects,
                &script,
                options,
                &mut reporter,
            );
        }
    }

    for eff in &ir.scripted_effects {
        cancel.check()?;
        check_ir_stmts_effect(
            &virtual_path,
            &eff.id,
            &eff.body,
            &script,
            options,
            &mut reporter,
        );
    }
    for trig in &ir.scripted_triggers {
        cancel.check()?;
        check_ir_stmts_trigger(
            &virtual_path,
            &trig.id,
            &trig.body,
            &script,
            options,
            &mut reporter,
        );
    }

    errors.extend(reporter.errors);
    warnings.extend(reporter.warnings);

    cancel.check()
}
