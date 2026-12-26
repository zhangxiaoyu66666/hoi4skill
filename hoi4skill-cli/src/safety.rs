use crate::*;

pub(crate) fn cmd_symbol_registration_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let kind = require_value(&map, "kind")?;
    let symbols = requested_symbols(&map)?;
    let index = safety_game_index(&map)?;
    let catalog = symbol_catalog(&index, &kind)?;
    let rows = symbols
        .iter()
        .map(|symbol| symbol_audit_row(symbol, &kind, catalog))
        .collect::<Vec<_>>();
    let missing_count = rows.iter().filter(|row| !row.ok).count();
    let json = render_symbol_registration_audit_json(&kind, &rows, missing_count);
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && missing_count > 0 {
        return Err(format!(
            "{missing_count} unregistered {kind} symbol(s); fix typos or register the symbols before writing HOI4 code"
        ));
    }
    Ok(())
}

pub(crate) fn cmd_condition_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let conditions = repeated_values(&map, "condition")
        .into_iter()
        .map(str::to_string)
        .chain(value(&map, "trigger").map(str::to_string))
        .collect::<Vec<_>>();
    if conditions.is_empty() {
        return Err("missing --condition or --trigger".to_string());
    }
    let index = safety_game_index(&map)?;
    let rows = conditions
        .iter()
        .map(|condition| symbol_audit_row(condition, "trigger", &index.triggers))
        .collect::<Vec<_>>();
    let missing_count = rows.iter().filter(|row| !row.ok).count();
    let json = render_condition_plan_json(&rows, missing_count, value(&map, "context"));
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && missing_count > 0 {
        return Err("one or more preconditions are not registered HOI4 triggers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_modifier_scope_catalog(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let index = safety_game_index(&map)?;
    let max_items = parse_usize_option(&map, "max-items", 400)?;
    let rows = index
        .modifiers
        .iter()
        .take(max_items)
        .map(|modifier| {
            let scope = classify_modifier_scope(modifier);
            format!(
                "{{\"modifier\": {}, \"scope_class\": {}, \"shared\": {}, \"rule\": {}}}",
                json_str(modifier),
                json_str(scope),
                json_bool(scope == "shared"),
                json_str(scope_rule(scope))
            )
        })
        .collect::<Vec<_>>();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"modifier_count\": {},\n  \"reported_count\": {},\n  \"rules\": {},\n  \"modifiers\": [{}]\n}}\n",
        json_str("hoi4skill.modifier_scope_catalog.v1"),
        json_str("scope_catalog_ready"),
        index.modifiers.len(),
        rows.len(),
        json_array(&scope_catalog_rules()),
        rows.join(", ")
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_scope_compat_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let modifier = require_value(&map, "modifier")?;
    let container = require_value(&map, "container")?;
    let index = safety_game_index(&map)?;
    let mut blockers = Vec::new();
    if !index.modifiers.contains(&modifier) {
        blockers.push(format!(
            "modifier `{modifier}` is not registered in the code index"
        ));
    }
    let scope_class = classify_modifier_scope(&modifier);
    if !modifier_scope_compatible(
        scope_class,
        &container,
        map.flags.contains("allow-ambiguous"),
    ) {
        blockers.push(format!(
            "modifier `{modifier}` is classified as `{scope_class}` and is not safe in `{container}`"
        ));
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"modifier\": {},\n  \"container\": {},\n  \"scope_class\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.scope_compat_audit.v1"),
        json_bool(ok),
        json_str(if ok { "scope_compatible" } else { "blocked" }),
        json_str(&modifier),
        json_str(&container),
        json_str(scope_class),
        json_array(&blockers),
        json_str(scope_rule(scope_class))
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_iterator_effect_plan(args: &[String]) -> Result<(), String> {
    render_iterator_gate(args, "hoi4skill.iterator_effect_plan.v1")
}

pub(crate) fn cmd_iterator_scope_audit(args: &[String]) -> Result<(), String> {
    render_iterator_gate(args, "hoi4skill.iterator_scope_audit.v1")
}

pub(crate) fn cmd_weak_ai_regression_suite(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let mut blockers = Vec::new();
    if game_root.as_ref().is_none_or(|root| !root.exists()) {
        blockers.push("weak-ai-regression-suite requires existing --game-root".to_string());
    }
    if mod_root.as_ref().is_none_or(|root| !root.exists()) {
        blockers.push("weak-ai-regression-suite requires existing --mod-root".to_string());
    }
    let cases = weak_ai_regression_cases();
    let ok = blockers.is_empty();
    let report = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"game_root\": {},\n  \"mod_root\": {},\n  \"case_count\": {},\n  \"cases\": [\n{}\n  ],\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.weak_ai_regression_suite.v1"),
        json_bool(ok),
        json_str(if ok { "weak_ai_regression_suite_ready" } else { "blocked" }),
        json_optional_str(game_root.as_ref().map(|root| root.display().to_string()).as_deref()),
        json_optional_str(mod_root.as_ref().map(|root| root.display().to_string()).as_deref()),
        cases.len(),
        cases
            .iter()
            .map(weak_ai_regression_case_json)
            .collect::<Vec<_>>()
            .join(",\n"),
        json_array(&blockers),
        json_array(&[
            "hoi4skill large-mod-ai-output-insurance --mod-root <mod> --game-root <hoi4> --text <bad_ai_output> --output .hoi4skill/ai_output_insurance.json".to_string(),
            "hoi4skill validate-repair-context <mod> --game-root <hoi4> --output .hoi4skill/ai_repair_context.json".to_string(),
            "hoi4skill runtime-evidence-gate --mod-root <mod> --game-root <hoi4> --transaction .hoi4skill/mod_transaction.json --require-passed".to_string(),
            "hoi4skill large-mod-release-gate --mod-root <mod> --require-passed --output .hoi4skill/release_gate.json".to_string(),
        ]),
        json_str("Every case is expected to fail before writing; semantic repair must search local indexed code and never invent Clausewitz syntax.")
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_semantic_repair_search(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let query = value(&map, "query")
        .or_else(|| value(&map, "text"))
        .or_else(|| value(&map, "symbol"))
        .map(str::to_string)
        .or_else(|| map.positionals.first().cloned())
        .ok_or_else(|| {
            "semantic-repair-search requires --query, --text, --symbol, or a positional query"
                .to_string()
        })?;
    let index = safety_game_index(&map)?;
    let explicit_kind = value(&map, "kind").map(str::to_string);
    let error_type = semantic_repair_error_type(&query, explicit_kind.as_deref());
    let kind =
        explicit_kind.or_else(|| semantic_repair_kind_for_error(&error_type).map(str::to_string));
    let symbol = value(&map, "symbol")
        .map(str::to_string)
        .or_else(|| semantic_repair_symbol(&query, kind.as_deref()));
    let max_candidates = parse_usize_option(&map, "max-candidates", 8)?;
    let candidates = if let (Some(kind), Some(symbol)) = (kind.as_deref(), symbol.as_deref()) {
        semantic_repair_candidates(&index, kind, symbol, max_candidates)?
    } else {
        Vec::new()
    };
    let blockers = semantic_repair_blockers(kind.as_deref(), symbol.as_deref(), &candidates);
    let ok = blockers.is_empty();
    let report = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"query\": {},\n  \"error_type\": {},\n  \"kind\": {},\n  \"symbol\": {},\n  \"local_index_only\": true,\n  \"stores_source_code\": false,\n  \"candidate_count\": {},\n  \"candidates\": [{}],\n  \"blockers\": {},\n  \"repair_rules\": {},\n  \"next_commands\": {}\n}}\n",
        json_str("hoi4skill.semantic_repair_search.v1"),
        json_bool(ok),
        json_str(if ok {
            "semantic_repair_candidates_ready"
        } else {
            "semantic_repair_blocked"
        }),
        json_str(&query),
        json_str(&error_type),
        kind.as_ref()
            .map(|value| json_str(value))
            .unwrap_or_else(|| "null".to_string()),
        symbol
            .as_ref()
            .map(|value| json_str(value))
            .unwrap_or_else(|| "null".to_string()),
        candidates.len(),
        candidates.join(", "),
        json_array(&blockers),
        json_array(&[
            "repair candidates come only from the local game/dependency/target code index".to_string(),
            "if candidates are empty or ambiguous, ask the user or extend the index before writing".to_string(),
            "AI must choose from candidates or structured CLI plans; it must not invent Clausewitz syntax".to_string(),
        ]),
        json_array(&semantic_repair_next_commands(kind.as_deref(), symbol.as_deref()))
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn render_iterator_gate(args: &[String], schema: &str) -> Result<(), String> {
    let map = parse_args(args);
    let iterator = require_value(&map, "iterator")?;
    let condition = require_value(&map, "condition")?;
    let effect = require_value(&map, "effect")?;
    let index = safety_game_index(&map)?;
    let mut blockers = Vec::new();
    if !known_iterator(&iterator) {
        blockers.push(format!(
            "iterator `{iterator}` is not in the P2 iterator whitelist"
        ));
    }
    if !index.triggers.contains(&condition) {
        blockers.push(format!(
            "condition `{condition}` is not a registered trigger"
        ));
    }
    if !index.effects.contains(&effect) {
        blockers.push(format!("effect `{effect}` is not a registered effect"));
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"iterator\": {},\n  \"condition\": {},\n  \"effect\": {},\n  \"scope_stack\": {},\n  \"clausewitz_shape\": {},\n  \"blockers\": {},\n  \"rules\": {}\n}}\n",
        json_str(schema),
        json_bool(ok),
        json_str(if ok { "iterator_plan_ready" } else { "blocked" }),
        json_str(&iterator),
        json_str(&condition),
        json_str(&effect),
        json_array(&["ROOT keeps caller scope".to_string(), "PREV points at the iterated object inside nested ROOT blocks".to_string()]),
        json_str(&format!("{iterator} = {{ limit = {{ {condition} = yes }} ROOT = {{ {effect} = {{ target = PREV }} }} }}")),
        json_array(&blockers),
        json_array(&[
            "use iterator + limit for conditional batch effects; do not replace with a fixed TAG unless the user explicitly requested that TAG".to_string(),
            "all conditions must be registered triggers and all actions must be registered effects".to_string(),
        ])
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn requested_symbols(map: &ArgMap) -> Result<Vec<String>, String> {
    let mut symbols = repeated_values(map, "symbol")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if symbols.is_empty() {
        if let Some(symbol) = map.positionals.first() {
            symbols.push(symbol.clone());
        }
    }
    if symbols.is_empty() {
        return Err("missing --symbol".to_string());
    }
    Ok(symbols)
}

fn safety_game_index(map: &ArgMap) -> Result<GameIndex, String> {
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    build_game_index_with_mod_paths(&game_root, &mod_paths).map_err(String::from)
}
