use crate::*;

pub(crate) fn cmd_oob_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = value(&map, "text").unwrap_or("");
    let tag = require_value(&map, "tag")?;
    let index = optional_history_index(&map)?;
    let oob_id = value(&map, "id")
        .map(str::to_string)
        .unwrap_or_else(|| format!("{tag}_generated_oob"));
    let sub_units = repeated_values(&map, "sub-unit")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let equipment = repeated_values(&map, "equipment")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if let Some(index) = &index {
        validate_country_tag(index, &tag, &mut blockers);
        for sub_unit in &sub_units {
            if !index.sub_units.contains(sub_unit) {
                blockers.push(format!("sub-unit `{sub_unit}` is not indexed"));
            }
        }
        for item in &equipment {
            if !index.equipment_types.contains(item) {
                blockers.push(format!("equipment type `{item}` is not indexed"));
            }
        }
    } else {
        questions.push("provide --game-root before final OOB writing so sub-units and equipment can be indexed".to_string());
    }
    if sub_units.is_empty() && text.contains("部队") {
        questions
            .push("which indexed sub-unit or division template should the OOB use?".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"tag\": {},\n  \"text\": {},\n  \"oob_id\": {},\n  \"sub_units\": {},\n  \"equipment\": {},\n  \"planned_files\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.oob_plan.v1"),
        json_bool(ok),
        json_str(if ok { "oob_plan_ready" } else { "blocked" }),
        json_str(&tag),
        json_str(text),
        json_str(&oob_id),
        json_array(&sub_units),
        json_array(&equipment),
        json_array(&[
            format!("history/units/{oob_id}.txt"),
            format!("history/countries/<TAG>.txt load_oob = \"{oob_id}\""),
        ]),
        json_array(&blockers),
        json_array(&questions),
        json_str("OOB plans may reference only indexed sub-units, equipment, and explicit load_oob IDs; do not guess division template syntax")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_oob_relocation_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root")
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| "missing --mod-root".to_string())?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&target_root), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
    let mut roots = vec![target_root.clone()];
    roots.extend(dependency_roots.iter().cloned());
    roots.push(game_root.clone());

    let tag = value(&map, "tag")
        .map(str::to_string)
        .or_else(|| infer_oob_relocation_tag(&text, &index))
        .unwrap_or_default();
    let oob_id = value(&map, "oob")
        .or_else(|| value(&map, "id"))
        .map(str::to_string)
        .unwrap_or_default();
    let target_state_id = option_i64(&map, "target-state-id")
        .or_else(|| option_i64(&map, "state-id"))
        .or_else(|| resolve_oob_state_id_by_text(&text, &index));
    let source_state_id = option_i64(&map, "source-state-id");
    let target_state = target_state_id.and_then(|id| oob_state_provinces_from_roots(&roots, id));
    let source_state = source_state_id.and_then(|id| oob_state_provinces_from_roots(&roots, id));
    let division_name = value(&map, "division-name")
        .map(str::to_string)
        .or_else(|| infer_oob_division_name(&text))
        .unwrap_or_else(|| format!("{tag}_generated_division"));
    let division_count = option_i64(&map, "division-count")
        .or_else(|| infer_oob_division_count(&text))
        .unwrap_or(1);
    let regiments = oob_regiment_plan(&map, &text, &index);
    let oob_source = if oob_id.is_empty() {
        None
    } else {
        find_oob_source_file(&roots, &oob_id)?
    };
    let target_oob_file = target_root
        .join("history")
        .join("units")
        .join(if oob_id.is_empty() {
            "<verified_oob>.txt".to_string()
        } else {
            format!("{oob_id}.txt")
        });

    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if tag.is_empty() {
        blockers.push("target country tag is not inferred; provide --tag".to_string());
    } else {
        validate_country_tag(&index, &tag, &mut blockers);
    }
    if oob_id.is_empty() {
        blockers.push(
            "OOB id is not inferred; provide --oob or --id from indexed local evidence".to_string(),
        );
    }
    if oob_source.is_none() {
        blockers.push(format!(
            "OOB `{oob_id}` was not found in target, dependency, or game history/units"
        ));
    }
    if target_state_id.is_none() {
        blockers.push(
            "target state is not verified; provide --target-state-id or indexed state localisation"
                .to_string(),
        );
    }
    if target_state
        .as_ref()
        .is_none_or(|state| state.provinces.is_empty())
    {
        blockers
            .push("target state has no verified province IDs for OOB location rewrite".to_string());
    }
    if division_count <= 0 {
        blockers.push("division-count must be positive".to_string());
    }
    for regiment in &regiments {
        if !index.sub_units.contains(&regiment.sub_unit) {
            blockers.push(format!(
                "sub-unit `{}` is not indexed; cannot write division_template regiments",
                regiment.sub_unit
            ));
        }
        if regiment.count <= 0 {
            blockers.push(format!(
                "sub-unit `{}` count must be positive",
                regiment.sub_unit
            ));
        }
    }
    if regiments.is_empty() {
        questions.push(
            "Which indexed battalions should the division template use? Provide --regiment <indexed_sub_unit>=<count>."
                .to_string(),
        );
    }

    let ok = blockers.is_empty();
    let report = oob_relocation_plan_json(OobRelocationPlanView {
        ok,
        tag: &tag,
        text: &text,
        target_root: &target_root,
        oob_id: &oob_id,
        oob_source: oob_source.as_ref(),
        target_oob_file: &target_oob_file,
        target_state: target_state.as_ref(),
        source_state: source_state.as_ref(),
        division_name: &division_name,
        division_count,
        regiments: &regiments,
        blockers: &blockers,
        questions: &questions,
    });
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_oob_relocation_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("oob-relocation-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("oob-relocation-apply requires --final-check".to_string());
    }
    if !plan.contains("\"schema\": \"hoi4skill.oob_relocation_plan.v1\"") {
        blockers.push("input is not an oob-relocation-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("input plan is not ok; fix blockers before apply".to_string());
    }
    let target_root = json_string_field(&plan, "target_root")
        .map(|path| normalize_path(&path))
        .transpose()?;
    let source_file = json_string_field(&plan, "source_file_abs")
        .map(|path| normalize_path(&path))
        .transpose()?;
    let target_file = json_string_field(&plan, "target_file_abs")
        .map(|path| normalize_path(&path))
        .transpose()?;
    let target_provinces = oob_json_i64_array_field(&plan, "target_provinces");
    let source_provinces = oob_json_i64_array_field(&plan, "source_provinces");
    let division_name = json_string_field(&plan, "division_name").unwrap_or_default();
    let division_count = oob_json_i64_field(&plan, "division_count").unwrap_or(0);
    let regiments = oob_regiments_from_plan_json(&plan);

    if target_root.is_none() {
        blockers.push("input plan is missing target_root".to_string());
    }
    if source_file.is_none() {
        blockers.push("input plan is missing source_file_abs".to_string());
    }
    if target_file.is_none() {
        blockers.push("input plan is missing target_file_abs".to_string());
    }
    if target_provinces.is_empty() {
        blockers.push("input plan is missing target_provinces".to_string());
    }
    if division_name.is_empty() {
        blockers.push("input plan is missing division_name".to_string());
    }
    if division_count <= 0 {
        blockers.push("input plan division_count must be positive".to_string());
    }
    if regiments.is_empty() {
        blockers.push("input plan is missing regiment definitions".to_string());
    }

    let mut changed_files = Vec::new();
    let mut backup_file = None;
    if blockers.is_empty() {
        let target_root = target_root.as_ref().unwrap();
        let source_file = source_file.as_ref().unwrap();
        let target_file = target_file.as_ref().unwrap();
        if !target_file.starts_with(target_root) {
            blockers.push("target_file_abs is outside target_root".to_string());
        } else {
            match apply_oob_relocation_file(
                source_file,
                target_file,
                target_root,
                &target_provinces,
                &source_provinces,
                &division_name,
                division_count,
                &regiments,
            ) {
                Ok(report) => {
                    backup_file = report.backup_file;
                    changed_files = report.changed_files;
                }
                Err(err) => blockers.push(err.to_string()),
            }
        }
    }

    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"changed_files\": {},\n  \"backup_file\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.oob_relocation_apply.v1"),
        json_bool(ok),
        json_str(if ok { "oob_relocation_applied" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_array(&changed_files),
        json_optional_str(backup_file.as_deref()),
        json_array(&blockers),
        json_str("OOB rewrite is performed by Rust after province and sub-unit validation; AI must not directly edit history/units")
    );
    write_or_print(&json, value(&map, "output"))?;
    if !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_tech_equipment_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let index = history_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let text = value(&map, "text").unwrap_or("");
    let technologies = repeated_values(&map, "technology")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let equipment = repeated_values(&map, "equipment")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    validate_country_tag(&index, &tag, &mut blockers);
    for tech in &technologies {
        if !index.technologies.contains(tech) {
            blockers.push(format!("technology `{tech}` is not indexed"));
        }
    }
    for item in &equipment {
        if !index.equipment_types.contains(item) {
            blockers.push(format!("equipment type `{item}` is not indexed"));
        }
    }
    if technologies.is_empty() && equipment.is_empty() {
        blockers.push("missing --technology or --equipment".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"tag\": {},\n  \"text\": {},\n  \"technologies\": {},\n  \"equipment\": {},\n  \"operations\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.tech_equipment_plan.v1"),
        json_bool(ok),
        json_str(if ok { "tech_equipment_plan_ready" } else { "blocked" }),
        json_str(&tag),
        json_str(text),
        json_array(&technologies),
        json_array(&equipment),
        json_array(&tech_equipment_operations(&technologies, &equipment)),
        json_array(&blockers),
        json_str("technology and equipment stockpile plans must use indexed technology and equipment IDs before country history or focus effects are assembled")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_history_country_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let index = history_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let capital = option_i64(&map, "capital")
        .or_else(|| option_i64(&map, "capital-province-id"))
        .ok_or_else(|| "missing --capital".to_string())?;
    let ruling_party = value(&map, "ruling-party").map(str::to_string);
    let oob = value(&map, "oob").map(str::to_string);
    let mut blockers = Vec::new();
    validate_country_tag(&index, &tag, &mut blockers);
    if !index.province_ids.contains(&capital) {
        blockers.push(format!(
            "capital `{capital}` is not indexed as a province id"
        ));
    }
    if index.state_ids.contains(&capital) {
        blockers.push(format!(
            "capital `{capital}` also matches a state id; country history capital expects a province id"
        ));
    }
    if let Some(party) = &ruling_party {
        if !index.ideologies.contains(party) {
            blockers.push(format!("ruling party ideology `{party}` is not indexed"));
        }
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"tag\": {},\n  \"capital_province_id\": {},\n  \"ruling_party\": {},\n  \"oob\": {},\n  \"planned_file\": {},\n  \"operations\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.history_country_plan.v1"),
        json_bool(ok),
        json_str(if ok { "history_country_plan_ready" } else { "blocked" }),
        json_str(&tag),
        capital,
        json_optional_str(ruling_party.as_deref()),
        json_optional_str(oob.as_deref()),
        json_str(&format!("history/countries/{tag}.txt or changed-only patch")),
        json_array(&history_country_operations(
            capital,
            ruling_party.as_deref(),
            oob.as_deref(),
        )),
        json_array(&blockers),
        json_str("country history plans verify capital as a province id and avoid full-file copies unless explicitly authorized")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn optional_history_index(map: &ArgMap) -> Result<Option<GameIndex>, String> {
    value(map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|root| {
            let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
            let mod_paths =
                dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
            build_game_index_with_mod_paths(&root, &mod_paths)
        })
        .transpose()
        .map_err(String::from)
}

fn oob_regiment_plan(map: &ArgMap, text: &str, index: &GameIndex) -> Vec<OobRegimentSpec> {
    let explicit = repeated_values(map, "regiment")
        .into_iter()
        .filter_map(parse_oob_regiment_arg)
        .collect::<Vec<_>>();
    if !explicit.is_empty() {
        return explicit;
    }
    dynamic_oob_regiment_plan(index, text)
}

fn history_index(map: &ArgMap) -> Result<GameIndex, String> {
    optional_history_index(map)?.ok_or_else(|| "missing --game-root".to_string())
}
