use crate::*;

pub(crate) fn cmd_parse_focus_excel(args: &[String]) -> EngineResult<()> {
    cmd_parse_focus_excel_options(parse_args(args))
}

pub(crate) fn cmd_parse_focus_excel_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let sheet = value(&map, "sheet");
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
            "--mod-path requires --game-root during Excel focus parsing".to_string(),
        ));
    }
    let format = value(&map, "format").unwrap_or(DEFAULT_FOCUS_EXCEL_FORMAT);
    let mut layout = read_focus_excel_layout(&input, sheet, tag, prefix)?;
    if let Some(tree_id) = value(&map, "tree-id") {
        layout.tree_id = tree_id.to_string();
    }
    let local_root = mod_root
        .or_else(|| input.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    enforce_strict_focus_layout_gate(&map, &local_root, &layout, tag, game_index.as_ref())?;
    let output = match normalise_focus_excel_format(format).as_str() {
        "markdown" => render_focus_excel_markdown(&input, sheet, tag, prefix)?,
        "json" => focus_excel_layout_json(&layout, &input, sheet, tag, prefix),
        "focus-tree" => render_focus_tree(&layout, tag),
        other => {
            return Err(EngineError::Analysis(format!(
                "unknown --format `{other}`; use focus-tree, json, or markdown"
            )))
        }
    };
    write_or_print(&output, value(&map, "output"))
}

pub(crate) fn cmd_apply_focus_excel(args: &[String]) -> EngineResult<()> {
    cmd_apply_focus_excel_options(parse_args(args))
}

pub(crate) fn cmd_apply_focus_excel_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let sheet = value(&map, "sheet");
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
            "--mod-path requires --game-root during Excel focus application".to_string(),
        ));
    }
    let mut layout = read_focus_excel_layout(&input, sheet, tag, prefix)?;
    if let Some(tree_id) = value(&map, "tree-id") {
        layout.tree_id = tree_id.to_string();
    }
    enforce_strict_focus_layout_gate(&map, &mod_root, &layout, tag, game_index.as_ref())?;

    let changed =
        apply_focus_layout_to_mod_with_index(&mod_root, &layout, tag, prefix, game_index.as_ref())?;
    println!(
        "Applied Excel focus layout: {} focuses",
        layout.focuses.len()
    );
    if changed.is_empty() {
        println!("No file changes were needed.");
    } else {
        println!("Changed:");
        for path in changed {
            println!("  {}", path.display());
        }
    }
    run_post_apply_checks(&mod_root, &map, game_index.as_ref(), Some(&input))?;
    Ok(())
}
