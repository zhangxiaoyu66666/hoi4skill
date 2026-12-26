use crate::*;

pub(crate) fn cmd_overall_core_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;

    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "game root is not a directory: {}",
            game_root.display()
        )));
    }
    if !target_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root is not a directory: {}",
            target_root.display()
        )));
    }

    let rows = overall_system_rows(&target_root);
    let partial_systems = rows
        .iter()
        .filter(|row| row.coverage_level != "writer")
        .map(|row| format!("{}:{}", row.system, row.coverage_level))
        .collect::<Vec<_>>();
    let missing_runtime = rows
        .iter()
        .filter(|row| !row.runtime_gate)
        .map(|row| row.system.to_string())
        .collect::<Vec<_>>();
    let blockers = core_safety_blockers(&rows);
    let ok = blockers.is_empty();

    let report = overall_core_audit_json(
        ok,
        &game_root,
        &target_root,
        &parent_roots,
        &rows,
        &partial_systems,
        &missing_runtime,
        &blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if let Some(output) = value(&map, "markdown-output") {
        write_or_print(
            &overall_core_audit_markdown(ok, &rows, &partial_systems, &missing_runtime, &blockers),
            Some(output),
        )?;
    }
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
