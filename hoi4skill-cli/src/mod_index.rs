use crate::*;

pub(crate) fn cmd_build_mod_index(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let max_symbols = parse_usize_option(&map, "max-symbols", 20000)?;
    let index = build_mod_index(&resolved.root)?;
    let json = mod_index_json(&resolved, &index, max_symbols);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_query_symbol(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let query = require_value(&map, "symbol")?;
    let kind_filter = value(&map, "kind");
    let contains = map.flags.contains("contains");
    let max_results = parse_usize_option(&map, "max-results", 50)?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let index = build_mod_index(&resolved.root)?;
    let results = query_mod_symbols(&index.symbols, &query, kind_filter, contains, max_results);
    let json = query_symbol_json(&resolved, &query, kind_filter, contains, &index, &results);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_impact(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let symbol = value(&map, "symbol").map(str::to_string);
    let changed = value(&map, "changed").map(str::to_string);
    if symbol.is_none() && changed.is_none() {
        return Err(EngineError::Analysis(
            "missing --symbol or --changed".to_string(),
        ));
    }
    let max_symbols = parse_usize_option(&map, "max-symbols", 80)?;
    let max_references = parse_usize_option(&map, "max-references", 200)?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let index = build_mod_index(&resolved.root)?;
    let report = build_impact_report(
        &resolved.root,
        &index,
        symbol.as_deref(),
        changed.as_deref(),
        max_symbols,
        max_references,
    )?;
    let json = impact_report_json(&resolved, &report);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_reserve_id(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let kind = require_value(&map, "kind")?;
    let count = parse_usize_option(&map, "count", 1)?;
    if count == 0 {
        return Err(EngineError::Analysis(
            "--count must be at least 1".to_string(),
        ));
    }
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let index = build_mod_index(&resolved.root)?;
    let reservation = reserve_ids(
        &index,
        &kind,
        value(&map, "namespace"),
        value(&map, "prefix"),
        value(&map, "tag"),
        count,
    )?;
    let json = reserve_id_json(&resolved, &reservation);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_check_namespace(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let namespace = value(&map, "namespace").map(normalize_namespace);
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let index = build_mod_index(&resolved.root)?;
    let report = check_event_namespaces(&resolved.root, &index, namespace.as_deref())?;
    let json = namespace_check_json(&resolved, namespace.as_deref(), &report);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_feature_context(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let tag = value(&map, "tag").map(str::to_string);
    let system = value(&map, "system").map(str::to_string);
    if tag.is_none() && system.is_none() {
        return Err(EngineError::Analysis(
            "missing --tag or --system".to_string(),
        ));
    }
    let max_symbols = parse_usize_option(&map, "max-symbols", 120)?;
    let max_references = parse_usize_option(&map, "max-references", 120)?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let index = build_mod_index(&resolved.root)?;
    let context = build_feature_context(
        &resolved.root,
        &index,
        tag.as_deref(),
        system.as_deref(),
        max_symbols,
        max_references,
    )?;
    let markdown = feature_context_markdown(&resolved, &context);
    write_or_print(&markdown, value(&map, "output"))
}
