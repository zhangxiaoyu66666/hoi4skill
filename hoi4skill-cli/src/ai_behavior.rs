use crate::*;

pub(crate) fn cmd_ai_behavior_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &mod_paths)?;

    let focuses = repeated_owned(&map, "focus");
    let technologies = repeated_owned(&map, "technology");
    let equipment = repeated_owned(&map, "equipment");
    let wargoal_types = repeated_owned(&map, "wargoal-type");
    let target_tags = repeated_owned(&map, "target-tag");
    let player_route = repeated_owned(&map, "player-route");
    let ai_route = repeated_owned(&map, "ai-route");
    let strategy_types = repeated_owned(&map, "strategy-type");
    let target_filter = value(&map, "target-filter");
    let route_generated = map.flags.contains("route-generated") || !player_route.is_empty();

    let mut blockers = Vec::new();
    validate_indexed_values("focus", &focuses, &index.focus_ids, &mut blockers);
    validate_indexed_values(
        "technology",
        &technologies,
        &index.technologies,
        &mut blockers,
    );
    validate_indexed_values(
        "equipment",
        &equipment,
        &index.equipment_types,
        &mut blockers,
    );
    validate_indexed_values(
        "wargoal type",
        &wargoal_types,
        &index.wargoal_types,
        &mut blockers,
    );
    validate_indexed_values(
        "target tag",
        &target_tags,
        &index.country_tags,
        &mut blockers,
    );
    for strategy_type in &strategy_types {
        if !matches!(
            strategy_type.as_str(),
            "declare_war" | "befriend" | "protect" | "conquer" | "antagonize" | "ignore"
        ) {
            blockers.push(format!(
                "AI strategy type `{strategy_type}` is not whitelisted"
            ));
        }
    }
    if route_generated && !target_tags.is_empty() && target_filter.is_none() {
        blockers.push(
            "route-generated AI preferences with target tags need --target-filter; do not hard-code a fixed tag shortcut"
                .to_string(),
        );
    }

    let route_diff = route_diff_rows(&player_route, &ai_route);
    let ai_chance = mod_root
        .as_deref()
        .map(scan_ai_chance)
        .transpose()?
        .unwrap_or_default();
    let ok = blockers.is_empty();
    let json = ai_behavior_audit_json(AiBehaviorReport {
        ok,
        game_root: &game_root,
        mod_root: mod_root.as_deref(),
        focuses: &focuses,
        technologies: &technologies,
        equipment: &equipment,
        wargoal_types: &wargoal_types,
        target_tags: &target_tags,
        target_filter,
        strategy_types: &strategy_types,
        route_diff: &route_diff,
        ai_chance: &ai_chance,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_ai_behavior_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let audit = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("ai-behavior-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("ai-behavior-apply requires --final-check".to_string());
    }
    let evidence = report_status(&audit);
    if evidence.schema.as_deref() != Some("hoi4skill.ai_behavior_audit.v1") {
        blockers.push("input is not an ai-behavior-audit report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("input AI behavior audit is not ok".to_string());
    }
    let mod_root = json_string_field(&audit, "mod_root")
        .filter(|value| !value.is_empty())
        .map(|path| normalize_path(&path))
        .transpose()?;
    if mod_root.is_none() {
        blockers.push("input audit is missing mod_root; apply needs a target mod".to_string());
    }
    let prefix = value(&map, "prefix").unwrap_or("ai_behavior");
    let focuses = json_string_array_field(&audit, "focuses");
    let technologies = json_string_array_field(&audit, "technologies");
    let equipment = json_string_array_field(&audit, "equipment");
    let wargoal_types = json_string_array_field(&audit, "wargoal_types");
    let target_tags = json_string_array_field(&audit, "target_tags");
    let strategy_types = json_string_array_field(&audit, "strategy_types");
    let route_diff = json_string_array_field(&audit, "route_diff");
    if focuses.is_empty()
        && technologies.is_empty()
        && equipment.is_empty()
        && strategy_types.is_empty()
    {
        blockers.push("AI behavior apply needs at least one focus, technology, equipment, or strategy reference".to_string());
    }
    let mut write_plan = Vec::new();
    if let Some(mod_root) = mod_root.as_ref() {
        for (relative, content) in ai_behavior_skeleton_files(AiBehaviorSkeleton {
            prefix,
            focuses: &focuses,
            technologies: &technologies,
            equipment: &equipment,
            wargoal_types: &wargoal_types,
            target_tags: &target_tags,
            strategy_types: &strategy_types,
            route_diff: &route_diff,
        }) {
            let path = mod_root.join(Path::new(&relative));
            if path.exists() {
                blockers.push(format!(
                    "transaction target already exists and will not be overwritten: {}",
                    path.display()
                ));
            }
            write_plan.push((relative, path, content));
        }
    }

    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        match write_ai_behavior_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_ai_behavior_files(&changed));
                blockers
                    .push("AI behavior transaction failed and rollback was attempted".to_string());
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }

    let ok = blockers.is_empty();
    let report = ai_behavior_apply_json(
        &input,
        ok,
        prefix,
        &changed_files,
        &blockers,
        &rollback_blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if (map.flags.contains("require-passed") || !blockers.is_empty()) && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn repeated_owned(map: &ArgMap, key: &str) -> Vec<String> {
    repeated_values(map, key)
        .into_iter()
        .map(str::to_string)
        .collect()
}
