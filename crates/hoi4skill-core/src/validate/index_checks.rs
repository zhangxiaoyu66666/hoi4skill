use super::*;

pub(super) fn report_indexed_game_data_refs_checked<P: PathRef>(
    files: &[PathBuf],
    tag_refs: &BTreeMap<String, BTreeSet<P>>,
    game_data_refs: &GameDataRefs<P>,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut reporter = Reporter::default();
    let Some(index) = game_index else {
        return Ok(reporter);
    };
    for (tag, paths) in tag_refs {
        cancel.check()?;
        if !index.country_tags.contains(tag) && !is_dynamic_tag_ref(tag) {
            report_paths(
                files,
                &mut reporter,
                "country_tag",
                tag,
                true,
                format!("country tag {tag} is referenced but not present in game index"),
                paths,
            );
        }
    }
    report_unknown_index_refs_checked(
        files,
        cancel,
        "building type",
        &game_data_refs.buildings,
        &index.buildings,
        &mut reporter,
        true,
        Some((index, "building")),
    )?;
    warn_building_levels_in(files, &game_data_refs.building_levels, index, &mut reporter);
    report_unknown_index_refs_checked(
        files,
        cancel,
        "resource",
        &game_data_refs.resources,
        &index.resources,
        &mut reporter,
        true,
        Some((index, "resource")),
    )?;
    let known_ideology_ids = index
        .ideologies
        .iter()
        .chain(index.ideology_types.iter())
        .cloned()
        .collect::<BTreeSet<_>>();
    let ideology_refs = game_data_refs
        .ideologies
        .iter()
        .filter(|(ideology, _)| {
            !is_builtin_scope_key(ideology)
                && !index.country_tags.contains(ideology)
                && !looks_like_tag(ideology)
        })
        .map(|(ideology, paths)| (ideology.clone(), paths.clone()))
        .collect::<BTreeMap<_, _>>();
    report_unknown_index_refs_checked(
        files,
        cancel,
        "ideology",
        &ideology_refs,
        &SetView::single(&known_ideology_ids),
        &mut reporter,
        true,
        None,
    )?;
    let known_character_trait_tokens = index
        .traits
        .iter()
        .chain(known_ideology_ids.iter())
        .chain(game_data_refs.advisor_slots.iter())
        .cloned()
        .collect::<BTreeSet<_>>();
    report_unknown_index_refs_if_indexed_checked(
        files,
        cancel,
        "trait",
        &game_data_refs.traits,
        &SetView::single(&known_character_trait_tokens),
        &mut reporter,
        true,
        options.strict_code_index,
        None,
    )?;
    for (label, references, known, related_kind) in [
        (
            "equipment type",
            &game_data_refs.equipment,
            &index.equipment_types,
            "resource_id",
        ),
        (
            "technology",
            &game_data_refs.technologies,
            &index.technologies,
            "resource_id",
        ),
        (
            "technology category",
            &game_data_refs.technology_categories,
            &index.technology_categories,
            "resource_id",
        ),
        (
            "sub unit",
            &game_data_refs.sub_units,
            &index.sub_units,
            "resource_id",
        ),
        (
            "wargoal type",
            &game_data_refs.wargoal_types,
            &index.wargoal_types,
            "resource_id",
        ),
        (
            "modifier",
            &game_data_refs.modifiers,
            &index.modifiers,
            "modifier",
        ),
        ("idea", &game_data_refs.ideas, &index.ideas, "idea"),
    ] {
        cancel.check()?;
        report_unknown_index_refs_if_indexed_checked(
            files,
            cancel,
            label,
            references,
            known,
            &mut reporter,
            true,
            options.strict_code_index,
            Some((index, related_kind)),
        )?;
    }
    report_dynamic_modifiers_used_as_ideas_checked(
        files,
        cancel,
        &game_data_refs.ideas,
        index,
        &mut reporter,
        options.strict_code_index,
    )?;
    report_unknown_index_refs_if_indexed_checked(
        files,
        cancel,
        "dynamic modifier",
        &game_data_refs.dynamic_modifiers,
        &index.dynamic_modifiers,
        &mut reporter,
        true,
        options.strict_code_index,
        Some((index, "dynamic_modifier")),
    )?;
    report_unknown_index_refs_if_indexed_checked(
        files,
        cancel,
        "dynamic modifier variable",
        &game_data_refs.dynamic_modifier_variables,
        &index.dynamic_modifier_variables,
        &mut reporter,
        true,
        options.strict_code_index,
        Some((index, "dynamic_modifier_variable")),
    )?;
    Ok(reporter)
}

pub(super) fn report_focus_refs_checked<P: PathRef>(
    files: &[PathBuf],
    focus_refs: &BTreeMap<String, BTreeSet<P>>,
    local_focus_ids: &BTreeSet<String>,
    game_index: Option<&ValidationIndex<'_>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut reporter = Reporter::default();
    for (focus_id, paths) in focus_refs {
        cancel.check()?;
        let known = local_focus_ids.contains(focus_id)
            || game_index.is_some_and(|index| index.focus_ids.contains(focus_id));
        if !known {
            report_paths(
                files,
                &mut reporter,
                "reference",
                focus_id,
                game_index.is_some(),
                format!(
                    "focus id {focus_id} is referenced but not present in the indexed focus trees"
                ),
                paths,
            );
        }
    }
    Ok(reporter)
}

// Kept for callers that explicitly request the owned CLI projection.
#[cfg(feature = "cli-workflows")]
pub fn clone_game_index_for_validation(index: &GameIndex) -> GameIndex {
    GameIndex {
        game_root: index.game_root.clone(),
        indexed_roots: index.indexed_roots.clone(),
        country_tags: index.country_tags.clone(),
        focus_ids: index.focus_ids.clone(),
        state_ids: index.state_ids.clone(),
        province_ids: index.province_ids.clone(),
        sprites: index.sprites.clone(),
        raw_gfx_names: index.raw_gfx_names.clone(),
        idea_pictures: index.idea_pictures.clone(),
        event_pictures: index.event_pictures.clone(),
        buildings: index.buildings.clone(),
        building_max_levels: index.building_max_levels.clone(),
        resources: index.resources.clone(),
        ideologies: index.ideologies.clone(),
        ideology_types: index.ideology_types.clone(),
        characters: index.characters.clone(),
        traits: index.traits.clone(),
        equipment_types: index.equipment_types.clone(),
        technologies: index.technologies.clone(),
        technology_categories: index.technology_categories.clone(),
        sub_units: index.sub_units.clone(),
        wargoal_types: index.wargoal_types.clone(),
        effects: index.effects.clone(),
        documented_effect_parameters: index.documented_effect_parameters.clone(),
        triggers: index.triggers.clone(),
        documented_dynamic_variables: index.documented_dynamic_variables.clone(),
        modifiers: index.modifiers.clone(),
        modifier_definitions: index.modifier_definitions.clone(),
        ideas: index.ideas.clone(),
        opinion_modifiers: index.opinion_modifiers.clone(),
        event_ids: index.event_ids.clone(),
        dynamic_modifiers: index.dynamic_modifiers.clone(),
        dynamic_modifier_variables: index.dynamic_modifier_variables.clone(),
        layered_scan: index.layered_scan.clone(),
        suppress_related_symbol_search: index.suppress_related_symbol_search,
        ..Default::default()
    }
}
