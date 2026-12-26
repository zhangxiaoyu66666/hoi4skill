use crate::*;
pub use hoi4skill_core::author_ir::*;

pub(crate) fn cmd_schema(args: &[String]) -> EngineResult<()> {
    cmd_schema_options(parse_args(args))
}

pub(crate) fn cmd_schema_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let doc = authoring_ir_schema_json();
    write_or_print(&doc, value(&map, "output"))
}

pub(crate) fn cmd_apply_ir(args: &[String]) -> EngineResult<()> {
    cmd_apply_ir_options(parse_args(args))
}

pub(crate) fn cmd_apply_ir_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let raw = try_read_utf8_lossy(&input)?;
    let mut ir: AuthoringIr = serde_json::from_str(&raw)
        .map_err(|e| format!("parse AuthoringIr {}: {e}", input.display()))?;
    if map.flags.contains("preserve-idea-ids") {
        ir.preserve_idea_ids = true;
    }
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods =
        dependency_mod_roots_for_edited_mod(&map, &mod_root, game_root.is_some())?;
    if game_root.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during apply-ir".to_string(),
        ));
    }
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    let options = validation_options_from_args(&map);
    let dry_run = map.flags.contains("dry-run");
    let allow_new_tag = map.flags.contains("allow-new-tag");
    let report = apply_authoring_ir_to_mod(
        &mod_root,
        &ir,
        game_index.as_ref(),
        options,
        dry_run,
        allow_new_tag,
    )?;
    let report_json =
        serde_json::to_string_pretty(&report).map_err(|e| format!("serialize report: {e}"))? + "\n";
    write_or_print(&report_json, value(&map, "output"))?;
    if !report.ok {
        return Err(EngineError::Analysis(format!(
            "apply-ir failed:\n{}",
            report.errors.join("\n")
        )));
    }
    Ok(())
}
