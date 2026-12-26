use crate::*;

pub(crate) fn cmd_parse_feature_cards(args: &[String]) -> Result<(), String> {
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
        return Err("--mod-path requires --game-root during feature-card parsing".to_string());
    }
    let text = read_utf8_lossy(&input)?;
    let cards = parse_cards(&text, FEATURE_CARD_HEADERS);
    enforce_strict_feature_card_gate(&map, &cards, tag, prefix, game_index.as_ref())?;
    let json = build_feature_cards_report(cards, tag, prefix, &NeverCancel)
        .map_err(|e| e.to_string())?
        .to_json();
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_apply_feature_cards(args: &[String]) -> Result<(), String> {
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
        return Err("--mod-path requires --game-root during feature-card generation".to_string());
    }
    let text = read_utf8_lossy(&input)?;
    let cards = parse_cards(&text, FEATURE_CARD_HEADERS);
    enforce_strict_feature_card_gate(&map, &cards, tag, prefix, game_index.as_ref())?;
    let changed =
        apply_feature_cards_to_mod_with_index(&mod_root, &cards, tag, prefix, game_index.as_ref())?;

    println!("Applied feature cards: {}", cards.len());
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
            "hoi4skill.feature_cards_apply.v1",
            &input,
            &mod_root,
            tag,
            prefix,
            "feature_count",
            cards.len(),
            &changed,
        );
        write_or_print(&report, Some(output))?;
    }
    Ok(())
}

pub(crate) fn enforce_strict_feature_card_gate(
    map: &ArgMap,
    cards: &[Card],
    tag: &str,
    prefix: &str,
    game_index: Option<&GameIndex>,
) -> Result<(), String> {
    let options = validation_options_from_args(map);
    enforce_strict_feature_card_gate_with_options(options, cards, tag, prefix, game_index)
        .map_err(String::from)
}

#[cfg(test)]
pub(crate) fn apply_feature_cards_to_mod(
    mod_root: &Path,
    cards: &[Card],
    tag: &str,
    prefix: &str,
) -> Result<Vec<PathBuf>, String> {
    apply_feature_cards_to_mod_with_index(mod_root, cards, tag, prefix, None).map_err(String::from)
}

#[cfg(test)]
pub(crate) fn render_idea_block(card: &Card, idea_id: &str) -> String {
    let picture = resolve_idea_picture(card, &BTreeSet::new());
    render_idea_block_with_picture(card, idea_id, &picture)
}
