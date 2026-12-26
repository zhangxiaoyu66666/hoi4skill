use crate::*;

pub(crate) fn cmd_unit_taxonomy_build(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
    let mut roots = vec![game_root.clone()];
    roots.extend(dependency_roots);
    let entries = build_unit_taxonomy_entries(&roots, &index)?;
    let blockers = unit_taxonomy_blockers(&entries);
    let ok = blockers.is_empty();
    let json = render_unit_taxonomy_json(&game_root, mod_root.as_deref(), &entries, &blockers);
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_unit_intent_classify(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let taxonomy_path = normalize_path(&require_value(&map, "taxonomy")?)?;
    let text = history_plan_input_text(&map)?;
    let taxonomy = read_utf8_lossy(&taxonomy_path)?;
    let entries = parse_unit_taxonomy_entries(&taxonomy);
    let matches = classify_unit_intent_matches(&entries, &text);
    let blockers = unit_intent_blockers(&matches);
    let ok = blockers.is_empty();
    let json = render_unit_intent_json(&taxonomy_path, &text, &matches, &blockers);
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_oob_template_resolve(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let (taxonomy_source, entries) = if let Some(raw) = value(&map, "taxonomy") {
        let taxonomy_path = normalize_path(raw)?;
        let taxonomy = read_utf8_lossy(&taxonomy_path)?;
        if !taxonomy.contains("\"schema\": \"hoi4skill.unit_taxonomy.v1\"") {
            return Err("input is not a unit taxonomy report".to_string());
        }
        (
            taxonomy_path.display().to_string(),
            parse_unit_taxonomy_entries(&taxonomy),
        )
    } else {
        let game_root = normalize_path(&require_value(&map, "game-root")?)?;
        let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
        let dependency_roots =
            dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
        let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
        let mut roots = vec![game_root.clone()];
        roots.extend(dependency_roots);
        (
            format!("built_from:{}", game_root.display()),
            build_unit_taxonomy_entries(&roots, &index)?,
        )
    };
    let kind = classify_oob_kind_from_taxonomy(&entries, &text);
    let matches = classify_unit_intent_matches(&entries, &text);
    let specs = division_specs_from_text(&entries, &text);
    let regiments = specs
        .iter()
        .filter(|spec| matches!(spec.class.as_str(), "line_battalion" | "special_forces"))
        .cloned()
        .collect::<Vec<_>>();
    let support = specs
        .iter()
        .filter(|spec| spec.class == "support_company")
        .cloned()
        .collect::<Vec<_>>();
    let unknown_matches = matches
        .iter()
        .filter(|entry| entry.class == "special_or_unknown")
        .map(|entry| entry.id.clone())
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if matches.is_empty() {
        blockers.push("no indexed unit aliases matched request text".to_string());
        questions.push(
            "Which indexed parent/target unit or equipment template should this OOB use?"
                .to_string(),
        );
    }
    if !unknown_matches.is_empty() {
        blockers.push(format!(
            "matched units require user classification before OOB writing: {}",
            unknown_matches.join(", ")
        ));
        questions.push("Classify matched special units as line_battalion, support_company, air_wing, or naval_ship before apply.".to_string());
    }
    if kind == "land" && regiments.is_empty() {
        blockers.push(
            "land OOB template requires at least one indexed line battalion or special forces unit"
                .to_string(),
        );
    }
    if kind == "air" {
        questions.push(
            "Run air-oob-plan with indexed aircraft equipment, province, and amount.".to_string(),
        );
    } else if kind == "naval" {
        questions.push(
            "Run naval-oob-plan with indexed ship equipment, base province, and amount."
                .to_string(),
        );
    } else if kind == "unknown" {
        blockers
            .push("OOB kind is ambiguous; choose land, air, or naval before writing".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"taxonomy\": {},\n  \"text\": {},\n  \"kind\": {},\n  \"matches\": {},\n  \"regiments\": {},\n  \"support\": {},\n  \"questions\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"rules\": {}\n}}\n",
        json_str("hoi4skill.oob_template_resolve.v1"),
        json_bool(ok),
        json_str(if ok { "oob_template_resolved" } else { "needs_user_confirmation" }),
        json_str(&taxonomy_source),
        json_str(&text),
        json_str(&kind),
        unit_entries_json(&matches),
        division_specs_json(&regiments),
        division_specs_json(&support),
        json_array(&questions),
        json_array(&blockers),
        json_array(&oob_template_next_commands(&kind)),
        json_array(&[
            "unit aliases are read from indexed game/parent/target common/units and localisation evidence".to_string(),
            "do not hard-code parent-mod unit names; unknown or ambiguous custom units require user classification".to_string(),
            "air and naval OOB requests must use typed OOB plans, not land division-template writers".to_string(),
        ])
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_unit_taxonomy_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let taxonomy_path = normalize_path(&require_value(&map, "taxonomy")?)?;
    let taxonomy = read_utf8_lossy(&taxonomy_path)?;
    let entries = parse_unit_taxonomy_entries(&taxonomy);
    let mut blockers = Vec::new();
    if !taxonomy.contains("\"schema\": \"hoi4skill.unit_taxonomy.v1\"") {
        blockers.push("input is not a unit taxonomy report".to_string());
    }
    if entries.is_empty() {
        blockers.push("unit taxonomy has no indexed sub-units".to_string());
    }
    blockers.extend(unit_taxonomy_blockers(&entries));
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"taxonomy\": {},\n  \"unit_count\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.unit_taxonomy_audit.v1"),
        json_bool(ok),
        json_str(if ok { "unit_taxonomy_ok" } else { "blocked" }),
        json_str(&taxonomy_path.display().to_string()),
        entries.len(),
        json_array(&blockers),
        json_str("unit taxonomy must be built from indexed game/parent/target unit definitions; unknown classes require user confirmation before OOB writing")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_division_template_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let taxonomy_path = normalize_path(&require_value(&map, "taxonomy")?)?;
    let text = history_plan_input_text(&map)?;
    let taxonomy = read_utf8_lossy(&taxonomy_path)?;
    let entries = parse_unit_taxonomy_entries(&taxonomy);
    let name = value(&map, "name")
        .map(str::to_string)
        .or_else(|| infer_division_template_name(&text))
        .unwrap_or_else(|| "generated_division_template".to_string());
    let mut blockers = Vec::new();
    if !taxonomy.contains("\"schema\": \"hoi4skill.unit_taxonomy.v1\"") {
        blockers.push("input is not a unit taxonomy report".to_string());
    }
    let specs = division_specs_from_text(&entries, &text);
    let regiments = specs
        .iter()
        .filter(|spec| matches!(spec.class.as_str(), "line_battalion" | "special_forces"))
        .cloned()
        .collect::<Vec<_>>();
    let support = specs
        .iter()
        .filter(|spec| spec.class == "support_company")
        .cloned()
        .collect::<Vec<_>>();
    let unknown = specs
        .iter()
        .filter(|spec| spec.class == "special_or_unknown")
        .map(|spec| spec.sub_unit.clone())
        .collect::<Vec<_>>();
    if specs.is_empty() {
        blockers.push("no indexed unit aliases matched division template text".to_string());
    }
    if regiments.is_empty() {
        blockers.push(
            "division template requires at least one line battalion or special forces battalion"
                .to_string(),
        );
    }
    if !unknown.is_empty() {
        blockers.push(format!(
            "cannot write unknown unit classes into a division template: {}",
            unknown.join(", ")
        ));
    }
    let regiment_slots: i64 = regiments.iter().map(|spec| spec.count).sum();
    let support_slots: i64 = support.iter().map(|spec| spec.count).sum();
    if regiment_slots > 25 {
        blockers.push(format!(
            "division template has {regiment_slots} regiment slots; maximum supported writer layout is 25"
        ));
    }
    if support_slots > 5 {
        blockers.push(format!(
            "division template has {support_slots} support companies; maximum supported writer layout is 5"
        ));
    }
    let ok = blockers.is_empty();
    let json = render_division_template_plan_json(
        &taxonomy_path,
        &text,
        &name,
        &regiments,
        &support,
        &blockers,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_division_template_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !plan.contains("\"schema\": \"hoi4skill.division_template_plan.v1\"") {
        blockers.push("input is not a division-template-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("division template plan is not ok".to_string());
    }
    let regiments = division_specs_from_plan_json(&plan, "regiments");
    let support = division_specs_from_plan_json(&plan, "support");
    if regiments.is_empty() {
        blockers.push("division template plan has no regiments".to_string());
    }
    if regiments.iter().any(|spec| spec.class == "support_company") {
        blockers.push("support company appears in regiments".to_string());
    }
    if support
        .iter()
        .any(|spec| matches!(spec.class.as_str(), "line_battalion" | "special_forces"))
    {
        blockers.push("line battalion appears in support".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.division_template_audit.v1"),
        json_bool(ok),
        json_str(if ok { "division_template_ok" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_array(&blockers),
        json_str("regiments and support must remain separated before division_template code is assembled")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_division_template_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let oob = require_value(&map, "oob")?;
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("division-template-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("division-template-apply requires --final-check".to_string());
    }
    if !plan.contains("\"schema\": \"hoi4skill.division_template_plan.v1\"") {
        blockers.push("input is not a division-template-plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("division template plan is not ok".to_string());
    }
    let name = json_string_field(&plan, "division_name").unwrap_or_default();
    let regiments = division_specs_from_plan_json(&plan, "regiments");
    let support = division_specs_from_plan_json(&plan, "support");
    if name.is_empty() {
        blockers.push("division template plan is missing division_name".to_string());
    }
    if regiments.is_empty() {
        blockers.push("division template plan is missing regiments".to_string());
    }
    let target_file = mod_root
        .join("history")
        .join("units")
        .join(format!("{oob}.txt"));
    let mut changed_files = Vec::new();
    if blockers.is_empty() {
        if target_file.exists() {
            let existing = read_utf8_lossy(&target_file)?;
            if existing.contains(&format!("name = \"{name}\""))
                || existing.contains(&format!("division_template = \"{name}\""))
            {
                blockers.push(format!(
                    "division template `{name}` already appears in {}",
                    target_file.display()
                ));
            }
        }
        if blockers.is_empty() {
            fs::create_dir_all(target_file.parent().unwrap())
                .map_err(|e| format!("create {}: {e}", target_file.display()))?;
            let mut text = if target_file.exists() {
                read_utf8_lossy(&target_file)?
            } else {
                String::new()
            };
            if !text.ends_with('\n') && !text.is_empty() {
                text.push('\n');
            }
            text.push('\n');
            text.push_str(&render_division_template_code(&name, &regiments, &support));
            fs::write(&target_file, text)
                .map_err(|e| format!("write {}: {e}", target_file.display()))?;
            changed_files.push(target_file.display().to_string());
        }
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.division_template_apply.v1"),
        json_bool(ok),
        json_str(if ok { "division_template_applied" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_array(&changed_files),
        json_array(&blockers),
        json_str("Rust writer assembles division_template only after taxonomy class separation and final-check gate")
    );
    write_or_print(&json, value(&map, "output"))?;
    if !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_oob_kind_classify(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let taxonomy = value(&map, "taxonomy").map(normalize_path).transpose()?;
    let kind = if let Some(path) = &taxonomy {
        let entries = parse_unit_taxonomy_entries(&read_utf8_lossy(path)?);
        classify_oob_kind_from_taxonomy(&entries, &text)
    } else {
        classify_oob_kind_from_text(&text)
    };
    let blockers = if kind == "unknown" {
        vec!["OOB kind is ambiguous; choose land, air, or naval before writing".to_string()]
    } else {
        Vec::new()
    };
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"text\": {},\n  \"kind\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.oob_kind_classify.v1"),
        json_bool(ok),
        json_str(if ok { "oob_kind_classified" } else { "needs_user_confirmation" }),
        json_str(&text),
        json_str(&kind),
        json_array(&blockers),
        json_str("air and naval OOB requests must not be routed to land division writers")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_air_oob_plan(args: &[String]) -> Result<(), String> {
    cmd_typed_oob_plan(args, "air")
}

pub(crate) fn cmd_naval_oob_plan(args: &[String]) -> Result<(), String> {
    cmd_typed_oob_plan(args, "naval")
}

pub(crate) fn cmd_oob_kind_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("oob_kind_apply"));
    let plan = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("oob-kind-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("oob-kind-apply requires --final-check".to_string());
    }
    if !plan.contains("\"schema\": \"hoi4skill.typed_oob_plan.v1\"")
        && !plan.contains("\"schema\": \"hoi4skill.oob_kind_classify.v1\"")
    {
        blockers.push("input is not an OOB kind or typed OOB plan report".to_string());
    }
    if !plan.contains("\"ok\": true") {
        blockers.push("input OOB plan is not ok".to_string());
    }
    let mut changed_files = Vec::new();
    if blockers.is_empty() {
        fs::create_dir_all(&output_dir)
            .map_err(|e| format!("create {}: {e}", output_dir.display()))?;
        let readme = output_dir.join("README.md");
        fs::write(
            &readme,
            "OOB kind apply gate passed. Air/naval OOB still requires a dedicated changed-file writer before runtime use.\n",
        )
        .map_err(|e| format!("write {}: {e}", readme.display()))?;
        changed_files.push(readme.display().to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"changed_files\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.oob_kind_apply.v1"),
        json_bool(ok),
        json_str(if ok { "oob_kind_apply_pack_written" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_array(&changed_files),
        json_array(&blockers),
        json_str("P26 apply writes a review pack only; do not paste air/naval OOB into land division files")
    );
    write_or_print(&json, value(&map, "output"))?;
    if !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_parent_oob_compat_smoke(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let parent_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), false)?;
    let mut blockers = Vec::new();
    if parent_roots.is_empty() {
        blockers.push(
            "parent OOB compat smoke requires at least one --mod-path or --dependency-mod root"
                .to_string(),
        );
    }
    let index = build_game_index_with_mod_paths(&game_root, &parent_roots)?;
    let mut roots = vec![game_root.clone()];
    roots.extend(parent_roots.iter().cloned());
    if let Some(root) = &mod_root {
        roots.push(root.clone());
    }
    let evidence_roots = parent_compat_evidence_roots(&parent_roots, mod_root.as_deref());
    let entries = build_unit_taxonomy_entries(&evidence_roots, &index)?;
    let matches = classify_unit_intent_matches(&entries, &text);
    let kind = classify_oob_kind_from_taxonomy(&entries, &text);
    if entries.is_empty() {
        blockers
            .push("no indexed sub_units were found in game or parent mod common/units".to_string());
    }
    if matches.is_empty() {
        blockers.push("request did not match any indexed parent/game sub_unit alias".to_string());
    }
    for entry in &matches {
        if entry.class == "special_or_unknown" {
            blockers.push(format!(
                "matched unit `{}` has unknown class; ask the user before writing OOB",
                entry.id
            ));
        }
    }
    let questions = parent_oob_questions(&matches, &blockers);
    let snippets = parent_unit_snippets(&evidence_roots, &matches)?;
    let ok = blockers.is_empty();
    let json = parent_oob_compat_smoke_json(ParentOobCompatReport {
        ok,
        game_root: &game_root,
        mod_root: mod_root.as_deref(),
        parent_roots: &parent_roots,
        text: &text,
        kind: &kind,
        matches: &matches,
        snippets: &snippets,
        questions: &questions,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_parent_history_compat_smoke(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = history_plan_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let parent_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), false)?;
    let mut blockers = Vec::new();
    if parent_roots.is_empty() {
        blockers.push(
            "parent history compat smoke requires at least one --mod-path or --dependency-mod root"
                .to_string(),
        );
    }
    let index = build_game_index_with_mod_paths(&game_root, &parent_roots)?;
    let evidence_roots = parent_compat_evidence_roots(&parent_roots, mod_root.as_deref());
    let country_files = parent_history_file_count(&evidence_roots, "history/countries")?;
    let state_files = parent_history_file_count(&evidence_roots, "history/states")?;
    let unit_files = parent_history_file_count(&evidence_roots, "history/units")?;
    let diplomacy_files = parent_history_file_count(&evidence_roots, "history/diplomacy")?;
    if index.country_tags.is_empty() {
        blockers.push("no indexed country tags from game or parent mod".to_string());
    }
    if state_files == 0 {
        blockers.push("no history/states files found in game or parent mod".to_string());
    }
    if unit_files == 0 {
        blockers.push("no history/units files found in game or parent mod".to_string());
    }
    if parent_compat_text_requests_war(&text) && diplomacy_files == 0 {
        blockers.push("war request has no observed history/diplomacy template".to_string());
    }
    let snippets = parent_history_snippets(&evidence_roots, &text)?;
    let questions = parent_history_questions(&blockers, &snippets);
    let ok = blockers.is_empty();
    let json = parent_history_compat_smoke_json(ParentHistoryCompatReport {
        ok,
        game_root: &game_root,
        mod_root: mod_root.as_deref(),
        parent_roots: &parent_roots,
        text: &text,
        country_files,
        state_files,
        unit_files,
        diplomacy_files,
        snippets: &snippets,
        questions: &questions,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_parent_compat_release_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let inputs = repeated_values(&map, "input")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let mut blockers = Vec::new();
    if inputs.is_empty() {
        blockers.push(
            "parent-compat-release-gate requires at least one --input smoke report".to_string(),
        );
    }
    let mut reports = Vec::new();
    for input in &inputs {
        let text = read_utf8_lossy(input)?;
        let schema_ok = text.contains("\"schema\": \"hoi4skill.parent_oob_compat_smoke.v1\"")
            || text.contains("\"schema\": \"hoi4skill.parent_history_compat_smoke.v1\"");
        if !schema_ok {
            blockers.push(format!(
                "{} is not a P29 parent compat smoke report",
                input.display()
            ));
        }
        if !text.contains("\"ok\": true") {
            blockers.push(format!(
                "{} did not pass parent compat smoke",
                input.display()
            ));
        }
        reports.push(input.display().to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"inputs\": {},\n  \"blockers\": {},\n  \"required_final_checks\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.parent_compat_release_gate.v1"),
        json_bool(ok),
        json_str(if ok { "parent_compat_ready" } else { "blocked" }),
        json_array(&reports),
        json_array(&blockers),
        json_array(&[
            "validate --strict-code-index with every parent --mod-path".to_string(),
            "runtime-error-regression after applying changed-only patch packs".to_string(),
            "core-capability-audit --phase all --require-passed".to_string(),
        ]),
        json_str("parent compatibility release requires passing OOB and history smoke reports before generated patches can be considered release candidates")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn cmd_typed_oob_plan(args: &[String], kind: &str) -> Result<(), String> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let index = history_index_from_game_and_mods(&map, &game_root)?;
    let tag = require_value(&map, "tag")?;
    let text = value(&map, "text").unwrap_or("");
    let equipment = require_value(&map, "equipment")?;
    let province = option_i64(&map, "province")
        .or_else(|| option_i64(&map, "province-id"))
        .ok_or_else(|| "missing --province".to_string())?;
    let amount = option_i64(&map, "amount")
        .or_else(|| option_i64(&map, "size"))
        .or_else(|| typed_oob_amount_from_text(text, kind))
        .unwrap_or(1);
    let mut blockers = Vec::new();
    validate_typed_oob_country_tag(&index, &tag, &mut blockers);
    if !index.equipment_types.contains(&equipment) {
        blockers.push(format!("equipment `{equipment}` is not indexed"));
    }
    if !index.province_ids.contains(&province) {
        blockers.push(format!("province `{province}` is not indexed"));
    }
    let required_building = if kind == "air" {
        "air_base"
    } else {
        "naval_base"
    };
    if !index.buildings.contains(required_building) {
        blockers.push(format!(
            "building `{required_building}` is not indexed; cannot verify {kind} base placement"
        ));
    }
    if amount <= 0 {
        blockers.push("amount must be positive".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"kind\": {},\n  \"tag\": {},\n  \"text\": {},\n  \"equipment\": {},\n  \"province\": {},\n  \"amount\": {},\n  \"required_building\": {},\n  \"operations\": {},\n  \"blockers\": {},\n  \"rules\": {}\n}}\n",
        json_str("hoi4skill.typed_oob_plan.v1"),
        json_bool(ok),
        json_str(if ok { "typed_oob_plan_ready" } else { "blocked" }),
        json_str(kind),
        json_str(&tag),
        json_str(text),
        json_str(&equipment),
        province,
        amount,
        json_str(required_building),
        json_array(&typed_oob_operations(kind, &tag, &equipment, province, amount)),
        json_array(&blockers),
        json_array(&[
            "air OOB requests must use air-wing writers, not land division templates".to_string(),
            "naval OOB requests must use fleet/task-force writers, not land division templates".to_string(),
            "base province and equipment must be indexed before any writer runs".to_string(),
        ])
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn history_index_from_game_and_mods(map: &ArgMap, game_root: &Path) -> Result<GameIndex, String> {
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    build_game_index_with_mod_paths(game_root, &mod_paths).map_err(String::from)
}
