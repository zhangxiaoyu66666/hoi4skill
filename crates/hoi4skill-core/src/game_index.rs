//! HOI4 game-data indexing used by validation and generation.

use crate::*;
use rayon::prelude::*;
use std::sync::{Arc, Mutex};

mod modifier_definitions;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModifierDefinition {
    pub color_type: Option<String>,
    pub value_type: Option<String>,
    pub precision: Option<i32>,
    pub postfix: Option<String>,
    pub categories: Vec<String>,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct GameIndex {
    pub game_root: PathBuf,
    pub indexed_roots: Vec<PathBuf>,
    pub country_tags: BTreeSet<String>,
    pub country_name_tags: BTreeMap<String, BTreeSet<String>>,
    pub localisation_icon_names: BTreeMap<String, BTreeSet<String>>,
    pub focus_ids: BTreeSet<String>,
    pub state_ids: BTreeSet<i64>,
    pub state_names: BTreeMap<String, i64>,
    pub province_ids: BTreeSet<i64>,
    pub sprites: BTreeSet<String>,
    pub raw_gfx_names: BTreeSet<String>,
    pub focus_goal_sprites: BTreeSet<String>,
    pub idea_pictures: BTreeSet<String>,
    pub event_pictures: BTreeSet<String>,
    pub decision_icons: BTreeSet<String>,
    pub decision_categories: BTreeSet<String>,
    pub decision_category_pictures: BTreeSet<String>,
    pub leader_portraits: BTreeSet<String>,
    pub buildings: BTreeSet<String>,
    pub building_max_levels: BTreeMap<String, i64>,
    pub resources: BTreeSet<String>,
    pub ideologies: BTreeSet<String>,
    pub ideology_types: BTreeSet<String>,
    pub characters: BTreeSet<String>,
    pub traits: BTreeSet<String>,
    pub equipment_types: BTreeSet<String>,
    pub equipment_duplicate_archetypes: BTreeMap<String, String>,
    pub technologies: BTreeSet<String>,
    pub technology_categories: BTreeSet<String>,
    pub sub_units: BTreeSet<String>,
    pub wargoal_types: BTreeSet<String>,
    pub effects: BTreeSet<String>,
    pub documented_effect_parameters: BTreeSet<String>,
    pub triggers: BTreeSet<String>,
    pub documented_dynamic_variables: BTreeSet<String>,
    pub modifiers: BTreeSet<String>,
    #[serde(default)]
    pub modifier_definitions: BTreeMap<String, ModifierDefinition>,
    pub observed_modifiers: BTreeSet<String>,
    pub ideas: BTreeSet<String>,
    pub idea_names: BTreeMap<String, BTreeSet<String>>,
    #[serde(default)]
    pub event_ids: BTreeSet<String>,
    #[serde(default)]
    pub opinion_modifiers: BTreeSet<String>,
    pub dynamic_modifiers: BTreeSet<String>,
    pub dynamic_modifier_variables: BTreeSet<String>,
    pub dynamic_modifier_names: BTreeMap<String, BTreeSet<String>>,
    pub dynamic_modifier_effect_tooltips: BTreeMap<String, BTreeSet<String>>,
    pub localisation_entries: BTreeMap<String, String>,
    pub localisation_entry_aliases: BTreeMap<String, BTreeSet<String>>,
    #[serde(default)]
    pub layered_scan: LayeredScanReport,
    #[serde(skip)]
    pub related_symbol_cache: Arc<Mutex<HashMap<(String, String, usize), Vec<CodeSymbolMatch>>>>,
    #[serde(skip)]
    pub suppress_related_symbol_search: bool,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GameIndexProfile {
    Full,
    CodeCatalog,
    ClausewitzReference,
    Validation,
}

#[cfg(feature = "cli-workflows")]
pub fn build_country_tag_index_with_mod_paths(
    game_root: &Path,
    mod_paths: &[PathBuf],
) -> EngineResult<GameIndex> {
    let indexed_roots = std::iter::once(game_root.to_path_buf())
        .chain(mod_paths.iter().cloned())
        .collect::<Vec<_>>();
    let plan = LayeredSourcePlan::from_roots(&indexed_roots)?;
    let mut index = GameIndex {
        game_root: game_root.to_path_buf(),
        indexed_roots: plan.roots(),
        layered_scan: plan.report(LayeredScanOptions::effective())?,
        ..Default::default()
    };
    for (layer_index, root) in plan.roots().into_iter().enumerate() {
        if !root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "{}: indexed root is not a directory",
                root.display()
            )));
        }
        for file in plan.collect_files(layer_index, "common/country_tags")? {
            if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
                continue;
            }
            collect_country_tags(&try_read_utf8_lossy(&file)?, &mut index.country_tags);
        }
    }
    Ok(index)
}

#[cfg(feature = "cli-workflows")]
pub fn build_gui_request_game_index_with_mod_paths(
    game_root: &Path,
    mod_paths: &[PathBuf],
) -> EngineResult<GameIndex> {
    if !game_root.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: game root does not exist",
            game_root.display()
        )));
    }
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "{}: game root is not a directory",
            game_root.display()
        )));
    }
    let indexed_roots = std::iter::once(game_root.to_path_buf())
        .chain(mod_paths.iter().cloned())
        .collect::<Vec<_>>();
    let plan = LayeredSourcePlan::from_roots(&indexed_roots)?;
    let mut index = GameIndex {
        game_root: game_root.to_path_buf(),
        indexed_roots: plan.roots(),
        layered_scan: plan.report(LayeredScanOptions::effective())?,
        ..Default::default()
    };
    for (idx, root) in plan.roots().into_iter().enumerate() {
        if !root.exists() {
            return Err(EngineError::Analysis(format!(
                "{}: indexed root does not exist",
                root.display()
            )));
        }
        if !root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "{}: indexed root is not a directory",
                root.display()
            )));
        }
        let include_localisation =
            idx > 0 || gui_request_should_scan_game_root_localisation(&root)?;
        collect_gui_request_index_root(&mut index, &plan, idx, include_localisation)?;
    }
    finalize_localisation_icon_names(&mut index);
    finalize_dynamic_modifier_localisation(&mut index);
    Ok(index)
}

#[cfg(feature = "cli-workflows")]
fn collect_gui_request_index_root(
    index: &mut GameIndex,
    plan: &LayeredSourcePlan,
    layer_index: usize,
    include_localisation: bool,
) -> EngineResult<()> {
    collect_gui_request_files(
        plan,
        layer_index,
        "common/country_tags",
        &["txt"],
        |_, text| {
            collect_country_tags(text, &mut index.country_tags);
        },
    )?;
    if include_localisation {
        collect_gui_request_files(
            plan,
            layer_index,
            "localisation",
            &["yml", "yaml"],
            |_, text| {
                collect_localisation_index_data(index, text);
            },
        )?;
    }
    collect_gui_request_files(
        plan,
        layer_index,
        "common/decisions/categories",
        &["txt"],
        |_, text| collect_direct_child_entries(text, &mut index.decision_categories),
    )?;
    collect_gui_request_files(
        plan,
        layer_index,
        "common/scripted_effects",
        &["txt"],
        |_, text| {
            collect_direct_child_entries(text, &mut index.effects);
        },
    )?;
    collect_gui_request_files(
        plan,
        layer_index,
        "common/scripted_triggers",
        &["txt"],
        |_, text| {
            collect_direct_child_entries(text, &mut index.triggers);
        },
    )?;
    collect_gui_request_files(plan, layer_index, "common/ideas", &["txt"], |_, text| {
        collect_idea_ids(text, &mut index.ideas);
    })?;
    collect_gui_request_files(
        plan,
        layer_index,
        "common/dynamic_modifiers",
        &["txt"],
        |_, text| {
            collect_dynamic_modifier_definition_ids(text, &mut index.dynamic_modifiers);
            collect_direct_entries_in_wrappers(
                text,
                &mut index.dynamic_modifiers,
                &["dynamic_modifiers"],
            );
            collect_dynamic_modifier_variables(text, &mut index.dynamic_modifier_variables);
        },
    )?;
    collect_gui_request_files(plan, layer_index, "interface", &["gfx"], |file, text| {
        collect_sprite_names(text, &mut index.sprites);
        index.raw_gfx_names.extend(raw_gfx_name_assignments(text));
        collect_focus_goal_icons_from_gfx_file(file, text, &mut index.focus_goal_sprites);
        collect_idea_pictures(text, &mut index.idea_pictures);
        collect_event_pictures(text, &mut index.event_pictures);
        collect_decision_icons(text, &mut index.decision_icons);
        collect_decision_category_pictures(text, &mut index.decision_category_pictures);
        collect_leader_portraits(text, &mut index.leader_portraits);
    })?;
    for (rel, target) in [
        ("documentation/effects_documentation.md", &mut index.effects),
        (
            "documentation/triggers_documentation.md",
            &mut index.triggers,
        ),
        (
            "documentation/modifiers_documentation.md",
            &mut index.modifiers,
        ),
    ] {
        if let Some(path) = plan.visible_file(layer_index, rel) {
            collect_markdown_heading_identifiers(&try_read_utf8_lossy(&path)?, target);
        }
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
fn collect_gui_request_files<F>(
    plan: &LayeredSourcePlan,
    layer_index: usize,
    relative_directory: &str,
    extensions: &[&str],
    mut collect: F,
) -> EngineResult<()>
where
    F: FnMut(&Path, &str),
{
    let root = &plan.layers()[layer_index].root;
    for file in plan.collect_files(layer_index, relative_directory)? {
        if !file.is_file() {
            continue;
        }
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !extensions.iter().any(|candidate| *candidate == ext) {
            continue;
        }
        let norm = slash_path(&file);
        let root_norm = slash_path(root);
        if !norm.starts_with(&root_norm) {
            continue;
        }
        let text = try_read_utf8_lossy(&file)?;
        collect(&file, &text);
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
fn gui_request_should_scan_game_root_localisation(root: &Path) -> EngineResult<bool> {
    const MAX_FAST_LOCALISATION_BYTES: u64 = 20 * 1024 * 1024;
    directory_total_bytes_at_or_below(&root.join("localisation"), MAX_FAST_LOCALISATION_BYTES)
}

#[cfg(feature = "cli-workflows")]
fn directory_total_bytes_at_or_below(dir: &Path, limit: u64) -> EngineResult<bool> {
    if !dir.is_dir() {
        return Ok(true);
    }
    let mut stack = vec![dir.to_path_buf()];
    let mut total = 0_u64;
    while let Some(current) = stack.pop() {
        let entries = fs::read_dir(&current)
            .map_err(|e| format!("read directory {}: {e}", current.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|e| format!("read directory entry {}: {e}", current.display()))?;
            let path = entry.path();
            let metadata = entry
                .metadata()
                .map_err(|e| format!("metadata {}: {e}", path.display()))?;
            if metadata.is_dir() {
                stack.push(path);
            } else if metadata.is_file() {
                total = total.saturating_add(metadata.len());
                if total > limit {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

#[cfg(feature = "cli-workflows")]
pub fn build_game_index_with_mod_paths(
    game_root: &Path,
    mod_paths: &[PathBuf],
) -> EngineResult<GameIndex> {
    build_game_index_with_profile(game_root, mod_paths, GameIndexProfile::Full)
}

#[cfg(feature = "cli-workflows")]
pub fn build_game_index_with_profile(
    game_root: &Path,
    mod_paths: &[PathBuf],
    profile: GameIndexProfile,
) -> EngineResult<GameIndex> {
    build_game_index_with_profile_options(
        game_root,
        mod_paths,
        profile,
        LayeredScanOptions::effective(),
    )
}

pub fn build_game_index_with_profile_options(
    game_root: &Path,
    mod_paths: &[PathBuf],
    profile: GameIndexProfile,
    scan_options: LayeredScanOptions,
) -> EngineResult<GameIndex> {
    if !game_root.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: game root does not exist",
            game_root.display()
        )));
    }
    if !game_root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "{}: game root is not a directory",
            game_root.display()
        )));
    }

    let roots = std::iter::once(game_root.to_path_buf())
        .chain(mod_paths.iter().cloned())
        .collect::<Vec<_>>();
    let plan = LayeredSourcePlan::from_roots(&roots)?;
    let mut index = GameIndex {
        game_root: game_root.to_path_buf(),
        indexed_roots: plan.roots(),
        layered_scan: plan.report(scan_options)?,
        ..Default::default()
    };
    let roots = plan.roots();
    for root in &roots {
        if !root.exists() {
            return Err(EngineError::Analysis(format!(
                "{}: indexed root does not exist",
                root.display()
            )));
        }
        if !root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "{}: indexed root is not a directory",
                root.display()
            )));
        }
    }
    let snapshots = (0..roots.len())
        .into_par_iter()
        .map(|layer_index| {
            cached_game_index_layer_snapshot(&plan, layer_index, profile, scan_options)
        })
        .collect::<Vec<_>>();
    for (layer_index, snapshot) in snapshots.into_iter().enumerate() {
        merge_game_index_layer(&mut index, &snapshot?, layer_index);
    }
    finalize_ideology_derived_modifiers(&mut index);
    finalize_building_derived_modifiers(&mut index);
    finalize_resource_derived_modifiers(&mut index);
    finalize_equipment_derived_types(&mut index);
    if profile == GameIndexProfile::Full {
        finalize_localisation_icon_names(&mut index);
        finalize_dynamic_modifier_localisation(&mut index);
    }
    Ok(index)
}

