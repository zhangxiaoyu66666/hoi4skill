use crate::*;

pub(crate) fn cmd_parse_event_cards(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(
        &map,
        mod_root.as_deref(),
        game_root.is_some(),
    )?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during event-card parsing".to_string(),
        ));
    }
    let text = read_text_document(&input)?;
    let cards = parse_cards(&text, &["事件"]);
    let parse_errors = event_card_command_parse_errors(&text, &cards);
    if validation_options_from_args(&map).strict_code_index && !parse_errors.is_empty() {
        return Err(EngineError::Analysis(format!(
            "strict event-card generation blocked malformed event cards:\n{}",
            parse_errors.join("\n")
        )));
    }
    let chain_plan = mod_root
        .as_ref()
        .map(|mod_root| build_event_chain_index_for_mod_with_ids(mod_root, &cards, prefix))
        .transpose()?;
    enforce_strict_event_card_gate_with_chain(
        &map,
        &cards,
        game_index.as_ref(),
        chain_plan.as_ref().map(|(chain_index, _)| chain_index),
        chain_plan
            .as_ref()
            .map(|(_, planned_ids)| planned_ids.as_slice()),
    )?;
    let json = if let Some((chain_index, planned_ids)) = chain_plan.as_ref() {
        parse_event_cards_json_with_chain(&text, tag, prefix, Some(chain_index), Some(planned_ids))
    } else {
        parse_event_cards_json(&text, tag, prefix)
    };
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_apply_event_cards(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods =
        dependency_mod_roots_for_edited_mod(&map, &mod_root, game_root.is_some())?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during event-card generation".to_string(),
        ));
    }
    let text = read_text_document(&input)?;
    let cards = parse_cards(&text, &["事件"]);
    let parse_errors = event_card_command_parse_errors(&text, &cards);
    if !parse_errors.is_empty() {
        return Err(EngineError::Analysis(format!(
            "event-card generation blocked malformed event cards:\n{}",
            parse_errors.join("\n")
        )));
    }
    let (chain_index, planned_ids) =
        build_event_chain_index_for_mod_with_ids(&mod_root, &cards, prefix)?;
    enforce_strict_event_card_gate_with_chain(
        &map,
        &cards,
        game_index.as_ref(),
        Some(&chain_index),
        Some(&planned_ids),
    )?;
    let changed =
        apply_event_cards_to_mod_with_index(&mod_root, &cards, tag, prefix, game_index.as_ref())?;

    println!("Applied event cards: {}", cards.len());
    if changed.is_empty() {
        println!("No file changes were needed.");
    } else {
        println!("Changed:");
        for path in &changed {
            println!("  {}", path.display());
        }
    }
    run_post_apply_checks(&mod_root, &map, game_index.as_ref(), Some(&input))?;
    if let Some(output) = value(&map, "output") {
        let report = apply_writer_report_json(
            "hoi4skill.event_cards_apply.v1",
            &input,
            &mod_root,
            tag,
            prefix,
            "event_count",
            cards.len(),
            &changed,
        );
        write_or_print(&report, Some(output))?;
    }
    Ok(())
}

pub(crate) fn cmd_event_trigger_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let text = read_text_document(&input)?;
    let cards = parse_cards(&text, &["事件"]);
    let parse_errors = event_card_command_parse_errors(&text, &cards);
    if !parse_errors.is_empty() {
        return Err(EngineError::Analysis(format!(
            "event trigger report blocked malformed event cards:\n{}",
            parse_errors.join("\n")
        )));
    }
    let planned_ids = if let Some(mod_root) = mod_root.as_ref() {
        build_event_chain_index_for_mod_with_ids(mod_root, &cards, prefix)?.1
    } else {
        plan_event_card_ids(
            &cards,
            prefix,
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        )?
    };
    write_or_print(
        &event_trigger_report_json(&cards, &planned_ids, tag, prefix),
        value(&map, "output"),
    )
}

pub(crate) fn enforce_strict_event_card_gate_with_chain(
    map: &ArgMap,
    cards: &[Card],
    game_index: Option<&GameIndex>,
    chain_index: Option<&EventChainIndex>,
    planned_ids: Option<&[PlannedEventId]>,
) -> EngineResult<()> {
    let options = validation_options_from_args(map);
    enforce_strict_event_card_gate_with_options_and_chain(
        options,
        cards,
        game_index,
        chain_index,
        planned_ids,
    )
}

#[cfg(test)]
pub(crate) fn apply_event_cards_to_mod(
    mod_root: &Path,
    cards: &[Card],
    tag: &str,
    prefix: &str,
) -> EngineResult<Vec<PathBuf>> {
    apply_event_cards_to_mod_with_index(mod_root, cards, tag, prefix, None)
}
