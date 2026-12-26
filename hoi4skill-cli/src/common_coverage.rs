use crate::*;

pub(crate) fn cmd_common_coverage_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;

    let game_dirs = common_subdirs(&game_root)?;
    let target_dirs = optional_common_subdirs(&target_root)?;
    let parent_dirs = parent_common_subdirs(&parent_roots)?;
    let mut all_dirs = game_dirs.clone();
    all_dirs.extend(target_dirs.iter().cloned());
    all_dirs.extend(parent_dirs.iter().cloned());

    let rows = all_dirs
        .iter()
        .map(|dir| {
            let info = common_coverage_info(dir);
            let target_has = target_dirs.contains(dir);
            let coverage_level = info.0;
            CommonCoverageRow {
                dir: dir.clone(),
                coverage_level,
                evidence: info.1,
                risk: info.2,
                recommended_action: info.3,
                game_has: game_dirs.contains(dir),
                target_has,
                parent_has: parent_dirs.contains(dir),
                blocking: target_has && coverage_level == "none",
            }
        })
        .collect::<Vec<_>>();
    let mut blockers = rows
        .iter()
        .filter(|row| row.blocking)
        .map(|row| {
            format!(
                "target mod uses common/{} but CLI coverage_level is none",
                row.dir
            )
        })
        .collect::<Vec<_>>();

    for required in required_non_none_common_dirs().iter().copied() {
        if game_dirs.contains(required) && common_coverage_info(required).0 == "none" {
            blockers.push(format!(
                "required common/{required} must not be coverage_level none"
            ));
        }
    }

    let ok = blockers.is_empty();
    let json = common_coverage_json(
        ok,
        &game_root,
        &target_root,
        &parent_roots,
        &rows,
        &blockers,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_common_release_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;

    let _game_dirs = common_subdirs(&game_root)?;
    let target_dirs = optional_common_subdirs(&target_root)?;
    let parent_dirs = parent_common_subdirs(&parent_roots)?;
    let mut rows = Vec::new();
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    let mut cosmetic_risks = Vec::new();

    for dir in &target_dirs {
        let info = common_coverage_info(dir);
        let row = common_release_row(dir, info, parent_dirs.contains(dir));
        match row.severity {
            "blocking" => blockers.push(row.repair_entry.clone()),
            "cosmetic_risk" => cosmetic_risks.push(row.repair_entry.clone()),
            "warning" => warnings.push(row.repair_entry.clone()),
            _ => {}
        }
        rows.push(row);
    }

    let ok = blockers.is_empty();
    let validation = format!(
        "hoi4skill validate {} --game-root {} --strict-code-index --output validation.json",
        target_root.display(),
        game_root.display()
    );
    let coverage = format!(
        "hoi4skill common-coverage-audit --mod-root {} --game-root {}{} --require-passed --output common_coverage.json",
        target_root.display(),
        game_root.display(),
        common_release_parent_args(&parent_roots),
    );
    let runtime = format!(
        "hoi4skill runtime-error-regression --mod-root {} --error-log <after error.log> --baseline baseline.json --require-passed --output runtime_regression.json",
        target_root.display()
    );
    let playable = "hoi4skill playable-acceptance-gate --validation validation.json --error-regression runtime_regression.json --route-guide route_guide.json --require-passed --output playable_gate.json".to_string();
    let repair_checklist = rows
        .iter()
        .filter(|row| row.severity != "ok")
        .map(|row| row.repair_entry.clone())
        .collect::<Vec<_>>();
    let json = common_release_gate_json(
        ok,
        &game_root,
        &target_root,
        &parent_roots,
        &rows,
        &[coverage, validation, runtime, playable],
        &blockers,
        &warnings,
        &cosmetic_risks,
        &repair_checklist,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