pub fn build_game_index_with_profile_for_target(
    game_root: &Path,
    dependency_mods: &[PathBuf],
    target_root: &Path,
    profile: GameIndexProfile,
    scan_options: LayeredScanOptions,
) -> EngineResult<GameIndex> {
    let mut roots = dependency_mods.to_vec();
    if !roots
        .iter()
        .any(|root| slash_path(root).eq_ignore_ascii_case(&slash_path(target_root)))
    {
        roots.push(target_root.to_path_buf());
    }
    build_game_index_with_profile_options(game_root, &roots, profile, scan_options)
}

pub fn collect_game_index_root_with_profile(
    index: &mut GameIndex,
    root: &Path,
    profile: GameIndexProfile,
) -> EngineResult<()> {
    let plan = LayeredSourcePlan::from_roots(&[root.to_path_buf()])?;
    for file in collect_game_index_files_for_layer(&plan, 0, profile)? {
        collect_game_index_file(index, root, &file, profile)?;
    }
    Ok(())
}

pub fn collect_game_index_file(
    index: &mut GameIndex,
    root: &Path,
    file: &Path,
    profile: GameIndexProfile,
) -> EngineResult<()> {
    collect_index_content(
        index,
        root,
        file,
        profile,
        || try_read_utf8_lossy(file),
        &NeverCancel,
    )
}

pub(crate) fn collect_index_content(
    index: &mut GameIndex,
    root: &Path,
    file: &Path,
    profile: GameIndexProfile,
    read: impl FnOnce() -> EngineResult<String>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    cancel.check()?;
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let norm = format!("/{}", relative_slash_path(root, file).to_ascii_lowercase());
    if ext == "txt" && norm.contains("/common/country_tags/") {
        let text = read()?;
        collect_country_tags(&text, &mut index.country_tags);
    } else if ext == "txt" && norm.contains("/common/country_tag_aliases/") {
        let text = read()?;
        collect_direct_child_entries(&text, &mut index.country_tags);
    } else if ext == "txt" && norm.contains("/common/countries/") {
        let text = read()?;
        collect_cosmetic_country_tags(&text, &mut index.country_tags);
    } else if matches!(ext.as_str(), "yml" | "yaml") && norm.contains("/localisation/") {
        let text = read()?;

        if profile == GameIndexProfile::Validation
            && text.len() >= 512 * 1024
            && rayon::current_num_threads() > 1
        {
            let keys = text
                .par_lines()
                .map(|line| {
                    cancel.check()?;
                    Ok(parse_localisation_line(line).map(|(key, _)| key))
                })
                .collect::<EngineResult<Vec<_>>>()?;
            for key in keys.into_iter().flatten() {
                cancel.check()?;
                index.localisation_entries.entry(key).or_default();
            }
        } else {
            // Check at line boundaries even when the entire database is a single file.
            for line in text.lines() {
                cancel.check()?;
                if profile == GameIndexProfile::Validation {
                    if let Some((key, _)) = parse_localisation_line(line) {
                        index.localisation_entries.entry(key).or_default();
                    }
                } else {
                    collect_localisation_index_data(index, line);
                }
            }
        }
    } else if ext == "txt" && norm.contains("/common/national_focus/") {
        let text = read()?;
        index.focus_ids.extend(focus_tree_existing_ids(&text));
    } else if ext == "txt" && norm.contains("/history/states/") {
        let text = read()?;
        collect_state_data(
            &text,
            &mut index.state_ids,
            &mut index.state_names,
            &mut index.province_ids,
        );
    } else if ext == "csv" && norm.ends_with("/map/definition.csv") {
        let text = read()?;
        collect_province_ids_from_definition(&text, &mut index.province_ids);
    } else if ext == "txt" && norm.contains("/common/buildings/") {
        let text = read()?;
        collect_buildings(&text, &mut index.buildings, &mut index.building_max_levels);
    } else if ext == "txt" && norm.contains("/common/resources/") {
        let text = read()?;
        collect_named_entries(&text, &mut index.resources, &["resources"]);
    } else if ext == "txt" && norm.contains("/common/ideologies/") {
        let text = read()?;
        collect_ideology_ids(&text, &mut index.ideologies, &mut index.ideology_types);
    } else if ext == "txt" && norm.contains("/common/characters/") {
        let text = read()?;
        collect_direct_entries_in_wrappers(&text, &mut index.characters, &["characters"]);
        collect_character_advisor_idea_tokens(&text, &mut index.ideas);
    } else if ext == "txt" && is_trait_definition_path(&norm) {
        let text = read()?;
        if norm.contains("/common/scientist_traits/") {
            collect_direct_child_entries(&text, &mut index.traits);
        } else {
            collect_direct_entries_in_wrappers(
                &text,
                &mut index.traits,
                &[
                    "leader_traits",
                    "country_leader_traits",
                    "unit_leader_traits",
                    "traits",
                ],
            );
        }
    } else if ext == "txt" && norm.contains("/common/units/equipment/") {
        let text = read()?;
        collect_direct_entries_in_wrappers(
            &text,
            &mut index.equipment_types,
            &["equipments", "equipment", "duplicate_archetypes"],
        );
        collect_duplicate_equipment_archetypes(
            &text,
            &mut index.equipment_types,
            &mut index.equipment_duplicate_archetypes,
        );
    } else if ext == "txt" && norm.contains("/common/technologies/") {
        let text = read()?;
        collect_direct_entries_in_wrappers(&text, &mut index.technologies, &["technologies"]);
        collect_technology_categories(&text, &mut index.technology_categories);
    } else if ext == "txt" && norm.contains("/common/units/unit_modifiers/") {
        let text = read()?;
        collect_identifier_tokens_in_wrappers(&text, &mut index.modifiers, &["sub_unit_modifiers"]);
    } else if ext == "txt"
        && norm.contains("/common/units/")
        && !norm.contains("/common/units/equipment/")
    {
        let text = read()?;
        collect_direct_entries_in_wrappers(&text, &mut index.sub_units, &["sub_units"]);
    } else if ext == "txt" && norm.contains("/common/wargoals/") {
        let text = read()?;
        collect_direct_entries_in_wrappers(&text, &mut index.wargoal_types, &["wargoal_types"]);
    } else if ext == "txt" && norm.contains("/common/decisions/categories/") {
        let text = read()?;
        collect_direct_child_entries(&text, &mut index.decision_categories);
    } else if ext == "txt" && norm.contains("/common/scripted_effects/") {
        let text = read()?;
        collect_direct_child_entries(&text, &mut index.effects);
        collect_generated_character_tokens(&text, &mut index.characters);
    } else if ext == "txt" && norm.contains("/common/scripted_triggers/") {
        let text = read()?;
        collect_direct_child_entries(&text, &mut index.triggers);
    } else if ext == "txt" && norm.contains("/common/ideas/") {
        let text = read()?;
        collect_idea_ids(&text, &mut index.ideas);
        collect_observed_modifier_ids(&text, &mut index.observed_modifiers);
    } else if ext == "txt" && norm.starts_with("/events/") {
        crate::event_cards::visit_event_ids(&read()?, cancel, |id, _| {
            index.event_ids.insert(id);
        })?;
    } else if ext == "txt" && norm.starts_with("/common/opinion_modifiers/") {
        collect_opinion_ids(&read()?, &mut index.opinion_modifiers);
    } else if ext == "txt" && norm.contains("/common/dynamic_modifiers/") {
        let text = read()?;
        collect_dynamic_modifier_definition_ids(&text, &mut index.dynamic_modifiers);
        collect_direct_entries_in_wrappers(
            &text,
            &mut index.dynamic_modifiers,
            &["dynamic_modifiers"],
        );
        collect_dynamic_modifier_variables(&text, &mut index.dynamic_modifier_variables);
    } else if ext == "txt" && norm.contains("/common/modifier_definitions/") {
        modifier_definitions::collect(index, &read()?, cancel)?;
    } else if ext == "txt" && norm.contains("/common/special_projects/specialization/") {
        let text = read()?;
        collect_specialization_derived_modifiers(&text, &mut index.modifiers);
    } else if ext == "txt" && is_modifier_definition_path(&norm) {
        modifier_definitions::collect_static(&mut index.modifiers, &read()?, cancel)?;
    } else if ext == "md" && norm.ends_with("/documentation/modifiers_documentation.md") {
        let text = read()?;
        collect_markdown_heading_identifiers(&text, &mut index.modifiers);
        collect_documented_modifier_expansions(&text, &mut index.modifiers);
    } else if ext == "md" && norm.ends_with("/documentation/effects_documentation.md") {
        let text = read()?;
        collect_markdown_heading_identifiers(&text, &mut index.effects);
        collect_markdown_code_assignment_keys(&text, &mut index.documented_effect_parameters);
    } else if ext == "md" && norm.ends_with("/documentation/triggers_documentation.md") {
        let text = read()?;
        collect_markdown_heading_identifiers(&text, &mut index.triggers);
    } else if ext == "md" && norm.ends_with("/documentation/dynamic_variables_documentation.md") {
        let text = read()?;
        collect_documented_dynamic_scope_identifiers(
            &text,
            &mut index.documented_dynamic_variables,
        );
    } else if ext == "gfx" && norm.contains("/interface/") {
        let text = read()?;
        if text.len() >= 512 * 1024 && rayon::current_num_threads() > 1 {
            let GameIndex {
                sprites,
                raw_gfx_names,
                focus_goal_sprites,
                idea_pictures,
                event_pictures,
                decision_icons,
                decision_category_pictures,
                leader_portraits,
                ..
            } = index;
            rayon::scope(|scope| {
                scope.spawn(|_| collect_sprite_names(&text, sprites));
                scope.spawn(|_| raw_gfx_names.extend(raw_gfx_name_assignments(&text)));
                scope.spawn(|_| {
                    collect_focus_goal_icons_from_gfx_file(file, &text, focus_goal_sprites)
                });
                scope.spawn(|_| collect_idea_pictures(&text, idea_pictures));
                scope.spawn(|_| collect_event_pictures(&text, event_pictures));
                scope.spawn(|_| collect_decision_icons(&text, decision_icons));
                scope.spawn(|_| {
                    collect_decision_category_pictures(&text, decision_category_pictures)
                });
                scope.spawn(|_| collect_leader_portraits(&text, leader_portraits));
            });
        } else {
            collect_sprite_names(&text, &mut index.sprites);
            index.raw_gfx_names.extend(raw_gfx_name_assignments(&text));
            collect_focus_goal_icons_from_gfx_file(file, &text, &mut index.focus_goal_sprites);
            collect_idea_pictures(&text, &mut index.idea_pictures);
            collect_event_pictures(&text, &mut index.event_pictures);
            collect_decision_icons(&text, &mut index.decision_icons);
            collect_decision_category_pictures(&text, &mut index.decision_category_pictures);
            collect_leader_portraits(&text, &mut index.leader_portraits);
        }
    }
    Ok(())
}

