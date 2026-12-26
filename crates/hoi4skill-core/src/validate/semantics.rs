use super::*;

#[cfg(any(test, feature = "cli-workflows"))]
pub fn check_script_semantics(
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    reporter: &mut Reporter,
) {
    check_script_semantics_with_options(
        path,
        text,
        game_index,
        ValidationOptions::default(),
        reporter,
    )
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn check_script_semantics_with_options(
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    let cleaned = strip_comments(text);
    check_script_semantics_cleaned(
        path,
        text,
        &cleaned,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        ValidationPurpose::Authoring,
        reporter,
    );
}

pub(super) fn check_script_semantics_cleaned(
    path: &Path,
    text: &str,
    cleaned: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    let norm = slash_path(path);
    if !(norm.contains("/common/")
        || norm.contains("/events/")
        || norm.contains("/history/")
        || norm.ends_with(".txt"))
    {
        return;
    }
    let structured =
        super::ast_checks::check_ast(path, &norm, text, game_index, options, purpose, reporter);
    if norm.contains("/common/national_focus/") {
        check_focus_fields(path, cleaned, purpose, reporter, structured);
    }
    if !structured {
        if norm.contains("/events/") {
            check_event_fields(path, cleaned, reporter);
        }
        if !norm.contains("/common/game_rules/") {
            check_effect_contexts_for_purpose(
                path, cleaned, game_index, options, purpose, reporter,
            );
            check_trigger_contexts_in(path, cleaned, game_index, options, reporter);
        }
        check_scripted_helper_contexts_in(path, &norm, cleaned, game_index, options, reporter);
    }
    check_dynamic_modifier_definition_contexts_in(
        path, &norm, cleaned, game_index, options, reporter,
    );
    check_suspicious_assignments(path, cleaned, None, reporter);
}

pub(super) fn check_scripted_helper_contexts_in(
    path: &Path,
    norm_path: &str,
    text: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if norm_path.contains("/common/scripted_effects/") {
        for (name, block) in direct_child_blocks(text) {
            check_unknown_effect_keys_in(
                path,
                &format!("scripted_effect `{name}`"),
                &block,
                game_index,
                options,
                reporter,
            );
        }
    }
    if norm_path.contains("/common/scripted_triggers/") {
        for (name, block) in direct_child_blocks(text) {
            check_unknown_trigger_keys_in(
                path,
                &format!("scripted_trigger `{name}`"),
                &block,
                game_index,
                options,
                reporter,
            );
        }
    }
}

pub(super) fn check_dynamic_modifier_definition_contexts_in(
    path: &Path,
    norm_path: &str,
    text: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if !norm_path.contains("/common/dynamic_modifiers/") {
        return;
    }
    let Some(index) = game_index else {
        return;
    };
    for (name, block) in direct_child_blocks(text) {
        if name == "dynamic_modifiers" {
            for (nested_name, nested_block) in direct_child_blocks(&block) {
                check_dynamic_modifier_definition_block_in(
                    path,
                    &nested_name,
                    &nested_block,
                    index,
                    options,
                    reporter,
                );
            }
        } else {
            check_dynamic_modifier_definition_block_in(
                path, &name, &block, index, options, reporter,
            );
        }
    }
}

pub(super) fn check_dynamic_modifier_definition_block_in(
    path: &Path,
    name: &str,
    block: &str,
    index: &ValidationIndex<'_>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    for key in direct_assignment_keys(block) {
        if is_dynamic_modifier_definition_meta_key(&key) {
            continue;
        }
        if index.modifiers.is_empty() {
            if options.strict_code_index && is_modifier_ref_candidate(&key) {
                reporter.emit("error", "reference", Site::symbol(path, &key).explain("modifier_index_empty", "修正索引为空，无法核对修正项"), format!(
                    "{}: dynamic_modifier `{name}` uses modifier-like key `{key}`, but strict code index has no indexed modifiers; rebuild the index from `documentation/modifiers_documentation.md` or load the required game/dependency code before final output",
                    path.display()
                ));
            }
        } else if is_modifier_ref_candidate(&key)
            && !index.modifiers.contains(&key)
            && !index.modifiers.contains(&key.to_ascii_lowercase())
            && !index.observed_modifiers.contains(&key)
            && !index.observed_modifiers.contains(&key.to_ascii_lowercase())
        {
            let related = index.related(&key, Some("modifier"));
            reporter.emit("error", "reference", Site::symbol(path, &key).explain("definition_reference_missing", "动态修正使用了未收录的修正项"), format!(
                "{}: dynamic_modifier `{name}` uses unknown modifier `{key}`; use a real modifier from `documentation/modifiers_documentation.md` or verified local code{}",
                path.display(),
                related
            ));
        }
    }
    for trigger_name in ["enable", "remove_trigger"] {
        for trigger_block in blocks_named(block, trigger_name) {
            check_unknown_trigger_keys_in_block_in(
                path,
                &format!("dynamic_modifier `{name}` {trigger_name}"),
                &trigger_block,
                index,
                options,
                reporter,
            );
        }
    }
}

