use crate::*;

pub(crate) fn cmd_localisation_token_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = value(&map, "input")
        .or_else(|| map.positionals.first().map(String::as_str))
        .ok_or_else(|| "missing --input <localisation-file-or-dir>".to_string())?;
    let input = normalize_path(input)?;
    let files = collect_localisation_token_files(&input)?;
    let max_items = parse_usize_option(&map, "max-items", usize::MAX)?;
    let json = localisation_token_report_json(&input, &files, max_items)?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_localisation_token_check(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let source = value(&map, "source")
        .or_else(|| value(&map, "input"))
        .ok_or_else(|| "missing --source <source-localisation-file-or-dir>".to_string())?;
    let translated = value(&map, "translated")
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| "missing --translated <translated-localisation-file-or-dir>".to_string())?;
    let source = normalize_path(source)?;
    let translated = normalize_path(translated)?;
    let max_items = parse_usize_option(&map, "max-items", usize::MAX)?;
    let report = localisation_token_check_json(&source, &translated, max_items)?;
    write_or_print(&report.json, value(&map, "output"))?;
    if map.flags.contains("strict") && !report.ok {
        return Err(EngineError::Analysis(format!(
            "localisation token check failed: {} mismatch(es), {} missing translation(s), {} extra translation key(s)",
            report.mismatch_count, report.missing_translation_count, report.extra_translation_count
        )));
    }
    Ok(())
}

pub(crate) fn cmd_author_placeholder_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = author_placeholder_text_from_args(&map)?;
    let dependency_mods = dependency_mod_roots(&map)?;
    let game_root = normalize_path(
        value(&map, "game-root")
            .ok_or_else(|| "author-placeholder-plan requires --game-root".to_string())?,
    )?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let report = author_placeholder_plan_json(&text, &index);
    write_or_print(&report.json, value(&map, "output"))?;
    if report.ok {
        Ok(())
    } else {
        Err(EngineError::Analysis("author placeholder plan blocked unresolved placeholders; answer questions before final localisation".to_string()))
    }
}

pub(crate) fn author_placeholder_text_from_args(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "copy")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    Err(EngineError::Analysis(
        "author-placeholder-plan requires --text or --input".to_string(),
    ))
}