pub(crate) fn index_directories(profile: GameIndexProfile) -> &'static [&'static str] {
    const FULL_DIRECTORIES: &[&str] = &[
        "common/country_tags",
        "common/country_tag_aliases",
        "common/countries",
        "common/national_focus",
        "common/buildings",
        "common/resources",
        "common/ideologies",
        "common/characters",
        "common/country_leader",
        "common/unit_leader",
        "common/traits",
        "common/scientist_traits",
        "common/units",
        "common/technologies",
        "common/wargoals",
        "common/decisions/categories",
        "common/scripted_effects",
        "common/scripted_triggers",
        "common/ideas",
        "events",
        "common/opinion_modifiers",
        "common/dynamic_modifiers",
        "common/modifier_definitions",
        "common/modifiers",
        "common/special_projects/specialization",
        "history/states",
        "interface",
        "localisation",
        "documentation",
    ];
    const CODE_CATALOG_DIRECTORIES: &[&str] = &[
        "common/country_tags",
        "common/country_tag_aliases",
        "common/countries",
        "common/national_focus",
        "common/buildings",
        "common/resources",
        "common/ideologies",
        "common/characters",
        "common/country_leader",
        "common/unit_leader",
        "common/traits",
        "common/scientist_traits",
        "common/units",
        "common/technologies",
        "common/wargoals",
        "common/decisions/categories",
        "common/scripted_effects",
        "common/scripted_triggers",
        "common/ideas",
        "events",
        "common/opinion_modifiers",
        "common/dynamic_modifiers",
        "common/modifier_definitions",
        "common/modifiers",
        "common/special_projects/specialization",
        "history/states",
        "interface",
        "documentation",
    ];
    const REFERENCE_DIRECTORIES: &[&str] = &[
        "common/scripted_effects",
        "common/scripted_triggers",
        "common/modifier_definitions",
        "common/modifiers",
        "interface",
        "documentation",
    ];
    match profile {
        GameIndexProfile::Full | GameIndexProfile::Validation => FULL_DIRECTORIES,
        GameIndexProfile::CodeCatalog => CODE_CATALOG_DIRECTORIES,
        GameIndexProfile::ClausewitzReference => REFERENCE_DIRECTORIES,
    }
}

pub fn collect_game_index_files_for_layer(
    plan: &LayeredSourcePlan,
    layer_index: usize,
    profile: GameIndexProfile,
) -> EngineResult<Vec<PathBuf>> {
    let mut files = collect_index_directories(plan, layer_index, index_directories(profile))?;
    let root = &plan.layers()[layer_index].root;
    if profile != GameIndexProfile::ClausewitzReference {
        if let Some(definition) = plan.visible_file(layer_index, "map/definition.csv") {
            files.push(definition);
        }
    }
    if layer_index == 0 {
        let intrinsic_ideas = root.join("common").join("ideas");
        if intrinsic_ideas.is_dir() {
            files.extend(collect_files(&intrinsic_ideas)?.into_iter().filter(|path| {
                path.extension()
                    .and_then(OsStr::to_str)
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
            }));
        }
    }
    files.sort_unstable();
    files.dedup();
    Ok(files)
}

fn collect_index_directories(
    plan: &LayeredSourcePlan,
    layer_index: usize,
    indexed_directories: &[&str],
) -> EngineResult<Vec<PathBuf>> {
    let root = &plan.layers()[layer_index].root;
    let mut files = Vec::new();
    for relative in indexed_directories {
        files.extend(plan.collect_files(layer_index, relative)?);
    }
    for container in ["dlc", "integrated_dlc"] {
        if !plan.is_visible(layer_index, container) {
            continue;
        }
        let container = root.join(container);
        if !container.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&container)
            .map_err(|error| format!("read dir {}: {error}", container.display()))?
        {
            let entry = entry.map_err(|error| error.to_string())?;
            if !entry
                .file_type()
                .map_err(|error| format!("read type {}: {error}", entry.path().display()))?
                .is_dir()
            {
                continue;
            }
            let container_name = container
                .file_name()
                .and_then(OsStr::to_str)
                .unwrap_or("dlc");
            let package_name = entry.file_name();
            for relative in indexed_directories {
                let physical = format!(
                    "{}/{}/{}",
                    container_name,
                    package_name.to_string_lossy(),
                    relative
                );
                files.extend(plan.collect_files_from(layer_index, &physical, relative)?);
            }
        }
    }
    Ok(files)
}

