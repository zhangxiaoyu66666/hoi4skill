use crate::*;

pub(crate) fn cmd_scope_container_contract(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &mod_paths)?;
    let rows = scope_container_rows();
    let typo_samples = vec!["political_p_gain".to_string()];
    let typo_registered = typo_samples
        .iter()
        .filter(|sample| index.modifiers.contains(*sample))
        .cloned()
        .collect::<Vec<_>>();
    let blockers = typo_registered
        .iter()
        .map(|sample| format!("typo sample `{sample}` is registered; update the regression sample"))
        .collect::<Vec<_>>();
    let ok = blockers.is_empty();
    let report = scope_container_contract_json(
        ok,
        &game_root,
        &mod_paths,
        &index,
        &rows,
        &typo_samples,
        &blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
