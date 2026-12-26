use super::*;

pub(super) const IDEA_FIELDS: [&str; 3] = ["add_ideas", "remove_ideas", "has_idea"];
pub(super) const SWAP_FIELDS: [&str; 2] = ["remove_idea", "add_idea"];
pub(super) const DYNAMIC_FIELDS: [&str; 3] = [
    "add_dynamic_modifier",
    "remove_dynamic_modifier",
    "has_dynamic_modifier",
];

#[derive(Default)]
pub struct GameDataRefs<P = PathBuf> {
    pub buildings: BTreeMap<String, BTreeSet<P>>,
    pub building_levels: Vec<BuildingLevelRef<P>>,
    pub resources: BTreeMap<String, BTreeSet<P>>,
    pub ideologies: BTreeMap<String, BTreeSet<P>>,
    pub traits: BTreeMap<String, BTreeSet<P>>,
    pub advisor_slots: BTreeSet<String>,
    pub equipment: BTreeMap<String, BTreeSet<P>>,
    pub technologies: BTreeMap<String, BTreeSet<P>>,
    pub technology_categories: BTreeMap<String, BTreeSet<P>>,
    pub sub_units: BTreeMap<String, BTreeSet<P>>,
    pub wargoal_types: BTreeMap<String, BTreeSet<P>>,
    pub modifiers: BTreeMap<String, BTreeSet<P>>,
    pub ideas: BTreeMap<String, BTreeSet<P>>,
    pub dynamic_modifiers: BTreeMap<String, BTreeSet<P>>,
    pub dynamic_modifier_variables: BTreeMap<String, BTreeSet<P>>,
}