/// The code catalog intentionally omits the full localisation database. Resolve
/// only a requested definition, respecting the same layer and DLC visibility.
#[cfg(feature = "cli-workflows")]
pub fn load_modifier_display_name(
    index: &mut GameIndex,
    symbol: &str,
    requested_kind: Option<&str>,
) -> EngineResult<()> {
    let key = symbol.trim().trim_matches('"').trim_matches('\'');
    if !index.modifier_definitions.contains_key(key)
        || !code_symbol_kind_allowed(requested_kind, "modifiers", "modifier")
        || index.localisation_entries.contains_key(key)
    {
        return Ok(());
    }
    let alternative = format!("MODIFIER_{}", key.to_ascii_uppercase());
    let plan = LayeredSourcePlan::from_roots(&index.indexed_roots)?;
    // Keep mod priority first. Within a layer prefer the same two languages
    // as the authoring workflow, then fall back to any available translation.
    let language_rank = |path: &Path| {
        let stem = path.file_stem().and_then(OsStr::to_str).unwrap_or_default();
        let folder = path
            .parent()
            .and_then(Path::file_name)
            .and_then(OsStr::to_str);
        if stem.ends_with("_l_simp_chinese") || folder == Some("simp_chinese") {
            2
        } else if stem.ends_with("_l_english") || folder == Some("english") {
            1
        } else {
            0
        }
    };
    for layer in (0..plan.layers().len()).rev() {
        let mut files = collect_index_directories(&plan, layer, &["localisation"])?;
        files.sort_unstable_by(|a, b| {
            language_rank(a)
                .cmp(&language_rank(b))
                .then_with(|| a.cmp(b))
        });
        for file in files.into_iter().rev() {
            let Some(ext) = file.extension().and_then(OsStr::to_str) else {
                continue;
            };
            if !ext.eq_ignore_ascii_case("yml") && !ext.eq_ignore_ascii_case("yaml") {
                continue;
            }
            // A missing optional translation must not turn a valid symbol into a failed query.
            let Ok(text) = try_read_utf8_lossy(&file) else {
                continue;
            };
            if !text.contains(key) && !text.contains(&alternative) {
                continue;
            }
            for line in text.lines().rev() {
                let Some((id, value)) = crate::localisation_value::quoted_entry(line) else {
                    continue;
                };
                if (id == key || id == alternative) && !value.decoded.trim().is_empty() {
                    index
                        .localisation_entries
                        .insert(id.to_owned(), value.decoded.into_owned());
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "cli-workflows"))]
pub struct ModDependencyReport {
    pub mod_root: PathBuf,
    pub descriptor: PathBuf,
    pub dependency_names: Vec<String>,
    pub searched_dirs: Vec<PathBuf>,
    pub dependencies: Vec<ResolvedModDependency>,
    pub recommended_roots: Vec<PathBuf>,
}

#[cfg(any(test, feature = "cli-workflows"))]
#[derive(serde::Serialize)]
pub struct ResolvedModDependency {
    pub name: String,
    pub status: String,
    pub candidates: Vec<LauncherDependencyCandidate>,
}

#[cfg(any(test, feature = "cli-workflows"))]
#[derive(serde::Serialize)]
pub struct LauncherDependencyCandidate {
    #[serde(serialize_with = "json::display_path")]
    pub launcher_file: PathBuf,
    #[serde(serialize_with = "json::display_optional_path")]
    pub root: Option<PathBuf>,
    pub exists: bool,
    pub match_kind: String,
    pub metadata: BTreeMap<String, String>,
}

#[cfg(feature = "cli-workflows")]
pub fn resolve_mod_dependency_report(
    resolved: &ModRootResolution,
    launcher_dir: Option<&Path>,
) -> EngineResult<ModDependencyReport> {
    let descriptor = resolved.root.join("descriptor.mod");
    let descriptor_text = if descriptor.exists() {
        try_read_utf8_lossy(&descriptor)?
    } else {
        String::new()
    };
    let dependency_names = descriptor_list_values(&descriptor_text, "dependencies");
    let searched_dirs = dependency_launcher_search_dirs(&resolved.root, launcher_dir);
    let launchers = collect_launcher_dependency_candidates(&searched_dirs)?;
    let mut dependencies = Vec::new();
    let mut recommended_roots = Vec::new();
    for dependency_name in &dependency_names {
        let mut candidates = launchers
            .iter()
            .filter_map(|candidate| candidate_for_dependency(dependency_name, candidate))
            .collect::<Vec<_>>();
        candidates.sort_by(|left, right| {
            left.match_kind
                .cmp(&right.match_kind)
                .then_with(|| left.launcher_file.cmp(&right.launcher_file))
        });
        let exact_existing = candidates
            .iter()
            .filter(|candidate| candidate.match_kind == "exact_name" && candidate.exists)
            .collect::<Vec<_>>();
        let status = if dependency_name.trim().is_empty() {
            "empty"
        } else if exact_existing.len() == 1 {
            if let Some(root) = &exact_existing[0].root {
                recommended_roots.push(root.clone());
            }
            "resolved"
        } else if candidates.is_empty() {
            "missing"
        } else {
            "ambiguous"
        };
        dependencies.push(ResolvedModDependency {
            name: dependency_name.clone(),
            status: status.to_string(),
            candidates,
        });
    }
    Ok(ModDependencyReport {
        mod_root: resolved.root.clone(),
        descriptor,
        dependency_names,
        searched_dirs,
        dependencies,
        recommended_roots: dedupe_paths(recommended_roots),
    })
}

#[cfg(feature = "cli-workflows")]
fn dependency_launcher_search_dirs(root: &Path, launcher_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = launcher_dir {
        dirs.push(dir.to_path_buf());
    }
    if let Some(parent) = root.parent() {
        dirs.push(parent.to_path_buf());
    }
    dedupe_paths(dirs)
}

#[cfg(feature = "cli-workflows")]
fn collect_launcher_dependency_candidates(
    search_dirs: &[PathBuf],
) -> EngineResult<Vec<LauncherDependencyCandidate>> {
    let mut candidates = Vec::new();
    for dir in search_dirs {
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(dir).map_err(|e| format!("read dir {}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if !path.is_file() || path.extension().and_then(OsStr::to_str).unwrap_or("") != "mod" {
                continue;
            }
            let text = try_read_utf8_lossy(&path)?;
            let metadata = scan_descriptor_metadata(&text);
            let root = descriptor_scalar_value(&text, "path").map(|raw| {
                let candidate = PathBuf::from(raw.replace('/', "\\"));
                if candidate.is_absolute() {
                    candidate
                } else {
                    path.parent()
                        .unwrap_or_else(|| Path::new("."))
                        .join(candidate)
                }
            });
            let exists = root.as_ref().is_some_and(|path| path.is_dir());
            candidates.push(LauncherDependencyCandidate {
                launcher_file: path,
                root,
                exists,
                match_kind: "candidate".to_string(),
                metadata,
            });
        }
    }
    Ok(candidates)
}

#[cfg(feature = "cli-workflows")]
fn candidate_for_dependency(
    dependency_name: &str,
    candidate: &LauncherDependencyCandidate,
) -> Option<LauncherDependencyCandidate> {
    let dep = dependency_name.trim();
    let dep_lc = dep.to_ascii_lowercase();
    let launcher_name = candidate
        .metadata
        .get("name")
        .map(String::as_str)
        .unwrap_or("");
    let launcher_lc = launcher_name.to_ascii_lowercase();
    let stem_lc = candidate
        .launcher_file
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let match_kind = if !launcher_lc.is_empty() && launcher_lc == dep_lc {
        "exact_name"
    } else if !stem_lc.is_empty() && stem_lc == dep_lc {
        "exact_file_stem"
    } else if !launcher_lc.is_empty()
        && (launcher_lc.contains(&dep_lc) || dep_lc.contains(&launcher_lc))
    {
        "partial_name"
    } else {
        return None;
    };
    Some(LauncherDependencyCandidate {
        launcher_file: candidate.launcher_file.clone(),
        root: candidate.root.clone(),
        exists: candidate.exists,
        match_kind: match_kind.to_string(),
        metadata: candidate.metadata.clone(),
    })
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn mod_dependency_report_json(report: &ModDependencyReport) -> String {
    let searched_dirs = report
        .searched_dirs
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let recommended_roots = report
        .recommended_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    json::with_newline(json::report_object! {
        "schema" => "hoi4skill.mod_dependencies.v1",
        "mod_root" => report.mod_root.to_string_lossy(),
        "descriptor" => report.descriptor.to_string_lossy(),
        "dependency_names" => report.dependency_names,
        "searched_dirs" => searched_dirs,
        "recommended_mod_path_args" => recommended_roots,
        "dependencies" => report.dependencies,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn split_path_option(raw: &str) -> Vec<&str> {
    raw.split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

pub fn collect_country_tags(text: &str, tags: &mut BTreeSet<String>) {
    for line in strip_comments(text).lines() {
        if let Some(key) = assignment_key(line) {
            if looks_like_tag(key) {
                tags.insert(key.to_string());
            }
        }
    }
}

pub fn collect_cosmetic_country_tags(text: &str, tags: &mut BTreeSet<String>) {
    for (key, _) in direct_child_blocks(&strip_comments(text)) {
        if looks_like_tag(&key) {
            tags.insert(key);
        }
    }
}

pub fn collect_localisation_index_data(index: &mut GameIndex, text: &str) {
    collect_localisation_data(index, text, false)
}

// A singleton alias is identical to the winning value. Snapshots only keep
// additional spellings and reconstruct the public alias map on export.
pub(crate) fn collect_localisation_data(index: &mut GameIndex, text: &str, compact: bool) {
    for line in text.lines() {
        let Some((key, value)) = parse_localisation_line(line) else {
            continue;
        };
        if let Some(tag) = country_tag_from_localisation_key(&key) {
            let name = value.trim();
            if !name.is_empty() && !contains_localisation_control_token(name) {
                index
                    .country_name_tags
                    .entry(name.to_string())
                    .or_default()
                    .insert(tag);
            }
        }
        for (icon, label) in localisation_icon_label_pairs(&value) {
            index
                .localisation_icon_names
                .entry(label)
                .or_default()
                .insert(icon);
        }
        if compact {
            insert_compact_localisation(index, key, value);
        } else {
            index
                .localisation_entry_aliases
                .entry(key.clone())
                .or_default()
                .insert(value.clone());
            index.localisation_entries.insert(key, value);
        }
    }
}

pub(crate) fn insert_compact_localisation(index: &mut GameIndex, key: String, value: String) {
    use std::collections::btree_map::Entry;
    match index.localisation_entries.entry(key) {
        Entry::Vacant(e) => {
            e.insert(value);
        }
        Entry::Occupied(mut e) if e.get() != &value => {
            let old = e.insert(value);
            index
                .localisation_entry_aliases
                .entry(e.key().clone())
                .or_default()
                .insert(old);
        }
        _ => {}
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_localisation_keys_for_index(index: &mut GameIndex, text: &str) {
    for line in text.lines() {
        if let Some((key, _)) = parse_localisation_line(line) {
            index.localisation_entries.entry(key).or_default();
        }
    }
}

pub fn finalize_localisation_icon_names(index: &mut GameIndex) {
    finalize_localisation_icon_names_with_cancel(index, &NeverCancel).expect("infallible probe");
}

pub(crate) fn finalize_localisation_icon_names_with_cancel(
    index: &mut GameIndex,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    extend_localised_names(
        index.sprites.iter(),
        |key| index.localisation_entries.get(key).map(String::as_str),
        clean_localisation_icon_label,
        false,
        &mut index.localisation_icon_names,
        cancel,
    )
}

pub(crate) fn extend_localised_names<'id, 'text>(
    ids: impl Iterator<Item = &'id String>,
    lookup: impl Fn(&str) -> Option<&'text str>,
    clean: fn(&str) -> String,
    include_ids: bool,
    out: &mut BTreeMap<String, BTreeSet<String>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    for id in ids {
        cancel.check()?;
        if let Some(label) = lookup(id).map(clean).filter(|s| !s.is_empty()) {
            out.entry(label).or_default().insert(id.clone());
        }
        if include_ids {
            out.entry(id.clone()).or_default().insert(id.clone());
        }
    }
    Ok(())
}

pub fn collect_idea_ids(text: &str, ideas: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    let parseable = close_unterminated_blocks_at_eof(&cleaned);
    for (ideas_block, _) in blocks_named_slices(&parseable, "ideas") {
        for (_, category_block, _) in direct_block_slices(ideas_block) {
            for (idea, _, _) in direct_block_slices(category_block) {
                if looks_like_idea_id(idea) {
                    ideas.insert(idea.to_owned());
                }
            }
        }
    }
}

fn close_unterminated_blocks_at_eof(text: &str) -> String {
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    for ch in text.chars() {
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            if escape {
                escape = false;
            } else {
                escape = ch == '\\';
            }
            continue;
        }
        if ch == '"' {
            in_quote = true;
            continue;
        }
        match ch {
            '{' => depth += 1,
            '}' => depth = (depth - 1).max(0),
            _ => {}
        }
    }
    if depth == 0 {
        return text.to_string();
    }
    let mut parseable = String::with_capacity(text.len() + depth as usize);
    parseable.push_str(text);
    parseable.extend(std::iter::repeat_n('}', depth as usize));
    parseable
}

pub fn looks_like_idea_id(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-')
}

pub fn finalize_dynamic_modifier_localisation(index: &mut GameIndex) {
    finalize_dynamic_modifier_localisation_with_cancel(index, &NeverCancel)
        .expect("infallible probe");
}

pub(crate) fn finalize_dynamic_modifier_localisation_with_cancel(
    index: &mut GameIndex,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    index.dynamic_modifier_names.clear();
    index.dynamic_modifier_effect_tooltips.clear();
    index.idea_names.clear();
    let lookup = |key: &str| index.localisation_entries.get(key).map(String::as_str);
    extend_localised_names(
        index.ideas.iter(),
        lookup,
        clean_dynamic_modifier_label,
        true,
        &mut index.idea_names,
        cancel,
    )?;
    extend_localised_names(
        index.dynamic_modifiers.iter(),
        lookup,
        clean_dynamic_modifier_label,
        true,
        &mut index.dynamic_modifier_names,
        cancel,
    )?;
    extend_modifier_tooltips(
        index.effects.iter(),
        index.dynamic_modifiers.iter(),
        lookup,
        &mut index.dynamic_modifier_effect_tooltips,
        cancel,
    )
}

pub(crate) fn extend_modifier_tooltips<'id, 'text>(
    effects: impl Iterator<Item = &'id String>,
    modifiers: impl Iterator<Item = &'id String> + Clone,
    lookup: impl Fn(&str) -> Option<&'text str>,
    out: &mut BTreeMap<String, BTreeSet<String>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    for effect in effects {
        cancel.check()?;
        let Some(rest) = effect.strip_prefix("change_") else {
            continue;
        };
        for dynamic_modifier in modifiers.clone() {
            cancel.check()?;
            let Some(slot) = rest.strip_prefix(dynamic_modifier) else {
                continue;
            };
            if slot.is_empty() || !slot.chars().all(|ch| ch.is_ascii_digit()) {
                continue;
            }
            let tooltip_key = format!("{effect}_tt");
            let Some(tooltip) = lookup(&tooltip_key) else {
                continue;
            };
            let label = clean_dynamic_modifier_label(tooltip);
            if label.is_empty() {
                continue;
            }
            out.entry(format!("{dynamic_modifier}|{label}"))
                .or_default()
                .insert(effect.clone());
            out.entry(label).or_default().insert(effect.clone());
        }
    }
    Ok(())
}

pub fn clean_dynamic_modifier_label(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'n') {
            break;
        }
        if ch == '[' || ch == '$' || ch == '£' {
            break;
        }
        if ch == '§' {
            chars.next();
            continue;
        }
        if matches!(
            ch,
            ':' | '：' | '；' | ';' | '，' | ',' | '。' | '\n' | '\r'
        ) {
            break;
        }
        out.push(ch);
    }
    out.trim().to_string()
}

pub fn contains_localisation_control_token(value: &str) -> bool {
    value.contains('£') || value.contains('§') || value.contains('[') || value.contains('$')
}

pub fn country_tag_from_localisation_key(key: &str) -> Option<String> {
    if looks_like_tag(key) {
        return Some(key.to_string());
    }
    if let Some(tag) = key.strip_suffix("_DEF") {
        if looks_like_tag(tag) {
            return Some(tag.to_string());
        }
    }
    if key.ends_with("_ADJ") {
        return None;
    }
    let base = key.split('_').next().unwrap_or(key);
    looks_like_tag(base).then(|| base.to_string())
}

pub fn localisation_icon_label_pairs(value: &str) -> Vec<(String, String)> {
    if !value.contains('£') {
        return Vec::new();
    }
    let chars = value.char_indices().collect::<Vec<_>>();
    let mut pairs = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let (start, ch) = chars[i];
        if ch != '£' {
            i += 1;
            continue;
        }
        let mut end_i = i + 1;
        while let Some((_, next)) = chars.get(end_i) {
            if next.is_ascii_alphanumeric() || matches!(next, '_' | '.' | '-') {
                end_i += 1;
            } else {
                break;
            }
        }
        if end_i == i + 1 {
            i += 1;
            continue;
        }
        let icon_end = chars.get(end_i).map(|(idx, _)| *idx).unwrap_or(value.len());
        let icon = value[start + '£'.len_utf8()..icon_end].to_string();
        if let Some(label) = localisation_icon_label_after(&value[icon_end..]) {
            pairs.push((icon, label));
        }
        i = end_i;
    }
    pairs
}

pub fn localisation_icon_label_after(text: &str) -> Option<String> {
    let mut rest = text.trim_start();
    loop {
        if rest.starts_with('§') {
            let mut chars = rest.chars();
            chars.next();
            if let Some(marker) = chars.next() {
                rest = &rest['§'.len_utf8() + marker.len_utf8()..];
                rest = rest.trim_start();
                continue;
            }
        }
        break;
    }
    let mut out = String::new();
    for ch in rest.chars() {
        if ch == '§' || ch == '£' || ch == '[' || ch == '$' || ch == '\\' {
            break;
        }
        if ch.is_whitespace()
            || matches!(
                ch,
                '，' | '。'
                    | '、'
                    | '；'
                    | '：'
                    | '！'
                    | '？'
                    | ','
                    | '.'
                    | ';'
                    | ':'
                    | '!'
                    | '?'
                    | '('
                    | ')'
                    | '（'
                    | '）'
                    | '['
                    | ']'
            )
        {
            break;
        }
        out.push(ch);
    }
    let out = out.trim().to_string();
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn clean_localisation_icon_label(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '§' {
            chars.next();
            continue;
        }
        if ch == '£' || ch == '[' || ch == '$' || ch == '\\' {
            break;
        }
        out.push(ch);
    }
    out.trim()
        .trim_matches(|ch: char| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    '，' | '。'
                        | '、'
                        | '；'
                        | '：'
                        | '！'
                        | '？'
                        | ','
                        | '.'
                        | ';'
                        | ':'
                        | '!'
                        | '?'
                        | '('
                        | ')'
                        | '（'
                        | '）'
                )
        })
        .to_string()
}

pub fn collect_state_data(
    text: &str,
    state_ids: &mut BTreeSet<i64>,
    state_names: &mut BTreeMap<String, i64>,
    province_ids: &mut BTreeSet<i64>,
) {
    for block in blocks_named(text, "state") {
        if let Some(id) = block_assignment(&block, "id").and_then(|s| s.parse::<i64>().ok()) {
            state_ids.insert(id);
            if let Some(name) = block_assignment(&block, "name") {
                state_names.insert(name, id);
            }
            for provinces in blocks_named(&block, "provinces") {
                collect_i64_tokens(&provinces, province_ids);
            }
        }
    }
}

pub fn collect_province_ids_from_definition(text: &str, province_ids: &mut BTreeSet<i64>) {
    for line in text.lines() {
        let trimmed = line.trim_start_matches('\u{feff}').trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let first = trimmed.split(';').next().unwrap_or("").trim();
        if let Ok(id) = first.parse::<i64>() {
            if id > 0 {
                province_ids.insert(id);
            }
        }
    }
}

pub fn collect_i64_tokens(text: &str, out: &mut BTreeSet<i64>) {
    for token in token_candidates(text) {
        if let Ok(value) = token.parse::<i64>() {
            out.insert(value);
        }
    }
}

pub fn collect_buildings(
    text: &str,
    buildings: &mut BTreeSet<String>,
    building_max_levels: &mut BTreeMap<String, i64>,
) {
    let mut found = BTreeSet::new();
    collect_named_entries(text, &mut found, &["buildings"]);
    for building in found {
        buildings.insert(building.clone());
        for block in blocks_named(text, &building) {
            if let Some(max_level) =
                block_assignment(&block, "max_level").and_then(|s| s.parse::<i64>().ok())
            {
                building_max_levels.insert(building.clone(), max_level);
            }
        }
    }
}

pub fn is_trait_definition_path(norm: &str) -> bool {
    norm.contains("/common/country_leader/")
        || norm.contains("/common/unit_leader/")
        || norm.contains("/common/traits/")
        || norm.contains("/common/scientist_traits/")
}

pub fn is_modifier_definition_path(norm: &str) -> bool {
    norm.contains("/common/modifiers/") || norm.contains("/common/dynamic_modifiers/")
}

pub fn collect_direct_entries_in_wrappers(
    text: &str,
    entries: &mut BTreeSet<String>,
    wrappers: &[&str],
) {
    let cleaned = strip_comments(text);
    for wrapper in wrappers {
        for block in blocks_named(&cleaned, wrapper) {
            for key in direct_block_keys(&block) {
                if !is_common_definition_field(&key) && is_identifier_like(&key) {
                    entries.insert(key);
                }
            }
        }
    }
}

pub fn collect_identifier_tokens_in_wrappers(
    text: &str,
    entries: &mut BTreeSet<String>,
    wrappers: &[&str],
) {
    let cleaned = strip_comments(text);
    for wrapper in wrappers {
        for block in blocks_named(&cleaned, wrapper) {
            entries.extend(
                token_candidates(&block)
                    .into_iter()
                    .filter(|token| is_reference_identifier(token))
                    .map(str::to_string),
            );
        }
    }
}

pub(crate) fn collect_opinion_ids(text: &str, ids: &mut BTreeSet<String>) {
    for (wrapper, block) in direct_child_blocks(&strip_comments(text)) {
        if wrapper == "opinion_modifiers" {
            collect_direct_child_entries(&block, ids);
        }
    }
}

pub fn collect_direct_child_entries(text: &str, entries: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for (key, _) in direct_child_blocks(&cleaned) {
        if is_identifier_like(&key) {
            entries.insert(key);
        }
    }
}

pub fn collect_dynamic_modifier_definition_ids(text: &str, entries: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for (key, _) in direct_child_blocks(&cleaned) {
        if key == "dynamic_modifiers" || is_common_definition_field(&key) {
            continue;
        }
        if is_identifier_like(&key) {
            entries.insert(key);
        }
    }
}

pub fn collect_dynamic_modifier_variables(text: &str, entries: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for (name, block) in direct_child_blocks(&cleaned) {
        if name == "dynamic_modifiers" {
            for (_, nested) in direct_child_blocks(&block) {
                collect_dynamic_modifier_variables_in_block(&nested, entries);
            }
        } else {
            collect_dynamic_modifier_variables_in_block(&block, entries);
        }
    }
}

pub fn collect_dynamic_modifier_variables_in_block(block: &str, entries: &mut BTreeSet<String>) {
    for key in direct_assignment_keys(block) {
        if is_dynamic_modifier_definition_meta_key_for_index(&key) {
            continue;
        }
        if let Some(value) = block_assignment(block, &key) {
            if is_dynamic_modifier_variable_ref(&value) {
                entries.insert(value);
            }
        }
    }
}

pub fn is_dynamic_modifier_definition_meta_key_for_index(key: &str) -> bool {
    matches!(
        key,
        "icon" | "enable" | "remove_trigger" | "attacker_modifier"
    )
}

pub fn is_dynamic_modifier_variable_ref(value: &str) -> bool {
    let value = value.trim();
    if value.is_empty()
        || matches!(value, "yes" | "no")
        || value.starts_with("GFX_")
        || value.parse::<f64>().is_ok()
    {
        return false;
    }
    value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '@'))
}

pub fn collect_markdown_heading_identifiers(text: &str, entries: &mut BTreeSet<String>) {
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("## ") else {
            continue;
        };
        let key = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('`');
        if is_identifier_like(key) && !is_documentation_section_heading(key) {
            entries.insert(key.to_string());
        }
    }
}

