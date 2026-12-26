use super::*;

pub fn validation_repair_context_json(
    root: &Path,
    game_root: &Path,
    dependency_mods: &[PathBuf],
    report: &ValidationReport,
    index: &GameIndex,
    libraries: &[PathBuf],
    retrieval_error: Option<&str>,
    max_items: usize,
    max_examples: usize,
) -> String {
    let items = report
        .effective_reporter
        .errors
        .iter()
        .take(max_items)
        .enumerate()
        .map(|(idx, message)| {
            validation_repair_item_json_with_context(
                idx + 1,
                message,
                index,
                Some(root),
                Some(game_root),
                dependency_mods,
                libraries,
                max_examples,
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let dependency_strings = dependency_mods
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let dependency_args = validation_repair_dependency_args(dependency_mods);
    let changed_args = validation_repair_changed_args(&report.changed_files);
    let next_commands = vec![
        format!(
            "hoi4skill validate {} --game-root {}{} --strict-code-index{} --output .hoi4skill/validation.json",
            validation_command_path_arg(root),
            validation_command_path_arg(game_root),
            dependency_args,
            changed_args
        ),
        format!(
            "hoi4skill validate-repair-context {} --game-root {}{}{} --output .hoi4skill/ai_repair_context.json",
            validation_command_path_arg(root),
            validation_command_path_arg(game_root),
            dependency_args,
            changed_args
        ),
    ];
    let ai_rules = vec![
        "Treat every repair item as blocking until strict validation passes.".to_string(),
        "Use only indexed candidates, explicit user-provided symbols, or CLI-generated patch plans.".to_string(),
        "If candidates are empty or ambiguous, ask the user or run check-code-symbol/query-clausewitz-library before writing code.".to_string(),
        "Do not delete player-visible user text to hide text-alignment failures.".to_string(),
        "Do not replace dynamic modifiers with national spirits unless the user explicitly changes the design.".to_string(),
    ];
    let retrieval_status = if retrieval_error.is_some() {
        "unavailable"
    } else if libraries.is_empty() {
        "disabled"
    } else {
        "ok"
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.validation_repair_context.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"dependency_mods\": {},\n  \"changed_files\": {},\n  \"strict_code_index\": true,\n  \"code_example_retrieval\": {{\"status\": {}, \"library_count\": {}, \"error\": {}}},\n  \"effective_errors\": {},\n  \"effective_warnings\": {},\n  \"included_repair_items\": {},\n  \"repair_items\": [\n{}\n  ],\n  \"ai_rules\": {},\n  \"next_commands\": {},\n  \"anti_hallucination_rule\": {}\n}}\n",
        json_bool(report.effective_reporter.errors.is_empty()),
        if report.effective_reporter.errors.is_empty() {
            json_str("ok")
        } else {
            json_str("needs_repair")
        },
        json_str(&root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&dependency_strings),
        json_array(&report.changed_files),
        json_str(retrieval_status),
        libraries.len(),
        json_optional_str(retrieval_error),
        report.effective_reporter.errors.len(),
        report.effective_reporter.warnings.len(),
        report.effective_reporter.errors.len().min(max_items),
        items,
        json_array(&ai_rules),
        json_array(&next_commands),
        json_str("If a symbol, syntax, scope, picture, idea, or modifier is absent from this context and strict code index, fail or ask instead of inventing Clausewitz code.")
    )
}

pub fn validation_repair_context_markdown(
    root: &Path,
    game_root: &Path,
    dependency_mods: &[PathBuf],
    report: &ValidationReport,
    index: &GameIndex,
    libraries: &[PathBuf],
    retrieval_error: Option<&str>,
    max_items: usize,
    max_examples: usize,
) -> String {
    let mut out = String::new();
    out.push_str("# Validation Repair Context\n\n");
    out.push_str("- schema: `hoi4skill.validation_repair_context.v1`\n");
    out.push_str(&format!(
        "- status: `{}`\n",
        if report.effective_reporter.errors.is_empty() {
            "ok"
        } else {
            "needs_repair"
        }
    ));
    out.push_str(&format!("- mod_root: `{}`\n", root.display()));
    out.push_str(&format!("- game_root: `{}`\n", game_root.display()));
    if !dependency_mods.is_empty() {
        out.push_str("- dependency_mods:\n");
        for dependency in dependency_mods {
            out.push_str(&format!("  - `{}`\n", dependency.display()));
        }
    }
    if !report.changed_files.is_empty() {
        out.push_str("- changed_files:\n");
        for changed in &report.changed_files {
            out.push_str(&format!("  - `{}`\n", changed));
        }
    }
    out.push_str(&format!(
        "- effective_errors: `{}`\n",
        report.effective_reporter.errors.len()
    ));
    out.push_str(&format!(
        "- effective_warnings: `{}`\n",
        report.effective_reporter.warnings.len()
    ));
    let retrieval_status = if retrieval_error.is_some() {
        "unavailable"
    } else if libraries.is_empty() {
        "disabled"
    } else {
        "ok"
    };
    out.push_str(&format!(
        "- code_example_retrieval: `{}` (libraries: `{}`)\n",
        retrieval_status,
        libraries.len()
    ));
    if let Some(error) = retrieval_error {
        out.push_str(&format!(
            "- retrieval_error: `{}`\n",
            error.replace('`', "'")
        ));
    }
    out.push_str("\n## AI Rules\n\n");
    out.push_str("- Treat every repair item as blocking until strict validation passes.\n");
    out.push_str("- Use only indexed candidates, explicitly authorized dependency/user-mod examples, explicit user-provided symbols, or CLI-generated patch plans.\n");
    out.push_str("- If candidates are empty or ambiguous, ask the user or run `check-code-symbol` / `code-catalog` before writing code.\n");
    out.push_str("- Do not delete player-visible user text to hide text-alignment failures.\n");
    out.push_str("- Do not replace dynamic modifiers with national spirits unless the user explicitly changes the design.\n");
    out.push_str("\n## Repair Items\n\n");
    if report.effective_reporter.errors.is_empty() {
        out.push_str("- No blocking repair items.\n");
    } else {
        for (idx, message) in report
            .effective_reporter
            .errors
            .iter()
            .take(max_items)
            .enumerate()
        {
            out.push_str(&validation_repair_item_markdown(
                idx + 1,
                message,
                index,
                Some(root),
                Some(game_root),
                dependency_mods,
                libraries,
                max_examples,
            ));
            out.push('\n');
        }
    }
    out.push_str("\n## Required Next Commands\n\n");
    let dependency_args = validation_repair_dependency_args(dependency_mods);
    out.push_str(&format!(
        "- `hoi4skill validate {} --game-root {}{} --strict-code-index{} --output .hoi4skill/validation.json`\n",
        validation_command_path_arg(root),
        validation_command_path_arg(game_root),
        dependency_args,
        validation_repair_changed_args(&report.changed_files)
    ));
    out.push_str(&format!(
        "- `hoi4skill validate-repair-context {} --game-root {}{}{} --output .hoi4skill/ai_repair_context.json --markdown-output .hoi4skill/ai_repair_context.md`\n",
        validation_command_path_arg(root),
        validation_command_path_arg(game_root),
        dependency_args,
        validation_repair_changed_args(&report.changed_files)
    ));
    out.push_str("\n## Anti Hallucination Rule\n\n");
    out.push_str("If a symbol, syntax, scope, picture, idea, or modifier is absent from this context and strict code index, fail or ask instead of inventing Clausewitz code.\n");
    out
}

fn validation_repair_item_markdown(
    priority: usize,
    message: &str,
    index: &GameIndex,
    mod_root: Option<&Path>,
    game_root: Option<&Path>,
    dependency_mods: &[PathBuf],
    libraries: &[PathBuf],
    max_examples: usize,
) -> String {
    let file = validation_repair_file(message);
    let (kind, symbol) = validation_repair_kind_symbol(message);
    let query = symbol.as_deref().unwrap_or(message);
    let candidates = related_code_symbol_matches(index, query, kind.as_deref(), 8);
    let repair_queries = validation_repair_queries(message, symbol.as_deref(), &candidates);
    let examples = validation_repair_code_examples(libraries, &repair_queries, max_examples);
    let commands = validation_repair_commands(
        kind.as_deref(),
        symbol.as_deref(),
        mod_root,
        game_root,
        dependency_mods,
    );
    let do_not_fix_by = validation_repair_do_not_fix_by(message, kind.as_deref());
    let questions = validation_repair_questions(message, symbol.as_deref());
    let mut out = String::new();
    out.push_str(&format!(
        "### {}. {}\n\n",
        priority,
        validation_repair_category(message, kind.as_deref())
    ));
    out.push_str("- blocking: `true`\n");
    if let Some(file) = file {
        out.push_str(&format!("- file: `{}`\n", file.replace('`', "'")));
    }
    if let Some(kind) = kind.as_deref() {
        out.push_str(&format!("- kind: `{kind}`\n"));
    }
    if let Some(symbol) = symbol.as_deref() {
        out.push_str(&format!("- symbol: `{}`\n", symbol.replace('`', "'")));
    }
    out.push_str(&format!("- message: `{}`\n", message.replace('`', "'")));
    out.push_str(&format!(
        "- required_action: `{}`\n",
        validation_repair_required_action(message).replace('`', "'")
    ));
    out.push_str("\nRelated indexed code:\n");
    if candidates.is_empty() {
        out.push_str("- none; ask the user or run `check-code-symbol` instead of guessing.\n");
    } else {
        for candidate in candidates.iter().take(8) {
            out.push_str(&format!(
                "- `{}` / `{}`: `{}`\n",
                candidate.category, candidate.kind, candidate.symbol
            ));
        }
    }
    out.push_str("\nRepair queries:\n");
    for query in repair_queries.iter().take(8) {
        out.push_str(&format!("- `{}`\n", query.replace('`', "'")));
    }
    if !examples.is_empty() {
        out.push_str("\nRetrieved local examples:\n");
        for example in examples.iter().take(max_examples) {
            out.push_str(&format!(
                "- `{}` `{}` from `{}`\n",
                example.system,
                example.symbol,
                example.source.replace('`', "'")
            ));
            out.push_str(&markdown_fence(
                "hoi4",
                &truncate_chars(&example.code, 4_000),
            ));
        }
    }
    if !questions.is_empty() {
        out.push_str("\nQuestions if evidence is missing:\n");
        for question in questions {
            out.push_str(&format!("- {question}\n"));
        }
    }
    out.push_str("\nDo not fix by:\n");
    for rule in do_not_fix_by {
        out.push_str(&format!("- {rule}\n"));
    }
    out.push_str("\nSuggested commands:\n");
    for command in commands {
        out.push_str(&format!("- `{command}`\n"));
    }
    out
}

pub(super) fn validation_repair_dependency_args(dependency_mods: &[PathBuf]) -> String {
    let mut out = String::new();
    for dependency in dependency_mods {
        out.push_str(" --mod-path ");
        out.push_str(&validation_command_path_arg(dependency));
    }
    out
}

fn validation_repair_changed_args(changed_files: &[String]) -> String {
    if changed_files.is_empty() {
        return String::new();
    }
    let mut out = String::from(" --changed-only");
    for changed in changed_files {
        out.push_str(" --changed ");
        out.push_str(&validation_command_path_arg(Path::new(changed)));
    }
    out
}

pub(super) fn validation_command_path_arg(path: &Path) -> String {
    format!("\"{}\"", path.display().to_string().replace('"', "\\\""))
}

pub fn validation_repair_item_json(priority: usize, message: &str, index: &GameIndex) -> String {
    validation_repair_item_json_with_context(priority, message, index, None, None, &[], &[], 0)
}

fn validation_repair_item_json_with_context(
    priority: usize,
    message: &str,
    index: &GameIndex,
    mod_root: Option<&Path>,
    game_root: Option<&Path>,
    dependency_mods: &[PathBuf],
    libraries: &[PathBuf],
    max_examples: usize,
) -> String {
    let file = validation_repair_file(message);
    let (kind, symbol) = validation_repair_kind_symbol(message);
    let query = symbol.as_deref().unwrap_or(message);
    let candidates = related_code_symbol_matches(index, query, kind.as_deref(), 8);
    let repair_queries = validation_repair_queries(message, symbol.as_deref(), &candidates);
    let examples = validation_repair_code_examples(libraries, &repair_queries, max_examples);
    let commands = validation_repair_commands(
        kind.as_deref(),
        symbol.as_deref(),
        mod_root,
        game_root,
        dependency_mods,
    );
    let do_not_fix_by = validation_repair_do_not_fix_by(message, kind.as_deref());
    let questions = validation_repair_questions(message, symbol.as_deref());
    format!(
        "    {{\n      \"priority\": {},\n      \"blocking\": true,\n      \"category\": {},\n      \"file\": {},\n      \"kind\": {},\n      \"symbol\": {},\n      \"message\": {},\n      \"related_indexed_code\": {},\n      \"repair_queries\": {},\n      \"retrieved_code_examples\": {},\n      \"required_action\": {},\n      \"questions\": {},\n      \"do_not_fix_by\": {},\n      \"suggested_commands\": {}\n    }}",
        priority,
        json_str(&validation_repair_category(message, kind.as_deref())),
        file.map(|value| json_str(&value)).unwrap_or_else(|| "null".to_string()),
        kind.map(|value| json_str(&value)).unwrap_or_else(|| "null".to_string()),
        symbol.map(|value| json_str(&value)).unwrap_or_else(|| "null".to_string()),
        json_str(message),
        validation_code_matches_json(&candidates),
        json_array(&repair_queries),
        validation_clausewitz_examples_json(&examples),
        json_str(&validation_repair_required_action(message)),
        json_array(&questions),
        json_array(&do_not_fix_by),
        json_array(&commands)
    )
}