impl<P: Ord> GameDataRefs<P> {
    pub(super) fn merge(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        merge_validation_ref_map(&mut self.buildings, other.buildings, cancel)?;
        self.building_levels.extend(other.building_levels);
        merge_validation_ref_map(&mut self.resources, other.resources, cancel)?;
        merge_validation_ref_map(&mut self.ideologies, other.ideologies, cancel)?;
        merge_validation_ref_map(&mut self.traits, other.traits, cancel)?;
        self.advisor_slots.extend(other.advisor_slots);
        merge_validation_ref_map(&mut self.equipment, other.equipment, cancel)?;
        merge_validation_ref_map(&mut self.technologies, other.technologies, cancel)?;
        merge_validation_ref_map(
            &mut self.technology_categories,
            other.technology_categories,
            cancel,
        )?;
        merge_validation_ref_map(&mut self.sub_units, other.sub_units, cancel)?;
        merge_validation_ref_map(&mut self.wargoal_types, other.wargoal_types, cancel)?;
        merge_validation_ref_map(&mut self.modifiers, other.modifiers, cancel)?;
        merge_validation_ref_map(&mut self.ideas, other.ideas, cancel)?;
        merge_validation_ref_map(&mut self.dynamic_modifiers, other.dynamic_modifiers, cancel)?;
        merge_validation_ref_map(
            &mut self.dynamic_modifier_variables,
            other.dynamic_modifier_variables,
            cancel,
        )?;
        Ok(())
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_game_data_refs(path: &Path, text: &str, refs: &mut GameDataRefs) {
    let cleaned = strip_comments(text);
    collect_game_data_refs_cleaned(path, &cleaned, refs);
}

pub(super) fn collect_game_data_refs_cleaned(path: &Path, cleaned: &str, refs: &mut GameDataRefs) {
    let norm = slash_path(path);
    if !(norm.contains("/common/")
        || norm.contains("/events/")
        || norm.contains("/history/")
        || norm.ends_with(".txt"))
    {
        return;
    }
    for block in blocks_named(cleaned, "add_building_construction") {
        if let Some(building) = block_assignment(&block, "type") {
            add_ref(&mut refs.buildings, &building, path);
            if let Some(level) = block_assignment(&block, "level").and_then(|s| s.parse().ok()) {
                refs.building_levels.push(BuildingLevelRef {
                    building,
                    level,
                    path: path.to_path_buf(),
                });
            }
        }
    }
    for block in blocks_named(cleaned, "add_resource") {
        if let Some(resource) = block_assignment(&block, "type") {
            add_ref(&mut refs.resources, &resource, path);
        }
    }
    for key in ["ruling_party", "ideology"] {
        for ideology in assignment_values_in_text(cleaned, key) {
            if is_identifier_like(&ideology) {
                add_ref(&mut refs.ideologies, &ideology, path);
            }
        }
    }
    for block in blocks_named(cleaned, "advisor") {
        if let Some(slot) = direct_assignment_value(&block, "slot") {
            if is_reference_identifier(slot) {
                refs.advisor_slots.insert(slot.to_string());
            }
        }
    }
    for block in blocks_named(cleaned, "traits") {
        for token in token_candidates(&block) {
            if is_reference_identifier(token) {
                add_ref(&mut refs.traits, token, path);
            }
        }
    }
    for key in [
        "add_trait",
        "remove_trait",
        "add_unit_leader_trait",
        "remove_unit_leader_trait",
        "add_country_leader_trait",
        "remove_country_leader_trait",
    ] {
        for value in assignment_values_in_text(cleaned, key) {
            if is_reference_identifier(&value) {
                add_ref(&mut refs.traits, &value, path);
            }
        }
    }
    for name in [
        "add_equipment_to_stockpile",
        "create_equipment_variant",
        "add_equipment_production",
    ] {
        for block in blocks_named(cleaned, name) {
            if let Some(equipment) = block_assignment(&block, "type") {
                if is_reference_identifier(&equipment) {
                    add_ref(&mut refs.equipment, &equipment, path);
                }
            }
        }
    }
    if !norm.contains("/common/units/equipment/") {
        for block in blocks_named(cleaned, "equipment") {
            if let Some(equipment) = direct_assignment_value(&block, "type") {
                if is_reference_identifier(equipment) {
                    add_ref(&mut refs.equipment, equipment, path);
                }
            }
            let nested_keys = direct_child_blocks(&block)
                .into_iter()
                .map(|(key, _)| key)
                .collect::<BTreeSet<_>>();
            for key in direct_assignment_keys(&block) {
                if !nested_keys.contains(&key)
                    && !is_equipment_block_metadata_key(&key)
                    && is_reference_identifier(&key)
                {
                    add_ref(&mut refs.equipment, &key, path);
                }
            }
            for (key, child) in direct_child_blocks(&block) {
                let is_concrete_equipment = ["owner", "creator", "version_name"]
                    .iter()
                    .any(|field| direct_assignment_value(&child, field).is_some());
                if is_concrete_equipment && is_reference_identifier(&key) {
                    add_ref(&mut refs.equipment, &key, path);
                }
            }
        }
    }
    for block in blocks_named(cleaned, "set_technology") {
        for key in direct_block_keys(&block) {
            if !is_set_technology_metadata_key(&key) && is_reference_identifier(&key) {
                add_ref(&mut refs.technologies, &key, path);
            }
        }
    }
    if norm.contains("/common/technologies/") {
        for block in blocks_named(cleaned, "categories") {
            for token in token_candidates(&block) {
                if is_reference_identifier(token) {
                    add_ref(&mut refs.technology_categories, token, path);
                }
            }
        }
    }
    for name in ["regiments", "support"] {
        for block in blocks_named(cleaned, name) {
            for key in direct_block_keys(&block) {
                if is_reference_identifier(&key) {
                    add_ref(&mut refs.sub_units, &key, path);
                }
            }
        }
    }
    for block in blocks_named(cleaned, "create_wargoal") {
        if let Some(wargoal) = block_assignment(&block, "type") {
            if is_reference_identifier(&wargoal) {
                add_ref(&mut refs.wargoal_types, &wargoal, path);
            }
        }
    }
    for block in blocks_named(cleaned, "modifier") {
        let assignment_keys = direct_assignment_keys(&block);
        if assignment_keys
            .iter()
            .any(|key| matches!(key.as_str(), "factor" | "base"))
        {
            continue;
        }
        let nested_scope_keys = direct_child_blocks(&block)
            .into_iter()
            .map(|(key, _)| key)
            .collect::<BTreeSet<_>>();
        let conditional_add = assignment_keys.iter().any(|key| key == "add");
        for key in assignment_keys {
            if nested_scope_keys.contains(&key) {
                continue;
            }
            if conditional_add && !is_likely_modifier_assignment_key(&key) {
                continue;
            }
            if is_modifier_ref_candidate(&key) {
                add_ref(&mut refs.modifiers, &key, path);
            }
        }
    }
    for key in IDEA_FIELDS {
        for idea in assignment_values_in_text(cleaned, key) {
            if idea != "{"
                && !matches!(idea.as_str(), "yes" | "no")
                && is_reference_identifier(&idea)
            {
                add_ref(&mut refs.ideas, &idea, path);
            }
        }
    }
    for block in blocks_named(cleaned, "swap_ideas") {
        for key in SWAP_FIELDS {
            if let Some(idea) = block_assignment(&block, key) {
                if is_reference_identifier(&idea) {
                    add_ref(&mut refs.ideas, &idea, path);
                }
            }
        }
    }
    for key in DYNAMIC_FIELDS {
        for block in blocks_named(cleaned, key) {
            if let Some(dynamic_modifier) = block_assignment(&block, "modifier") {
                if is_reference_identifier(&dynamic_modifier) {
                    add_ref(&mut refs.dynamic_modifiers, &dynamic_modifier, path);
                }
            }
        }
        for dynamic_modifier in assignment_values_in_text(cleaned, key) {
            if dynamic_modifier != "{"
                && !matches!(dynamic_modifier.as_str(), "yes" | "no")
                && is_reference_identifier(&dynamic_modifier)
            {
                add_ref(&mut refs.dynamic_modifiers, &dynamic_modifier, path);
            }
        }
    }
    if norm.contains("/common/dynamic_modifiers/") {
        collect_dynamic_modifier_definition_refs(path, cleaned, refs);
    }
    if norm.contains("/common/scripted_effects/") {
        collect_dynamic_modifier_change_effect_refs(path, cleaned, refs);
    }
}

pub(super) fn is_equipment_block_metadata_key(key: &str) -> bool {
    matches!(
        key,
        "type"
            | "owner"
            | "creator"
            | "version_name"
            | "version"
            | "amount"
            | "requested_factories"
            | "producer"
    )
}

pub fn is_set_technology_metadata_key(key: &str) -> bool {
    matches!(key, "popup")
}

pub fn collect_dynamic_modifier_definition_refs(path: &Path, text: &str, refs: &mut GameDataRefs) {
    for (name, block) in direct_child_blocks(text) {
        if name == "dynamic_modifiers" {
            for (_, nested) in direct_child_blocks(&block) {
                collect_dynamic_modifier_block_modifier_refs(path, &nested, refs);
            }
        } else {
            collect_dynamic_modifier_block_modifier_refs(path, &block, refs);
        }
    }
}

pub fn collect_dynamic_modifier_block_modifier_refs(
    path: &Path,
    block: &str,
    refs: &mut GameDataRefs,
) {
    for key in direct_assignment_keys(block) {
        if is_dynamic_modifier_definition_meta_key(&key) {
            continue;
        }
        if is_modifier_ref_candidate(&key) {
            add_ref(&mut refs.modifiers, &key, path);
        }
    }
}

pub fn is_dynamic_modifier_definition_meta_key(key: &str) -> bool {
    matches!(
        key,
        "icon" | "enable" | "remove_trigger" | "attacker_modifier"
    )
}

pub fn collect_dynamic_modifier_change_effect_refs(
    path: &Path,
    text: &str,
    refs: &mut GameDataRefs,
) {
    for (name, block) in direct_child_blocks(text) {
        if !name.starts_with("change_") {
            continue;
        }
        for variable_block in blocks_named(&block, "add_to_variable") {
            for key in direct_assignment_keys(&variable_block) {
                if is_reference_identifier(&key) {
                    add_ref(&mut refs.dynamic_modifier_variables, &key, path);
                }
            }
        }
        for variable_block in blocks_named(&block, "set_variable") {
            for key in direct_assignment_keys(&variable_block) {
                if is_reference_identifier(&key) {
                    add_ref(&mut refs.dynamic_modifier_variables, &key, path);
                }
            }
        }
    }
}