pub fn collect_documented_dynamic_scope_identifiers(text: &str, entries: &mut BTreeSet<String>) {
    let mut current = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("### ") {
            let key = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_matches('`');
            current = is_identifier_like(key).then(|| key.to_string());
            continue;
        }
        let Some(key) = current.as_ref() else {
            continue;
        };
        let Some(description) = trimmed.strip_prefix("* description:") else {
            continue;
        };
        let description = description.to_ascii_lowercase();
        let describes_return = description.contains("return") || description.contains("leader of");
        let describes_scope_object = [
            "country",
            "state",
            "character",
            "leader",
            "advisor",
            "operative",
            "scientist",
            "organization",
        ]
        .iter()
        .any(|kind| description.contains(kind));
        if describes_return && describes_scope_object {
            entries.insert(key.clone());
        }
    }
}

pub fn collect_markdown_code_assignment_keys(text: &str, entries: &mut BTreeSet<String>) {
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if !in_code {
            continue;
        }
        if let Some(key) = assignment_key(line) {
            if is_identifier_like(key) {
                entries.insert(key.to_string());
            }
        }
    }
}

pub fn collect_documented_modifier_expansions(text: &str, entries: &mut BTreeSet<String>) {
    let mut template = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            let candidate = heading
                .rsplit_once("</span>")
                .map(|(_, value)| value)
                .unwrap_or(heading)
                .trim();
            template = modifier_template_placeholder(candidate).map(str::to_string);
            continue;
        }
        let Some(current) = template.as_deref() else {
            continue;
        };
        let Some(types) = trimmed.strip_prefix("* **Modified types**:") else {
            continue;
        };
        let Some(start) = current.find('<') else {
            continue;
        };
        let Some(relative_end) = current[start..].find('>') else {
            continue;
        };
        let end = start + relative_end + 1;
        for value in types
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let value = value.trim_matches('`');
            let expanded = format!("{}{}{}", &current[..start], value, &current[end..]);
            if is_identifier_like(&expanded) {
                entries.insert(expanded);
            }
        }
    }
}

fn modifier_template_placeholder(value: &str) -> Option<&str> {
    let start = value.find('<')?;
    let end = start + value[start..].find('>')?;
    let placeholder = &value[start..=end];
    if placeholder.contains("span") {
        None
    } else {
        Some(value)
    }
}

pub fn is_documentation_section_heading(key: &str) -> bool {
    matches!(key, "Effects" | "Modifiers" | "Triggers" | "Table")
}

pub fn collect_technology_categories(text: &str, entries: &mut BTreeSet<String>) {
    for block in blocks_named(&strip_comments(text), "categories") {
        for token in token_candidates(&block) {
            if is_reference_identifier(token) {
                entries.insert(token.to_string());
            }
        }
    }
}

pub fn collect_named_entries(text: &str, entries: &mut BTreeSet<String>, wrappers: &[&str]) {
    for line in strip_comments(text).lines() {
        if let Some(key) = assignment_key(line) {
            if wrappers.contains(&key) || is_common_definition_field(key) {
                continue;
            }
            if key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            {
                entries.insert(key.to_string());
            }
        }
    }
}

pub fn collect_character_advisor_idea_tokens(text: &str, ideas: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for advisor in blocks_named(&cleaned, "advisor") {
        let Some(idea_token) = direct_assignment_value(&advisor, "idea_token") else {
            continue;
        };
        if is_reference_identifier(idea_token) {
            ideas.insert(idea_token.to_string());
        }
    }
}

pub fn collect_ideology_ids(
    text: &str,
    ideologies: &mut BTreeSet<String>,
    ideology_types: &mut BTreeSet<String>,
) {
    collect_direct_entries_in_wrappers(text, ideologies, &["ideologies"]);
    collect_direct_entries_in_wrappers(text, ideology_types, &["types"]);
}

pub fn finalize_ideology_derived_modifiers(index: &mut GameIndex) {
    for ideology in index.ideologies.clone() {
        if !is_reference_identifier(&ideology) {
            continue;
        }
        index.modifiers.insert(format!("{ideology}_drift"));
        index.modifiers.insert(format!("{ideology}_acceptance"));
    }
}

pub fn finalize_building_derived_modifiers(index: &mut GameIndex) {
    for building in index.buildings.clone() {
        if is_reference_identifier(&building) {
            index
                .modifiers
                .insert(format!("production_speed_{building}_factor"));
        }
    }
}

pub fn finalize_resource_derived_modifiers(index: &mut GameIndex) {
    for resource in index.resources.clone() {
        if !is_reference_identifier(&resource) {
            continue;
        }
        for prefix in [
            "country_resource_",
            "country_resource_cost_",
            "state_resource_",
            "temporary_state_resource_",
        ] {
            index.modifiers.insert(format!("{prefix}{resource}"));
        }
    }
}

pub fn collect_specialization_derived_modifiers(text: &str, modifiers: &mut BTreeSet<String>) {
    for (specialization, _) in direct_child_blocks(&strip_comments(text)) {
        if is_reference_identifier(&specialization) {
            modifiers.insert(format!("{specialization}_speed_factor"));
        }
    }
}

pub fn collect_duplicate_equipment_archetypes(
    text: &str,
    equipment_types: &mut BTreeSet<String>,
    aliases: &mut BTreeMap<String, String>,
) {
    let cleaned = strip_comments(text);
    for wrappers in blocks_named(&cleaned, "duplicate_archetypes") {
        for (alias, block) in direct_child_blocks(&wrappers) {
            let Some(archetype) = direct_assignment_value(&block, "archetype") else {
                continue;
            };
            if is_reference_identifier(&alias) && is_reference_identifier(archetype) {
                aliases.insert(alias, archetype.to_string());
            }
            for variants in blocks_named(&block, "variant_name") {
                equipment_types.extend(
                    direct_assignment_keys(&variants)
                        .into_iter()
                        .filter(|key| is_reference_identifier(key)),
                );
            }
        }
    }
}

