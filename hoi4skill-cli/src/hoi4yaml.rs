use crate::*;

pub(crate) fn cmd_emit_hoi4yaml(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = require_value(&map, "input")?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let text = try_read_utf8_lossy(&normalize_path(&input)?)?;
    let kind = emit_hoi4yaml_kind(value(&map, "kind"), &text)?;
    let yaml = emit_hoi4yaml(&text, kind, tag, prefix);
    let dependency_mods = dependency_mod_roots(&map)?;
    let game_index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|path| build_game_index_with_mod_paths(&path, &dependency_mods))
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during emit-hoi4yaml".to_string(),
        ));
    }
    if validation_options_from_args(&map).strict_code_index {
        let Some(index) = game_index.as_ref() else {
            return Err(EngineError::Analysis(
                "strict emit-hoi4yaml requires --game-root before accepting generated HOI4 YAML"
                    .to_string(),
            ));
        };
        enforce_strict_emit_hoi4yaml_gate(&text, kind, tag, prefix, &yaml, index)?;
    }
    write_or_print(&yaml, value(&map, "output"))
}