pub fn check_unresolved_generation_markers(
    path: &Path,
    text: &str,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if !options.strict_code_index {
        return;
    }
    for row in source_lines(text) {
        check_marker(path, row, reporter);
    }
}
pub(super) fn check_marker(path: &Path, row: SourceLine, reporter: &mut Reporter) {
    let line = row.text;
    let marker = unresolved_generation_marker(line);
    if let Some(marker) = marker {
        let evidence = line
            .find(marker)
            .map(|i| &line[i..i + marker.len()])
            .unwrap_or_else(|| line.trim());
        reporter.emit("error", "general", Site::symbol(path, marker).at(row.span(evidence)).explain("generation_marker_unresolved", "生成标记尚未替换为游戏脚本"), format!(
                "{}:{}: unresolved generated code marker `{marker}`; AI intent must be mapped to verified CLI output before final acceptance",
                path.display(),
                row.number
            ));
    }
}

pub fn check_unresolved_generation_markers_for_purpose(
    path: &Path,
    text: &str,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    if purpose.is_project_check() {
        return;
    }
    check_unresolved_generation_markers(path, text, options, reporter);
}

pub fn unresolved_generation_marker(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();
    if line.contains("Needs Codex mapping before final code") {
        Some("Needs Codex mapping before final code")
    } else if line.contains("TODO raw HOI4 block") {
        Some("TODO raw HOI4 block")
    } else if line.contains("TODO unmapped line") {
        Some("TODO unmapped line")
    } else if line.contains("TODO: add effects from card text") {
        Some("TODO: add effects from card text")
    } else if line.contains("TODO: add idea modifiers from card effects") {
        Some("TODO: add idea modifiers from card effects")
    } else if line.contains("TODO: add scripted effect body") {
        Some("TODO: add scripted effect body")
    } else if line.contains("TODO: add scripted trigger body") {
        Some("TODO: add scripted trigger body")
    } else if line.contains("TODO: add state effects") {
        Some("TODO: add state effects")
    } else if line.contains("TODO: add option effects") {
        Some("TODO: add option effects")
    } else if trimmed.starts_with("# TODO:") || trimmed.starts_with("# TODO ") {
        Some("TODO generated code marker")
    } else if line.contains("<idea id for") {
        Some("<idea id for ...>")
    } else if line.contains("<event id for") {
        Some("<event id for ...>")
    } else if line.contains("<focus id for") {
        Some("<focus id for ...>")
    } else if line.contains("<number>") {
        Some("<number>")
    } else {
        None
    }
}

#[cfg(feature = "cli-workflows")]
pub fn check_scripted_helper_contexts(
    path: &Path,
    norm_path: &str,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_scripted_helper_contexts_in(
        path,
        norm_path,
        text,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn check_dynamic_modifier_definition_contexts(
    path: &Path,
    norm_path: &str,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_dynamic_modifier_definition_contexts_in(
        path,
        norm_path,
        text,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
}

#[cfg(feature = "cli-workflows")]
pub fn check_dynamic_modifier_definition_block(
    path: &Path,
    name: &str,
    block: &str,
    index: &GameIndex,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_dynamic_modifier_definition_block_in(
        path,
        name,
        block,
        &ValidationIndex::single(index),
        options,
        reporter,
    )
}