pub fn finalize_equipment_derived_types(index: &mut GameIndex) {
    let base_types = index.equipment_types.clone();
    for (alias, archetype) in &index.equipment_duplicate_archetypes {
        for base_type in &base_types {
            let Some(suffix) = base_type.strip_prefix(archetype) else {
                continue;
            };
            if suffix.strip_prefix('_').is_some_and(|level| {
                !level.is_empty() && level.chars().all(|ch| ch.is_ascii_digit())
            }) {
                index.equipment_types.insert(format!("{alias}{suffix}"));
            }
        }
    }
}

pub fn collect_observed_modifier_ids(text: &str, entries: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for block in blocks_named(&cleaned, "modifier") {
        let assignment_keys = direct_assignment_keys(&block);
        if assignment_keys
            .iter()
            .any(|key| matches!(key.as_str(), "factor" | "base"))
        {
            continue;
        }
        let nested_keys = direct_child_blocks(&block)
            .into_iter()
            .map(|(key, _)| key)
            .collect::<BTreeSet<_>>();
        let conditional_add = assignment_keys.iter().any(|key| key == "add");
        for key in assignment_keys {
            if !nested_keys.contains(&key)
                && (!conditional_add || is_likely_modifier_assignment_key(&key))
                && is_modifier_ref_candidate(&key)
            {
                entries.insert(key);
            }
        }
    }
}

pub fn collect_generated_character_tokens(text: &str, entries: &mut BTreeSet<String>) {
    let cleaned = strip_comments(text);
    for block in blocks_named(&cleaned, "generate_character") {
        let Some(token) = block_assignment(&block, "token_base") else {
            continue;
        };
        if is_reference_identifier(&token) {
            entries.insert(token);
        }
    }
}

pub fn collect_modifier_definition_ids(text: &str, entries: &mut BTreeSet<String>) {
    for (key, _) in direct_child_blocks(&strip_comments(text)) {
        if is_reference_identifier(&key) {
            entries.insert(key);
        }
    }
}

pub fn is_common_definition_field(key: &str) -> bool {
    matches!(
        key,
        "cost"
            | "value"
            | "icon"
            | "show_on_map"
            | "always_shown"
            | "infrastructure_construction_effect"
            | "base_cost_conversion"
            | "damage"
            | "max_level"
            | "type"
            | "types"
            | "rules"
            | "modifiers"
            | "dynamic_faction_names"
    )
}

pub fn collect_idea_pictures(text: &str, pictures: &mut BTreeSet<String>) {
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    pictures.extend(
        sprites
            .into_iter()
            .filter_map(|sprite| sprite.strip_prefix("GFX_idea_").map(str::to_string)),
    );
}

pub fn collect_event_pictures(text: &str, pictures: &mut BTreeSet<String>) {
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    pictures.extend(
        sprites
            .into_iter()
            .filter(|sprite| sprite.starts_with("GFX_report_event_")),
    );
}

pub fn collect_decision_icons(text: &str, icons: &mut BTreeSet<String>) {
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    icons.extend(sprites.into_iter().filter_map(|sprite| {
        sprite
            .strip_prefix("GFX_decision_")
            .filter(|name| !name.starts_with("category_"))
            .map(str::to_string)
    }));
}

pub fn collect_decision_category_pictures(text: &str, pictures: &mut BTreeSet<String>) {
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    pictures.extend(sprites.into_iter().filter(|sprite| {
        sprite.starts_with("GFX_decision_category_")
            || sprite.starts_with("GFX_decision_cat_picture_")
    }));
}

