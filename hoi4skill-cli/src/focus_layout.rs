use crate::*;

pub(crate) fn cmd_parse_focus_layout(args: &[String]) -> EngineResult<()> {
    cmd_parse_focus_layout_options(parse_args(args))
}

pub(crate) fn cmd_parse_focus_layout_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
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
            "--mod-path requires --game-root during focus layout parsing".to_string(),
        ));
    }
    let text = try_read_utf8_lossy(&input)?;
    let mut layout = parse_focus_layout_with_rewards(&text, tag, prefix);
    if let Some(tree_id) = value(&map, "tree-id") {
        layout.tree_id = tree_id.to_string();
    }
    let local_root = mod_root
        .or_else(|| input.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    enforce_strict_focus_layout_gate(&map, &local_root, &layout, tag, game_index.as_ref())?;
    let rendered = match value(&map, "format").unwrap_or("json") {
        "json" | "plan" if value(&map, "tree-id").is_none() => {
            parse_focus_layout_json(&text, tag, prefix)
        }
        "json" | "plan" => focus_layout_json(&layout, tag, prefix),
        "focus-tree" | "focus_tree" | "script" | "code" | "txt" => render_focus_tree(&layout, tag),
        other => {
            return Err(EngineError::Analysis(format!(
                "unknown focus layout format: {other}; use json or focus-tree"
            )))
        }
    };
    write_or_print(&rendered, value(&map, "output"))
}

pub(crate) fn cmd_render_focus_code(args: &[String]) -> EngineResult<()> {
    let mut forwarded = args.to_vec();
    if !forwarded
        .iter()
        .any(|arg| arg == "--format" || arg.starts_with("--format="))
    {
        forwarded.push("--format".to_string());
        forwarded.push("focus-tree".to_string());
    }
    cmd_parse_focus_layout(&forwarded)
}

pub(crate) fn cmd_apply_focus_layout(args: &[String]) -> EngineResult<()> {
    cmd_apply_focus_layout_options(parse_args(args))
}

pub(crate) fn cmd_apply_focus_layout_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let tree_id = value(&map, "tree-id");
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
            "--mod-path requires --game-root during focus layout application".to_string(),
        ));
    }
    let text = try_read_utf8_lossy(&input)?;
    let mut layout = parse_focus_layout_with_rewards(&text, tag, prefix);
    if let Some(tree_id) = tree_id {
        layout.tree_id = tree_id.to_string();
    }
    enforce_strict_focus_layout_gate(&map, &mod_root, &layout, tag, game_index.as_ref())?;
    let changed =
        apply_focus_layout_to_mod_with_index(&mod_root, &layout, tag, prefix, game_index.as_ref())?;

    println!("Applied focus layout: {} focuses", layout.focuses.len());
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
            "hoi4skill.focus_layout_apply.v1",
            &input,
            &mod_root,
            tag,
            prefix,
            "focus_count",
            layout.focuses.len(),
            &changed,
        );
        write_or_print(&report, Some(output))?;
    }
    Ok(())
}

pub(crate) fn enforce_strict_focus_layout_gate(
    map: &ArgMap,
    mod_root: &Path,
    layout: &FocusLayout,
    tag: &str,
    game_index: Option<&GameIndex>,
) -> EngineResult<()> {
    let options = validation_options_from_args(map);
    enforce_strict_focus_layout_gate_with_options(options, mod_root, layout, tag, game_index)
}
