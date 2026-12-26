use crate::*;

pub(crate) fn cmd_map_data_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let (roots, layered_scan) = map_data_roots(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        layered_scan_options_from_args(&map)?,
    )?;
    let report = map_data_audit_json(&roots, &layered_scan)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed")
        && (report.contains("\"status\": \"blocked\"") || report.contains("\"blocking_count\": 1"))
    {
        return Err("map-data-audit has blocking items".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_intent_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    if text.trim().is_empty() {
        return Err("map-intent-plan requires --text or --input".to_string());
    }
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), false)?;
    let game_index = game_root
        .as_ref()
        .map(|root| build_game_index_with_mod_paths(root, &dependency_roots))
        .transpose()?;
    let report = map_intent_plan_json(
        &text,
        mod_root.as_deref(),
        game_root.as_deref(),
        &dependency_roots,
        game_index.as_ref(),
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("map-intent-plan has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_province_query(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = value(&map, "text").unwrap_or("").trim().to_string();
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    if mod_root.is_none() && game_root.is_none() {
        return Err("province-query requires --mod-root or --game-root".to_string());
    }
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), false)?;
    let state_ids = repeated_values(&map, "state-id")
        .into_iter()
        .chain(repeated_values(&map, "state"))
        .filter_map(parse_int)
        .collect::<Vec<_>>();
    let explicit_provinces = repeated_values(&map, "province-id")
        .into_iter()
        .chain(repeated_values(&map, "province"))
        .filter_map(parse_int)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let building_filters = repeated_values(&map, "with-building")
        .into_iter()
        .chain(repeated_values(&map, "building"))
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>();
    let vp_only = map.flags.contains("with-victory-point")
        || map.flags.contains("vp-only")
        || map.flags.contains("victory-point-only");
    let report = province_query_json(
        mod_root.as_deref(),
        game_root.as_deref(),
        &dependency_roots,
        &state_ids,
        &explicit_provinces,
        &building_filters,
        vp_only,
        &text,
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("province-query has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_state_transaction_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let text = history_plan_input_text(&map)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let game_index = game_root
        .as_ref()
        .map(|root| build_game_index_with_mod_paths(root, &dependency_roots))
        .transpose()?;
    let states = repeated_values(&map, "state")
        .into_iter()
        .filter_map(parse_int)
        .collect::<Vec<_>>();
    if states.is_empty() && text.trim().is_empty() {
        return Err("state-transaction-plan requires --state <id>".to_string());
    }
    let operations = if states.is_empty() {
        let Some(index) = game_index.as_ref() else {
            return Err("state-transaction-plan --text requires --game-root for indexed state/resource localisation".to_string());
        };
        state_transaction_operations_from_text(
            &text,
            &mod_root,
            game_root.as_deref(),
            &dependency_roots,
            index,
        )?
    } else {
        state_transaction_operations(
            &map,
            &mod_root,
            game_root.as_deref(),
            &dependency_roots,
            game_index.as_ref(),
            &states,
        )?
    };
    let blockers = state_transaction_blockers(&operations);
    let ok = blockers.is_empty();
    let report = state_transaction_plan_json(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        game_index.is_some(),
        &operations,
        &blockers,
        ok,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_state_transaction_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !plan.contains("\"schema\": \"hoi4skill.state_transaction_plan.v1\"") {
        blockers.push("input is not a state-transaction-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("input plan is not ok".to_string());
    }
    if !map.flags.contains("execute") {
        blockers.push("state-transaction-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("state-transaction-apply requires --final-check".to_string());
    }
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    if map.flags.contains("write-overrides") && mod_root.is_none() {
        blockers.push("state-transaction-apply --write-overrides requires --mod-root".to_string());
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("state_transaction_apply"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let changed_files = state_transaction_plan_changed_files(&plan);
    let changed_path = output_dir.join("changed_files.txt");
    fs::write(&changed_path, changed_files.join("\n"))
        .map_err(|e| format!("write {}: {e}", changed_path.display()))?;
    let rollback_path = output_dir.join("rollback_plan.md");
    fs::write(
        &rollback_path,
        state_transaction_rollback_markdown(&input, &changed_files),
    )
    .map_err(|e| format!("write {}: {e}", rollback_path.display()))?;
    let mut written_files = Vec::new();
    let mut backup_files = Vec::new();
    if map.flags.contains("write-overrides") && blockers.is_empty() {
        let Some(mod_root) = mod_root.as_deref() else {
            unreachable!("mod-root blocker should have fired");
        };
        match state_transaction_write_target_overrides(&plan, mod_root, &output_dir) {
            Ok((written, backups)) => {
                written_files = written;
                backup_files = backups;
            }
            Err(err) => blockers.push(err.to_string()),
        }
    }
    let ok = blockers.is_empty();
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.state_transaction_apply.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"execute\": {},\n  \"final_check\": {},\n  \"write_overrides\": {},\n  \"output_dir\": {},\n  \"changed_files\": {},\n  \"written_files\": {},\n  \"backup_files\": {},\n  \"changed_files_report\": {},\n  \"rollback_plan\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok && map.flags.contains("write-overrides") {
            "state_transaction_overrides_written"
        } else if ok {
            "state_transaction_review_pack_ready"
        } else {
            "blocked"
        }),
        json_str(&input.display().to_string()),
        json_bool(map.flags.contains("execute")),
        json_bool(map.flags.contains("final-check")),
        json_bool(map.flags.contains("write-overrides")),
        json_str(&output_dir.display().to_string()),
        json_array(&changed_files),
        json_array(&written_files),
        json_array(&backup_files),
        json_str(&changed_path.display().to_string()),
        json_str(&rollback_path.display().to_string()),
        blockers.len(),
        json_array(&blockers),
        json_str("P43 apply emits a review pack and rollback manifest; final release still requires validate/runtime/map release gates")
    );
    write_or_print(&manifest, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_supply_network_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let game_index = game_root
        .as_ref()
        .map(|root| build_game_index_with_mod_paths(root, &dependency_roots))
        .transpose()?;
    let state_id = value(&map, "state-id")
        .or_else(|| value(&map, "state"))
        .and_then(parse_int);
    let report = supply_network_plan_json(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        game_index.as_ref(),
        state_id,
        &map,
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("supply-network-plan has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_supply_network_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !plan.contains("\"schema\": \"hoi4skill.supply_network_plan.v1\"") {
        blockers.push("input is not a supply-network-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("input supply-network-plan is not ok".to_string());
    }
    if !map.flags.contains("execute") {
        blockers.push("supply-network-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("supply-network-apply requires --final-check".to_string());
    }
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    if map.flags.contains("write-overrides") && mod_root.is_none() {
        blockers.push("supply-network-apply --write-overrides requires --mod-root".to_string());
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("supply_network_apply"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let changed_files = json_string_array_field_simple(&plan, "changed_files");
    let changed_path = output_dir.join("changed_files.txt");
    fs::write(&changed_path, changed_files.join("\n"))
        .map_err(|e| format!("write {}: {e}", changed_path.display()))?;
    let rollback_path = output_dir.join("rollback_plan.md");
    fs::write(
        &rollback_path,
        state_transaction_rollback_markdown(&input, &changed_files),
    )
    .map_err(|e| format!("write {}: {e}", rollback_path.display()))?;
    let mut written_files = Vec::new();
    let mut backup_files = Vec::new();
    if map.flags.contains("write-overrides") && blockers.is_empty() {
        let Some(mod_root) = mod_root.as_deref() else {
            unreachable!("mod-root blocker should have fired");
        };
        match supply_network_write_target_overrides(&plan, mod_root, &output_dir) {
            Ok((written, backups)) => {
                written_files = written;
                backup_files = backups;
            }
            Err(err) => blockers.push(err.to_string()),
        }
    }
    let ok = blockers.is_empty();
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.supply_network_apply.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"execute\": {},\n  \"final_check\": {},\n  \"write_overrides\": {},\n  \"output_dir\": {},\n  \"changed_files\": {},\n  \"written_files\": {},\n  \"backup_files\": {},\n  \"changed_files_report\": {},\n  \"rollback_plan\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok && map.flags.contains("write-overrides") {
            "supply_network_overrides_written"
        } else if ok {
            "supply_network_review_pack_ready"
        } else {
            "blocked"
        }),
        json_str(&input.display().to_string()),
        json_bool(map.flags.contains("execute")),
        json_bool(map.flags.contains("final-check")),
        json_bool(map.flags.contains("write-overrides")),
        json_str(&output_dir.display().to_string()),
        json_array(&changed_files),
        json_array(&written_files),
        json_array(&backup_files),
        json_str(&changed_path.display().to_string()),
        json_str(&rollback_path.display().to_string()),
        blockers.len(),
        json_array(&blockers),
        json_str("P45 apply emits a review pack only; final release still requires validate/runtime/map release gates")
    );
    write_or_print(&manifest, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_strategic_region_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let game_index = game_root
        .as_ref()
        .map(|root| build_game_index_with_mod_paths(root, &dependency_roots))
        .transpose()?;
    let report = strategic_region_plan_json(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        game_index.as_ref(),
        &map,
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("strategic-region-plan has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_topology_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let game_index = game_root
        .as_ref()
        .map(|root| build_game_index_with_mod_paths(root, &dependency_roots))
        .transpose()?;
    let report = map_topology_plan_json(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        game_index.as_ref(),
        &map,
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("map-topology-plan has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_topology_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !plan.contains("\"schema\": \"hoi4skill.map_topology_plan.v1\"") {
        blockers.push("input is not a map-topology-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("map-topology-plan is not ok".to_string());
    }
    if !map.flags.contains("manual-confirmed") {
        blockers.push(
            "map-topology-gate requires --manual-confirmed for high-risk topology edits"
                .to_string(),
        );
    }
    let ok = blockers.is_empty();
    let report = format!(
        "{{\n  \"schema\": \"hoi4skill.map_topology_gate.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"manual_confirmation\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"rules\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "map_topology_gate_ready" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_bool(map.flags.contains("manual-confirmed")),
        blockers.len(),
        json_array(&blockers),
        json_array(&[
            "high-risk topology plans are release candidates only after manual confirmation".to_string(),
            "bitmap, definition, adjacency, state, strategic-region, railway, supply, OOB, and weather references must be reviewed before release".to_string(),
        ])
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_map_override_risk_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let report = map_override_risk_audit_json(
        &mod_root,
        game_root.as_deref(),
        &dependency_roots,
        value(&map, "plan").map(PathBuf::from).as_deref(),
    )?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("map-override-risk-audit has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_runtime_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let report = map_runtime_gate_json(&map)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("map-runtime-gate has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_release_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let reports = repeated_values(&map, "report")
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let report = map_release_gate_json(&mod_root, &reports)?;
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && report.contains("\"ok\": false") {
        return Err("map-release-gate has unresolved blockers".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_map_transaction_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let reports = repeated_values(&map, "report")
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    if reports.is_empty() {
        return Err("map-transaction-gate requires at least one --report".to_string());
    }
    let mut rows = Vec::new();
    let mut schemas = BTreeSet::new();
    let mut blockers = Vec::new();
    for report in &reports {
        let text = read_utf8_lossy(report)?;
        let schema = json_schema_name(&text).unwrap_or_else(|| "unknown".to_string());
        let ok = text.contains("\"ok\": true");
        if !ok {
            blockers.push(format!("map report `{}` is not ok", report.display()));
        }
        schemas.insert(schema.clone());
        rows.push(format!(
            "{{\"path\": {}, \"schema\": {}, \"ok\": {}}}",
            json_str(&report.display().to_string()),
            json_str(&schema),
            json_bool(ok)
        ));
    }
    for required in [
        "hoi4skill.map_data_audit.v1",
        "hoi4skill.map_intent_plan.v1",
    ] {
        if !schemas.contains(required) {
            blockers.push(format!("map-transaction-gate requires `{required}` report"));
        }
    }
    if schemas.contains("hoi4skill.map_topology_plan.v1")
        && !schemas.contains("hoi4skill.map_topology_gate.v1")
    {
        blockers.push(
            "topology plan evidence requires map-topology-gate manual confirmation".to_string(),
        );
    }
    let has_apply_or_plan = schemas.iter().any(|schema| {
        matches!(
            schema.as_str(),
            "hoi4skill.state_transaction_plan.v1"
                | "hoi4skill.state_transaction_apply.v1"
                | "hoi4skill.supply_network_plan.v1"
                | "hoi4skill.supply_network_apply.v1"
                | "hoi4skill.strategic_region_plan.v1"
                | "hoi4skill.province_query.v1"
                | "hoi4skill.map_topology_plan.v1"
        )
    });
    if !has_apply_or_plan {
        blockers.push("map-transaction-gate requires at least one province/state/supply/strategic/topology report".to_string());
    }
    let ok = blockers.is_empty();
    let report = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"report_count\": {},\n  \"reports\": [{}],\n  \"schemas\": {},\n  \"risk_lanes\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"rules\": {}\n}}\n",
        json_str("hoi4skill.map_transaction_gate.v1"),
        json_bool(ok),
        json_str(if ok { "map_transaction_ready" } else { "blocked" }),
        reports.len(),
        rows.join(", "),
        json_array(&schemas.iter().cloned().collect::<Vec<_>>()),
        json_array(&map_transaction_risk_lanes(&schemas)),
        blockers.len(),
        json_array(&blockers),
        json_array(&[
            "hoi4skill map-runtime-gate --report <runtime logs> --require-passed".to_string(),
            "hoi4skill map-release-gate --mod-root <mod> --report <reports...> --require-passed".to_string(),
        ]),
        json_array(&[
            "state/province/VP/resource/building edits require indexed low-risk state evidence".to_string(),
            "supply and strategic-region edits require endpoint/province ownership evidence".to_string(),
            "topology reports are never sufficient without map-topology-gate manual confirmation".to_string(),
        ])
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn state_transaction_operations(
    map: &ArgMap,
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_roots: &[PathBuf],
    index: Option<&GameIndex>,
    states: &[i64],
) -> Result<Vec<StateTransactionOperation>, String> {
    let (target_states, parent_states, game_states) =
        layered_history_state_views(Some(mod_root), game_root, dependency_roots)?;
    let mut out = Vec::new();
    for state_id in states {
        let evidence =
            state_transaction_evidence(*state_id, &target_states, &parent_states, &game_states);
        let state_known =
            evidence.is_some() || index.is_some_and(|index| index.state_ids.contains(state_id));
        let (source_layer, source_file, risk) = evidence.clone().unwrap_or_else(|| {
            (
                "unknown".to_string(),
                format!("history/states/<state_{state_id}>.txt"),
                "blocking".to_string(),
            )
        });
        if !state_known {
            out.push(StateTransactionOperation {
                state_id: *state_id,
                field: "state".to_string(),
                old_value: "unknown".to_string(),
                new_value: state_id.to_string(),
                source_layer,
                source_file,
                risk,
                ok: false,
                blocker: Some(format!("state id `{state_id}` is not indexed or observed")),
            });
            continue;
        }
        let old_state =
            state_transaction_state_view(*state_id, &target_states, &parent_states, &game_states);
        if let Some(owner) = value(map, "owner") {
            out.push(state_transaction_tag_op(
                *state_id,
                "owner",
                old_state.as_ref().and_then(|state| state.owner.clone()),
                owner,
                &source_layer,
                &source_file,
                &risk,
                index,
            ));
        }
        if let Some(controller) = value(map, "controller") {
            out.push(state_transaction_tag_op(
                *state_id,
                "controller",
                old_state
                    .as_ref()
                    .and_then(|state| state.controller.clone()),
                controller,
                &source_layer,
                &source_file,
                &risk,
                index,
            ));
        }
        if let Some(population) = value(map, "population").or_else(|| value(map, "manpower")) {
            let ok = parse_int(population).is_some();
            out.push(StateTransactionOperation {
                state_id: *state_id,
                field: "manpower".to_string(),
                old_value: old_state
                    .as_ref()
                    .and_then(|state| state.manpower)
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "absent".to_string()),
                new_value: population.to_string(),
                source_layer: source_layer.clone(),
                source_file: source_file.clone(),
                risk: risk.clone(),
                ok,
                blocker: (!ok).then(|| format!("manpower `{population}` is not an integer")),
            });
        }
        if let Some(category) = value(map, "state-category") {
            out.push(StateTransactionOperation {
                state_id: *state_id,
                field: "state_category".to_string(),
                old_value: old_state
                    .as_ref()
                    .and_then(|state| state.state_category.clone())
                    .unwrap_or_else(|| "absent".to_string()),
                new_value: category.to_string(),
                source_layer: source_layer.clone(),
                source_file: source_file.clone(),
                risk: risk.clone(),
                ok: true,
                blocker: None,
            });
        }
        for core in repeated_values(map, "core")
            .into_iter()
            .chain(repeated_values(map, "add-core"))
        {
            out.push(state_transaction_tag_op(
                *state_id,
                "add_core_of",
                None,
                core,
                &source_layer,
                &source_file,
                &risk,
                index,
            ));
        }
        for core in repeated_values(map, "remove-core") {
            out.push(state_transaction_tag_op(
                *state_id,
                "remove_core_of",
                None,
                core,
                &source_layer,
                &source_file,
                &risk,
                index,
            ));
        }
        for resource in repeated_values(map, "resource") {
            out.push(state_transaction_resource_op(
                *state_id,
                resource,
                &source_layer,
                &source_file,
                &risk,
                index,
                old_state.as_ref(),
            ));
        }
        for vp in repeated_values(map, "victory-point") {
            out.push(state_transaction_vp_op(
                *state_id,
                vp,
                &source_layer,
                &source_file,
                &risk,
                index,
                old_state.as_ref(),
            ));
        }
        for building in repeated_values(map, "building") {
            out.push(state_transaction_building_op(
                *state_id,
                building,
                &source_layer,
                &source_file,
                &risk,
                index,
            ));
        }
    }
    Ok(out)
}

fn map_topology_plan_json(
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_roots: &[PathBuf],
    index: Option<&GameIndex>,
    map: &ArgMap,
) -> Result<String, String> {
    let (roots, _layered_scan) = map_data_roots(
        mod_root,
        game_root,
        dependency_roots,
        layered_scan_options_from_args(map)?,
    )?;
    let required_files = map_topology_required_files(&roots);
    let missing_required = [
        "map/definition.csv",
        "map/provinces.bmp",
        "map/terrain.bmp",
        "map/rivers.bmp",
        "map/adjacencies.csv",
        "map/default.map",
        "map/continent.txt",
        "map/ambient_object.txt",
    ]
    .into_iter()
    .filter(|relative_path| {
        !required_files
            .iter()
            .any(|file| file.relative_path == *relative_path && file.exists)
    })
    .map(str::to_string)
    .collect::<Vec<_>>();
    let new_province = value(map, "new-province")
        .or_else(|| value(map, "province-id"))
        .and_then(parse_int);
    let delete_province = value(map, "delete-province").and_then(parse_int);
    let rgb = value(map, "rgb").and_then(parse_rgb_triplet);
    let state_id = value(map, "state-id")
        .or_else(|| value(map, "state"))
        .and_then(parse_int);
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if index.is_none() {
        blockers.push(
            "map-topology-plan requires --game-root so province and adjacency ids can be indexed"
                .to_string(),
        );
    }
    if !missing_required.is_empty() {
        blockers.push(format!(
            "topology evidence files missing: {}",
            missing_required.join(", ")
        ));
    }
    if new_province.is_none()
        && delete_province.is_none()
        && repeated_values(map, "adjacency").is_empty()
    {
        blockers.push("no topology operation requested; specify --new-province, --delete-province, or --adjacency".to_string());
    }
    if let Some(id) = new_province {
        if index.is_some_and(|index| index.province_ids.contains(&id)) {
            blockers.push(format!(
                "new province id `{id}` already exists in indexed map data"
            ));
        }
        if let Some(rgb_val) = rgb {
            if map_rgb_exists(&roots, rgb_val)? {
                blockers.push(format!(
                    "new province rgb `{}` already exists in definition.csv",
                    rgb_string(rgb_val)
                ));
            }
        } else {
            blockers.push("new province requires --rgb R,G,B".to_string());
        }
        if state_id.is_none() {
            blockers.push("new province requires --state-id for state assignment".to_string());
        }
        if !map.flags.contains("definition-row") {
            blockers.push("new province requires --definition-row evidence".to_string());
        }
        if !map.flags.contains("province-pixel-evidence") {
            blockers.push("new province requires --province-pixel-evidence".to_string());
        }
    }
    let delete_references = if let Some(id) = delete_province {
        map_topology_references(&roots, id)?
    } else {
        Vec::new()
    };
    for adjacency in repeated_values(map, "adjacency") {
        let values = collect_i64_from_text(adjacency);
        if values.len() < 2 {
            blockers.push(format!(
                "adjacency `{adjacency}` must contain two province ids"
            ));
        }
        for id in values.iter().take(3) {
            if index.is_some_and(|index| !index.province_ids.contains(id)) {
                blockers.push(format!(
                    "adjacency `{adjacency}` references unindexed province `{id}`"
                ));
            }
        }
    }
    if !map.flags.contains("review-only") {
        questions.push("Topology edits are high risk; rerun with --review-only to generate a review pack, then gate with --manual-confirmed.".to_string());
        blockers
            .push("map-topology-plan is review-only; direct apply is not supported".to_string());
    }
    let ok = blockers.is_empty();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.map_topology_plan.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"risk\": \"high\",\n  \"review_only\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"new_province\": {},\n  \"delete_province\": {},\n  \"rgb\": {},\n  \"state_id\": {},\n  \"required_files\": [{}],\n  \"delete_references\": {},\n  \"adjacency_requests\": {},\n  \"changed_files\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"next_commands\": {},\n  \"rules\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "map_topology_review_pack_ready" } else { "blocked" }),
        json_bool(map.flags.contains("review-only")),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|root| root.display().to_string()).as_deref()),
        json_optional_i64(new_province),
        json_optional_i64(delete_province),
        json_optional_str(rgb.map(rgb_string).as_deref()),
        json_optional_i64(state_id),
        required_files
            .iter()
            .map(supply_network_file_json)
            .collect::<Vec<_>>()
            .join(", "),
        json_array(&delete_references),
        json_array(&repeated_values(map, "adjacency").into_iter().map(str::to_string).collect::<Vec<_>>()),
        json_array(&map_topology_changed_files(new_province, delete_province, !repeated_values(map, "adjacency").is_empty())),
        blockers.len(),
        json_array(&blockers),
        json_array(&questions),
        json_array(&["hoi4skill map-topology-gate --input <plan> --manual-confirmed --require-passed".to_string()]),
        json_array(&[
            "new province requires unique RGB, definition row, province pixel evidence, and state assignment".to_string(),
            "adjacency endpoints, through province, and deleted province references must be indexed local evidence".to_string(),
            "topology plans never apply bitmap or CSV edits directly from AI output".to_string(),
        ])
    ))
}

fn map_runtime_gate_json(map: &ArgMap) -> Result<String, String> {
    let baseline = value(map, "baseline")
        .map(normalize_path)
        .transpose()?
        .filter(|path| path.exists())
        .map(|path| read_utf8_lossy(&path))
        .transpose()?
        .unwrap_or_default();
    let log_paths = ["error-log", "map-log", "setup-log"]
        .into_iter()
        .filter_map(|key| value(map, key).map(|value| (key, PathBuf::from(value))))
        .collect::<Vec<_>>();
    let mut findings = Vec::new();
    let mut blockers = Vec::new();
    if log_paths.is_empty() {
        blockers
            .push("map-runtime-gate requires --error-log, --map-log, or --setup-log".to_string());
    }
    for (kind, path) in &log_paths {
        if !path.exists() {
            blockers.push(format!("{kind} `{}` does not exist", path.display()));
            continue;
        }
        for line in read_utf8_lossy(path)?.lines() {
            if map_runtime_line_is_relevant(line) && !baseline.contains(line) {
                findings.push(format!("{kind}:{}", line.trim()));
            }
        }
    }
    if !findings.is_empty() {
        blockers.push(format!(
            "new map runtime errors detected: {}",
            findings.len()
        ));
    }
    let ok = blockers.is_empty();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.map_runtime_gate.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"log_count\": {},\n  \"new_error_count\": {},\n  \"new_errors\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"manual_smoke_checklist\": {},\n  \"rules\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "map_runtime_gate_ready" } else { "blocked" }),
        log_paths.len(),
        findings.len(),
        json_array(&findings),
        blockers.len(),
        json_array(&blockers),
        json_array(&[
            "launch HOI4 with the target mod and parent mod enabled".to_string(),
            "open the affected state/region and verify map mode, supply map mode, and air map mode".to_string(),
            "compare error.log/map.log/setup.log against the saved baseline".to_string(),
        ]),
        json_array(&[
            "new province/state/adjacency/strategic-region/supply runtime errors block release".to_string(),
            "baseline log lines are reported separately by the caller and do not block".to_string(),
        ])
    ))
}

fn strategic_region_plan_json(
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_roots: &[PathBuf],
    index: Option<&GameIndex>,
    map: &ArgMap,
) -> Result<String, String> {
    let (roots, _layered_scan) = map_data_roots(
        mod_root,
        game_root,
        dependency_roots,
        layered_scan_options_from_args(map)?,
    )?;
    let regions = scan_strategic_regions(&roots)?;
    let parent_region_files = roots
        .iter()
        .filter(|root| root.layer == "parent")
        .filter(|root| root.exists("map/strategicregions"))
        .count();
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if index.is_none() {
        blockers.push(
            "strategic-region-plan requires --game-root so province ids can be indexed".to_string(),
        );
    }
    if !dependency_roots.is_empty() && parent_region_files == 0 {
        blockers.push("parent mod strategicregions were not indexed; do not rewrite air regions from stale evidence".to_string());
    }
    blockers.extend(strategic_region_duplicate_province_blockers(&regions));
    let operations = strategic_region_operations(map, &regions, index);
    blockers.extend(
        operations
            .iter()
            .filter(|operation| operation.contains("\"ok\": false"))
            .map(|operation| {
                if operation.contains("province_not_indexed") {
                    "strategic region operation references an unindexed province".to_string()
                } else if operation.contains("region_not_found") {
                    "strategic region operation references an unknown region id".to_string()
                } else if operation.contains("name_conflict") {
                    "strategic region rename conflicts with an existing region name".to_string()
                } else {
                    "strategic region operation is incomplete".to_string()
                }
            }),
    );
    if operations.is_empty() {
        questions.push("Specify --region-id with --province, --move-province <province=region>, --name, or --weather-position <province>.".to_string());
    }
    let ok = blockers.is_empty();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.strategic_region_plan.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"region_count\": {},\n  \"regions\": [{}],\n  \"operations\": [{}],\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"changed_files\": {},\n  \"rules\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "strategic_region_plan_ready" } else { "blocked" }),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|root| root.display().to_string()).as_deref()),
        regions.len(),
        regions
            .iter()
            .take(40)
            .map(strategic_region_json)
            .collect::<Vec<_>>()
            .join(", "),
        operations.join(", "),
        blockers.len(),
        json_array(&blockers),
        json_array(&questions),
        json_array(&strategic_region_changed_files(&regions, map)),
        json_array(&[
            "a province cannot belong to two strategic regions in the effective local evidence set".to_string(),
            "region id and name changes must reference an indexed existing strategic region".to_string(),
            "weather or air-region requests must list affected province ids and remain review-only until runtime gates pass".to_string(),
            "missing parent-mod strategicregions evidence blocks submod edits based on stale templates".to_string(),
        ])
    ))
}

fn strategic_region_operations(
    map: &ArgMap,
    regions: &[StrategicRegionSummary],
    index: Option<&GameIndex>,
) -> Vec<String> {
    let mut out = Vec::new();
    let region_id = value(map, "region-id")
        .or_else(|| value(map, "region"))
        .and_then(parse_int);
    for province in repeated_values(map, "province") {
        out.push(strategic_region_operation_json(
            "add_province",
            parse_int(province),
            region_id,
            value(map, "name"),
            regions,
            index,
        ));
    }
    for raw in repeated_values(map, "move-province") {
        let values = collect_i64_from_text(raw);
        out.push(strategic_region_operation_json(
            "move_province",
            values.first().copied(),
            values.get(1).copied().or(region_id),
            None,
            regions,
            index,
        ));
    }
    if let Some(name) = value(map, "name") {
        out.push(strategic_region_operation_json(
            "rename_region",
            None,
            region_id,
            Some(name),
            regions,
            index,
        ));
    }
    for province in repeated_values(map, "weather-position") {
        out.push(strategic_region_operation_json(
            "weather_position_review",
            parse_int(province),
            region_id,
            None,
            regions,
            index,
        ));
    }
    out
}

fn strategic_region_changed_files(regions: &[StrategicRegionSummary], map: &ArgMap) -> Vec<String> {
    let region_id = value(map, "region-id")
        .or_else(|| value(map, "region"))
        .and_then(parse_int);
    regions
        .iter()
        .filter(|region| region_id.is_none() || region.id == region_id)
        .map(|region| region.file.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn supply_network_plan_json(
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_roots: &[PathBuf],
    index: Option<&GameIndex>,
    state_id: Option<i64>,
    map: &ArgMap,
) -> Result<String, String> {
    let (roots, _layered_scan) = map_data_roots(
        mod_root,
        game_root,
        dependency_roots,
        layered_scan_options_from_args(map)?,
    )?;
    let network_files = supply_network_file_evidence(&roots);
    let has_network_file = network_files.iter().any(|file| file.exists);
    let (target_states, parent_states, game_states) =
        layered_history_state_views(Some(mod_root), game_root, dependency_roots)?;
    let state_view = state_id.and_then(|id| {
        state_transaction_state_view(id, &target_states, &parent_states, &game_states)
    });
    let existing_supply_nodes = scan_existing_supply_nodes(&roots)?;
    let existing_railways = scan_existing_railway_lines(&roots)?;
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if index.is_none() {
        blockers.push(
            "supply-network-plan requires --game-root so province endpoints can be indexed"
                .to_string(),
        );
    }
    if !has_network_file {
        blockers.push(
            "no indexed railways.txt or supply_nodes.txt found in game, parent, or target roots"
                .to_string(),
        );
    }
    if repeated_values(map, "railway").is_empty()
        && repeated_values(map, "supply-node").is_empty()
        && repeated_values(map, "naval-base").is_empty()
        && repeated_values(map, "air-base").is_empty()
        && repeated_values(map, "infrastructure").is_empty()
    {
        questions.push("Specify --railway <from-to=level>, --supply-node <province>, --naval-base <province>, --air-base <level>, or --infrastructure <level>.".to_string());
        blockers.push("no supply-network operation was requested".to_string());
    }
    let mut operations = Vec::new();
    for railway in repeated_values(map, "railway") {
        operations.push(supply_network_railway_op(
            railway,
            index,
            &existing_railways,
            has_network_file,
        ));
    }
    for node in repeated_values(map, "supply-node") {
        operations.push(supply_network_supply_node_op(
            node,
            index,
            &existing_supply_nodes,
            has_network_file,
        ));
    }
    for province in repeated_values(map, "naval-base") {
        operations.push(supply_network_state_province_building_op(
            "naval_base",
            province,
            index,
            state_id,
            state_view.as_ref(),
        ));
    }
    for level in repeated_values(map, "air-base") {
        operations.push(supply_network_state_level_building_op(
            "air_base", level, index, state_id,
        ));
    }
    for level in repeated_values(map, "infrastructure") {
        operations.push(supply_network_state_level_building_op(
            "infrastructure",
            level,
            index,
            state_id,
        ));
    }
    blockers.extend(operations.iter().filter_map(|op| op.blocker.clone()));
    let changed_files = supply_network_changed_files(&operations);
    let ok = blockers.is_empty();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.supply_network_plan.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"state_id\": {},\n  \"network_files\": [{}],\n  \"operation_count\": {},\n  \"operations\": [\n{}\n  ],\n  \"changed_files\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"next_commands\": {},\n  \"rules\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "supply_network_plan_ready" } else { "blocked" }),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|root| root.display().to_string()).as_deref()),
        json_optional_i64(state_id),
        network_files
            .iter()
            .map(supply_network_file_json)
            .collect::<Vec<_>>()
            .join(", "),
        operations.len(),
        operations
            .iter()
            .map(supply_network_operation_json)
            .collect::<Vec<_>>()
            .join(",\n"),
        json_array(&changed_files),
        blockers.len(),
        json_array(&blockers),
        json_array(&questions),
        json_array(&["hoi4skill supply-network-apply --input <plan> --execute --final-check --require-passed".to_string()]),
        json_array(&[
            "railway endpoints and supply node provinces must be indexed local province ids".to_string(),
            "supply node province must not already exist in target, parent, or game supply_nodes.txt".to_string(),
            "naval base province must belong to the selected state when --state-id is supplied".to_string(),
            "network files are review-pack only until runtime/map release gates pass".to_string(),
        ])
    ))
}