pub fn collect_leader_portraits(text: &str, portraits: &mut BTreeSet<String>) {
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    portraits.extend(
        sprites
            .into_iter()
            .filter(|sprite| sprite.starts_with("GFX_portrait_")),
    );
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn game_index_json(index: &GameIndex) -> String {
    let indexed_roots = index
        .indexed_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    json::with_newline(json::report_object! {
        "game" => json::record!({
            "id": HOI4_PROFILE.id,
            "display_name": HOI4_PROFILE.display_name,
        }),
        "game_root" => index.game_root.to_string_lossy(),
        "indexed_roots" => indexed_roots,
        "layered_scan" => index.layered_scan.view(),
        "country_tags" => index.country_tags,
        "country_name_tags" => index.country_name_tags,
        "localisation_icon_names" => index.localisation_icon_names,
        "state_ids" => index.state_ids,
        "state_names" => index.state_names,
        "province_ids" => index.province_ids,
        "sprites" => index.sprites,
        "focus_goal_sprites" => index.focus_goal_sprites,
        "idea_pictures" => index.idea_pictures,
        "event_pictures" => index.event_pictures,
        "decision_icons" => index.decision_icons,
        "decision_categories" => index.decision_categories,
        "decision_category_pictures" => index.decision_category_pictures,
        "leader_portraits" => index.leader_portraits,
        "buildings" => index.buildings,
        "building_max_levels" => index.building_max_levels,
        "resources" => index.resources,
        "ideologies" => index.ideologies,
        "traits" => index.traits,
        "equipment_types" => index.equipment_types,
        "technologies" => index.technologies,
        "technology_categories" => index.technology_categories,
        "sub_units" => index.sub_units,
        "wargoal_types" => index.wargoal_types,
        "effects" => index.effects,
        "triggers" => index.triggers,
        "modifiers" => index.modifiers,
        "ideas" => index.ideas,
        "idea_names" => index.idea_names,
        "dynamic_modifiers" => index.dynamic_modifiers,
        "dynamic_modifier_variables" => index.dynamic_modifier_variables,
        "counts" => json::record!({
            "indexed_roots": index.indexed_roots.len(),
            "country_tags": index.country_tags.len(),
            "country_name_tags": index.country_name_tags.len(),
            "localisation_icon_names": index.localisation_icon_names.len(),
            "state_ids": index.state_ids.len(),
            "state_names": index.state_names.len(),
            "province_ids": index.province_ids.len(),
            "sprites": index.sprites.len(),
            "focus_goal_sprites": index.focus_goal_sprites.len(),
            "idea_pictures": index.idea_pictures.len(),
            "event_pictures": index.event_pictures.len(),
            "decision_icons": index.decision_icons.len(),
            "decision_categories": index.decision_categories.len(),
            "decision_category_pictures": index.decision_category_pictures.len(),
            "leader_portraits": index.leader_portraits.len(),
            "buildings": index.buildings.len(),
            "building_max_levels": index.building_max_levels.len(),
            "resources": index.resources.len(),
            "ideologies": index.ideologies.len(),
            "traits": index.traits.len(),
            "equipment_types": index.equipment_types.len(),
            "technologies": index.technologies.len(),
            "technology_categories": index.technology_categories.len(),
            "sub_units": index.sub_units.len(),
            "wargoal_types": index.wargoal_types.len(),
            "effects": index.effects.len(),
            "triggers": index.triggers.len(),
            "modifiers": index.modifiers.len(),
            "ideas": index.ideas.len(),
            "idea_names": index.idea_names.len(),
            "dynamic_modifiers": index.dynamic_modifiers.len(),
            "dynamic_modifier_variables": index.dynamic_modifier_variables.len(),
        });
        "modifier_definitions" => (!index.modifier_definitions.is_empty()).then_some(&index.modifier_definitions)
    })
}

#[cfg(feature = "cli-workflows")]
pub fn country_name_tags_json(values: &BTreeMap<String, BTreeSet<String>>) -> String {
    json::report_json(values)
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn code_catalog_json(index: &GameIndex, max_items: usize) -> String {
    let indexed_roots = index
        .indexed_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let mut categories = vec![
        code_catalog_category(
            "effects",
            "script_command",
            "Commands allowed in effect contexts such as completion_reward, option, immediate, and complete_effect.",
            &index.effects,
            max_items,
        ),
        code_catalog_category(
            "triggers",
            "script_condition",
            "Conditions allowed in trigger contexts such as available, visible, trigger, and limit.",
            &index.triggers,
            max_items,
        ),
        code_catalog_category(
            "modifiers",
            "modifier",
            "Modifier keys for national spirits, static modifiers, dynamic modifiers, and other verified modifier blocks.",
            &index.modifiers,
            max_items,
        ),
        code_catalog_category(
            "ideas",
            "idea",
            "National spirit and idea IDs from common/ideas; use these in add_ideas, remove_ideas, has_idea, and swap_ideas.",
            &index.ideas,
            max_items,
        ),
        code_catalog_category(
            "dynamic_modifiers",
            "dynamic_modifier",
            "Dynamic modifier definition IDs from common/dynamic_modifiers; use these in add_dynamic_modifier, remove_dynamic_modifier, and has_dynamic_modifier.",
            &index.dynamic_modifiers,
            max_items,
        ),
        code_catalog_category(
            "dynamic_modifier_variables",
            "dynamic_modifier_variable",
            "Variables read by dynamic modifiers; update them through verified scripted effects or set_variable/add_to_variable before forcing a dynamic modifier refresh.",
            &index.dynamic_modifier_variables,
            max_items,
        ),
        code_catalog_category(
            "buildings",
            "game_data_id",
            "Building IDs for state-scoped construction effects.",
            &index.buildings,
            max_items,
        ),
        code_catalog_category(
            "resources",
            "game_data_id",
            "Resource IDs for state resource effects.",
            &index.resources,
            max_items,
        ),
        code_catalog_category(
            "equipment_types",
            "game_data_id",
            "Equipment IDs for stockpile, production, and technology effects.",
            &index.equipment_types,
            max_items,
        ),
        code_catalog_category(
            "technologies",
            "game_data_id",
            "Technology IDs for set_technology and prerequisite checks.",
            &index.technologies,
            max_items,
        ),
        code_catalog_category(
            "technology_categories",
            "game_data_id",
            "Technology category IDs for technology definitions and bonuses.",
            &index.technology_categories,
            max_items,
        ),
        code_catalog_category(
            "sub_units",
            "game_data_id",
            "Sub-unit IDs for division templates and unit effects.",
            &index.sub_units,
            max_items,
        ),
        code_catalog_category(
            "wargoal_types",
            "game_data_id",
            "Wargoal type IDs for create_wargoal.",
            &index.wargoal_types,
            max_items,
        ),
        code_catalog_category(
            "country_tags",
            "resource_id",
            "Country tags found in indexed country tag files.",
            &index.country_tags,
            max_items,
        ),
        code_catalog_category(
            "focus_ids",
            "resource_id",
            "National focus IDs already defined in indexed roots.",
            &index.focus_ids,
            max_items,
        ),
        code_catalog_category(
            "sprites",
            "resource_id",
            "All named GFX *Type resource IDs, including tiled, animated, progress, shield, text, and ordinary sprite blocks.",
            &index.sprites,
            max_items,
        ),
        code_catalog_category(
            "focus_goal_sprites",
            "resource_id",
            "Registered focus goal sprite IDs.",
            &index.focus_goal_sprites,
            max_items,
        ),
        code_catalog_category(
            "idea_pictures",
            "resource_id",
            "Bare idea picture names derived from registered GFX_idea_* sprites.",
            &index.idea_pictures,
            max_items,
        ),
        code_catalog_category(
            "event_pictures",
            "resource_id",
            "Registered event picture sprite IDs.",
            &index.event_pictures,
            max_items,
        ),
        code_catalog_category(
            "decision_icons",
            "resource_id",
            "Bare decision icon names derived from registered GFX_decision_* sprites.",
            &index.decision_icons,
            max_items,
        ),
        code_catalog_category(
            "decision_categories",
            "decision_category",
            "Decision category IDs defined under common/decisions/categories; reuse these when adding decisions to dependency categories.",
            &index.decision_categories,
            max_items,
        ),
        code_catalog_category(
            "decision_category_pictures",
            "resource_id",
            "Registered decision category picture sprite IDs.",
            &index.decision_category_pictures,
            max_items,
        ),
        code_catalog_category(
            "leader_portraits",
            "resource_id",
            "Registered leader portrait sprite IDs.",
            &index.leader_portraits,
            max_items,
        ),
        code_catalog_category(
            "state_ids",
            "map_id",
            "Indexed state IDs; use plan-history-edit before writing history/state files.",
            &index.state_ids,
            max_items,
        ),
        code_catalog_category(
            "province_ids",
            "map_id",
            "Indexed province IDs; use plan-history-edit before writing capitals, VP, or unit locations.",
            &index.province_ids,
            max_items,
        ),
    ];
    if !index.modifier_definitions.is_empty() {
        let definitions = &index.modifier_definitions;
        categories.push(CatalogCategory {
            id: "modifier_definitions",
            kind: "modifier",
            description: "Custom modifier keys. Query a symbol for its display format and declared categories.",
            count: definitions.len(),
            truncated: definitions.len() > max_items,
            items: definitions.keys().take(max_items).cloned().collect(),
        });
    }
    let rules = vec![
        "Treat missing category entries as unknown; do not invent Clausewitz keys or resource IDs.",
        "LLM output should state intent or structured cards; Rust writers assemble final Clausewitz code.",
        "Use effects only in effect contexts, triggers only in trigger contexts, modifiers inside verified modifier blocks, and dynamic modifier IDs only through add_dynamic_modifier/remove_dynamic_modifier/has_dynamic_modifier.",
        "For variable-driven dynamic modifiers, prefer a verified scripted_effect such as change_<dynamic_modifier><slot> = yes after setting temp_<dynamic_modifier>; do not invent change_* helpers or variable names.",
        "Unresolved mapping comments, TODO generated code markers, and placeholder IDs are strict validation errors.",
        "Run validate --game-root <HOI4 root> --strict-code-index or --final-check before accepting generated code.",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    json::with_newline(json::report_object! {
        "schema" => "hoi4skill.code_catalog.v1",
        "game" => json::record!({
            "id": HOI4_PROFILE.id,
            "display_name": HOI4_PROFILE.display_name,
        }),
        "game_root" => index.game_root.to_string_lossy(),
        "indexed_roots" => indexed_roots,
        "layered_scan" => index.layered_scan.view(),
        "max_items_per_category" => max_items,
        "anti_hallucination_rules" => rules,
        "categories" => categories,
        "counts" => json::record!({
            "categories": categories.len(),
            "effects": index.effects.len(),
            "triggers": index.triggers.len(),
            "modifiers": index.modifiers.len(),
            "dynamic_modifiers": index.dynamic_modifiers.len(),
            "dynamic_modifier_variables": index.dynamic_modifier_variables.len(),
            "resources": index.buildings.len()
                + index.resources.len()
                + index.equipment_types.len()
                + index.technologies.len()
                + index.technology_categories.len()
                + index.sub_units.len()
                + index.wargoal_types.len(),
            "resource_ids": index.country_tags.len()
                + index.focus_ids.len()
                + index.sprites.len()
                + index.focus_goal_sprites.len()
                + index.idea_pictures.len()
                + index.event_pictures.len()
                + index.decision_icons.len()
                + index.decision_categories.len()
                + index.decision_category_pictures.len()
                + index.leader_portraits.len(),
            "map_ids": index.state_ids.len()
                + index.province_ids.len(),
        }),
    })
}

#[cfg(any(test, feature = "cli-workflows"))]
#[derive(serde::Serialize)]
struct CatalogCategory<'a> {
    id: &'a str,
    kind: &'a str,
    description: &'a str,
    count: usize,
    truncated: bool,
    items: Vec<String>,
}

// v1 lists every symbol as text, including numeric province and state IDs.
#[cfg(any(test, feature = "cli-workflows"))]
fn code_catalog_category<'a, T: std::fmt::Display>(
    id: &'a str,
    kind: &'a str,
    description: &'a str,
    values: &BTreeSet<T>,
    max_items: usize,
) -> CatalogCategory<'a> {
    CatalogCategory {
        id,
        kind,
        description,
        count: values.len(),
        truncated: values.len() > max_items,
        items: values
            .iter()
            .take(max_items)
            .map(ToString::to_string)
            .collect(),
    }
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct CodeSymbolMatch {
    pub category: &'static str,
    pub kind: &'static str,
    pub symbol: String,
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn check_code_symbol_json(
    index: &GameIndex,
    symbol: &str,
    requested_kind: Option<&str>,
) -> (String, bool) {
    let matches = code_symbol_matches(index, symbol, requested_kind);
    #[derive(serde::Serialize)]
    struct DefinitionView<'a> {
        #[serde(flatten)]
        definition: &'a ModifierDefinition,
        #[serde(skip_serializing_if = "Option::is_none")]
        display_name: Option<&'a str>,
    }
    let definition = matches
        .iter()
        .filter(|m| m.kind == "modifier")
        .find_map(|m| {
            let definition = index.modifier_definitions.get(&m.symbol)?;
            let display_name = index
                .localisation_entries
                .get(&m.symbol)
                .or_else(|| {
                    index
                        .localisation_entries
                        .get(&format!("MODIFIER_{}", m.symbol.to_ascii_uppercase()))
                })
                .map(String::as_str)
                .filter(|name| !name.is_empty());
            Some(DefinitionView {
                definition,
                display_name,
            })
        });
    let ok = !matches.is_empty();
    let semantic_candidates = if ok {
        Vec::new()
    } else {
        related_code_symbol_matches(index, symbol, requested_kind, 8)
    };
    let candidates = code_symbol_candidates(symbol)
        .into_iter()
        .collect::<Vec<_>>();
    let message = if ok {
        format!(
            "`{}` is indexed as {}.",
            symbol,
            matches
                .iter()
                .map(|item| format!("{}/{}", item.category, item.kind))
                .collect::<Vec<_>>()
                .join(", ")
        )
    } else {
        format!(
            "`{}` is not indexed{}; do not emit it as Clausewitz code until code-catalog evidence exists.",
            symbol,
            requested_kind
                .map(|kind| format!(" as `{kind}`"))
                .unwrap_or_default()
        )
    };
    (
        json::with_newline(json::report_object! {
            "schema" => "hoi4skill.code_symbol_check.v1",
            "ok" => ok,
            "symbol" => symbol,
            "requested_kind" => requested_kind,
            "normalized_candidates" => candidates,
            "matches" => matches,
            "semantic_candidates" => semantic_candidates,
            "message" => message,
            "anti_hallucination_rule" => "If ok is false, fail generation instead of inventing syntax or resources.";
            "modifier_definition" => definition
        }),
        ok,
    )
}

pub fn related_code_symbol_matches(
    index: &GameIndex,
    query: &str,
    requested_kind: Option<&str>,
    limit: usize,
) -> Vec<CodeSymbolMatch> {
    related_layer_matches(index, None, false, query, requested_kind, limit)
}

// Rank the combined candidates before truncating. A project cache is tied to
// one base generation and must never populate the base's own query cache.
pub(crate) fn related_layer_matches(
    index: &GameIndex,
    project: Option<&GameIndex>,
    validation_profile: bool,
    query: &str,
    requested_kind: Option<&str>,
    limit: usize,
) -> Vec<CodeSymbolMatch> {
    let cache = project.unwrap_or(index);
    if index.suppress_related_symbol_search {
        return Vec::new();
    }
    let cache_key = (
        requested_kind.unwrap_or("").to_string(),
        query.to_string(),
        limit,
    );
    if let Some(cached) = cache
        .related_symbol_cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .get(&cache_key)
        .cloned()
    {
        return cached;
    }
    let matches = related_code_symbol_matches_uncached(
        index,
        project,
        validation_profile,
        query,
        requested_kind,
        limit,
    );
    cache
        .related_symbol_cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(cache_key, matches.clone());
    matches
}

fn related_code_symbol_matches_uncached(
    index: &GameIndex,
    project: Option<&GameIndex>,
    validation_profile: bool,
    query: &str,
    requested_kind: Option<&str>,
    limit: usize,
) -> Vec<CodeSymbolMatch> {
    let mut scored = Vec::new();
    let query = SearchQuery::new(query);
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "effects",
        "effect",
        Some(&index.effects),
        project.map(|p| &p.effects),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "triggers",
        "trigger",
        Some(&index.triggers),
        project.map(|p| &p.triggers),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "modifiers",
        "modifier",
        Some(&index.modifiers),
        project.map(|p| &p.modifiers),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "ideas",
        "idea",
        Some(&index.ideas),
        project.map(|p| &p.ideas),
    );
    collect_related_name_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "ideas",
        "idea",
        &project.unwrap_or(index).idea_names,
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "dynamic_modifiers",
        "dynamic_modifier",
        Some(&index.dynamic_modifiers),
        project.map(|p| &p.dynamic_modifiers),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "dynamic_modifier_variables",
        "dynamic_modifier_variable",
        Some(&index.dynamic_modifier_variables),
        project.map(|p| &p.dynamic_modifier_variables),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "buildings",
        "resource_id",
        Some(&index.buildings),
        project.map(|p| &p.buildings),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "resources",
        "resource_id",
        Some(&index.resources),
        project.map(|p| &p.resources),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "equipment_types",
        "resource_id",
        Some(&index.equipment_types),
        project.map(|p| &p.equipment_types),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "technologies",
        "resource_id",
        Some(&index.technologies),
        project.map(|p| &p.technologies),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "technology_categories",
        "resource_id",
        Some(&index.technology_categories),
        project.map(|p| &p.technology_categories),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "sub_units",
        "resource_id",
        Some(&index.sub_units),
        project.map(|p| &p.sub_units),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "wargoal_types",
        "resource_id",
        Some(&index.wargoal_types),
        project.map(|p| &p.wargoal_types),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "country_tags",
        "resource_id",
        Some(&index.country_tags),
        project.map(|p| &p.country_tags),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "sprites",
        "resource_id",
        Some(&index.sprites),
        project.map(|p| &p.sprites),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "focus_goal_sprites",
        "resource_id",
        (!validation_profile).then_some(&index.focus_goal_sprites),
        project.map(|p| &p.focus_goal_sprites),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "idea_pictures",
        "resource_id",
        Some(&index.idea_pictures),
        project.map(|p| &p.idea_pictures),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "event_pictures",
        "resource_id",
        Some(&index.event_pictures),
        project.map(|p| &p.event_pictures),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "decision_icons",
        "resource_id",
        (!validation_profile).then_some(&index.decision_icons),
        project.map(|p| &p.decision_icons),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "decision_categories",
        "decision_category",
        (!validation_profile).then_some(&index.decision_categories),
        project.map(|p| &p.decision_categories),
    );
    collect_related_code_symbol_matches(
        &mut scored,
        &query,
        requested_kind,
        "decision_category_pictures",
        "resource_id",
        (!validation_profile).then_some(&index.decision_category_pictures),
        project.map(|p| &p.decision_category_pictures),
    );
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.symbol.cmp(&b.1.symbol)));
    scored.dedup_by(|a, b| a.1.category == b.1.category && a.1.symbol == b.1.symbol);
    scored
        .into_iter()
        .filter(|(score, _)| *score > 0)
        .take(limit)
        .map(|(_, item)| item)
        .collect()
}

fn collect_related_code_symbol_matches(
    out: &mut Vec<(i32, CodeSymbolMatch)>,
    query: &SearchQuery<'_>,
    requested_kind: Option<&str>,
    category: &'static str,
    kind: &'static str,
    base: Option<&BTreeSet<String>>,
    project: Option<&BTreeSet<String>>,
) {
    if !code_symbol_kind_allowed(requested_kind, category, kind) {
        return;
    }
    for symbol in base
        .into_iter()
        .flatten()
        .chain(project.into_iter().flatten())
    {
        let score = query.score(symbol);
        if score > 0 {
            out.push((
                score,
                CodeSymbolMatch {
                    category,
                    kind,
                    symbol: symbol.clone(),
                },
            ));
        }
    }
}

