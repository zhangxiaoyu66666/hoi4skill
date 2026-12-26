use crate::*;

pub(crate) fn cmd_documentation_catalog(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let documentation_root = game_root.join("documentation");
    if !documentation_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "{}: HOI4 documentation directory does not exist",
            documentation_root.display()
        )));
    }
    let query = value(&map, "query")
        .or_else(|| map.positionals.first().map(String::as_str))
        .map(str::trim)
        .filter(|query| !query.is_empty());
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let catalog = build_documentation_catalog(&game_root, query, max_items)?;
    let json = serde_json::to_string_pretty(&catalog)
        .map_err(|error| format!("serialize documentation catalog: {error}"))?;
    write_or_print(&format!("{json}\n"), value(&map, "output"))
}
