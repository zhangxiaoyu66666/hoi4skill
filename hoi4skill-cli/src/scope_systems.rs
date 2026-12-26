use crate::*;
mod reports;

pub(crate) fn cmd_mio_intent_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let index = scope_system_index(&map)?;
    let modifiers = repeated_values(&map, "modifier")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    for modifier in &modifiers {
        validate_modifier_family(&index, modifier, "mio", &mut blockers);
    }
    if modifiers.is_empty() {
        questions.push("which indexed MIO modifier or trait should this use?".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::MioIntentPlan {
        schema: "hoi4skill.mio_intent_plan.v1",
        ok,
        status: if ok { "mio_plan_ready" } else { "blocked" },
        text: &text,
        modifiers: &modifiers,
        planned_files: &[
            "common/military_industrial_organization/generated_mios.txt",
            "localisation/simp_chinese/generated_mios_l_simp_chinese.yml",
        ],
        blockers: &blockers,
        questions: &questions,
        rule: "MIO authoring may use only MIO-family modifiers in MIO containers; \
            do not convert MIO bonuses into national spirits",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_tech_scope_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = scope_system_index(&map)?;
    let technology = require_value(&map, "technology")?;
    let effect = require_value(&map, "effect")?;
    let mut blockers = Vec::new();
    if !index.technologies.contains(&technology) {
        blockers.push(format!("technology `{technology}` is not indexed"));
    }
    if !index.effects.contains(&effect) {
        blockers.push(format!("effect `{effect}` is not indexed"));
    }
    if !technology_effect_compatible(&effect) {
        blockers.push(format!(
            "effect `{effect}` is not classified as safe for technology plans"
        ));
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::TechScopeAudit {
        schema: "hoi4skill.tech_scope_audit.v1",
        ok,
        status: if ok { "technology_scope_ok" } else { "blocked" },
        technology: &technology,
        effect: &effect,
        compatible_containers: &["technology", "country_history", "focus_effect"],
        blockers: &blockers,
        rule: "technology effects must reference indexed technology IDs and stay \
            out of MIO/equipment-only containers",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_equipment_scope_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = scope_system_index(&map)?;
    let equipment = require_value(&map, "equipment")?;
    let container = require_value(&map, "container")?;
    let mut blockers = Vec::new();
    if !index.equipment_types.contains(&equipment) {
        blockers.push(format!("equipment type `{equipment}` is not indexed"));
    }
    if !equipment_container_compatible(&container) {
        blockers.push(format!(
            "equipment `{equipment}` is not safe in `{container}`"
        ));
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::EquipmentScopeAudit {
        schema: "hoi4skill.equipment_scope_audit.v1",
        ok,
        status: if ok { "equipment_scope_ok" } else { "blocked" },
        equipment: &equipment,
        container: &container,
        allowed_containers: &[
            "equipment",
            "technology",
            "mio",
            "stockpile_effect",
            "production_line",
        ],
        blockers: &blockers,
        rule: "equipment IDs may be used in equipment, technology, MIO, stockpile, \
            or production contexts; not as country-wide national-spirit modifiers",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_modifier_family_catalog(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = scope_system_index(&map)?;
    let family = require_value(&map, "family")?;
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    if !matches!(
        family.as_str(),
        "country" | "state" | "mio" | "character" | "technology" | "equipment" | "shared"
    ) {
        return Err(EngineError::Analysis(format!(
            "unknown modifier family `{family}`"
        )));
    }
    let rows = index
        .modifiers
        .iter()
        .filter(|modifier| modifier_family(modifier) == family)
        .take(max_items)
        .map(|modifier| reports::ModifierFamily {
            modifier,
            family: &family,
            rule: modifier_family_rule(&family),
        })
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::ModifierFamilyCatalog {
        schema: "hoi4skill.modifier_family_catalog.v1",
        ok: true,
        status: "modifier_family_ready",
        family: &family,
        reported_count: rows.len(),
        modifiers: &rows,
        rule: "modifier families are routing hints; final writes still require \
            scope-compatible containers",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

fn scope_system_index(map: &ArgMap) -> EngineResult<GameIndex> {
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    build_game_index_with_mod_paths(&game_root, &mod_paths)
}