fn collect_related_name_code_symbol_matches(
    out: &mut Vec<(i32, CodeSymbolMatch)>,
    query: &SearchQuery<'_>,
    requested_kind: Option<&str>,
    category: &'static str,
    kind: &'static str,
    names: &BTreeMap<String, BTreeSet<String>>,
) {
    if !code_symbol_kind_allowed(requested_kind, category, kind) {
        return;
    }
    for (name, symbols) in names {
        let score = query.score(name);
        if score <= 0 {
            continue;
        }
        for symbol in symbols {
            out.push((
                score,
                CodeSymbolMatch {
                    category,
                    kind,
                    symbol: symbol.clone(),
                },
            ));
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn related_code_symbol_score(query: &str, symbol: &str) -> i32 {
    SearchQuery::new(query).score(symbol)
}

// Prepare the query once, even for a miss against many thousands of IDs.
struct SearchQuery<'a> {
    trimmed: &'a str,
    norm: String,
    terms: Vec<String>,
}
impl<'a> SearchQuery<'a> {
    fn new(query: &'a str) -> Self {
        Self {
            trimmed: query.trim(),
            norm: normalize_code_search_text(query),
            terms: semantic_code_search_terms(query)
                .into_iter()
                .map(normalize_code_search_text)
                .collect(),
        }
    }
    fn score(&self, symbol: &str) -> i32 {
        let query_trimmed = self.trimmed;
        let symbol_trimmed = symbol.trim();
        if !query_trimmed.is_empty() && !symbol_trimmed.is_empty() {
            if query_trimmed == symbol_trimmed {
                return 220;
            }
            if query_trimmed.contains(symbol_trimmed) || symbol_trimmed.contains(query_trimmed) {
                return 110;
            }
        }
        let query_norm = self.norm.as_str();
        let symbol_norm = normalize_code_search_text(symbol);
        if query_norm.is_empty() || symbol_norm.is_empty() {
            return 0;
        }
        let mut score = 0;
        if query_norm == symbol_norm {
            score += 200;
        } else if symbol_norm.contains(query_norm) || query_norm.contains(&symbol_norm) {
            score += 90;
        }
        let symbol_tokens = symbol_norm.split('_');
        for token in query_norm.split('_') {
            if is_generic_code_search_token(token) {
                continue;
            }
            if token.len() >= 3 && symbol_tokens.clone().any(|candidate| candidate == token) {
                score += 20;
            } else if token.len() >= 4
                && symbol_tokens
                    .clone()
                    .any(|candidate| candidate.contains(token) || token.contains(candidate))
            {
                score += 8;
            }
        }
        for term_norm in &self.terms {
            if symbol_norm == *term_norm {
                score += 120;
            } else if symbol_norm.contains(term_norm) {
                score += 70;
            }
        }
        let distance = bounded_levenshtein(query_norm, &symbol_norm, 4);
        if distance <= 4 && query_norm.len().abs_diff(symbol_norm.len()) <= 4 {
            score += 30 - distance as i32 * 5;
        }
        score
    }
}
pub fn semantic_code_search_terms(query: &str) -> Vec<&'static str> {
    let mut terms = Vec::new();
    if contains_any(
        query,
        &["政治点", "政治力量", "political power", "political_power"],
    ) {
        terms.extend(["add_political_power", "political_power_factor"]);
    }
    if contains_any(query, &["稳定", "stability"]) {
        terms.extend(["add_stability", "stability_factor"]);
    }
    if contains_any(
        query,
        &["战争支持", "战争支援", "war support", "war_support"],
    ) {
        terms.extend(["add_war_support", "war_support_factor"]);
    }
    if contains_any(
        query,
        &["战争正当化", "正当化战争", "war goal", "wargoal", "justify"],
    ) {
        terms.extend(["justify_war_goal_time", "create_wargoal"]);
    }
    if contains_any(query, &["民族精神", "idea"]) {
        terms.extend(["add_ideas", "remove_ideas", "has_idea"]);
    }
    if contains_any(query, &["事件", "event"]) {
        terms.extend(["country_event", "news_event"]);
    }
    if contains_any(query, &["战争中", "无战争", "和平", "has war"]) {
        terms.push("has_war");
    }
    if contains_any(query, &["工厂", "军工", "民工", "building", "factory"]) {
        terms.extend([
            "add_building_construction",
            "arms_factory",
            "industrial_complex",
        ]);
    }
    terms
}

fn normalize_code_search_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut separator = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            if separator && !out.is_empty() {
                out.push('_');
            }
            separator = false;
            out.push(ch.to_ascii_lowercase());
        } else if ch == '_' || ch == '-' || ch.is_whitespace() {
            separator = true;
        }
    }
    out
}

fn is_generic_code_search_token(token: &str) -> bool {
    matches!(
        token,
        "add" | "set" | "remove" | "has" | "is" | "get" | "create" | "delete"
    )
}

fn bounded_levenshtein(a: &str, b: &str, max_distance: usize) -> usize {
    if a.len().abs_diff(b.len()) > max_distance {
        return max_distance + 1;
    }
    let mut prev = (0..=b.len()).collect::<Vec<_>>();
    let mut curr = vec![0; b.len() + 1];
    for (i, ca) in a.bytes().enumerate() {
        curr[0] = i + 1;
        let mut row_min = curr[0];
        for (j, cb) in b.bytes().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
            row_min = row_min.min(curr[j + 1]);
        }
        if row_min > max_distance {
            return max_distance + 1;
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn code_symbol_matches(
    index: &GameIndex,
    symbol: &str,
    requested_kind: Option<&str>,
) -> Vec<CodeSymbolMatch> {
    let candidates = code_symbol_candidates(symbol);
    let mut matches = Vec::new();
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "effects",
        "effect",
        &index.effects,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "triggers",
        "trigger",
        &index.triggers,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "modifiers",
        "modifier",
        &index.modifiers,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "ideas",
        "idea",
        &index.ideas,
    );
    if code_symbol_kind_allowed(requested_kind, "ideas", "idea") {
        for candidate in &candidates {
            if let Some(ids) = index.idea_names.get(candidate) {
                for id in ids {
                    matches.push(CodeSymbolMatch {
                        category: "ideas",
                        kind: "idea",
                        symbol: id.clone(),
                    });
                }
            }
        }
    }
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "dynamic_modifiers",
        "dynamic_modifier",
        &index.dynamic_modifiers,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "dynamic_modifier_variables",
        "dynamic_modifier_variable",
        &index.dynamic_modifier_variables,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "buildings",
        "resource_id",
        &index.buildings,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "resources",
        "resource_id",
        &index.resources,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "equipment_types",
        "resource_id",
        &index.equipment_types,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "technologies",
        "resource_id",
        &index.technologies,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "technology_categories",
        "resource_id",
        &index.technology_categories,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "sub_units",
        "resource_id",
        &index.sub_units,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "wargoal_types",
        "resource_id",
        &index.wargoal_types,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "country_tags",
        "resource_id",
        &index.country_tags,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "focus_ids",
        "resource_id",
        &index.focus_ids,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "sprites",
        "resource_id",
        &index.sprites,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "focus_goal_sprites",
        "resource_id",
        &index.focus_goal_sprites,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "idea_pictures",
        "resource_id",
        &index.idea_pictures,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "event_pictures",
        "resource_id",
        &index.event_pictures,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "decision_icons",
        "resource_id",
        &index.decision_icons,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "decision_categories",
        "decision_category",
        &index.decision_categories,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "decision_category_pictures",
        "resource_id",
        &index.decision_category_pictures,
    );
    push_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "leader_portraits",
        "resource_id",
        &index.leader_portraits,
    );
    push_i64_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "state_ids",
        "map_id",
        &index.state_ids,
    );
    push_i64_code_symbol_match(
        &mut matches,
        requested_kind,
        &candidates,
        "province_ids",
        "map_id",
        &index.province_ids,
    );
    matches
}

#[cfg(any(test, feature = "cli-workflows"))]
fn code_symbol_candidates(symbol: &str) -> BTreeSet<String> {
    let mut candidates = BTreeSet::new();
    let trimmed = symbol.trim().trim_matches('"').trim_matches('\'');
    if trimmed.is_empty() {
        return candidates;
    }
    candidates.insert(trimmed.to_string());
    if let Some(rest) = trimmed.strip_prefix("GFX_idea_") {
        candidates.insert(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("GFX_decision_") {
        candidates.insert(rest.to_string());
    }
    candidates
}

#[cfg(any(test, feature = "cli-workflows"))]
fn push_code_symbol_match(
    matches: &mut Vec<CodeSymbolMatch>,
    requested_kind: Option<&str>,
    candidates: &BTreeSet<String>,
    category: &'static str,
    kind: &'static str,
    values: &BTreeSet<String>,
) {
    if !code_symbol_kind_allowed(requested_kind, category, kind) {
        return;
    }
    for candidate in candidates {
        if values.contains(candidate) {
            matches.push(CodeSymbolMatch {
                category,
                kind,
                symbol: candidate.clone(),
            });
        }
    }
}

#[cfg(any(test, feature = "cli-workflows"))]
fn push_i64_code_symbol_match(
    matches: &mut Vec<CodeSymbolMatch>,
    requested_kind: Option<&str>,
    candidates: &BTreeSet<String>,
    category: &'static str,
    kind: &'static str,
    values: &BTreeSet<i64>,
) {
    if !code_symbol_kind_allowed(requested_kind, category, kind) {
        return;
    }
    for candidate in candidates {
        if let Ok(value) = candidate.parse::<i64>() {
            if values.contains(&value) {
                matches.push(CodeSymbolMatch {
                    category,
                    kind,
                    symbol: value.to_string(),
                });
            }
        }
    }
}

fn code_symbol_kind_allowed(requested_kind: Option<&str>, category: &str, kind: &str) -> bool {
    let Some(requested_kind) = requested_kind else {
        return true;
    };
    let requested = requested_kind.trim().to_ascii_lowercase();
    if requested == kind || requested == category {
        return true;
    }
    matches!(
        (requested.as_str(), category, kind),
        ("script_command", "effects", "effect")
            | ("effect", "effects", "effect")
            | ("script_condition", "triggers", "trigger")
            | ("condition", "triggers", "trigger")
            | ("trigger", "triggers", "trigger")
            | ("modifier", "modifiers", "modifier")
            | ("idea", "ideas", "idea")
            | ("ideas", "ideas", "idea")
            | ("national_spirit", "ideas", "idea")
            | ("national-spirit", "ideas", "idea")
            | ("dynamic_modifier", "dynamic_modifiers", "dynamic_modifier")
            | ("dynamic_modifiers", "dynamic_modifiers", "dynamic_modifier")
            | (
                "dynamic_modifier_variable",
                "dynamic_modifier_variables",
                "dynamic_modifier_variable"
            )
            | (
                "dynamic_modifier_variables",
                "dynamic_modifier_variables",
                "dynamic_modifier_variable"
            )
            | (
                "decision_category",
                "decision_categories",
                "decision_category"
            )
            | ("decision", "decision_categories", "decision_category")
            | ("building", "buildings", "resource_id")
            | ("buildings", "buildings", "resource_id")
            | ("resource", "resources", "resource_id")
            | ("resources", "resources", "resource_id")
            | ("resource_id", _, "resource_id")
            | ("event_picture", "event_pictures", "resource_id")
            | ("event_picture", "sprites", "resource_id")
            | ("sprite", "sprites", "resource_id")
            | ("gfx", "sprites", "resource_id")
            | ("map", _, "map_id")
            | ("map_id", _, "map_id")
    )
}
