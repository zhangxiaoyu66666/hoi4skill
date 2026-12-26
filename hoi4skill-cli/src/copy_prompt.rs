use crate::*;

pub(crate) fn cmd_focus_copy_prompt(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let options = focus_prompt_options(&map)?;
    let mut roots = map
        .positionals
        .iter()
        .map(|root| normalize_path(root))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(root) = value(&map, "mod-root") {
        roots.push(normalize_path(root)?);
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing mod root; pass one or more mod paths".to_string(),
        ));
    }

    let mut entries = Vec::new();
    for root in &roots {
        entries.extend(scan_focus_copy_entries(root)?);
    }
    let markdown = render_focus_copy_prompt(&roots, &entries, &options);
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_idea_copy_prompt(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let options = focus_prompt_options(&map)?;
    let mut roots = map
        .positionals
        .iter()
        .map(|root| normalize_path(root))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(root) = value(&map, "mod-root") {
        roots.push(normalize_path(root)?);
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing mod root; pass one or more mod paths".to_string(),
        ));
    }

    let mut resolved_roots = Vec::new();
    let mut entries = Vec::new();
    let all_categories = map.flags.contains("all-categories");
    for root in &roots {
        let resolved = resolve_mod_root(root)?;
        entries.extend(scan_idea_copy_entries(&resolved.root, all_categories)?);
        resolved_roots.push(resolved.root);
    }
    let markdown = render_idea_copy_prompt(&resolved_roots, &entries, &options, all_categories);
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_event_copy_prompt(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let options = focus_prompt_options(&map)?;
    let language = value(&map, "language").unwrap_or("all");
    validate_copy_prompt_language(language)?;
    let template = value(&map, "template")
        .or_else(|| value(&map, "event-template"))
        .unwrap_or("auto");
    validate_event_copy_prompt_template(template)?;
    let mut roots = map
        .positionals
        .iter()
        .map(|root| normalize_path(root))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(root) = value(&map, "mod-root") {
        roots.push(normalize_path(root)?);
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing mod root; pass one or more mod paths".to_string(),
        ));
    }

    let mut resolved_roots = Vec::new();
    let mut entries = Vec::new();
    for root in &roots {
        let resolved = resolve_mod_root(root)?;
        entries.extend(scan_event_copy_entries_with_language(
            &resolved.root,
            language,
        )?);
        resolved_roots.push(resolved.root);
    }
    let markdown =
        render_event_copy_prompt(&resolved_roots, &entries, &options, language, template);
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_event_style_profile(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let language = value(&map, "language").unwrap_or("all");
    validate_copy_prompt_language(language)?;
    let template = value(&map, "template")
        .or_else(|| value(&map, "event-template"))
        .unwrap_or("auto");
    validate_event_copy_prompt_template(template)?;
    let format = value(&map, "format").unwrap_or("markdown");
    if !matches!(format, "markdown" | "md" | "json") {
        return Err(EngineError::Analysis(format!(
            "unsupported event-style-profile format `{format}`; expected markdown or json"
        )));
    }
    let mut roots = map
        .positionals
        .iter()
        .map(|root| normalize_path(root))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(root) = value(&map, "mod-root") {
        roots.push(normalize_path(root)?);
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing mod root; pass one or more mod paths".to_string(),
        ));
    }

    let mut resolved_roots = Vec::new();
    let mut entries = Vec::new();
    for root in &roots {
        let resolved = resolve_mod_root(root)?;
        entries.extend(scan_event_copy_entries_with_language(
            &resolved.root,
            language,
        )?);
        resolved_roots.push(resolved.root);
    }
    let output = render_event_style_profile(&resolved_roots, &entries, language, template, format);
    write_or_print(&output, value(&map, "output"))
}

pub(crate) fn cmd_work_package_style_context(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let language = value(&map, "language").unwrap_or("all");
    validate_copy_prompt_language(language)?;
    let template = value(&map, "template")
        .or_else(|| value(&map, "event-template"))
        .unwrap_or("auto");
    validate_event_copy_prompt_template(template)?;
    let mut roots = map
        .positionals
        .iter()
        .map(|root| normalize_path(root))
        .collect::<Result<Vec<_>, _>>()?;
    for root in repeated_values(&map, "style-mod") {
        roots.push(normalize_path(root)?);
    }
    for root in repeated_values(&map, "style-root") {
        roots.push(normalize_path(root)?);
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing style mod root; pass one or more paths or --style-mod".to_string(),
        ));
    }

    let mut resolved_roots = Vec::new();
    let mut focus_entries = Vec::new();
    let mut idea_entries = Vec::new();
    let mut event_entries = Vec::new();
    for root in &roots {
        let resolved = resolve_mod_root(root)?;
        focus_entries.extend(scan_focus_copy_entries(&resolved.root)?);
        idea_entries.extend(scan_idea_copy_entries(&resolved.root, false)?);
        event_entries.extend(scan_event_copy_entries_with_language(
            &resolved.root,
            language,
        )?);
        resolved_roots.push(resolved.root);
    }
    let markdown = render_work_package_style_context(
        &resolved_roots,
        &focus_entries,
        &idea_entries,
        &event_entries,
        language,
        template,
    );
    write_or_print(&markdown, value(&map, "output"))
}

fn focus_prompt_options(map: &ArgMap) -> EngineResult<FocusCopyPromptOptions> {
    let style = match value(map, "style").unwrap_or("full") {
        "full" => FocusCopyPromptStyle::Full,
        "compact" => FocusCopyPromptStyle::Compact,
        other => {
            return Err(EngineError::Analysis(format!(
                "unsupported focus-copy-prompt style: {other}"
            )))
        }
    };
    Ok(FocusCopyPromptOptions {
        title_examples: parse_usize_option(map, "title-examples", 16)?,
        sample_keys: parse_usize_option(map, "sample-keys", 8)?,
        style,
    })
}

pub(crate) fn cmd_parse_focus_copy_cards(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = require_value(&map, "input")?;
    let text = try_read_utf8_lossy(&normalize_path(&input)?)?;
    let cards = parse_focus_copy_cards(&text);
    let markdown = render_focus_copy_card_prompts(&cards);
    write_or_print(&markdown, value(&map, "output"))
}
