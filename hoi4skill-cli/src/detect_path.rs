use crate::*;

pub(crate) fn cmd_detect_hoi4_path(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mut explicit = Vec::new();
    if let Some(path) = value(&map, "hoi4-path").or_else(|| value(&map, "game-root")) {
        explicit.push(normalize_path(path)?);
    }
    for path in &map.positionals {
        explicit.push(normalize_path(path)?);
    }
    let candidates = detect_hoi4_path_candidates(&explicit, &default_steam_roots());
    let json = detect_hoi4_path_json(&candidates);
    write_or_print(&json, value(&map, "output"))
}
