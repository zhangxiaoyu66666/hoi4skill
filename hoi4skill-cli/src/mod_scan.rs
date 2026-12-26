use crate::*;

pub(crate) fn cmd_scan_mod_style(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let input = normalize_path(&input)?;
    let options = ModStyleScanOptions {
        max_sprites: parse_usize_option(&map, "max-sprites", 400)?,
        max_non_ascii_paths: parse_usize_option(&map, "max-non-ascii-paths", 80)?,
    };
    let resolved = resolve_mod_root(&input)?;
    let json = scan_mod_style_json(&resolved, &options)?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_mod_knowledge(args: &[String]) -> Result<(), String> {
    cmd_mod_knowledge_options(parse_args(args))
}

pub(crate) fn cmd_mod_knowledge_options(map: crate::args::ArgMap) -> Result<(), String> {
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let input = normalize_path(&input)?;
    let max_items = parse_usize_option(&map, "max-items", 80)?;
    let max_sprites = parse_usize_option(&map, "max-sprites", max_items.max(80))?;
    let dependency_roots = dependency_mod_roots(&map)?;
    let resolved = resolve_mod_root(&input)?;
    let json = mod_knowledge_json(&resolved, max_items, max_sprites, &dependency_roots)?;
    write_or_print(&json, value(&map, "output"))
}
