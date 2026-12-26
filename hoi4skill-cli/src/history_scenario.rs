use crate::*;
mod reports;

pub(crate) fn cmd_history_scenario_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
    let mut roots = vec![game_root.clone()];
    roots.extend(dependency_roots.iter().cloned());
    if let Some(root) = &mod_root {
        roots.push(root.clone());
    }

    let tag = value(&map, "tag")
        .map(str::to_string)
        .or_else(|| infer_history_scenario_tag(&text, &index))
        .unwrap_or_default();
    let enemy_tag = value(&map, "enemy-tag")
        .or_else(|| value(&map, "war-target"))
        .map(str::to_string)
        .or_else(|| infer_history_scenario_enemy_tag(&text, &index, &tag));
    let leader_name = value(&map, "leader-name").map(str::to_string);
    let leader_character = value(&map, "leader-character").map(str::to_string);
    let tech_year = option_i64(&map, "technology-year")
        .or_else(|| option_i64(&map, "tech-year"))
        .or_else(|| infer_history_scenario_year(&text))
        .unwrap_or(1936);
    let state_id = option_i64(&map, "state-id").or_else(|| first_labeled_number(&text, "state"));
    let state_query = value(&map, "state-name")
        .map(str::to_string)
        .or_else(|| infer_history_scenario_state_query(&text, &index));
    let mut state_roots = vec![game_root.clone()];
    state_roots.extend(dependency_roots.iter().cloned());
    let state_match = resolve_history_scenario_state(
        mod_root.as_deref(),
        &state_roots,
        &index,
        state_id,
        state_query.as_deref(),
    )?;
    let technologies = collect_history_scenario_technologies(&roots, tech_year, &index)?;
    let leader_matches = resolve_history_scenario_leader(
        &roots,
        &index,
        leader_name.as_deref(),
        leader_character.as_deref(),
    )?;
    let oob = resolve_history_scenario_oob(&roots, &tag, value(&map, "oob"))?;
    let war_template = find_history_scenario_war_template(&roots)?;

    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    let mut warnings = Vec::new();

    if tag.is_empty() {
        blockers.push("target country tag is not inferred; provide --tag".to_string());
    } else if !index.country_tags.contains(&tag) {
        blockers.push(format!("target country tag `{tag}` is not indexed"));
    }
    if let Some(enemy) = &enemy_tag {
        if !index.country_tags.contains(enemy) {
            blockers.push(format!("enemy country tag `{enemy}` is not indexed"));
        }
    } else if history_scenario_requests_war(&text) {
        blockers.push(
            "start-war request needs --enemy-tag or an inferred indexed enemy tag".to_string(),
        );
    }
    if state_match.is_none() {
        blockers.push("requested state is not verified by --state-id, history/states, or localised STATE_* evidence".to_string());
        questions.push(format!(
            "Which indexed state id should receive {} owner/controller and OOB deployment?",
            if tag.is_empty() { "<TAG>" } else { &tag }
        ));
    }
    if technologies.is_empty() {
        blockers.push(format!(
            "no indexed technologies with start_year/year `{tech_year}` were found"
        ));
    }
    if leader_name.is_some() || leader_character.is_some() {
        if leader_matches.is_empty() {
            blockers.push("requested leader is not verified in common/characters or legacy history leader blocks".to_string());
            questions.push("Provide the existing leader character id or authorize creating a new leader first.".to_string());
        }
    } else if history_scenario_requests_leader(&text) {
        blockers.push(
            "leader request needs --leader-name or --leader-character from indexed local evidence"
                .to_string(),
        );
        questions.push("Which indexed leader should become the active country leader?".to_string());
    } else {
        questions.push("Which leader should become the active country leader?".to_string());
    }
    if history_scenario_requests_war(&text) && war_template.is_none() {
        blockers.push(
            "no history/diplomacy war template was observed; do not invent start-war syntax"
                .to_string(),
        );
    }
    if oob.is_none() {
        blockers.push("no OOB id was supplied or discovered in target country history".to_string());
        questions.push("Which existing OOB should be moved into the verified state, or should a new OOB be explicitly created?".to_string());
    }
    if let Some(state) = &state_match {
        if state.province_sample.is_empty() {
            blockers.push(format!(
                "state `{}` has no province sample for OOB deployment location",
                state.id
            ));
        }
        if state.source != "local_mod" {
            warnings.push("state owner/controller change targets an inherited state; apply must require explicit override approval and changed-file copy evidence".to_string());
        }
    }

    let ok = blockers.is_empty();
    let planned_effects = history_scenario_planned_effects(
        &tag,
        enemy_tag.as_deref(),
        leader_matches.first(),
        state_match.as_ref(),
        tech_year,
        &technologies,
        oob.as_ref(),
    );
    let planned_files = history_scenario_planned_files(
        &tag,
        enemy_tag.as_deref(),
        state_match.as_ref(),
        oob.as_ref(),
    );
    let json = render_history_scenario_plan_json(HistoryScenarioPlanView {
        ok,
        game_root: &game_root,
        mod_root: mod_root.as_deref(),
        text: &text,
        tag: &tag,
        enemy_tag: enemy_tag.as_deref(),
        leader_name: leader_name.as_deref(),
        leader_character: leader_character.as_deref(),
        tech_year,
        state_query: state_query.as_deref(),
        state_match: state_match.as_ref(),
        technologies: &technologies,
        leader_matches: &leader_matches,
        oob: oob.as_ref(),
        war_template: war_template.as_deref(),
        planned_effects: &planned_effects,
        planned_files: &planned_files,
        blockers: &blockers,
        warnings: &warnings,
        questions: &questions,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_history_scenario_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            target_root
                .join(".hoi4skill")
                .join("history_scenario_apply")
        });
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("history-scenario-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("history-scenario-apply requires --final-check".to_string());
    }
    let evidence = report_status(&plan);
    if evidence.schema.as_deref() != Some("hoi4skill.history_scenario_plan.v1") {
        blockers.push("input is not a history-scenario-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("input plan is not ok; fix blockers before apply".to_string());
    }

    let tag = json_string_field(&plan, "tag").unwrap_or_default();
    let enemy_tag = json_string_field(&plan, "enemy_tag");
    let tech_year = history_scenario_json_i64_field(&plan, "technology_year").unwrap_or(1936);
    let state_id = history_scenario_json_i64_field(&plan, "id");
    let technologies = json_string_array_field(&plan, "technologies");
    let planned_effects = json_string_array_field(&plan, "planned_effects");
    let planned_files = json_string_array_field(&plan, "planned_files");
    let leader_id = first_history_scenario_leader_id(&plan);
    let oob_id = first_history_scenario_oob_id(&plan);

    if tag.is_empty() {
        blockers.push("input plan is missing target tag".to_string());
    }
    if state_id.is_none() {
        blockers.push("input plan is missing verified state id".to_string());
    }
    if technologies.is_empty() {
        blockers.push("input plan is missing verified technologies".to_string());
    }
    if leader_id.is_none() {
        blockers.push("input plan is missing verified leader id".to_string());
    }
    if oob_id.is_none() {
        blockers.push("input plan is missing verified OOB id".to_string());
    }
    if enemy_tag.is_some() && json_string_field(&plan, "war_template").is_none() {
        blockers.push("input plan is missing observed war template".to_string());
    }

    let prefix = value(&map, "prefix").unwrap_or("history_scenario");
    let write_plan = if blockers.is_empty() {
        history_scenario_apply_write_plan(HistoryScenarioApplyInput {
            prefix,
            target_root: &target_root,
            output_dir: &output_dir,
            input_plan: &input,
            tag: &tag,
            enemy_tag: enemy_tag.as_deref(),
            state_id,
            tech_year,
            technologies: &technologies,
            leader_id: leader_id.as_deref(),
            oob_id: oob_id.as_deref(),
            planned_files: &planned_files,
            planned_effects: &planned_effects,
        })
    } else {
        Vec::new()
    };

    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        for (_, path, _) in &write_plan {
            if path.exists() {
                blockers.push(format!(
                    "transaction target already exists and will not be overwritten: {}",
                    path.display()
                ));
            }
        }
    }
    if blockers.is_empty() {
        match write_history_scenario_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_history_scenario_files(&changed));
                blockers.push(
                    "history scenario transaction failed and rollback was attempted".to_string(),
                );
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }

    let ok = blockers.is_empty();
    let report = history_scenario_apply_json(
        &input,
        &target_root,
        &output_dir,
        ok,
        &changed_files,
        &blockers,
        &rollback_blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_history_transaction_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
    let mut roots = vec![game_root.clone()];
    roots.extend(dependency_roots.iter().cloned());
    if let Some(root) = &mod_root {
        roots.push(root.clone());
    }

    let tag = value(&map, "tag")
        .map(str::to_string)
        .or_else(|| infer_history_scenario_tag(&text, &index))
        .unwrap_or_default();
    let enemy_tag = value(&map, "enemy-tag")
        .or_else(|| value(&map, "war-target"))
        .map(str::to_string)
        .or_else(|| infer_history_scenario_enemy_tag(&text, &index, &tag));
    let leader_name = value(&map, "leader-name").map(str::to_string);
    let leader_character = value(&map, "leader-character").map(str::to_string);
    let tech_year = option_i64(&map, "technology-year")
        .or_else(|| option_i64(&map, "tech-year"))
        .or_else(|| infer_history_scenario_year(&text))
        .unwrap_or(1936);
    let state_id = option_i64(&map, "state-id").or_else(|| first_labeled_number(&text, "state"));
    let state_query = value(&map, "state-name")
        .map(str::to_string)
        .or_else(|| infer_history_scenario_state_query(&text, &index));
    let mut state_roots = vec![game_root.clone()];
    state_roots.extend(dependency_roots.iter().cloned());
    let state_match = resolve_history_scenario_state(
        mod_root.as_deref(),
        &state_roots,
        &index,
        state_id,
        state_query.as_deref(),
    )?;
    let technologies = collect_history_scenario_technologies(&roots, tech_year, &index)?;
    let leader_matches = resolve_history_scenario_leader(
        &roots,
        &index,
        leader_name.as_deref(),
        leader_character.as_deref(),
    )?;
    let oob = resolve_history_scenario_oob(&roots, &tag, value(&map, "oob"))?;
    let war_template = find_history_scenario_war_template(&roots)?;

    let mut blockers = Vec::new();
    if tag.is_empty() || !index.country_tags.contains(&tag) {
        blockers.push("country_history component missing indexed target tag".to_string());
    }
    if state_match.is_none() {
        blockers.push("state_history component missing verified state".to_string());
    }
    if technologies.is_empty() {
        blockers.push(format!(
            "country_history component missing indexed `{tech_year}` technologies"
        ));
    }
    if leader_name.is_some() || leader_character.is_some() {
        if leader_matches.is_empty() {
            blockers.push("country_history component missing verified leader".to_string());
        }
    } else if history_scenario_requests_leader(&text) {
        blockers.push(
            "country_history component missing explicit leader-name or leader-character"
                .to_string(),
        );
    }
    if oob.is_none() {
        blockers.push("oob component missing verified OOB id".to_string());
    }
    if let Some(enemy) = &enemy_tag {
        if !index.country_tags.contains(enemy) {
            blockers.push(format!(
                "diplomacy component enemy tag `{enemy}` is not indexed"
            ));
        }
        if war_template.is_none() {
            blockers.push("diplomacy component missing observed war template".to_string());
        }
    } else if history_scenario_requests_war(&text) {
        blockers.push("diplomacy component missing enemy tag".to_string());
    }
    if let Some(state) = &state_match {
        if state.province_sample.is_empty() {
            blockers.push("oob component missing province inside verified state".to_string());
        }
    }

    let ok = blockers.is_empty();
    let planned_effects = history_scenario_planned_effects(
        &tag,
        enemy_tag.as_deref(),
        leader_matches.first(),
        state_match.as_ref(),
        tech_year,
        &technologies,
        oob.as_ref(),
    );
    let planned_files = history_scenario_planned_files(
        &tag,
        enemy_tag.as_deref(),
        state_match.as_ref(),
        oob.as_ref(),
    );
    let json = render_history_transaction_plan_json(HistoryTransactionPlanView {
        ok,
        game_root: &game_root,
        mod_root: mod_root.as_deref(),
        text: &text,
        tag: &tag,
        enemy_tag: enemy_tag.as_deref(),
        tech_year,
        state_match: state_match.as_ref(),
        technologies: &technologies,
        leader_matches: &leader_matches,
        oob: oob.as_ref(),
        war_template: war_template.as_deref(),
        planned_effects: &planned_effects,
        planned_files: &planned_files,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_history_transaction_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    let transaction =
        TransactionEvidence::check(&plan, &mut blockers, "history transaction plan is not ok");
    for component in ["country_history", "state_history", "oob", "diplomacy"] {
        if !transaction.ready(component) {
            blockers.push(format!(
                "history transaction component `{component}` is not ready"
            ));
        }
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::HistoryTransactionAudit {
        schema: "hoi4skill.history_transaction_audit.v1",
        ok,
        status: if ok {
            "history_transaction_ok"
        } else {
            "blocked"
        },
        input: &input.to_string_lossy(),
        blockers: &blockers,
        rule: "country/state/OOB/diplomacy components must all be ready before a \
            start-date transaction can apply",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_history_startdate_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let taxonomy_text = value(&map, "taxonomy")
        .map(normalize_path)
        .transpose()?
        .map(|path| try_read_utf8_lossy(&path).map(|text| (path, text)))
        .transpose()?;
    let mut blockers = Vec::new();
    let transaction =
        TransactionEvidence::check(&plan, &mut blockers, "history transaction plan is not ok");
    for component in ["country_history", "state_history", "oob"] {
        if !transaction.ready(component) {
            blockers.push(format!("start-date component `{component}` is not ready"));
        }
    }
    if transaction.enemy_tag.is_some() && !transaction.ready("diplomacy") {
        blockers.push("diplomacy component is not ready for start-war request".to_string());
    }
    let planned_files = json_string_array_field(&plan, "planned_files");
    for required in ["history/countries", "history/states", "history/units"] {
        if !planned_files.iter().any(|file| file.contains(required)) {
            blockers.push(format!("planned_files missing `{required}` surface"));
        }
    }
    if json_string_array_field(&plan, "technologies").is_empty() {
        blockers.push("history transaction has no verified technology list".to_string());
    }
    if first_history_scenario_oob_id(&plan).is_none() {
        blockers.push("history transaction has no verified OOB id".to_string());
    }
    if first_history_scenario_leader_id(&plan).is_none() {
        blockers.push("history transaction has no verified leader id".to_string());
    }
    if let Some((taxonomy_path, taxonomy)) = &taxonomy_text {
        if json_schema_name(taxonomy).as_deref() != Some("hoi4skill.unit_taxonomy.v1") {
            blockers.push(format!(
                "taxonomy `{}` is not a unit-taxonomy report",
                taxonomy_path.display()
            ));
        }
        if json_string_values_for_field(taxonomy, "class")
            .iter()
            .any(|class| class == "special_or_unknown")
            && !map.flags.contains("allow-unknown-units")
        {
            blockers.push("unit taxonomy contains special_or_unknown entries; confirm unit classes before OOB apply".to_string());
        }
    } else {
        blockers
            .push("missing --taxonomy built from local game/parent unit definitions".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::HistoryStartdateGate {
        schema: "hoi4skill.history_startdate_gate.v1",
        ok,
        status: if ok {
            "history_startdate_ready"
        } else {
            "blocked"
        },
        input: &input.to_string_lossy(),
        taxonomy: taxonomy_text
            .as_ref()
            .map(|(path, _)| path.to_string_lossy())
            .as_deref(),
        planned_files: &planned_files,
        blockers: &blockers,
        rules: &[
            "country/history, state/history, OOB, technology, and diplomacy \
            evidence must be in one transaction before apply",
            "unit taxonomy must come from local game/parent/target code; do not \
            hardcode parent-mod special units",
            "OOB deployment must use province evidence from the verified target state",
        ],
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_startdate_closure_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let reports = repeated_values(&map, "report")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let mut report_texts = Vec::new();
    for report in &reports {
        report_texts.push((report.clone(), try_read_utf8_lossy(report)?));
    }

    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    let transaction =
        TransactionEvidence::check(&plan, &mut blockers, "history transaction plan is not ok");
    for component in ["country_history", "state_history", "oob"] {
        if !transaction.ready(component) {
            blockers.push(format!(
                "start-date core component `{component}` is not ready"
            ));
        }
    }
    if transaction.enemy_tag.is_some() && !transaction.ready("diplomacy") {
        blockers.push("diplomacy start-war component is not ready".to_string());
    }
    if json_string_array_field(&plan, "technologies").is_empty() {
        blockers.push("technology list is missing from history transaction".to_string());
    }
    if first_history_scenario_leader_id(&plan).is_none() {
        blockers.push("active leader evidence is missing from history transaction".to_string());
    }
    if first_history_scenario_oob_id(&plan).is_none() {
        blockers.push("OOB evidence is missing from history transaction".to_string());
    }

    let has_air_oob = report_texts
        .iter()
        .any(|(_, text)| startdate_report_has_kind(text, "air"));
    let has_naval_oob = report_texts
        .iter()
        .any(|(_, text)| startdate_report_has_kind(text, "naval"));
    let has_bookmark = report_texts
        .iter()
        .any(|(_, text)| text.contains("bookmark") || text.contains("common/bookmarks"));
    let has_stockpile = report_texts.iter().any(|(_, text)| {
        text.contains("stockpile")
            || json_schema_name(text).as_deref() == Some("hoi4skill.technology_equipment_plan.v1")
            || text.contains("\"equipment\"")
    });

    if map.flags.contains("require-air-oob") && !has_air_oob {
        blockers.push("required air OOB report is missing".to_string());
    }
    if map.flags.contains("require-naval-oob") && !has_naval_oob {
        blockers.push("required naval OOB report is missing".to_string());
    }
    if map.flags.contains("require-bookmark") && !has_bookmark {
        blockers.push("required bookmark/common plan report is missing".to_string());
    } else if !has_bookmark {
        warnings.push("bookmark plan not supplied; scenario is start-date ready but bookmark UI is not closed".to_string());
    }
    if map.flags.contains("require-stockpile") && !has_stockpile {
        blockers.push("required stockpile/equipment report is missing".to_string());
    }

    let ok = blockers.is_empty();
    let json = render_startdate_closure_plan_json(
        ok,
        &input,
        &reports,
        &plan,
        has_air_oob,
        has_naval_oob,
        has_bookmark,
        has_stockpile,
        &warnings,
        &blockers,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_history_transaction_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            target_root
                .join(".hoi4skill")
                .join("history_transaction_apply")
        });
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("history-transaction-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("history-transaction-apply requires --final-check".to_string());
    }
    let transaction =
        TransactionEvidence::check(&plan, &mut blockers, "input transaction plan is not ok");
    let tag = json_string_field(&plan, "tag").unwrap_or_default();
    let enemy_tag = transaction.enemy_tag;
    let tech_year = history_scenario_json_i64_field(&plan, "technology_year").unwrap_or(1936);
    let state_id = history_scenario_json_i64_field(&plan, "id");
    let technologies = json_string_array_field(&plan, "technologies");
    let planned_effects = json_string_array_field(&plan, "planned_effects");
    let planned_files = json_string_array_field(&plan, "planned_files");
    let leader_id = first_history_scenario_leader_id(&plan);
    let oob_id = first_history_scenario_oob_id(&plan);
    if tag.is_empty() || state_id.is_none() || technologies.is_empty() || oob_id.is_none() {
        blockers
            .push("transaction plan is missing tag/state/technologies/OOB evidence".to_string());
    }
    if !planned_files
        .iter()
        .any(|file| file.contains("history/countries"))
    {
        blockers.push("transaction plan is missing country history file component".to_string());
    }
    let write_plan = if blockers.is_empty() {
        history_scenario_apply_write_plan(HistoryScenarioApplyInput {
            prefix: "history_transaction",
            target_root: &target_root,
            output_dir: &output_dir,
            input_plan: &input,
            tag: &tag,
            enemy_tag: enemy_tag.as_deref(),
            state_id,
            tech_year,
            technologies: &technologies,
            leader_id: leader_id.as_deref(),
            oob_id: oob_id.as_deref(),
            planned_files: &planned_files,
            planned_effects: &planned_effects,
        })
    } else {
        Vec::new()
    };
    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        for (_, path, _) in &write_plan {
            if path.exists() {
                blockers.push(format!(
                    "transaction target already exists and will not be overwritten: {}",
                    path.display()
                ));
            }
        }
    }
    if blockers.is_empty() {
        match write_history_scenario_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_history_scenario_files(&changed));
                blockers.push("history transaction failed and rollback was attempted".to_string());
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }
    let ok = blockers.is_empty();
    let report = history_transaction_apply_json(
        &input,
        &target_root,
        &output_dir,
        ok,
        &changed_files,
        &blockers,
        &rollback_blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct TransactionEvidence {
    schema: Option<String>,
    ok: Option<bool>,
    enemy_tag: Option<String>,
    components: Vec<ComponentEvidence>,
}

#[derive(serde::Deserialize)]
struct ComponentEvidence {
    component: String,
    status: String,
}

impl TransactionEvidence {
    fn check(plan: &str, blockers: &mut Vec<String>, failure: &str) -> Self {
        let evidence: Self = report_input::fields(plan);
        if evidence.schema.as_deref() != Some("hoi4skill.history_transaction_plan.v1") {
            blockers.push("input is not a history-transaction-plan report".to_string());
        }
        if evidence.ok != Some(true) {
            blockers.push(failure.to_string());
        }
        evidence
    }

    fn ready(&self, name: &str) -> bool {
        self.components
            .iter()
            .any(|row| row.component == name && row.status == "ready")
    }
}
