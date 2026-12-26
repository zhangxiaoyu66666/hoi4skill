use crate::*;

pub(crate) fn cmd_plan_history_edit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = map
        .positionals
        .first()
        .cloned()
        .or_else(|| map.values.get("mod-root").cloned())
        .ok_or_else(|| "missing mod root".to_string())?;
    let root = normalize_path(&root)?;
    let text = history_plan_input_text(&map)?;
    let dependency_roots = dependency_mod_roots(&map)?;
    let game_index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|path| build_game_index_with_mod_paths(&path, &dependency_roots))
        .transpose()?;
    let plan =
        render_history_edit_plan(&root, &dependency_roots, game_index.as_ref(), &map, &text)?;
    write_or_print(&plan, value(&map, "output"))
}

pub(crate) fn history_plan_input_text(map: &ArgMap) -> Result<String, String> {
    if let Some(input) = value(map, "input") {
        return read_utf8_lossy(&normalize_path(input)?);
    }
    Ok(value(map, "text").unwrap_or("").to_string())
}

pub(crate) fn render_history_edit_plan(
    root: &Path,
    dependency_roots: &[PathBuf],
    game_index: Option<&GameIndex>,
    map: &ArgMap,
    text: &str,
) -> Result<String, String> {
    let options = HistoryEditOptions {
        state_id: option_i64(map, "state-id"),
        province_id: option_i64(map, "province-id"),
        capital_id: option_i64(map, "capital").or_else(|| option_i64(map, "capital-province-id")),
        tag: value(map, "tag"),
        target: value(map, "target"),
        prefix: value(map, "prefix"),
        direct_history_edit: map.flags.contains("direct-history-edit"),
    };
    plan_history_edit(root, dependency_roots, game_index, &options, text).map_err(String::from)
}

pub(crate) fn option_i64(map: &ArgMap, key: &str) -> Option<i64> {
    value(map, key).and_then(parse_int)
}
