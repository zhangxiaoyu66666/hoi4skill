#[allow(unused_imports)]
use super::*;

#[test]
fn validator_warns_for_late_namespace_and_event_id_overflow() {
    let path = Path::new("M:\\mod\\events\\late_namespace.txt");
    let text = r#"
country_event = {
	id = sov_nep.200001
	title = sov_nep.200001.t
	desc = sov_nep.200001.d
	is_triggered_only = yes
	option = { name = sov_nep.200001.a }
}

add_namespace = sov_nep
"#;
    let mut ids = BTreeMap::new();
    let mut namespaces = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_ids_and_namespaces(path, text, &mut ids, &mut namespaces, &mut reporter);

    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("uses number 200001")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("should be declared at the top level")));
}

#[test]
fn validator_collects_focus_localisation_refs() {
    let path = Path::new("M:\\mod\\common\\national_focus\\sov_focus.txt");
    let mut refs = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_localisation_refs(
        path,
        "focus = { id = SOV_focus_0_0 icon = GFX_goal_generic_construct_civ_factory }",
        &mut refs,
        &mut reporter,
    );

    assert!(refs.contains_key("SOV_focus_0_0"));
    assert!(refs.contains_key("SOV_focus_0_0_desc"));
    assert!(reporter.warnings.is_empty());
}

#[test]
fn validator_warns_for_missing_sprite_texture() {
    let root = unique_temp_dir("missing-sprite");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("interface").join("icons.gfx");
    let mut reporter = Reporter::default();

    check_sprite_textures(
        &root,
        &path,
        r#"spriteType = { name = "GFX_missing_icon" texturefile = "gfx/interface/missing.png" }"#,
        None,
        &mut reporter,
    );
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("sprite texturefile not found")));
}

#[test]
fn validator_accepts_sprite_textures_from_indexed_roots() {
    let workspace = unique_temp_dir("indexed-sprite-texture");
    let root = workspace.join("submod");
    let dep = workspace.join("dep");
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(dep.join("gfx/interface/goals")).unwrap();
    let path = root.join("interface").join("icons.gfx");
    fs::write(dep.join("gfx/interface/goals/shared.dds"), dds::header()).unwrap();
    let mut index = GameIndex::default();
    index.indexed_roots.push(dep.clone());
    let mut reporter = Reporter::default();

    check_sprite_textures(
        &root,
        &path,
        r#"spriteType = { name = "GFX_shared_icon" texturefile = "gfx/interface/goals/shared.dds" }"#,
        Some(&index),
        &mut reporter,
    );
    fs::remove_dir_all(&workspace).unwrap();

    assert!(reporter.warnings.is_empty());
}

#[test]
fn validator_detects_unknown_custom_gfx_refs() {
    let script_path = Path::new("M:\\mod\\common\\national_focus\\focus.txt");
    let mut sprites = BTreeSet::new();
    let mut refs = BTreeMap::new();

    collect_sprite_names(
        r#"spriteType = { name = "GFX_local_icon" texturefile = "gfx/interface/local.png" }"#,
        &mut sprites,
    );
    collect_gfx_refs(
        script_path,
        "focus = { icon = GFX_local_icon }\nfocus = { icon = GFX_goal_generic_political_reform }\nfocus = { icon = GFX_my_missing_icon }",
        &mut refs,
    );

    let unknown = refs
        .keys()
        .filter(|sprite| !sprites.contains(*sprite) && !is_known_vanilla_gfx(sprite))
        .cloned()
        .collect::<Vec<_>>();

    assert_eq!(unknown, vec!["GFX_my_missing_icon".to_string()]);
}

#[test]
fn read_utf8_lossy_reuses_valid_utf8_and_preserves_bom_lossy_semantics() {
    let root = unique_temp_dir("read-utf8-lossy");
    let path = root.join("input.txt");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &path,
        [
            0xef, 0xbb, 0xbf, 0xef, 0xbb, 0xbf, b'v', b'a', b'l', b'i', b'd', b' ', 0xff,
        ],
    )
    .unwrap();

    let text = read_utf8_lossy(&path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(text, "valid �");
}

#[test]
fn validation_overlay_skips_heavy_maps_and_retains_base_localisation_lookups() {
    let root = unique_temp_dir("validation-index-overlay");
    let focus_dir = root.join("common").join("national_focus");
    fs::create_dir_all(&focus_dir).unwrap();
    fs::write(
        focus_dir.join("test.txt"),
        "focus_tree = { id = test_tree focus = { id = TST_base_focus } }\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.sprites.insert("GFX_test".to_string());
    index
        .country_name_tags
        .entry("测试国".to_string())
        .or_default()
        .insert("TST".to_string());
    index
        .localisation_entries
        .insert("TST_base_focus".to_string(), "基础国策".to_string());
    index.localisation_entries.insert(
        "TST_base_focus_desc".to_string(),
        "基础国策描述".to_string(),
    );

    let overlay = clone_game_index_for_validation(&index);
    assert!(overlay.sprites.contains("GFX_test"));
    assert!(overlay.country_name_tags.is_empty());
    assert!(overlay.localisation_entries.is_empty());

    let report = validate_mod_with_options(&root, Some(&index), ValidationOptions::default())
        .expect("validation should use the base index for localisation fallback");
    fs::remove_dir_all(&root).unwrap();
    assert!(!report
        .errors
        .iter()
        .any(|error| error.contains("localisation key TST_base_focus")));
}

#[test]
fn game_index_ignores_nested_shadow_resource_trees_outside_root_load_paths() {
    let root = unique_temp_dir("game-index-pruned-root");
    let shadow = root.join("unrelated").join("common").join("country_tags");
    let dlc_interface = root.join("dlc").join("dlc999_test").join("interface");
    let dlc_ideas = root
        .join("dlc")
        .join("dlc999_test")
        .join("common")
        .join("ideas");
    fs::create_dir_all(&shadow).unwrap();
    fs::create_dir_all(&dlc_interface).unwrap();
    fs::create_dir_all(&dlc_ideas).unwrap();
    fs::write(
        shadow.join("shadow_tags.txt"),
        "ZZZ = \"countries/Shadow.txt\"\n",
    )
    .unwrap();
    fs::write(
        dlc_interface.join("test.gfx"),
        "spriteType = { name = GFX_test_dlc_sprite texturefile = \"gfx/test.dds\" }\n",
    )
    .unwrap();
    fs::write(
        dlc_ideas.join("test.txt"),
        "ideas = { country = { TST_dlc_idea = {} } }\n",
    )
    .unwrap();

    let index = build_game_index(&root).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(!index.country_tags.contains("ZZZ"));
    assert!(index.sprites.contains("GFX_test_dlc_sprite"));
    assert!(index.ideas.contains("TST_dlc_idea"));
}

#[test]
fn validation_game_index_keeps_localisation_keys_without_heavy_values_or_aliases() {
    let root = unique_temp_dir("validation-index-profile");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("test_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_name:0 \"测试国\"\n TST_focus:0 \"测试国策\"\n",
    )
    .unwrap();

    let index = build_game_index_with_profile(&root, &[], GameIndexProfile::Validation).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(index.localisation_entries.contains_key("TST_name"));
    assert!(index.localisation_entries.contains_key("TST_focus"));
    assert!(index.localisation_entries.values().all(String::is_empty));
    assert!(index.localisation_entry_aliases.is_empty());
    assert!(index.country_name_tags.is_empty());
    assert!(index.localisation_icon_names.is_empty());
}

#[test]
fn reference_game_index_scans_only_reference_symbols_and_resource_rules() {
    let root = unique_temp_dir("reference-index-profile");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## add_political_power\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("buildings").join("test.txt"),
        "buildings = { test_factory = { max_level = 1 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("test_goals.gfx"),
        "spriteTypes = { spriteType = { name = GFX_goal_test texturefile = \"gfx/interface/goals/test.dds\" } }\n",
    )
    .unwrap();

    let index =
        build_game_index_with_profile(&root, &[], GameIndexProfile::ClausewitzReference).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(index.effects.contains("add_political_power"));
    assert!(index.focus_goal_sprites.contains("GFX_goal_test"));
    assert!(!index.buildings.contains("test_factory"));
}

#[test]
fn documentation_catalog_indexes_all_markdown_families_without_polluting_code_index() {
    let game = unique_temp_dir("documentation-catalog");
    let docs = game.join("documentation");
    fs::create_dir_all(&docs).unwrap();
    fs::write(
        docs.join("effects_documentation.md"),
        "# Effects\n## add_political_power\nAdds political power.\n",
    )
    .unwrap();
    fs::write(
        docs.join("script_math_functions.md"),
        "# Script Math Functions\n## clamp\nClamps a dynamic value.\n",
    )
    .unwrap();
    let output = game.join("documentation.json");

    cmd_documentation_catalog(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--query".to_string(),
        "clamp".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let index = build_game_index_with_profile(&game, &[], GameIndexProfile::CodeCatalog).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.documentation_catalog.v1\""));
    assert!(json.contains("\"documents_total\": 2"));
    assert!(json.contains("script_math_functions.md"));
    assert!(json.contains("\"heading\": \"clamp\""));
    assert!(!index.effects.contains("clamp"));
}

#[test]
fn game_index_cache_invalidates_changed_and_deleted_files() {
    let root = unique_temp_dir("game-index-cache-invalidation");
    let effects = root.join("common").join("scripted_effects");
    fs::create_dir_all(&effects).unwrap();
    let file = effects.join("test.txt");
    fs::write(&file, "cached_old_effect = { add_political_power = 1 }\n").unwrap();

    let first = build_game_index_with_profile(&root, &[], GameIndexProfile::CodeCatalog).unwrap();
    assert!(first.effects.contains("cached_old_effect"));

    fs::write(
        &file,
        "cached_new_effect_with_longer_name = { add_political_power = 2 }\n",
    )
    .unwrap();
    let second = build_game_index_with_profile(&root, &[], GameIndexProfile::CodeCatalog).unwrap();
    assert!(!second.effects.contains("cached_old_effect"));
    assert!(second
        .effects
        .contains("cached_new_effect_with_longer_name"));

    fs::remove_file(&file).unwrap();
    let third = build_game_index_with_profile(&root, &[], GameIndexProfile::CodeCatalog).unwrap();
    assert!(!third.effects.contains("cached_new_effect_with_longer_name"));

    let cache = game_index_cache_path(&root, GameIndexProfile::CodeCatalog).unwrap();
    fs::remove_dir_all(&root).unwrap();
    let _ = fs::remove_file(cache);
}

#[test]
fn game_index_collects_tags_states_and_sprites() {
    let root = unique_temp_dir("game-index");
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("common").join("country_tag_aliases")).unwrap();
    fs::create_dir_all(root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(root.join("common").join("resources")).unwrap();
    fs::create_dir_all(root.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(root.join("common").join("country_leader")).unwrap();
    fs::create_dir_all(root.join("common").join("units").join("equipment")).unwrap();
    fs::create_dir_all(root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(root.join("common").join("units")).unwrap();
    fs::create_dir_all(root.join("common").join("wargoals")).unwrap();
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("modifier_definitions")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("history").join("states")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(root.join("map")).unwrap();
    fs::write(
        root.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\nITA = \"countries/Italy.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("country_tag_aliases")
            .join("aliases.txt"),
        "SOV_ALIAS = { }\n",
    )
    .unwrap();
    fs::write(
        root.join("history").join("states").join("64-Moscow.txt"),
        "state = { id = 64 name = \"STATE_64\" provinces = { 123 456 } }",
    )
    .unwrap();
    fs::write(
        root.join("map").join("definition.csv"),
        "province;red;green;blue;x\n789;1;2;3;land\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("buildings").join("00_buildings.txt"),
        "buildings = {\n  arms_factory = { cost = 7200 max_level = 5 }\n  industrial_complex = {\n    cost = 7200\n    max_level = 10\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  oil = { icon = 1 }\n  steel = { icon = 2 }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { conservatism = {} } }\n  communism = { types = { marxism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("country_leader")
            .join("00_traits.txt"),
        "leader_traits = {\n  popular_figurehead = { random = no }\n  war_industrialist = { random = no }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = {\n  infantry_equipment = { year = 1936 }\n  artillery_equipment = { year = 1936 }\n}\nduplicate_archetypes = {\n  small_plane_cas_airframe = { archetype = small_plane_airframe type = cas }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("technologies")
            .join("infantry.txt"),
        "technologies = {\n  infantry_weapons = { categories = { infantry tech_infantry } }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("units").join("00_units.txt"),
        "sub_units = {\n  infantry = { sprite = infantry }\n  artillery_brigade = { sprite = artillery }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("wargoals").join("00_wargoals.txt"),
        "wargoal_types = {\n  annex_everything = { sprite_index = 1 }\n  puppet_wargoal_focus = { sprite_index = 2 }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("sov_dynamic_modifiers.txt"),
        "SOV_workers_dynamic_modifier = { icon = GFX_idea_workers_council stability_factor = SOV_workers_stability_factor }\ndynamic_modifiers = { SOV_wrapped_dynamic_modifier = { political_power_factor = SOV_wrapped_power } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("modifier_definitions")
            .join("modifier_definitions.txt"),
        "daily_popularity_drift = { color_type = good value_type = number }\ncustom_tooltip_modifier = { color_type = bad }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideas").join("sov_ideas.txt"),
        "ideas = { country = { SOV_workers_council = { picture = workers_council modifier = { stability_factor = 0.05 } } } hidden_ideas = { SOV_hidden_scars = { picture = workers_council } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## Table\n\n## stability_factor\n\n## political_power_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## Table\n\n## add_political_power\n\n## add_opinion_modifier\n\n## create_unit\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("triggers_documentation.md"),
        "## Triggers\n\n## Table\n\n## has_war\n\n## has_completed_focus\n\n## has_idea\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_game_focus_icon" texturefile = "gfx/interface/goals/game.dds" }
spriteType = { name = "GFX_focus_generic_workers" texturefile = "gfx/interface/goals/workers.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("interface").join("ideas.gfx"),
        r#"spriteTypes = {
 spriteType = { name = "GFX_idea_workers_council" texturefile = "gfx/interface/ideas/workers.dds" }
 corneredTileSpriteType = { name = "GFX_tiled_workers_panel" textureFile = "gfx/interface/panel.dds" }
}"#,
    )
    .unwrap();
    fs::write(
        root.join("interface").join("decisions.gfx"),
        r#"spriteType = { name = "GFX_decision_SOV_the_workers_dictatorship" texturefile = "gfx/interface/decisions/workers.dds" }
spriteType = { name = "GFX_decision_category_generic_communism" texturefile = "gfx/interface/decisions/category_communism.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_soviet_workers_revolution" texturefile = "gfx/event_pictures/workers.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("interface").join("leader_portraits.gfx"),
        r#"spriteType = { name = "GFX_portrait_SOV_lenin" texturefile = "gfx/leaders/SOV/lenin.dds" }
spriteType = { name = "GFX_portrait_GER_wilhelm_ii" texturefile = "gfx/leaders/GER/wilhelm_ii.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sov_l_simp_chinese.yml"),
        "l_simp_chinese:\n SOV_workers_council:0 \"工人委员会\"\n SOV_hidden_scars:0 \"隐藏的伤痕\"\n",
    )
    .unwrap();

    let index = build_game_index(&root).unwrap();
    let json = game_index_json(&index);
    fs::remove_dir_all(&root).unwrap();

    assert!(index.country_tags.contains("SOV"));
    assert!(index.country_tags.contains("ITA"));
    assert!(index.country_tags.contains("SOV_ALIAS"));
    assert!(index.state_ids.contains(&64));
    assert_eq!(index.state_names.get("STATE_64"), Some(&64));
    assert!(index.province_ids.contains(&123));
    assert!(index.province_ids.contains(&456));
    assert!(index.province_ids.contains(&789));
    assert!(index.sprites.contains("GFX_goal_game_focus_icon"));
    assert!(index
        .focus_goal_sprites
        .contains("GFX_goal_game_focus_icon"));
    assert!(index
        .focus_goal_sprites
        .contains("GFX_focus_generic_workers"));
    assert!(index.idea_pictures.contains("workers_council"));
    assert!(index
        .event_pictures
        .contains("GFX_report_event_soviet_workers_revolution"));
    assert!(index
        .decision_icons
        .contains("SOV_the_workers_dictatorship"));
    assert!(index
        .decision_category_pictures
        .contains("GFX_decision_category_generic_communism"));
    assert!(index.leader_portraits.contains("GFX_portrait_SOV_lenin"));
    assert!(index
        .leader_portraits
        .contains("GFX_portrait_GER_wilhelm_ii"));
    assert!(index.buildings.contains("arms_factory"));
    assert_eq!(index.building_max_levels.get("arms_factory"), Some(&5));
    assert_eq!(
        index.building_max_levels.get("industrial_complex"),
        Some(&10)
    );
    assert!(index.resources.contains("oil"));
    assert!(index.ideologies.contains("democratic"));
    assert!(index.ideologies.contains("communism"));
    assert!(!index.ideologies.contains("conservatism"));
    assert!(!index.ideologies.contains("marxism"));
    assert!(index.ideology_types.contains("conservatism"));
    assert!(index.ideology_types.contains("marxism"));
    assert!(index.traits.contains("popular_figurehead"));
    assert!(index.equipment_types.contains("infantry_equipment"));
    assert!(index.equipment_types.contains("small_plane_cas_airframe"));
    assert!(index.technologies.contains("infantry_weapons"));
    assert!(index.technology_categories.contains("tech_infantry"));
    assert!(index.sub_units.contains("infantry"));
    assert!(index.wargoal_types.contains("annex_everything"));
    assert!(index.effects.contains("add_political_power"));
    assert!(index.effects.contains("add_opinion_modifier"));
    assert!(!index.effects.contains("Effects"));
    assert!(index.triggers.contains("has_war"));
    assert!(index.triggers.contains("has_completed_focus"));
    assert!(!index.triggers.contains("Triggers"));
    assert!(index.modifiers.contains("stability_factor"));
    assert!(index.modifiers.contains("democratic_drift"));
    assert!(index.modifiers.contains("democratic_acceptance"));
    assert!(index.modifiers.contains("communism_drift"));
    assert!(index.modifiers.contains("communism_acceptance"));
    assert!(index.modifiers.contains("daily_popularity_drift"));
    assert!(index.modifiers.contains("custom_tooltip_modifier"));
    assert!(!index.modifiers.contains("Modifiers"));
    assert!(index.ideas.contains("SOV_workers_council"));
    assert!(index.ideas.contains("SOV_hidden_scars"));
    assert_eq!(
        index
            .idea_names
            .get("工人委员会")
            .and_then(|ids| ids.iter().next()),
        Some(&"SOV_workers_council".to_string())
    );
    assert!(index
        .dynamic_modifiers
        .contains("SOV_workers_dynamic_modifier"));
    assert!(index
        .dynamic_modifiers
        .contains("SOV_wrapped_dynamic_modifier"));
    assert!(!index.dynamic_modifiers.contains("dynamic_modifiers"));
    assert!(index
        .dynamic_modifier_variables
        .contains("SOV_workers_stability_factor"));
    assert!(index
        .dynamic_modifier_variables
        .contains("SOV_wrapped_power"));
    assert!(json.contains("\"country_tags\": [\"ITA\", \"SOV\", \"SOV_ALIAS\"]"));
    assert!(json.contains("\"state_ids\": [64]"));
    assert!(json.contains("\"state_names\": {\"STATE_64\": 64}"));
    assert!(json.contains("\"province_ids\": [123, 456, 789]"));
    assert!(json.contains("\"GFX_goal_game_focus_icon\""));
    assert!(json.contains(
        "\"focus_goal_sprites\": [\"GFX_focus_generic_workers\", \"GFX_goal_game_focus_icon\"]"
    ));
    assert!(json.contains("\"idea_pictures\": [\"workers_council\"]"));
    assert!(json.contains("\"event_pictures\": [\"GFX_report_event_soviet_workers_revolution\"]"));
    assert!(json.contains("\"decision_icons\": [\"SOV_the_workers_dictatorship\"]"));
    assert!(json
        .contains("\"decision_category_pictures\": [\"GFX_decision_category_generic_communism\"]"));
    assert!(json.contains(
        "\"leader_portraits\": [\"GFX_portrait_GER_wilhelm_ii\", \"GFX_portrait_SOV_lenin\"]"
    ));
    assert!(json.contains("\"buildings\": [\"arms_factory\", \"industrial_complex\"]"));
    assert!(
        json.contains("\"building_max_levels\": {\"arms_factory\": 5, \"industrial_complex\": 10}")
    );
    assert!(json.contains("\"resources\": [\"oil\", \"steel\"]"));
    assert!(json.contains("\"ideologies\": [\"communism\", \"democratic\"]"));
    assert!(json.contains("\"traits\": [\"popular_figurehead\", \"war_industrialist\"]"));
    assert!(json.contains(
        "\"equipment_types\": [\"artillery_equipment\", \"infantry_equipment\", \"small_plane_cas_airframe\"]"
    ));
    assert!(json.contains("\"technologies\": [\"infantry_weapons\"]"));
    assert!(json.contains("\"technology_categories\": [\"infantry\", \"tech_infantry\"]"));
    assert!(json.contains("\"sub_units\": [\"artillery_brigade\", \"infantry\"]"));
    assert!(json.contains("\"wargoal_types\": [\"annex_everything\", \"puppet_wargoal_focus\"]"));
    assert!(json.contains(
        "\"effects\": [\"add_opinion_modifier\", \"add_political_power\", \"create_unit\"]"
    ));
    assert!(json.contains("\"triggers\": [\"has_completed_focus\", \"has_idea\", \"has_war\"]"));
    assert!(json.contains("communism_acceptance"));
    assert!(json.contains("democratic_drift"));
    assert!(json.contains("daily_popularity_drift"));
    assert!(json.contains("\"ideas\": [\"SOV_hidden_scars\", \"SOV_workers_council\"]"));
    assert!(json.contains("\"工人委员会\": [\"SOV_workers_council\"]"));
    assert!(json.contains(
        "\"dynamic_modifiers\": [\"SOV_workers_dynamic_modifier\", \"SOV_wrapped_dynamic_modifier\"]"
    ));
    assert!(json.contains(
        "\"dynamic_modifier_variables\": [\"SOV_workers_stability_factor\", \"SOV_wrapped_power\"]"
    ));
}

#[test]
fn strict_dynamic_modifier_accepts_ideology_derived_modifiers() {
    let mut index = GameIndex::default();
    index.ideologies.insert("totalist".to_string());
    index.ideologies.insert("social_democrat".to_string());
    finalize_ideology_derived_modifiers(&mut index);
    let mut reporter = Reporter::default();

    check_dynamic_modifier_definition_block(
        Path::new("M:/mod/common/dynamic_modifiers/test.txt"),
        "test_policy",
        "icon = GFX_idea_test\ntotalist_drift = test_totalist_var\nsocial_democrat_acceptance = 0.05\nmystery_drift = 0.1\n",
        &index,
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    let errors = reporter.errors.join("\n");
    assert!(!errors.contains("unknown modifier `totalist_drift`"));
    assert!(!errors.contains("unknown modifier `social_democrat_acceptance`"));
    assert!(errors.contains("mystery_drift"));
}

#[test]
fn game_index_derives_building_modifiers_and_observes_real_modifier_blocks() {
    let mut index = GameIndex::default();
    index.buildings.insert("arms_factory".to_string());
    finalize_building_derived_modifiers(&mut index);
    assert!(index
        .modifiers
        .contains("production_speed_arms_factory_factor"));

    collect_observed_modifier_ids(
        r#"
ideas = {
    country = {
        official_idea = {
            modifier = {
                political_advisor_cost_factor = -0.25
                custom_modifier_tooltip = official_idea_tt
            }
            ai_will_do = {
                modifier = {
                    factor = 2
                    has_war = yes
                }
            }
        }
    }
}
"#,
        &mut index.observed_modifiers,
    );
    assert!(index
        .observed_modifiers
        .contains("political_advisor_cost_factor"));
    assert!(!index.observed_modifiers.contains("custom_modifier_tooltip"));
    assert!(!index.observed_modifiers.contains("has_war"));
}

#[test]
fn intrinsic_modifier_usage_is_cached_even_when_ideas_are_layer_masked() {
    let game_root = unique_temp_dir("intrinsic-modifier-usage");
    let target_root = unique_temp_dir("intrinsic-modifier-target");
    let ideas = game_root.join("common").join("ideas");
    fs::create_dir_all(&ideas).unwrap();
    fs::create_dir_all(&target_root).unwrap();
    fs::write(
        ideas.join("official.txt"),
        "ideas = { country = { official = { modifier = { political_advisor_cost_factor = -0.25 } } } }",
    )
    .unwrap();
    fs::write(
        target_root.join("descriptor.mod"),
        "name=\"Target\"\nreplace_path=\"common/ideas\"\n",
    )
    .unwrap();
    let index = build_game_index_with_profile_for_target(
        &game_root,
        &[],
        &target_root,
        GameIndexProfile::Validation,
        LayeredScanOptions {
            use_index_cache: false,
            ..LayeredScanOptions::effective()
        },
    )
    .unwrap();
    assert!(index.modifiers.contains("political_advisor_cost_factor"));
    fs::remove_dir_all(game_root).unwrap();
    fs::remove_dir_all(target_root).unwrap();
}

#[test]
fn code_catalog_classifies_indexed_hoi4_code_for_model_use() {
    let root = unique_temp_dir("code-catalog");
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(root.join("common").join("resources")).unwrap();
    fs::create_dir_all(root.join("common").join("modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("history").join("states")).unwrap();
    fs::write(
        root.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("buildings")
            .join("00_buildings.txt"),
        "buildings = { arms_factory = { max_level = 5 } industrial_complex = { max_level = 10 } }",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = { oil = {} steel = {} }",
    )
    .unwrap();
    fs::write(
        root.join("common").join("modifiers").join("00_static.txt"),
        "static_modifiers = { test_static = { stability_factor = 0.05 } }",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("00_dynamic.txt"),
        "test_dynamic = { icon = GFX_idea_unknown stability_factor = test_dynamic_stability }",
    )
    .unwrap();
    fs::write(
        root.join("history").join("states").join("64-Moscow.txt"),
        "state = { id = 64 name = \"STATE_64\" provinces = { 123 } }",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("triggers_documentation.md"),
        "## Triggers\n\n## has_war\n\n## has_idea\n",
    )
    .unwrap();
    let output = root.join("catalog.json");

    cmd_code_catalog(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--max-items".to_string(),
        "1".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.code_catalog.v1\""));
    assert!(json.contains("\"id\": \"effects\""));
    assert!(json.contains("\"kind\": \"script_command\""));
    assert!(json.contains("\"id\": \"triggers\""));
    assert!(json.contains("\"kind\": \"script_condition\""));
    assert!(json.contains("\"id\": \"modifiers\""));
    assert!(json.contains("\"kind\": \"modifier\""));
    assert!(json.contains("\"id\": \"dynamic_modifiers\""));
    assert!(json.contains("\"kind\": \"dynamic_modifier\""));
    assert!(json.contains("\"id\": \"dynamic_modifier_variables\""));
    assert!(json.contains("\"kind\": \"dynamic_modifier_variable\""));
    assert!(json.contains("\"id\": \"buildings\""));
    assert!(json.contains("\"id\": \"country_tags\""));
    assert!(json.contains("\"id\": \"state_ids\""));
    assert!(json.contains("\"items\": [\"add_political_power\"]"));
    assert!(json.contains("\"truncated\": true"));
    assert!(json.contains("Treat missing category entries as unknown"));
    assert!(json.contains("\"effects\": 2"));
    assert!(json.contains("\"triggers\": 2"));
    assert!(json.contains("\"modifiers\": 3"));
    assert!(json.contains("\"dynamic_modifiers\": 1"));
    assert!(json.contains("\"dynamic_modifier_variables\": 1"));
}

#[test]
fn check_code_symbol_classifies_known_hoi4_code_and_rejects_wrong_kind() {
    let root = unique_temp_dir("check-code-symbol");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("triggers_documentation.md"),
        "## Triggers\n\n## has_war\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("ideas.gfx"),
        r#"spriteTypes = {
 spriteType = { name = "GFX_idea_workers_council" texturefile = "gfx/interface/ideas/workers.dds" }
 corneredTileSpriteType = { name = "GFX_tiled_workers_panel" textureFile = "gfx/interface/panel.dds" }
}"#,
    )
    .unwrap();
    let effect_output = root.join("effect.json");
    let wrong_kind_output = root.join("wrong_kind.json");
    let idea_output = root.join("idea.json");
    let sprite_output = root.join("sprite.json");

    cmd_check_code_symbol(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "add_political_power".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--output".to_string(),
        effect_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_check_code_symbol(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "GFX_tiled_workers_panel".to_string(),
        "--kind".to_string(),
        "sprite".to_string(),
        "--output".to_string(),
        sprite_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let err = cmd_check_code_symbol(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "add_political_power".to_string(),
        "--kind".to_string(),
        "modifier".to_string(),
        "--output".to_string(),
        wrong_kind_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_check_code_symbol(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "GFX_idea_workers_council".to_string(),
        "--kind".to_string(),
        "resource_id".to_string(),
        "--output".to_string(),
        idea_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let effect_json = read_utf8_lossy(&effect_output).unwrap();
    let wrong_kind_json = read_utf8_lossy(&wrong_kind_output).unwrap();
    let idea_json = read_utf8_lossy(&idea_output).unwrap();
    let sprite_json = read_utf8_lossy(&sprite_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(effect_json.contains("\"schema\": \"hoi4skill.code_symbol_check.v1\""));
    assert!(effect_json.contains("\"ok\": true"));
    assert!(effect_json.contains("\"category\": \"effects\""));
    assert!(effect_json.contains("\"kind\": \"effect\""));
    assert!(err.contains("was not found in the indexed HOI4 code catalog for kind `modifier`"));
    assert!(wrong_kind_json.contains("\"ok\": false"));
    assert!(wrong_kind_json.contains("do not emit it as Clausewitz code"));
    assert!(idea_json.contains("\"ok\": true"));
    assert!(idea_json.contains("\"category\": \"idea_pictures\""));
    assert!(idea_json.contains("\"symbol\": \"workers_council\""));
    assert!(idea_json.contains(
        "\"normalized_candidates\": [\"GFX_idea_workers_council\", \"workers_council\"]"
    ));
    assert!(sprite_json.contains("\"ok\": true"));
    assert!(sprite_json.contains("\"category\": \"sprites\""));
    assert!(sprite_json.contains("\"symbol\": \"GFX_tiled_workers_panel\""));
}

#[test]
fn check_code_symbol_returns_semantic_candidates_for_bad_ai_symbol() {
    let root = unique_temp_dir("check-code-symbol-semantic-candidates");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    let output = root.join("symbol.json");

    let err = cmd_check_code_symbol(&[
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "add_politicalpower".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("was not found"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"semantic_candidates\""));
    assert!(json.contains("\"symbol\": \"add_political_power\""));
}

#[test]
fn related_code_symbol_matches_can_scope_buildings_and_resources() {
    let mut index = GameIndex::default();
    index.buildings.insert("arms_factory".to_string());
    index.resources.insert("steel".to_string());
    index
        .focus_goal_sprites
        .insert("GFX_goal_steel".to_string());
    index.technologies.insert("steel_production".to_string());

    let building_matches = related_code_symbol_matches(&index, "arm_factory", Some("building"), 5)
        .into_iter()
        .map(|item| item.category.to_string())
        .collect::<Vec<_>>();
    let resource_matches = related_code_symbol_matches(&index, "steel", Some("resource"), 5)
        .into_iter()
        .map(|item| item.category.to_string())
        .collect::<Vec<_>>();

    assert_eq!(building_matches, vec!["buildings".to_string()]);
    assert_eq!(resource_matches, vec!["resources".to_string()]);
}

#[test]
fn compile_intent_turns_llm_shorthand_into_modifier_code() {
    let root = unique_temp_dir("compile-intent");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.intent_compile.v1\""));
    assert!(json.contains("\"intent\": \"战争正当化 = -10%\""));
    assert!(json.contains("\"kind\": \"idea_modifier_candidate\""));
    assert!(json.contains("\"code\": \"justify_war_goal_time = -0.1\""));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"status\": \"blocked\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("\"can_apply\": false"));
    assert!(json.contains("code index was not checked"));
    assert!(json.contains("\"anti_hallucination_rule\""));
}

#[test]
fn compile_intent_require_final_code_fails_on_draft_mappings() {
    let root = unique_temp_dir("compile-intent-require-final");
    fs::create_dir_all(&root).unwrap();
    let game = root.join("game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## justify_war_goal_time\n",
    )
    .unwrap();
    let no_index_output = root.join("no_index.json");
    let loose_index_output = root.join("loose_index.json");
    let strict_output = root.join("strict.json");

    let no_index = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--require-final-code".to_string(),
        "--output".to_string(),
        no_index_output.to_string_lossy().to_string(),
    ]);
    let loose_index = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--fail-on-draft".to_string(),
        "--output".to_string(),
        loose_index_output.to_string_lossy().to_string(),
    ]);
    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--no-draft".to_string(),
        "--output".to_string(),
        strict_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let no_index_json = read_utf8_lossy(&no_index_output).unwrap();
    let loose_index_json = read_utf8_lossy(&loose_index_output).unwrap();
    let strict_json = read_utf8_lossy(&strict_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(no_index.is_err());
    assert!(no_index
        .unwrap_err()
        .to_string()
        .contains("produced draft-only code"));
    assert!(no_index_json.contains("\"final_code_allowed\": false"));
    assert!(no_index_json.contains("code index was not checked"));
    assert!(loose_index.is_err());
    assert!(loose_index_json.contains("\"code_index_checked\": true"));
    assert!(loose_index_json.contains("\"final_code_allowed\": false"));
    assert!(loose_index_json.contains("strict code index was not requested"));
    assert!(strict_json.contains("\"strict_code_index\": true"));
    assert!(strict_json.contains("\"final_code_allowed\": true"));
    assert!(strict_json.contains("\"can_apply\": true"));
}

#[test]
fn compile_intent_routes_named_dynamic_modifier_effects_through_scripted_changes() {
    let root = unique_temp_dir("compile-intent-dynamic-modifier");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n production_factory_max_efficiency_factor = CHI_made_in_china15\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\nchange_CHI_made_in_china15 = { add_to_variable = { CHI_made_in_china15 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china15_tt }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n change_CHI_made_in_china15_tt:0 \"生产效率上限：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "中国制造 的效果 建造速度+10%\n生产效率上限+0.05".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"effect_strategies\": [\"dynamic_modifier_scripted_effect_protocol\"]"));
    assert!(json.contains("\"effect_strategy\": \"dynamic_modifier_scripted_effect_protocol\""));
    assert!(json.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(json.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(json.contains("change_CHI_made_in_china7 = yes"));
    assert!(json.contains("set_temp_variable = { temp_CHI_made_in_china = 0.05 }"));
    assert!(json.contains("change_CHI_made_in_china15 = yes"));
    assert!(json.contains("Variable-driven dynamic modifier update"));
    assert!(!json.contains("add_ideas"));
    assert!(!json.contains("_idea"));
}

#[test]
fn compile_intent_accepts_model_normalized_dynamic_modifier_change() {
    let root = unique_temp_dir("compile-intent-model-normalized-dynamic");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "hoi4skill_intent:\n类型：动态修正变更\n动态修正：中国制造\n效果：建造速度+10%".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"effect_strategies\": [\"dynamic_modifier_scripted_effect_protocol\"]"));
    assert!(json.contains("model_normalized: CHI_made_in_china"));
    assert!(json.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(json.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(json.contains("change_CHI_made_in_china7 = yes"));
    assert!(!json.contains("add_ideas"));
}

#[test]
fn plan_dynamic_modifier_change_outputs_verified_protocol_only() {
    let root = unique_temp_dir("plan-dynamic-modifier-change");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n production_factory_max_efficiency_factor = CHI_made_in_china15\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\nchange_CHI_made_in_china15 = { add_to_variable = { CHI_made_in_china15 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china15_tt }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n change_CHI_made_in_china15_tt:0 \"生产效率上限：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("dynamic_plan.json");

    cmd_plan_dynamic_modifier_change(&[
        "--text".to_string(),
        "中国制造 的效果 建造速度+10%\n生产效率上限+0.05".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\""));
    assert!(json.contains("\"dynamic_modifier\": \"CHI_made_in_china\""));
    assert!(json.contains("\"can_apply\": true"));
    assert!(json.contains("\"effect_strategies\": [\"dynamic_modifier_scripted_effect_protocol\"]"));
    assert!(json.contains("\"effect_strategy\": \"dynamic_modifier_scripted_effect_protocol\""));
    assert!(json.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(json.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(json.contains("change_CHI_made_in_china7 = yes"));
    assert!(json.contains("\"verified_scripted_effects\": [\"change_CHI_made_in_china15\", \"change_CHI_made_in_china7\"]"));
    assert!(json.contains("Do not convert a variable-driven dynamic modifier into add_ideas"));
    assert!(!json.contains("\"can_apply\": false"));
    assert!(!json.contains("add_ideas ="));
}

#[test]
fn plan_dynamic_modifier_change_execute_generates_dynamic_modifier_protocol() {
    let root = unique_temp_dir("plan-dynamic-modifier-change-execute");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(mod_root.join("common")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Generated Dynamic\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    let output = root.join("dynamic_plan.json");

    cmd_plan_dynamic_modifier_change(&[
        "--text".to_string(),
        "tgc_rus_made_in_country 的效果 建造速度 +10%\n生产效率上限 +0.05".to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "RUS".to_string(),
        "--prefix".to_string(),
        "tgc_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("tgc_rus_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("tgc_rus_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "RUS")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"executed\": true"));
    assert!(json.contains("\"can_apply\": true"));
    assert!(json.contains("tgc_rus_made_in_country"));
    assert!(json.contains("change_tgc_rus_made_in_country_build_speed"));
    assert!(dynamic.contains("tgc_rus_made_in_country = {"));
    assert!(
        dynamic.contains("production_speed_buildings_factor = tgc_rus_made_in_country_build_speed")
    );
    assert!(dynamic.contains(
        "production_factory_max_efficiency_factor = tgc_rus_made_in_country_max_efficiency"
    ));
    assert!(scripted.contains(
        "add_to_variable = { tgc_rus_made_in_country_build_speed = temp_tgc_rus_made_in_country }"
    ));
    assert!(scripted.contains("add_dynamic_modifier = { modifier = tgc_rus_made_in_country }"));
    assert!(loc.contains("tgc_rus_made_in_country"));
    assert!(loc.contains("建造速度"));
    assert!(loc.contains("生产效率上限"));
    assert!(!dynamic.contains("ideas ="));
    assert!(!scripted.contains("add_ideas"));
}

#[test]
fn plan_dynamic_modifier_change_blocks_missing_scripted_helper_without_idea_fallback() {
    let root = unique_temp_dir("plan-dynamic-modifier-change-missing-helper");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("dynamic_plan.json");

    let err = cmd_plan_dynamic_modifier_change(&[
        "--text".to_string(),
        "中国制造 的效果 建造速度+10%".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("dynamic modifier change plan blocked"));
    assert!(json.contains("\"can_apply\": false"));
    assert!(json.contains("no verified change_* scripted effect slot matched"));
    assert!(json.contains("do not create a national spirit fallback"));
    assert!(
        json.contains("dynamic modifier change must resolve to verified country_effect snippets")
    );
    assert!(!json.contains("add_ideas ="));
}

#[test]
fn compile_intent_routes_national_spirit_replacement_to_swap_ideas() {
    let root = unique_temp_dir("compile-intent-swap-ideas");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common").join("ideas").join("cpc_ideas.txt"),
        "ideas = { country = { CPC_party_unity = { picture = generic_political_reform } CPC_party_split = { picture = generic_political_reform modifier = { stability_factor = -0.5 political_power_gain = -1 } } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## swap_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("cpc_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC_party_unity:0 \"中国共产党的团结\"\n CPC_party_split:0 \"中国共产党的分裂\"\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "逆转改革开放国策 效果：\n民族精神：中国共产党的团结 替换为中国共产党的分裂 效果为 稳定度-50% 政治点数-1"
            .to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"effect_strategies\": [\"replace_national_spirit_with_swap_ideas\"]"));
    assert!(json.contains("\"effect_strategy\": \"replace_national_spirit_with_swap_ideas\""));
    assert!(json.contains(
        "swap_ideas = {\\n\\tremove_idea = CPC_party_unity\\n\\tadd_idea = CPC_party_split\\n}"
    ));
    assert!(json.contains("stability_factor = -0.5"));
    assert!(json.contains("political_power_gain = -1"));
    assert!(!json.contains("add_ideas"));
    assert!(!json.contains("remove_ideas"));
}

#[test]
fn compile_intent_can_create_new_replacement_spirit_when_user_supplies_effects() {
    let root = unique_temp_dir("compile-intent-create-swap-idea");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common").join("ideas").join("cpc_ideas.txt"),
        "ideas = { country = { CPC_party_unity = { picture = generic_political_reform } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## swap_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("cpc_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC_party_unity:0 \"中国共产党的团结\"\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "民族精神：中国共产党的团结 替换为中国共产党的分裂 效果为 稳定度-50% 政治点数-1"
            .to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--prefix".to_string(),
        "cpc_reform".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains(
        "\"effect_strategies\": [\"create_national_spirit_definition\", \"localise_generated_symbol\", \"replace_national_spirit_with_swap_ideas\"]"
    ));
    assert!(json.contains("\"kind\": \"idea_definition\""));
    assert!(json.contains("\"effect_strategy\": \"replace_national_spirit_with_swap_ideas\""));
    assert!(json.contains("\"effect_strategy\": \"create_national_spirit_definition\""));
    assert!(json.contains("remove_idea = CPC_party_unity"));
    assert!(json.contains("add_idea = cpc_reform_spirit_"));
    assert!(json.contains("picture = generic_production_bonus"));
    assert!(json.contains("stability_factor = -0.5"));
    assert!(json.contains("political_power_gain = -1"));
    assert!(!json.contains("<idea id for 中国共产党的分裂>"));
}

#[test]
fn compile_intent_can_create_added_spirit_from_focus_effect_text() {
    let root = unique_temp_dir("compile-intent-add-new-spirit");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"kind\": \"country_effect\""));
    assert!(json.contains(
        "\"effect_strategies\": [\"add_existing_or_generated_national_spirit\", \"create_national_spirit_definition\", \"localise_generated_symbol\"]"
    ));
    assert!(json.contains("\"effect_strategy\": \"add_existing_or_generated_national_spirit\""));
    assert!(json.contains("add_ideas = chi_reform_spirit_"));
    assert!(json.contains("\"kind\": \"idea_definition\""));
    assert!(json.contains("\"effect_strategy\": \"create_national_spirit_definition\""));
    assert!(json.contains("picture = generic_production_bonus"));
    assert!(json.contains("stability_factor = -0.1"));
    assert!(json.contains("\"kind\": \"localisation_entry\""));
    assert!(json.contains("资本家的反抗"));
    assert!(json.contains("\"patch_plan\""));
    assert!(json.contains("\"planned_files\": [\"common/ideas/chi_reform_ideas.txt\", \"localisation/simp_chinese/CHI_l_simp_chinese.yml\"]"));
    assert!(json.contains("\"destination\": \"effect_context\""));
    assert!(json.contains("\"target\": \"common/ideas/chi_reform_ideas.txt\""));
    assert!(json.contains("\"target\": \"localisation/simp_chinese/CHI_l_simp_chinese.yml\""));
    assert!(json
        .contains("\"generated_symbols\": [{\"kind\": \"idea\", \"symbol\": \"chi_reform_spirit_"));
    assert!(!json.contains("<idea id for 资本家的反抗>"));
}

#[test]
fn compile_intent_accepts_model_normalized_english_add_spirit() {
    let root = unique_temp_dir("compile-intent-model-normalized-add-spirit");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "hoi4skill_intent:\ntype: add_national_spirit\nidea_name: Capitalist Resistance\neffects: stability -10%"
            .to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("add_ideas = chi_reform_capitalist_resistance_idea"));
    assert!(json.contains("stability_factor = -0.1"));
    assert!(json.contains("Capitalist Resistance"));
    assert!(!json.contains("Grant"));
    assert!(!json.contains("receive"));
}

#[test]
fn compile_intent_accepts_model_normalized_chinese_add_spirit() {
    let root = unique_temp_dir("compile-intent-model-normalized-cn-add-spirit");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "hoi4skill_intent:\n类型：新增民族精神\n民族精神：资本家的反抗\n效果：稳定度 -10%"
            .to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains(
        "\"effect_strategies\": [\"add_existing_or_generated_national_spirit\", \"create_national_spirit_definition\", \"localise_generated_symbol\"]"
    ));
    assert!(json.contains("add_ideas = chi_reform_spirit_"));
    assert!(json.contains("stability_factor = -0.1"));
    assert!(json.contains("资本家的反抗"));
    assert!(!json.contains("<idea id for 资本家的反抗>"));
}

#[test]
fn compile_intent_accepts_model_normalized_chinese_replace_spirit() {
    let root = unique_temp_dir("compile-intent-model-normalized-cn-replace-spirit");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common").join("ideas").join("cpc_ideas.txt"),
        "ideas = { country = { CPC_party_unity = { picture = generic_political_reform } CPC_party_split = { picture = generic_political_reform modifier = { stability_factor = -0.5 political_power_gain = -1 } } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## swap_ideas\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("cpc_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC_party_unity:0 \"中国共产党的团结\"\n CPC_party_split:0 \"中国共产党的分裂\"\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "hoi4skill_intent:\n类型：替换民族精神\n旧民族精神：中国共产党的团结\n新民族精神：中国共产党的分裂\n效果：稳定度-50% 政治点数-1"
            .to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"effect_strategies\": [\"replace_national_spirit_with_swap_ideas\"]"));
    assert!(json.contains(
        "swap_ideas = {\\n\\tremove_idea = CPC_party_unity\\n\\tadd_idea = CPC_party_split\\n}"
    ));
    assert!(json.contains("stability_factor = -0.5"));
    assert!(json.contains("political_power_gain = -1"));
    assert!(!json.contains("add_ideas"));
}

#[test]
fn apply_intent_patch_plan_writes_generated_spirit_and_reports_effect() {
    let root = unique_temp_dir("apply-intent-patch-plan");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Apply Intent Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    let output = root.join("applied.json");

    cmd_apply_intent_patch_plan(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_reform_ideas.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.intent_patch_apply.v1\""));
    assert!(report.contains("\"effect_snippets\": [\"add_ideas = chi_reform_spirit_"));
    assert!(report.contains("\"changed_files\""));
    assert!(report.contains("\"patch_plan\""));
    assert!(ideas.contains("chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea:0 \"资本家的反抗\""));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea_desc:0 \"\""));
}

#[test]
fn apply_intent_patch_plan_requires_final_check_before_write() {
    let root = unique_temp_dir("apply-intent-requires-final-check");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();

    let err = cmd_apply_intent_patch_plan(&[
        "--text".to_string(),
        "hoi4skill_intent:\ntype: add_national_spirit\nidea_name: Capitalist Resistance\neffects: stability -10%"
            .to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        root.join("game").display().to_string(),
    ])
    .unwrap_err().to_string();
    let idea_path = mod_root
        .join("common")
        .join("ideas")
        .join("chi_reform_ideas.txt");
    let wrote_ideas = idea_path.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requires --final-check"));
    assert!(!wrote_ideas);
}

#[test]
fn apply_focus_intent_creates_spirit_and_attaches_reward() {
    let root = unique_temp_dir("apply-focus-intent");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Apply Focus Intent Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    let layout = root.join("layout.txt");
    fs::write(&layout, "没收资本家\n").unwrap();
    let output = root.join("focus_intent.json");

    cmd_apply_focus_intent(&[
        "--input".to_string(),
        layout.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--focus-title".to_string(),
        "没收资本家".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = fs::read_to_string(
        mod_root
            .join("common")
            .join("national_focus")
            .join("chi_reform_CHI_focus.txt"),
    )
    .unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_reform_ideas.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.focus_intent_apply.v1\""));
    assert!(report.contains("\"focus_id\": \"CHI_"));
    assert!(report.contains("\"effect_snippets\": [\"add_ideas = chi_reform_spirit_"));
    assert!(focus.contains("completion_reward = {\n\t\t\tadd_ideas = chi_reform_spirit_"));
    assert!(ideas.contains("chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(loc.contains(":0 \"没收资本家\""));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea:0 \"资本家的反抗\""));
}

#[test]
fn apply_focus_intent_requires_final_check_before_write() {
    let root = unique_temp_dir("apply-focus-intent-requires-final-check");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();
    let layout = root.join("layout.txt");
    fs::write(&layout, "没收资本家\n").unwrap();

    let err = cmd_apply_focus_intent(&[
        "--input".to_string(),
        layout.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        root.join("game").display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = mod_root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requires --final-check"));
    assert!(!common_exists);
}

#[test]
fn apply_decision_intent_creates_spirit_and_attaches_complete_effect() {
    let root = unique_temp_dir("apply-decision-intent");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Apply Decision Intent Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("decisions.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    let cards = root.join("decisions.txt");
    fs::write(
        &cards,
        "决议：没收资本家\n目标：CHI\n分类：阶级斗争\n效果：政治点+25\n描述：没收资本家的资产。\n",
    )
    .unwrap();
    let output = root.join("decision_intent.json");

    cmd_apply_decision_intent(&[
        "--input".to_string(),
        cards.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--decision-title".to_string(),
        "没收资本家".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let decisions = fs::read_to_string(
        mod_root
            .join("common")
            .join("decisions")
            .join("chi_reform_decisions.txt"),
    )
    .unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_reform_ideas.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.decision_intent_apply.v1\""));
    assert!(report.contains("\"decision_title\": \"没收资本家\""));
    assert!(report.contains("\"effect_snippets\": [\"add_ideas = chi_reform_spirit_"));
    assert!(decisions.contains("complete_effect = {"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(decisions.contains("add_ideas = chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(loc.contains(":0 \"没收资本家\""));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea:0 \"资本家的反抗\""));
}

#[test]
fn apply_decision_intent_requires_final_check_before_write() {
    let root = unique_temp_dir("apply-decision-intent-requires-final-check");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();
    let cards = root.join("decisions.txt");
    fs::write(&cards, "决议：没收资本家\n目标：CHI\n效果：政治点+25\n").unwrap();

    let err = cmd_apply_decision_intent(&[
        "--input".to_string(),
        cards.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        root.join("game").display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = mod_root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requires --final-check"));
    assert!(!common_exists);
}

#[test]
fn apply_event_intent_creates_spirit_and_attaches_option_effect() {
    let root = unique_temp_dir("apply-event-intent");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Apply Event Intent Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("events.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    let events = root.join("events.txt");
    fs::write(
        &events,
        "事件：没收资本家\n目标：CHI\n命名空间：chi_reform\n标题：没收资本家\n描述：新政府开始处理旧经济秩序。\n图片：GFX_report_event_generic\n选项A：执行没收\n效果A：政治点+25\n",
    )
    .unwrap();
    let output = root.join("event_intent.json");

    cmd_apply_event_intent(&[
        "--input".to_string(),
        events.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--event-title".to_string(),
        "没收资本家".to_string(),
        "--option".to_string(),
        "A".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let event_code =
        fs::read_to_string(mod_root.join("events").join("chi_reform_events.txt")).unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_reform_ideas.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.event_intent_apply.v1\""));
    assert!(report.contains("\"event_title\": \"没收资本家\""));
    assert!(report.contains("\"option\": \"A\""));
    assert!(report.contains("\"field\": \"效果A\""));
    assert!(event_code.contains("option = {"));
    assert!(event_code.contains("add_political_power = 25"));
    assert!(event_code.contains("add_ideas = chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(loc.contains("chi_reform.1.t:0 \"没收资本家\""));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea:0 \"资本家的反抗\""));
}

#[test]
fn apply_event_intent_requires_final_check_before_write() {
    let root = unique_temp_dir("apply-event-intent-requires-final-check");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();
    let events = root.join("events.txt");
    fs::write(
        &events,
        "事件：没收资本家\n目标：CHI\n命名空间：chi_reform\n选项A：执行没收\n效果A：政治点+25\n",
    )
    .unwrap();

    let err = cmd_apply_event_intent(&[
        "--input".to_string(),
        events.display().to_string(),
        "--text".to_string(),
        "增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        root.join("game").display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let events_dir_exists = mod_root.join("events").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requires --final-check"));
    assert!(!events_dir_exists);
}

#[test]
fn compile_intent_error_reports_related_indexed_code_for_bad_ai_effect() {
    let root = unique_temp_dir("compile-intent-related-code");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：political_power = 50".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("related indexed code: effects/effect `add_political_power`"));
    assert!(json.contains("political_power = 50"));
}

#[test]
fn author_intent_plan_routes_focus_spirit_request_to_focus_writer() {
    let root = unique_temp_dir("author-intent-plan-focus-spirit");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let output = root.join("author_plan.json");

    cmd_author_intent_plan(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.author_intent_plan.v1\""));
    assert!(json.contains("\"primary_writer\": \"apply-focus-intent\""));
    assert!(json.contains("\"systems\": [\"focus\", \"localisation\", \"national_spirit\"]"));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"ready_to_execute\": false"));
    assert!(json.contains("focus parent input missing"));
    assert!(json.contains("\"system\": \"focus\""));
    assert!(json.contains("没收资本家\\n"));
    assert!(json.contains("hoi4skill apply-focus-intent --input <focus_layout.txt>"));
    assert!(json.contains("--focus-title 没收资本家"));
    assert!(json.contains("add_ideas = chi_reform_spirit_"));
    assert!(json.contains("common/ideas/chi_reform_ideas.txt"));
    assert!(json.contains("localisation/simp_chinese/CHI_l_simp_chinese.yml"));
}

#[test]
fn author_intent_plan_blocks_bad_ai_code_and_offers_related_search() {
    let root = unique_temp_dir("author-intent-plan-bad-ai-code");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let output = root.join("author_plan.json");

    cmd_author_intent_plan(&[
        "--text".to_string(),
        "llm：political_power = 50".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"primary_writer\": \"apply-intent-patch-plan\""));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"ready_to_execute\": false"));
    assert!(json.contains("political_power = 50"));
    assert!(json.contains("related indexed code: effects/effect `add_political_power`"));
    assert!(json.contains("hoi4skill query-clausewitz-library --query <failed intent or symbol>"));
    assert!(json.contains("Unknown effects, triggers, modifiers, sprites, ideas"));
}

#[test]
fn author_intent_plan_routes_dynamic_modifier_without_idea_fallback() {
    let root = unique_temp_dir("author-intent-plan-dynamic-modifier");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_plan.json");

    cmd_author_intent_plan(&[
        "--text".to_string(),
        "中国制造 的效果 建造速度+10%".to_string(),
        "--game-root".to_string(),
        root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"primary_writer\": \"plan-dynamic-modifier-change\""));
    assert!(json.contains("\"systems\": [\"dynamic_modifier\"]"));
    assert!(json.contains("\"effect_strategies\": [\"dynamic_modifier_scripted_effect_protocol\"]"));
    assert!(json.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(json.contains("change_CHI_made_in_china7 = yes"));
    assert!(json.contains("hoi4skill plan-dynamic-modifier-change --input <intent.txt>"));
    assert!(json.contains("Dynamic modifiers must use indexed custom_effect_tooltip"));
    assert!(!json.contains("add_ideas ="));
}

#[test]
fn author_intent_plan_routes_model_normalized_dynamic_modifier_without_spirit_lane() {
    let root = unique_temp_dir("author-intent-plan-model-normalized-dynamic");
    fs::create_dir_all(root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_plan.json");

    cmd_author_intent_plan(&[
        "--text".to_string(),
        "hoi4skill_intent:\n类型：动态修正变更\n动态修正：中国制造\n效果：建造速度+10%".to_string(),
        "--game-root".to_string(),
        root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"primary_writer\": \"plan-dynamic-modifier-change\""));
    assert!(json.contains("\"systems\": [\"dynamic_modifier\"]"));
    assert!(!json.contains("national_spirit"));
    assert!(json.contains("\"effect_strategies\": [\"dynamic_modifier_scripted_effect_protocol\"]"));
    assert!(json.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(json.contains("change_CHI_made_in_china7 = yes"));
    assert!(!json.contains("add_ideas ="));
}

#[test]
fn author_intent_execute_generates_focus_spirit_and_localisation() {
    let root = unique_temp_dir("author-intent-execute-focus");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Execute Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    let output = root.join("author_execute.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let parent = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent")
            .join("focus_parent.txt"),
    )
    .unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_reform_CHI_focus.txt"),
    )
    .unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_reform_ideas.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.focus_intent_apply.v1\""));
    assert_eq!(parent, "没收资本家\n");
    assert!(focus.contains("completion_reward = {"));
    assert!(focus.contains("add_ideas = chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("chi_reform_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(loc.contains(":0 \"没收资本家\""));
    assert!(loc.contains("chi_reform_spirit_b24ce64a_idea:0 \"资本家的反抗\""));
}

#[test]
fn author_intent_workflow_writes_changed_files_and_runs_changed_validation() {
    let root = unique_temp_dir("author-intent-workflow-focus-spirit");
    let blueprint_path = root.join("blueprint.yml");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Author Workflow Test\ncountries: CHI\nsystems: focus, national spirit, localisation"
            .to_string(),
        "--name".to_string(),
        "Author Workflow Test".to_string(),
        "--acronym".to_string(),
        "AWT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_intent_workflow(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--hoi4-path".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let changed = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_changed.txt"),
    )
    .unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let evidence =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_evidence.json")).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill/validation.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.author_intent_workflow.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"strict_validation_ok\": true"));
    assert!(report.contains("\"supported_input_modes\""));
    assert!(report.contains("docx_word"));
    assert!(report.contains("xlsx_excel"));
    assert!(report.contains("\"delivery_artifacts\""));
    assert!(report.contains("\"name\": \"changed_list\""));
    assert!(changed.contains("common/national_focus/chi_reform_CHI_focus.txt"));
    assert!(changed.contains("common/ideas/chi_reform_ideas.txt"));
    assert!(changed.contains("localisation/simp_chinese/CHI_l_simp_chinese.yml"));
    assert!(author.contains("\"schema\": \"hoi4skill.focus_intent_apply.v1\""));
    assert!(evidence.contains("\"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\""));
    assert!(evidence.contains("\"id\": \"strict_validation\", \"ok\": true"));
    assert!(validation.contains("common/national_focus/chi_reform_CHI_focus.txt"));
    assert!(validation.contains("\"changed_files\""));
}

#[test]
fn author_intent_workflow_input_reads_docx_and_xlsx_requests() {
    let root = unique_temp_dir("author-intent-workflow-office-inputs");
    let docx = root.join("request.docx");
    let xlsx = root.join("request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx(
        &docx,
        &[
            "中国国策：没收资本家",
            "效果：增加民族精神：资本家的反抗：稳定度 -10%",
        ],
    );
    write_request_xlsx(
        &xlsx,
        &[
            "事件：建国宣言",
            "效果：政治点+25",
            "本地化：chi_office_tt = 【红色：中华民国国民政府】宣布胜利",
        ],
    );

    let docx_text = intent_text_from_args(&parse_args(&[
        "--input".to_string(),
        docx.display().to_string(),
    ]))
    .unwrap();
    let xlsx_text = intent_text_from_args(&parse_args(&[
        "--input".to_string(),
        xlsx.display().to_string(),
    ]))
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(docx_text.contains("中国国策：没收资本家"));
    assert!(docx_text.contains("资本家的反抗"));
    assert!(xlsx_text.contains("# sheet:"));
    assert!(xlsx_text.contains("事件：建国宣言"));
    assert!(xlsx_text.contains("chi_office_tt"));
}

#[test]
fn author_intent_workflow_splits_multiple_parent_systems() {
    let root = unique_temp_dir("author-intent-workflow-multi-parent");
    let blueprint_path = root.join("blueprint.yml");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n\n## add_political_power\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("decisions.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Author Workflow Multi Test\ncountries: CHI\nsystems: focus, event, decision, national spirit, localisation".to_string(),
        "--name".to_string(),
        "Author Workflow Multi Test".to_string(),
        "--acronym".to_string(),
        "AWM".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_intent_workflow(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n民族精神：资本家的反抗\n稳定度 -10%\n事件：建国宣言\n效果：政治点+25\n决议：清查投机商\n效果：政治点+25\n动态修正：中国制造 建造速度 +10%\n本地化：chi_reform_custom_tt = 【红色：中华民国国民政府】宣布胜利".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let evidence =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_evidence.json")).unwrap();
    let production_gate =
        read_utf8_lossy(&mod_root.join(".hoi4skill/production_gate.json")).unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let changed = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_changed.txt"),
    )
    .unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_reform_CHI_focus.txt"),
    )
    .unwrap();
    let decisions = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("decisions")
            .join("chi_reform_decisions.txt"),
    )
    .unwrap();
    let events = read_utf8_lossy(&mod_root.join("events").join("chi_reform_events.txt")).unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    let placeholder_report = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author_parts")
            .join("005_localisation.json"),
    )
    .unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_reform_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("chi_reform_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"strict_validation_ok\": true"));
    assert!(evidence.contains("\"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\""));
    assert!(evidence.contains("\"id\": \"production_gate\""));
    assert!(evidence.contains("\"id\": \"sample_acceptance_country_chi\""));
    assert!(production_gate.contains("\"schema\": \"hoi4skill.large_mod_production_gate.v1\""));
    assert!(author.contains("\"schema\": \"hoi4skill.author_intent_workflow_author_batch.v1\""));
    assert!(author.contains("\"batch_count\": 5"));
    assert!(author.contains("\"system\": \"focus\""));
    assert!(author.contains("\"system\": \"event\""));
    assert!(author.contains("\"system\": \"decision\""));
    assert!(author.contains("\"system\": \"dynamic_modifier\""));
    assert!(author.contains("\"system\": \"localisation\""));
    assert!(placeholder_report.contains("hoi4skill.author_intent_workflow_localisation_apply.v1"));
    assert!(placeholder_report.contains("hoi4skill.author_placeholder_plan.v1"));
    assert!(placeholder_report.contains("\"status\": \"ok\""));
    assert!(changed.contains("common/national_focus/chi_reform_CHI_focus.txt"));
    assert!(changed.contains("common/decisions/chi_reform_decisions.txt"));
    assert!(changed.contains("events/chi_reform_events.txt"));
    assert!(changed.contains("common/dynamic_modifiers/chi_reform_dynamic_modifiers.txt"));
    assert!(changed.contains("common/scripted_effects/chi_reform_dynamic_modifier_effects.txt"));
    assert!(changed.contains("localisation/simp_chinese/CHI_l_simp_chinese.yml"));
    assert!(focus.contains("add_ideas = chi_reform_spirit_b24ce64a_idea"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(events.contains("add_political_power = 25"));
    assert!(dynamic.contains("production_speed_buildings_factor"));
    assert!(scripted.contains("add_dynamic_modifier"));
    assert!(!dynamic.contains("ideas ="));
    assert!(!scripted.contains("add_ideas"));
    assert!(loc.contains(":0 \"没收资本家\""));
    assert!(loc.contains("chi_reform.1.t:0 \"建国宣言\""));
    assert!(loc.contains(":0 \"清查投机商\""));
    assert!(loc.contains("chi_reform_custom_tt:0 \"§R中华民国国民政府§!宣布胜利\""));
}

#[test]
fn author_intent_workflow_handles_large_mixed_package_lanes() {
    let root = unique_temp_dir("author-intent-workflow-large-mixed");
    let blueprint_path = root.join("blueprint.yml");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("ideas").join("cpc_ideas.txt"),
        "ideas = { country = { CPC_party_unity = { picture = generic_political_reform } CPC_party_split = { picture = generic_political_reform modifier = { stability_factor = -0.5 political_power_gain = -1 } } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("cpc_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC_party_unity:0 \"中国共产党的团结\"\n CPC_party_split:0 \"中国共产党的分裂\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n\n## swap_ideas\n\n## add_political_power\n\n## country_event\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_generic_production_bonus" texturefile = "gfx/interface/ideas/generic.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("decisions.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Author Workflow Large Mixed Test\ncountries: CHI\nsystems: focus, event, decision, national spirit, dynamic modifier, localisation".to_string(),
        "--name".to_string(),
        "Author Workflow Large Mixed Test".to_string(),
        "--acronym".to_string(),
        "AWL".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_intent_workflow(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n增加民族精神：\n资本家的反抗：\n稳定度 -10%\n中国国策：逆转改革开放\n效果：\n民族精神：中国共产党的团结 替换为中国共产党的分裂 效果为 稳定度-50% 政治点数-1\n事件：开局党政会议\n选项A：继续会议\n后续事件A：建国宣言\n延迟A：3\n事件：建国宣言\n效果：政治点+25\n决议：清查投机商\n效果：政治点+25\n动态修正：中国制造 建造速度 +10%\n本地化：chi_large_custom_tt = 【红色：中华民国国民政府】宣布训政结束".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_large".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let evidence =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_evidence.json")).unwrap();
    let production_gate =
        read_utf8_lossy(&mod_root.join(".hoi4skill/production_gate.json")).unwrap();
    let sample_acceptance =
        read_utf8_lossy(&mod_root.join(".hoi4skill/sample_acceptance_country_chi.json")).unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let changed = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_changed.txt"),
    )
    .unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_large_CHI_focus.txt"),
    )
    .unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_large_ideas.txt"),
    )
    .unwrap();
    let decisions = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("decisions")
            .join("chi_large_decisions.txt"),
    )
    .unwrap();
    let events = read_utf8_lossy(&mod_root.join("events").join("chi_large_events.txt")).unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_large_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("chi_large_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_file(mod_root.join(".hoi4skill/sample_acceptance_country_chi.json")).unwrap();
    let missing_sample_gate_output = root.join("production_gate_missing_sample_acceptance.json");
    cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        missing_sample_gate_output.display().to_string(),
    ])
    .unwrap();
    let missing_sample_gate = read_utf8_lossy(&missing_sample_gate_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"strict_validation_ok\": true"));
    assert!(evidence.contains("\"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\""));
    assert!(evidence.contains("\"id\": \"production_gate\""));
    assert!(production_gate.contains("\"schema\": \"hoi4skill.large_mod_production_gate.v1\""));
    assert!(
        production_gate.contains("\"status\": \"changed_scope_ready\""),
        "{production_gate}"
    );
    assert!(production_gate.contains("\"changed_scope\": {\"active\": true"));
    assert!(production_gate.contains("\"semiauto_ready\": true"));
    assert!(production_gate.contains("\"scope_ok\": true"));
    assert!(production_gate.contains("\"sample_acceptance_ok\": true"));
    assert!(production_gate.contains("\"sample_acceptance_country_chi\""));
    assert!(sample_acceptance.contains("\"schema\": \"hoi4skill.large_mod_sample_acceptance.v1\""));
    assert!(sample_acceptance.contains("\"status\": \"written_content_accepted\""));
    assert!(sample_acceptance.contains("\"accepted\": true"));
    assert!(sample_acceptance.contains("\"check_written\": true"));
    assert!(sample_acceptance.contains("\"six_content_families_ok\": true"));
    assert!(sample_acceptance.contains("\"id\": \"dynamic_modifiers\", \"ok\": true"));
    assert!(missing_sample_gate.contains("\"sample_acceptance_ok\": false"));
    assert!(missing_sample_gate.contains("sample_acceptance_country_chi:missing_report"));
    assert!(missing_sample_gate.contains("\"semiauto_ready\": false"));
    assert!(author.contains("\"schema\": \"hoi4skill.author_intent_workflow_author_batch.v1\""));
    assert!(author.contains("\"system\": \"focus\""));
    assert!(author.contains("\"system\": \"event\""));
    assert!(author.contains("\"system\": \"decision\""));
    assert!(author.contains("\"system\": \"dynamic_modifier\""));
    assert!(author.contains("\"system\": \"localisation\""));
    assert!(changed.contains("common/national_focus/chi_large_CHI_focus.txt"));
    assert!(changed.contains("common/ideas/chi_large_ideas.txt"));
    assert!(changed.contains("common/decisions/chi_large_decisions.txt"));
    assert!(changed.contains("events/chi_large_events.txt"));
    assert!(changed.contains("common/dynamic_modifiers/chi_large_dynamic_modifiers.txt"));
    assert!(changed.contains("common/scripted_effects/chi_large_dynamic_modifier_effects.txt"));
    assert!(changed.contains("localisation/simp_chinese/CHI_l_simp_chinese.yml"));
    assert!(focus.contains("add_ideas = chi_large_spirit_b24ce64a_idea"));
    assert!(focus.contains("swap_ideas = {"));
    assert!(focus.contains("remove_idea = CPC_party_unity"));
    assert!(focus.contains("add_idea = CPC_party_split"));
    assert!(ideas.contains("chi_large_spirit_b24ce64a_idea"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(events.contains("id = chi_large.1"));
    assert!(events.contains("\tid = chi_large.2\n"));
    assert!(events.contains("country_event = { id = chi_large.2 days = 3 }"));
    assert!(events.contains("add_political_power = 25"));
    assert!(dynamic.contains("production_speed_buildings_factor"));
    assert!(scripted.contains("custom_effect_tooltip"));
    assert!(scripted.contains("set_temp_variable"));
    assert!(scripted.contains("add_dynamic_modifier"));
    assert!(!dynamic.contains("ideas ="));
    assert!(!scripted.contains("add_ideas"));
    assert!(loc.contains(":0 \"没收资本家\""));
    assert!(loc.contains(":0 \"逆转改革开放\""));
    assert!(loc.contains("chi_large_category_0_desc:0 \"\""));
    assert!(loc.contains("chi_large.2.t:0 \"建国宣言\""));
    assert!(loc.contains("chi_large_custom_tt:0 \"§R中华民国国民政府§!宣布训政结束\""));
}

#[test]
fn author_intent_workflow_groups_event_chain_into_event_cards_batch() {
    let root = unique_temp_dir("author-intent-workflow-event-chain");
    let blueprint_path = root.join("blueprint.yml");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## country_event\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Author Workflow Event Chain Test\ncountries: CHI\nsystems: event, localisation"
            .to_string(),
        "--name".to_string(),
        "Author Workflow Event Chain Test".to_string(),
        "--acronym".to_string(),
        "AWC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_intent_workflow(&[
        "--text".to_string(),
        "事件：整风会议召开\n选项A：继续整顿\n后续事件A：批评与自我批评\n延迟A：3\n事件：批评与自我批评\n效果：政治点+25".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_chain".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let event_report = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author_parts")
            .join("001_event.json"),
    )
    .unwrap();
    let event_input = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author_parts")
            .join("event_card_inputs")
            .join("001_event.txt"),
    )
    .unwrap();
    let changed = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_changed.txt"),
    )
    .unwrap();
    let events = read_utf8_lossy(&mod_root.join("events").join("chi_chain_events.txt")).unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"strict_validation_ok\": true"));
    assert!(author.contains("\"batch_count\": 1"));
    assert!(author.contains("\"system\": \"event\""));
    assert!(event_report.contains("\"schema\": \"hoi4skill.event_cards_apply.v1\""));
    assert!(event_report.contains("\"event_count\": 2"));
    assert!(event_input.contains("效果A：政治点+25"));
    assert!(changed.contains("events/chi_chain_events.txt"));
    assert!(events.contains("id = chi_chain.1"));
    assert!(events.contains("\tid = chi_chain.2\n"));
    assert!(events.contains("country_event = { id = chi_chain.2 days = 3 }"));
    assert!(events.contains("add_political_power = 25"));
    assert!(loc.contains("chi_chain.1.t:0 \"整风会议召开\""));
    assert!(loc.contains("chi_chain.2.t:0 \"批评与自我批评\""));
}

#[test]
fn author_intent_workflow_repair_context_uses_changed_only_bad_code() {
    let root = unique_temp_dir("author-intent-workflow-repair-context");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let baseline = mod_root.join(".hoi4skill").join("validation_baseline.json");
    let evidence = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_evidence.json");
    let repair_json = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_context.json");
    let repair_md = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_context.md");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Repair Context Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    cmd_validation_baseline(&[
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        baseline.display().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root.join("events").join("bad_events.txt"),
        "add_namespace = bad\ncountry_event = {\n id = bad.1\n title = bad.1.t\n desc = bad.1.d\n is_triggered_only = yes\n option = {\n  name = bad.1.a\n  add_politicalpower = 1\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &evidence,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\",\n  \"steps\": [\n    {\"id\": \"strict_validation\", \"ok\": false}\n  ]\n}\n",
    )
    .unwrap();
    let map = parse_args(&[
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
    ]);

    let changed = ["events/bad_events.txt".to_string()];
    let decision =
        author_repair_decision(&map, &changed, &evidence, &Ok(()), &repair_json, &repair_md);
    run_author_intent_workflow_repair_context_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline,
        &changed,
        None,
        &decision,
        &repair_json,
        &repair_md,
    )
    .unwrap();

    let repair = read_utf8_lossy(&repair_json).unwrap();
    let markdown = read_utf8_lossy(&repair_md).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(repair.contains("\"schema\": \"hoi4skill.validation_repair_context.v1\""));
    assert!(repair.contains("\"status\": \"needs_repair\""));
    assert!(repair.contains("add_politicalpower"));
    assert!(repair.contains("bad_events.txt"));
    assert!(markdown.contains("hoi4skill.validation_repair_context.v1"));
    assert!(markdown.contains("add_politicalpower"));
}

#[test]
fn author_intent_workflow_repair_bundle_uses_changed_only_bad_code() {
    let root = unique_temp_dir("author-intent-workflow-repair-bundle");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let baseline = mod_root.join(".hoi4skill").join("validation_baseline.json");
    let changed_output = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_changed.txt");
    let evidence = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_evidence.json");
    let repair_json = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_context.json");
    let repair_md = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_context.md");
    let repair_bundle = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_bundle.json");
    let repair_bundle_dir = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_repair_bundle");
    let edit_context = root.join("edit_context.md");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Repair Bundle Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    cmd_validation_baseline(&[
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        baseline.display().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root.join("events").join("bad_events.txt"),
        "add_namespace = bad\ncountry_event = { id = bad.1 title = bad.1.t desc = bad.1.d is_triggered_only = yes option = { name = bad.1.a add_fake_power = 1 } }\n",
    )
    .unwrap();
    fs::write(&changed_output, "events/bad_events.txt\n").unwrap();
    fs::write(
        &evidence,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\",\n  \"steps\": [\n    {\"id\": \"strict_validation\", \"ok\": false}\n  ]\n}\n",
    )
    .unwrap();
    fs::write(
        &repair_json,
        "{\"schema\":\"hoi4skill.validation_repair_context.v1\",\"status\":\"needs_repair\",\"repair_items\":[{\"symbol\":\"add_fake_power\"}]}\n",
    )
    .unwrap();
    fs::write(&repair_md, "# repair\nadd_fake_power\n").unwrap();
    let map = parse_args(&[
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--edit-context".to_string(),
        edit_context.display().to_string(),
        "--fast-repair-bundle".to_string(),
        "--repair-max-items".to_string(),
        "5".to_string(),
    ]);

    let changed = ["events/bad_events.txt".to_string()];
    let decision =
        author_repair_decision(&map, &changed, &evidence, &Ok(()), &repair_json, &repair_md);
    run_author_intent_workflow_repair_bundle_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline,
        &changed_output,
        None,
        &decision,
        &repair_md,
        &repair_bundle,
        &repair_bundle_dir,
    )
    .unwrap();

    let manifest = read_utf8_lossy(&repair_bundle).unwrap();
    let validation = read_utf8_lossy(&repair_bundle_dir.join("validation.json")).unwrap();
    let repair_context =
        read_utf8_lossy(&repair_bundle_dir.join("ai_repair_context.json")).unwrap();
    let failed_output = read_utf8_lossy(&repair_bundle_dir.join("failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&repair_bundle_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest.contains("\"schema\": \"hoi4skill.ai_repair_bundle.v1\""));
    assert!(manifest.contains("\"status\": \"repair_prompt_ready\""));
    assert!(validation.contains("\"changed_files\""));
    assert!(validation.contains("events/bad_events.txt"));
    assert!(validation.contains("add_fake_power"));
    assert!(validation.contains("add_political_power"));
    assert!(repair_context.contains("add_fake_power"));
    assert!(repair_context.contains("\"code_example_retrieval\": {\"status\": \"disabled\""));
    assert!(failed_output.contains("schema: `hoi4skill.failed_output_pack.v1`"));
    assert!(failed_output.contains("events/bad_events.txt"));
    assert!(repair_prompt.contains("schema: `hoi4skill.ai_repair_prompt.v1`"));
}

#[test]
fn author_intent_workflow_author_failed_writes_retrieved_code_context() {
    let root = unique_temp_dir("author-intent-workflow-author-failed-retrieval");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Retrieval Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_scaled_political_power\n\n## country_event\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();

    let err = cmd_author_intent_workflow(&[
        "--text".to_string(),
        "事件：建国宣言\n后续事件A：建国余波\n事件：建国余波\n效果：政治点+25".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_retrieval".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let retrieved_json = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_retrieved_code_context.json"),
    )
    .unwrap();
    let retrieved_md = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_retrieved_code_context.md"),
    )
    .unwrap();
    let events_exists = mod_root
        .join("events")
        .join("chi_retrieval_events.txt")
        .exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("author_failed"));
    assert!(report.contains("\"status\": \"author_failed\""));
    assert!(report.contains("\"retrieved_code_context_generated\": true"));
    assert!(report.contains("\"retrieved_code_context_status\": \"ok\""));
    assert!(author.contains("unindexed effect `add_political_power`"));
    assert!(retrieved_json
        .contains("\"schema\": \"hoi4skill.work_package_retrieved_repair_context.v1\""));
    assert!(retrieved_json.contains("\"status\": \"ok\""));
    assert!(retrieved_json.contains("add_scaled_political_power"));
    assert!(retrieved_json.contains("check-code-symbol effect add_political_power"));
    assert!(retrieved_md.contains("Related Indexed Symbols"));
    assert!(retrieved_md.contains("add_scaled_political_power"));
    assert!(!events_exists);
}

#[test]
fn author_intent_workflow_localisation_lane_blocks_unknown_icon_before_write() {
    let root = unique_temp_dir("author-intent-workflow-localisation-block");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    let output = root.join("workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Localisation Block Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();

    let err = cmd_author_intent_workflow(&[
        "--text".to_string(),
        "本地化：chi_reform_bad_tt = 【国民党图标】中华民国国民政府".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let author =
        read_utf8_lossy(&mod_root.join(".hoi4skill/author_intent_workflow_author.json")).unwrap();
    let local_report = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author_parts")
            .join("001_localisation.json"),
    )
    .unwrap();
    let loc_exists = target_localisation_path(&mod_root, "CHI").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("author_failed"));
    assert!(report.contains("\"status\": \"author_failed\""));
    assert!(author.contains("\"system\": \"localisation\""));
    assert!(local_report.contains("hoi4skill.author_placeholder_plan.v1"));
    assert!(local_report.contains("\"status\": \"questions_required\""));
    assert!(local_report.contains("\"asset_question_count\": 1"));
    assert!(local_report.contains("这个概念是否已有图标"));
    assert!(!loc_exists);
}

#[test]
fn author_intent_execute_attaches_dynamic_modifier_protocol_to_focus() {
    let root = unique_temp_dir("author-intent-execute-focus-dynamic");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Dynamic Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_confiscate_capitalists" texturefile = "gfx/interface/goals/confiscate.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_dynamic.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：\n中国制造 的效果 建造速度+10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_reform_CHI_focus.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.focus_intent_apply.v1\""));
    assert!(report.contains("\"dynamic_modifier_scripted_effect_protocol\""));
    assert!(focus.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(focus.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(focus.contains("change_CHI_made_in_china7 = yes"));
    assert!(!focus.contains("add_ideas"));
    assert!(!focus.contains("CHI_made_in_china_idea"));
}

#[test]
fn author_intent_execute_preserves_dynamic_modifier_label_from_parent_request() {
    let root = unique_temp_dir("author-intent-execute-focus-dynamic-label");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Dynamic Label Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_made_in_china" texturefile = "gfx/interface/goals/made_in_china.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_dynamic_label.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "中国国策：扩建中国制造\n动态修正：中国制造\n效果：建造速度+10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_reform_CHI_focus.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.focus_intent_apply.v1\""));
    assert!(report.contains("\"dynamic_modifier_scripted_effect_protocol\""));
    assert!(focus.contains("completion_reward = {"));
    assert!(focus.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(focus.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(focus.contains("change_CHI_made_in_china7 = yes"));
    assert!(!focus.contains("add_ideas"));
    assert!(!focus.contains("raw_effect"));
}

#[test]
fn author_intent_execute_generates_decision_from_user_text() {
    let root = unique_temp_dir("author-intent-execute-decision");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Decision Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("decisions.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    let output = root.join("author_decision.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "决议：清查投机商\n效果：政治点+25".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let parent = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent")
            .join("decision_parent.txt"),
    )
    .unwrap();
    let decisions = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("decisions")
            .join("chi_reform_decisions.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.decision_intent_apply.v1\""));
    assert!(parent.contains("决议：清查投机商"));
    assert!(decisions.contains("complete_effect = {"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(loc.contains(":0 \"清查投机商\""));
}

#[test]
fn author_intent_execute_attaches_dynamic_modifier_protocol_to_decision() {
    let root = unique_temp_dir("author-intent-execute-decision-dynamic");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Decision Dynamic Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("decisions.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_decision_dynamic.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "决议：扩大中国制造\n动态修正：中国制造\n效果：建造速度+10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_industry".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let decisions = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("decisions")
            .join("chi_industry_decisions.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.decision_intent_apply.v1\""));
    assert!(report.contains("\"dynamic_modifier_scripted_effect_protocol\""));
    assert!(decisions.contains("complete_effect = {"));
    assert!(decisions.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(decisions.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(decisions.contains("change_CHI_made_in_china7 = yes"));
    assert!(!decisions.contains("add_ideas"));
    assert!(!decisions.contains("raw_effect"));
}

#[test]
fn author_intent_execute_generates_event_from_user_text() {
    let root = unique_temp_dir("author-intent-execute-event");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Event Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    let output = root.join("author_event.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "事件：建国宣言\n效果：政治点+25".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_foundation".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let parent = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_intent")
            .join("event_parent.txt"),
    )
    .unwrap();
    let events =
        read_utf8_lossy(&mod_root.join("events").join("chi_foundation_events.txt")).unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.event_intent_apply.v1\""));
    assert!(parent.contains("事件：建国宣言"));
    assert!(events.contains("country_event = {"));
    assert!(events.contains("picture = GFX_report_event_generic"));
    assert!(events.contains("add_political_power = 25"));
    assert!(loc.contains("chi_foundation.1.t:0 \"建国宣言\""));
}

#[test]
fn author_intent_execute_attaches_dynamic_modifier_protocol_to_event_option() {
    let root = unique_temp_dir("author-intent-execute-event-dynamic");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Author Intent Event Dynamic Test\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = {\n icon = GFX_idea_factory\n production_speed_buildings_factor = CHI_made_in_china7\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("chi_scripted_effects.txt"),
        "change_CHI_made_in_china7 = { add_to_variable = { CHI_made_in_china7 = temp_CHI_made_in_china } custom_effect_tooltip = change_CHI_made_in_china7_tt }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## custom_effect_tooltip\n\n## set_temp_variable\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## production_speed_buildings_factor\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }"#,
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_made_in_china:0 \"中国制造\"\n CHI_made_in_china_tt:0 \"§H中国制造§!追加效果：\\n\"\n change_CHI_made_in_china7_tt:0 \"建造速度：[?temp_CHI_made_in_china|+%]\\n\"\n",
    )
    .unwrap();
    let output = root.join("author_event_dynamic.json");

    cmd_author_intent(&[
        "--text".to_string(),
        "事件：扩大生产运动\n动态修正：中国制造\n效果：建造速度+10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_industry".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let events = read_utf8_lossy(&mod_root.join("events").join("chi_industry_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.event_intent_apply.v1\""));
    assert!(report.contains("\"dynamic_modifier_scripted_effect_protocol\""));
    assert!(events.contains("option = {"));
    assert!(events.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(events.contains("set_temp_variable = { temp_CHI_made_in_china = 0.1 }"));
    assert!(events.contains("change_CHI_made_in_china7 = yes"));
    assert!(!events.contains("add_ideas"));
    assert!(!events.contains("raw_effect"));
}

#[test]
fn author_intent_execute_requires_final_check_before_write() {
    let root = unique_temp_dir("author-intent-execute-requires-final-check");
    let game_root = root.join("game");
    let mod_root = root.join("mod");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();

    let err = cmd_author_intent(&[
        "--text".to_string(),
        "中国国策：没收资本家\n效果：增加民族精神：资本家的反抗：稳定度 -10%".to_string(),
        "--execute".to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_reform".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = mod_root.join("common").exists();
    let author_intent_exists = mod_root.join(".hoi4skill").join("author_intent").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requires --final-check"));
    assert!(!common_exists);
    assert!(!author_intent_exists);
}

#[test]
fn compile_intent_blocks_context_mismatched_code_kind() {
    let root = unique_temp_dir("compile-intent-context-mismatch");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点+50".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("\"status\": \"blocked\""));
    assert!(json.contains("\"allowed_kinds\": [\"idea_modifier\""));
    assert!(json.contains("\"kind\": \"country_effect\""));
    assert!(json.contains("compiled to `country_effect` but --kind `idea`"));
}

#[test]
fn compile_intent_auto_infers_effect_context_without_raw_trigger_noise() {
    let root = unique_temp_dir("compile-intent-auto-effect");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点+50".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"context\": \"effect\""));
    assert!(json.contains("\"kind\": \"country_effect\""));
    assert!(json.contains("\"code\": \"add_political_power = 50\""));
    assert!(json.contains("\"ok\": true"));
    assert!(!json.contains("raw_trigger"));
}

#[test]
fn compile_intent_handles_fullwidth_numbers_and_negative_direction() {
    let root = unique_temp_dir("compile-intent-fullwidth");
    fs::create_dir_all(&root).unwrap();
    let game = root.join("game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## justify_war_goal_time\n",
    )
    .unwrap();
    let stable = root.join("stable.json");
    let justify = root.join("justify.json");
    let fullwidth = root.join("fullwidth.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：稳定度＋5％".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        stable.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化降低10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        justify.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 ＝ −10％".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        fullwidth.to_string_lossy().to_string(),
    ])
    .unwrap();

    let stable_json = read_utf8_lossy(&stable).unwrap();
    let justify_json = read_utf8_lossy(&justify).unwrap();
    let fullwidth_json = read_utf8_lossy(&fullwidth).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(stable_json.contains("\"code\": \"stability_factor = 0.05\""));
    assert!(stable_json.contains("\"ok\": true"));
    assert!(justify_json.contains("\"code\": \"justify_war_goal_time = -0.1\""));
    assert!(fullwidth_json.contains("\"code\": \"justify_war_goal_time = -0.1\""));
}

#[test]
fn compile_intent_blocks_keyword_effect_when_number_is_missing() {
    let root = unique_temp_dir("compile-intent-missing-number");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：稳定度提高很多".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("Could not parse a required numeric value"));
}

#[test]
fn compile_intent_applies_negative_direction_to_integer_effects() {
    let root = unique_temp_dir("compile-intent-negative-int");
    fs::create_dir_all(&root).unwrap();
    let game = root.join("game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## army_experience\n",
    )
    .unwrap();
    let pp = root.join("pp.json");
    let xp = root.join("xp.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点减少50".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        pp.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：陆军经验降低5".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        xp.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pp_json = read_utf8_lossy(&pp).unwrap();
    let xp_json = read_utf8_lossy(&xp).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(pp_json.contains("\"code\": \"add_political_power = -50\""));
    assert!(xp_json.contains("\"code\": \"army_experience = -5\""));
}

#[test]
fn compile_intent_blocks_unseparated_multiple_effects() {
    let root = unique_temp_dir("compile-intent-unseparated-effects");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点+50 稳定度+5%".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("Multiple effect intents appear in one segment"));
    assert!(!json.contains("\"code\": \"add_political_power = 5\""));
}

#[test]
fn compile_intent_accepts_newline_separated_effects() {
    let root = unique_temp_dir("compile-intent-newline-effects");
    fs::create_dir_all(&root).unwrap();
    let game = root.join("game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点+50\n稳定度+5%".to_string(),
        "--kind".to_string(),
        "auto".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"code\": \"add_political_power = 50\""));
    assert!(json.contains("\"code\": \"add_stability = 0.05\""));
    assert!(json.contains("\"ok\": true"));
}

#[test]
fn strict_compile_intent_blocks_unindexed_modifier_code() {
    let root = unique_temp_dir("strict-compile-intent");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("unindexed modifier `justify_war_goal_time`"));
    assert!(json.contains("\"symbol\": \"justify_war_goal_time\""));
    assert!(json.contains("\"kind\": \"modifier\""));
    assert!(json.contains("\"ok\": false"));
}

#[test]
fn strict_compile_intent_blocks_missing_modifier_index_category() {
    let root = unique_temp_dir("strict-compile-intent-missing-category");
    fs::create_dir_all(root.join("documentation")).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("strict code index has no indexed modifiers"));
    assert!(json.contains("documentation/modifiers_documentation.md"));
}

#[test]
fn strict_compile_intent_accepts_indexed_modifier_code() {
    let root = unique_temp_dir("strict-compile-intent-indexed");
    fs::create_dir_all(root.join("documentation")).unwrap();
    fs::write(
        root.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## justify_war_goal_time\n",
    )
    .unwrap();
    let output = root.join("intent.json");

    cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争正当化 = -10%".to_string(),
        "--kind".to_string(),
        "idea".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"code_index_checked\": true"));
    assert!(json.contains("\"symbol\": \"justify_war_goal_time\""));
    assert!(json.contains("\"kind\": \"modifier\""));
}

#[test]
fn strict_compile_intent_blocks_missing_effect_index_category() {
    let root = unique_temp_dir("strict-compile-intent-missing-effect-category");
    fs::create_dir_all(root.join("documentation")).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：政治点+50".to_string(),
        "--kind".to_string(),
        "effect".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("strict code index has no indexed effects"));
    assert!(json.contains("documentation/effects_documentation.md"));
}

#[test]
fn strict_compile_intent_blocks_missing_trigger_index_category() {
    let root = unique_temp_dir("strict-compile-intent-missing-trigger-category");
    fs::create_dir_all(root.join("documentation")).unwrap();
    let output = root.join("intent.json");

    let err = cmd_compile_intent(&[
        "--text".to_string(),
        "llm：战争中".to_string(),
        "--kind".to_string(),
        "trigger".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("intent compilation blocked unresolved or unindexed HOI4 code"));
    assert!(json.contains("strict code index has no indexed triggers"));
    assert!(json.contains("documentation/triggers_documentation.md"));
}

#[test]
fn game_index_helpers_distinguish_known_and_unknown_refs() {
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.focus_ids.insert("SOV_real_focus".to_string());
    index.sprites.insert("GFX_game_focus_icon".to_string());
    index.buildings.insert("arms_factory".to_string());
    index
        .building_max_levels
        .insert("arms_factory".to_string(), 5);
    index.resources.insert("oil".to_string());
    index.ideologies.insert("democratic".to_string());
    index.traits.insert("popular_figurehead".to_string());
    index
        .equipment_types
        .insert("infantry_equipment".to_string());
    index.technologies.insert("infantry_weapons".to_string());
    index
        .technology_categories
        .insert("tech_infantry".to_string());
    index.sub_units.insert("infantry".to_string());
    index.wargoal_types.insert("annex_everything".to_string());
    index.modifiers.insert("stability_factor".to_string());
    index.ideas.insert("known_old_idea".to_string());
    index.ideas.insert("known_added_idea".to_string());
    index
        .dynamic_modifiers
        .insert("CHI_made_in_china".to_string());
    index
        .dynamic_modifier_variables
        .insert("CHI_made_in_china2".to_string());
    let local_sprites = BTreeSet::new();
    let path = Path::new("M:\\mod\\common\\national_focus\\focus.txt");
    let scripted_effect_path = Path::new("M:\\mod\\common\\scripted_effects\\chi_dynamic.txt");
    let mut gfx_refs = BTreeMap::new();
    let mut tag_refs = BTreeMap::new();
    let mut game_data_refs = GameDataRefs::default();
    let technology_path = Path::new("M:\\mod\\common\\technologies\\sample.txt");

    collect_gfx_refs(
        path,
        "focus = { icon = GFX_game_focus_icon }\nfocus = { icon = GFX_missing_custom }",
        &mut gfx_refs,
    );
    collect_country_tag_refs(
        path,
        "tag = SOV\navailable = { tag = BAD }\ntag = ROOT",
        &mut tag_refs,
    );
    collect_game_data_refs(
        technology_path,
        "completion_reward = {\n add_building_construction = { type = arms_factory level = 1 }\n add_building_construction = { type = arms_factory level = 6 }\n add_building_construction = { type = mystery_factory level = 1 }\n add_resource = { type = oil amount = 4 }\n add_resource = { type = unobtainium amount = 4 }\n add_equipment_to_stockpile = { type = infantry_equipment amount = 100 }\n add_equipment_to_stockpile = { type = mystery_equipment amount = 100 }\n set_technology = { infantry_weapons = 1 mystery_tech = 1 }\n create_wargoal = { type = annex_everything target = BAD }\n create_wargoal = { type = mystery_wargoal target = BAD }\n add_ideas = known_added_idea\n add_ideas = missing_added_idea\n swap_ideas = { remove_idea = known_old_idea add_idea = missing_new_idea }\n add_dynamic_modifier = { modifier = CHI_made_in_china }\n has_dynamic_modifier = mystery_dynamic_modifier\n}\nset_politics = { ruling_party = democratic }\nset_politics = { ruling_party = monarchism }\ntraits = { popular_figurehead mystery_trait }\ntechnologies = { sample_tech = { categories = { tech_infantry mystery_category } } }\ndivision_template = { regiments = { infantry = { x = 0 y = 0 } mystery_battalion = { x = 0 y = 1 } } }\nmodifier = { stability_factor = 0.05 mystery_modifier = 0.1 add = 10 tag = SOV }",
        &mut game_data_refs,
    );
    collect_game_data_refs(
        scripted_effect_path,
        "change_CHI_made_in_china2 = { add_to_variable = { CHI_made_in_china2 = temp_CHI_made_in_china } }\nchange_CHI_made_in_china99 = { add_to_variable = { CHI_made_in_china99 = temp_CHI_made_in_china } }\n",
        &mut game_data_refs,
    );

    let unknown_gfx = gfx_refs
        .keys()
        .filter(|sprite| !is_known_sprite(sprite, &local_sprites, Some(&index)))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_tags = tag_refs
        .keys()
        .filter(|tag| !index.country_tags.contains(*tag) && !is_dynamic_tag_ref(tag))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_buildings = game_data_refs
        .buildings
        .keys()
        .filter(|building| !index.buildings.contains(*building))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_resources = game_data_refs
        .resources
        .keys()
        .filter(|resource| !index.resources.contains(*resource))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_ideologies = game_data_refs
        .ideologies
        .keys()
        .filter(|ideology| !index.ideologies.contains(*ideology))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_traits = game_data_refs
        .traits
        .keys()
        .filter(|name| !index.traits.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_equipment = game_data_refs
        .equipment
        .keys()
        .filter(|name| !index.equipment_types.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_modifiers = game_data_refs
        .modifiers
        .keys()
        .filter(|name| !index.modifiers.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_ideas = game_data_refs
        .ideas
        .keys()
        .filter(|name| !index.ideas.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_dynamic_modifiers = game_data_refs
        .dynamic_modifiers
        .keys()
        .filter(|name| !index.dynamic_modifiers.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_dynamic_modifier_variables = game_data_refs
        .dynamic_modifier_variables
        .keys()
        .filter(|name| !index.dynamic_modifier_variables.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_technologies = game_data_refs
        .technologies
        .keys()
        .filter(|name| !index.technologies.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_technology_categories = game_data_refs
        .technology_categories
        .keys()
        .filter(|name| !index.technology_categories.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_sub_units = game_data_refs
        .sub_units
        .keys()
        .filter(|name| !index.sub_units.contains(*name))
        .cloned()
        .collect::<Vec<_>>();
    let unknown_wargoals = game_data_refs
        .wargoal_types
        .keys()
        .filter(|name| !index.wargoal_types.contains(*name))
        .cloned()
        .collect::<Vec<_>>();

    assert_eq!(unknown_gfx, vec!["GFX_missing_custom".to_string()]);
    assert_eq!(unknown_tags, vec!["BAD".to_string()]);
    assert_eq!(unknown_buildings, vec!["mystery_factory".to_string()]);
    assert_eq!(unknown_resources, vec!["unobtainium".to_string()]);
    assert_eq!(unknown_ideologies, vec!["monarchism".to_string()]);
    assert_eq!(unknown_traits, vec!["mystery_trait".to_string()]);
    assert_eq!(unknown_equipment, vec!["mystery_equipment".to_string()]);
    assert_eq!(unknown_modifiers, vec!["mystery_modifier".to_string()]);
    assert_eq!(
        unknown_ideas,
        vec![
            "missing_added_idea".to_string(),
            "missing_new_idea".to_string()
        ]
    );
    assert_eq!(
        unknown_dynamic_modifiers,
        vec!["mystery_dynamic_modifier".to_string()]
    );
    assert_eq!(
        unknown_dynamic_modifier_variables,
        vec!["CHI_made_in_china99".to_string()]
    );
    assert_eq!(unknown_technologies, vec!["mystery_tech".to_string()]);
    assert_eq!(
        unknown_technology_categories,
        vec!["mystery_category".to_string()]
    );
    assert_eq!(unknown_sub_units, vec!["mystery_battalion".to_string()]);
    assert_eq!(unknown_wargoals, vec!["mystery_wargoal".to_string()]);
    assert_eq!(game_data_refs.building_levels.len(), 3);

    let mut reporter = Reporter::default();
    warn_building_levels(&game_data_refs.building_levels, &index, &mut reporter);
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("arms_factory level 6 exceeds game max_level 5")));
}

#[test]
fn game_index_collects_character_advisor_idea_tokens() {
    let mut ideas = BTreeSet::new();
    collect_character_advisor_idea_tokens(
        r#"
characters = {
    ARG_juan_peron = {
        advisor = { idea_token = ARG_juan_peron slot = political_advisor }
        advisor = { idea_token = ARG_juan_peron_high_command slot = high_command }
    }
}
"#,
        &mut ideas,
    );

    assert_eq!(
        ideas,
        BTreeSet::from([
            "ARG_juan_peron".to_string(),
            "ARG_juan_peron_high_command".to_string(),
        ])
    );
}

#[test]
fn game_index_collects_cosmetic_country_tags_without_country_file_fields() {
    let mut tags = BTreeSet::new();
    collect_cosmetic_country_tags(
        "graphical_culture = western_european_gfx\ncolor = { 1 2 3 }\nENE = { color = { 4 5 6 } }\n",
        &mut tags,
    );

    assert_eq!(tags, BTreeSet::from(["ENE".to_string()]));
}

#[test]
fn game_index_collects_ideas_from_vanilla_style_eof_unclosed_wrapper() {
    let mut ideas = BTreeSet::new();
    collect_idea_ids(
        r#"
ideas = {
    country = {
        PER_a_modern_iran_idea = { modifier = { stability_factor = 0.1 } }
    }
"#,
        &mut ideas,
    );

    assert!(ideas.contains("PER_a_modern_iran_idea"));
}

#[test]
fn game_index_derives_duplicate_equipment_archetype_levels_from_source_data() {
    let mut index = GameIndex::default();
    index
        .equipment_types
        .extend(["small_plane_airframe_0", "small_plane_airframe_1"].map(str::to_string));
    collect_duplicate_equipment_archetypes(
        "duplicate_archetypes = { small_plane_cas_airframe = { archetype = small_plane_airframe variant_name = { small_plane_cas_airframe_1 = CAS_1 } } }",
        &mut index.equipment_types,
        &mut index.equipment_duplicate_archetypes,
    );
    finalize_equipment_derived_types(&mut index);

    assert!(index.equipment_types.contains("small_plane_cas_airframe_0"));
    assert!(index.equipment_types.contains("small_plane_cas_airframe_1"));
}

#[test]
fn game_data_reference_scan_distinguishes_scope_blocks_and_equipment_metadata() {
    let path = Path::new("M:\\mod\\events\\sample.txt");
    let mut refs = GameDataRefs::default();

    collect_game_data_refs(
        path,
        r#"
ai_chance = {
    modifier = {
        factor = 5
        has_country_flag = sample_flag
        ALB = { is_in_faction_with = ROOT }
    }
}
random_list = {
    modifier = {
        add = 10
        has_global_flag = sample_flag
        owns_state = 1
    }
}
add_equipment_production = {
    equipment = {
        type = ship_hull_carrier_1
        creator = "JAP"
        version_name = "Shokaku Class"
    }
    requested_factories = 3
}
"#,
        &mut refs,
    );

    assert!(refs.modifiers.is_empty());
    assert_eq!(
        refs.equipment.keys().cloned().collect::<Vec<_>>(),
        vec!["ship_hull_carrier_1".to_string()]
    );
}

#[test]
fn validator_rejects_unknown_effect_keys_against_indexed_docs() {
    let root = unique_temp_dir("validate-unknown-effects");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n is_triggered_only = yes\n option = {\n  name = tst.1.a\n  add_stability = 0.05\n  add_army_org = 0.1\n  spawn_units = { division = { division = \"infantry\" } }\n  USA = { add_opinion = KOR = 20 }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("bad_focus.txt"),
        "focus_tree = {\n id = tst_focus\n country = { factor = 0 modifier = { add = 10 tag = KOR } }\n focus = {\n  id = KOR_bad_reward\n  icon = GFX_goal_unknown\n  x = 0\n  y = 0\n  cost = 10\n  ai_will_do = { factor = 100 }\n  available = { }\n  bypass = { }\n  cancel_if_invalid = yes\n  continue_if_invalid = no\n  available_if_capitulated = no\n  completion_reward = { add_modifier = { mystery = yes } }\n }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.country_tags.insert("USA".to_string());
    for effect in [
        "add_stability",
        "country_event",
        "news_event",
        "add_opinion_modifier",
        "create_unit",
    ] {
        index.effects.insert(effect.to_string());
    }

    let report = validate_mod(&root, Some(&index)).unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("unknown effect `add_army_org`"));
    assert!(errors.contains("unknown effect `spawn_units`"));
    assert!(errors.contains("unknown effect `add_opinion`"));
    assert!(errors.contains("related indexed code: effects/effect `add_opinion_modifier`"));
    assert!(errors.contains("unknown effect `add_modifier`"));
    assert!(!errors.contains("unknown effect `add_stability`"));
    assert!(!errors.contains("unknown effect `USA`"));
}

#[test]
fn validator_ignores_effect_parameter_blocks_but_keeps_real_unknown_effects() {
    let path = Path::new("M:\\mod\\common\\national_focus\\focus.txt");
    let block = r#"
random_owned_controlled_state = {
    prioritize = { 743 }
    tooltip = tst_tooltip
    count = 1
    create_unit = { owner = CPC }
}
set_ruling_party = syndicalist
"#;
    let mut index = GameIndex::default();
    index.country_tags.insert("CPC".to_string());
    index
        .effects
        .insert("random_owned_controlled_state".to_string());
    index.effects.insert("create_unit".to_string());
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "completion_reward",
        block,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    let errors = reporter.errors.join("\n");
    assert!(!errors.contains("unknown effect `prioritize`"), "{errors}");
    assert!(!errors.contains("unknown effect `tooltip`"), "{errors}");
    assert!(!errors.contains("unknown effect `count`"), "{errors}");
    assert!(errors.contains("unknown effect `set_ruling_party`"));
}

#[test]
fn validator_treats_capital_scope_as_script_scope() {
    let path = Path::new("M:\\mod\\events\\japan.txt");
    let block = "capital_scope = { controller = { is_ally_with = ROOT } }\n";
    let mut index = GameIndex::default();
    index.triggers.insert("is_ally_with".to_string());
    let mut reporter = Reporter::default();

    check_unknown_trigger_keys_in_block(
        path,
        "limit",
        block,
        &index,
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    let errors = reporter.errors.join("\n");
    assert!(
        !errors.contains("unknown trigger `capital_scope`"),
        "{errors}"
    );
    assert!(!errors.contains("unknown trigger `controller`"), "{errors}");
}

#[test]
fn validator_treats_engine_keywords_as_ascii_case_insensitive() {
    let path = Path::new("M:\\mod\\events\\case.txt");
    let effect_block = "IF = { LIMIT = { HAS_WAR = no } OWNER = { ADD_STABILITY = 0.1 } }\nELSE = { CONTROLLER = { ADD_STABILITY = 0.05 } }\n";
    let trigger_block = "NOt = { HAS_WAR = yes }\nCONTROLLER = { HAS_WAR = no }\n";
    let mut index = GameIndex::default();
    index.effects.insert("add_stability".to_string());
    index.triggers.insert("has_war".to_string());
    let options = ValidationOptions {
        strict_code_index: true,
    };
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "option",
        effect_block,
        Some(&index),
        options,
        &mut reporter,
    );
    check_unknown_trigger_keys_in_block(
        path,
        "limit",
        trigger_block,
        &index,
        options,
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn validator_treats_indexed_character_ids_as_scopes() {
    let path = Path::new("M:\\mod\\common\\decisions\\characters.txt");
    let block = "ger_EXAMPLE_character = { add_stability = 0.1 }\n";
    let mut index = GameIndex::default();
    index.characters.insert("GER_example_character".to_string());
    index.effects.insert("add_stability".to_string());
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "complete_effect",
        block,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn validator_accepts_effect_and_trigger_control_parameters_used_by_vanilla() {
    let path = Path::new("M:\\mod\\common\\scripted_effects\\control.txt");
    let mut index = GameIndex::default();
    index.effects.insert("random".to_string());
    index.triggers.insert("has_war".to_string());
    let options = ValidationOptions {
        strict_code_index: true,
    };
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "effect",
        "random = { chance = 75 visible_when_empty = yes }",
        Some(&index),
        options,
        &mut reporter,
    );
    check_unknown_trigger_keys_in_block(
        path,
        "limit",
        "value = 50 less_than = 75 not_equals = 100 FACTION_LEADER = { always = yes }",
        &index,
        options,
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn validator_recurses_through_variable_array_scopes_without_reporting_the_index() {
    let path = Path::new("M:\\mod\\common\\scripted_effects\\arrays.txt");
    let mut index = GameIndex::default();
    index.effects.insert("add_stability".to_string());
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "effect",
        "var:global.TNO_Espionage_Countries^RegionID = { add_stability = 0.1 }",
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn game_index_derives_modifiers_from_custom_resources() {
    let mut index = GameIndex::default();
    index.resources.insert("power".to_string());

    finalize_resource_derived_modifiers(&mut index);

    assert!(index.modifiers.contains("country_resource_power"));
    assert!(index.modifiers.contains("country_resource_cost_power"));
    assert!(index.modifiers.contains("state_resource_power"));
    assert!(index.modifiers.contains("temporary_state_resource_power"));
}

#[test]
fn game_index_reads_explicit_sub_unit_modifiers() {
    let mut modifiers = BTreeSet::new();
    collect_identifier_tokens_in_wrappers(
        "sub_unit_modifiers = { modifier_army_sub_unit_MBT_attack_factor }",
        &mut modifiers,
        &["sub_unit_modifiers"],
    );

    assert_eq!(
        modifiers,
        BTreeSet::from(["modifier_army_sub_unit_MBT_attack_factor".to_string()])
    );
}

#[test]
fn game_index_derives_speed_modifier_from_custom_specialization() {
    let mut modifiers = BTreeSet::new();

    collect_specialization_derived_modifiers(
        "specialization_theory = { icon = GFX_specialization_theory }",
        &mut modifiers,
    );

    assert_eq!(
        modifiers,
        BTreeSet::from(["specialization_theory_speed_factor".to_string()])
    );
}

#[test]
fn strict_sprite_lookup_accepts_numeric_frame_suffix() {
    let sprites = BTreeSet::from(["GFX_occupation_compliance_modifier_strip".to_string()]);

    assert!(is_known_sprite_with_options(
        "GFX_occupation_compliance_modifier_strip:3",
        &sprites,
        None,
        ValidationOptions {
            strict_code_index: true,
        },
    ));
}

#[test]
fn validator_allows_a_symbol_defined_as_both_idea_and_dynamic_modifier() {
    let mut index = GameIndex::default();
    index.ideas.insert("dual_symbol".to_string());
    index.dynamic_modifiers.insert("dual_symbol".to_string());
    let refs = BTreeMap::from([(
        "dual_symbol".to_string(),
        BTreeSet::from([PathBuf::from("M:\\mod\\events\\dual.txt")]),
    )]);
    let mut reporter = Reporter::default();

    report_dynamic_modifiers_used_as_ideas(&refs, &index, &mut reporter, true);

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn validator_uses_documented_effect_parameters_and_dynamic_scopes() {
    let path = Path::new("M:\\mod\\events\\documented.txt");
    let block = "every_country = { random_select_amount = 2 display_individual_scopes = yes faction_leader = { add_stability = 0.1 } }\n";
    let mut index = GameIndex::default();
    index.effects.insert("every_country".to_string());
    index.effects.insert("add_stability".to_string());
    index
        .documented_effect_parameters
        .extend(["random_select_amount", "display_individual_scopes"].map(str::to_string));
    index
        .documented_dynamic_variables
        .insert("faction_leader".to_string());
    let mut reporter = Reporter::default();

    check_unknown_effect_keys(
        path,
        "option",
        block,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn localisation_icon_parser_handles_closing_marker_and_sentence_punctuation() {
    let (tokens, issues) = extract_localisation_tokens(
        "Cost £pol_power£. Mission £operative_mission_icons_small|1£Build network. More £command_power.",
    );

    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(
        tokens
            .iter()
            .filter(|token| token.kind == "icon")
            .map(|token| token.text.as_str())
            .collect::<Vec<_>>(),
        vec![
            "£pol_power",
            "£operative_mission_icons_small|1",
            "£command_power"
        ]
    );
}

#[test]
fn localisation_reference_scan_ignores_commented_focuses_and_hidden_event_text() {
    let focus_path = Path::new("M:\\game\\common\\national_focus\\commented.txt");
    let event_path = Path::new("M:\\game\\events\\hidden.txt");
    let mut refs = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_localisation_refs(
        focus_path,
        "# focus = { id = COMMENTED_FOCUS }\n",
        &mut refs,
        &mut reporter,
    );
    collect_localisation_refs(
        event_path,
        "country_event = { id = test.1 hidden = yes title = MISSING_TITLE desc = MISSING_DESC option = { name = MISSING_OPTION } }\n",
        &mut refs,
        &mut reporter,
    );

    assert!(refs.is_empty(), "{refs:?}");
}

#[test]
fn game_index_expands_documented_modifier_templates_from_modified_types() {
    let docs = r#"
##  <span id="state_resource_"></span>state_resource_<Resource>
* **Modified types**: oil, steel
## <SpecialProject>_speed_factor
* **Modified types**: sp_tag_jet, sp_nuclear_bomb
"#;
    let mut modifiers = BTreeSet::new();

    collect_documented_modifier_expansions(docs, &mut modifiers);

    assert!(modifiers.contains("state_resource_oil"));
    assert!(modifiers.contains("state_resource_steel"));
    assert!(modifiers.contains("sp_tag_jet_speed_factor"));
    assert!(modifiers.contains("sp_nuclear_bomb_speed_factor"));
}

#[test]
fn game_index_only_collects_scope_valued_dynamic_variables() {
    let docs = r#"
### faction_leader
* description: faction leader of this country's faction
### modifier
* description: a modifier stored in country scope
### navy_chief
* description: returns the currently hired navy chief of the country
"#;
    let mut scopes = BTreeSet::new();

    collect_documented_dynamic_scope_identifiers(docs, &mut scopes);

    assert!(scopes.contains("faction_leader"));
    assert!(scopes.contains("navy_chief"));
    assert!(!scopes.contains("modifier"));
}

#[test]
fn effect_validation_does_not_treat_random_list_weight_modifiers_as_effects() {
    let path = Path::new("M:\\mod\\common\\decisions\\weights.txt");
    let text = r#"
hidden_effect = {
    random_list = {
        25 = {
            modifier = {
                factor = 0
                has_government = communism
            }
            set_country_flag = selected
        }
    }
}
"#;
    let mut index = GameIndex::default();
    index.effects.insert("set_country_flag".to_string());
    index.triggers.insert("has_government".to_string());
    let mut reporter = Reporter::default();

    check_effect_contexts(
        path,
        text,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{}", reporter.errors.join("\n"));
}

#[test]
fn texture_validation_resolves_paths_relative_to_their_dlc_package() {
    let workspace = unique_temp_dir("dlc-texture-resolution");
    let game = workspace.join("game");
    let source = game
        .join("dlc")
        .join("sample_pack")
        .join("interface")
        .join("sample.gfx");
    let texture = game
        .join("dlc")
        .join("sample_pack")
        .join("gfx")
        .join("interface")
        .join("sample.dds");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::create_dir_all(texture.parent().unwrap()).unwrap();
    fs::write(&texture, dds::header()).unwrap();
    let index = GameIndex {
        game_root: game.clone(),
        indexed_roots: vec![game.clone()],
        ..Default::default()
    };
    let mut reporter = Reporter::default();

    check_sprite_textures(
        &game,
        &source,
        "spriteType = { name = GFX_sample texturefile = \"gfx//interface//sample.dds\" }",
        Some(&index),
        &mut reporter,
    );

    fs::remove_dir_all(&workspace).unwrap();
    assert!(
        reporter.warnings.is_empty(),
        "{}",
        reporter.warnings.join("\n")
    );
}

#[test]
fn project_check_does_not_treat_vanilla_todo_comments_as_generated_code() {
    let path = Path::new("M:\\game\\common\\scripted_effects\\vanilla.txt");
    let text = "# TODO: Paradox source note\nexample_effect = { }\n";
    let options = ValidationOptions {
        strict_code_index: true,
    };
    let mut authoring = Reporter::default();
    let mut project_check = Reporter::default();

    check_unresolved_generation_markers(path, text, options, &mut authoring);
    check_unresolved_generation_markers_for_purpose(
        path,
        text,
        options,
        ValidationPurpose::ProjectCheck,
        &mut project_check,
    );

    assert_eq!(authoring.errors.len(), 1);
    assert!(project_check.errors.is_empty());
}

#[test]
fn project_check_uses_engine_compatible_clausewitz_syntax() {
    let path = Path::new("M:\\game\\common\\ideas\\legacy.txt");
    let mut project = Reporter::default();
    let mut authoring = Reporter::default();

    check_script_syntax_for_purpose(
        path,
        "ideas = { country = { legacy = { allowed = yes } }",
        "ideas = { country = { legacy = { allowed = yes } }",
        ValidationPurpose::ProjectCheck,
        &mut project,
    );
    check_script_syntax_for_purpose(
        path,
        "ideas = { country = { legacy = { allowed = yes } }",
        "ideas = { country = { legacy = { allowed = yes } }",
        ValidationPurpose::Authoring,
        &mut authoring,
    );

    assert!(project.errors.is_empty());
    assert!(authoring
        .errors
        .iter()
        .any(|message| message.contains("unbalanced braces")));
}

#[test]
fn clausewitz_adjudicator_rejects_lexical_failures() {
    assert!(!engine_accepts_clausewitz_text("title = \"unterminated"));
}

#[test]
fn validation_model_treats_unindexed_references_as_review_warnings() {
    let json = validation_diagnostic_json(
        "error",
        "localisation key `TST` uses unindexed country scope `UK2`",
    );

    assert!(json.contains("\"severity\": \"warning\""));
    assert!(json.contains("\"classification\": \"unresolved_reference\""));
}

#[test]
fn project_check_moves_non_blocking_reference_gaps_out_of_effective_errors() {
    let unresolved = "test.txt: localisation key `TST` uses unindexed country scope `UK2`";
    let confirmed = "test.txt: unbalanced braces, final depth 1";
    let mut errors = vec![unresolved.to_string(), confirmed.to_string()];
    let mut warnings: Vec<String> = Vec::new();

    downgrade_non_blocking_project_diagnostics(&mut errors, &mut warnings);

    assert_eq!(errors, [confirmed]);
    assert_eq!(warnings, [unresolved]);
    let json = validation_diagnostic_json("warning", &warnings[0]);
    assert!(json.contains("\"classification\": \"unresolved_reference\""));
}

#[test]
fn numeric_country_tags_are_valid_scope_identifiers() {
    assert!(looks_like_tag("UK2"));
    assert!(looks_like_tag("M23"));
    assert!(!looks_like_tag("123"));
    assert!(!looks_like_tag("uk2"));
}

#[test]
fn generated_character_tokens_are_indexed_as_dynamic_scopes() {
    let mut entries = BTreeSet::new();
    collect_generated_character_tokens(
        "create_people = { generate_character = { token_base = economic_sphere } }",
        &mut entries,
    );

    assert!(entries.contains("economic_sphere"));
}

#[test]
fn dynamic_modifier_validation_accepts_observed_modifiers() {
    let mut index = GameIndex::default();
    index.modifiers.insert("stability_factor".to_string());
    index
        .observed_modifiers
        .insert("foreign_minister_cost_factor".to_string());
    let mut reporter = Reporter::default();

    check_dynamic_modifier_definition_block(
        Path::new("M:\\mod\\common\\dynamic_modifiers\\test.txt"),
        "test_dynamic",
        "foreign_minister_cost_factor = test_value",
        &index,
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{:?}", reporter.errors);
}

#[test]
fn validator_treats_scripted_gui_callbacks_as_named_handlers() {
    let path = Path::new("M:\\mod\\common\\scripted_guis\\china_guis.txt");
    let text = r#"
scripted_gui = {
    sample_window = {
        triggers = {
            button_close_click_enabled = {
                has_country_flag = guide_entry_open
            }
        }
        effects = {
            button_close_click = {
                clr_country_flag = guide_entry_open
            }
        }
    }
}
"#;
    let mut index = GameIndex::default();
    index.triggers.insert("has_country_flag".to_string());
    index.effects.insert("clr_country_flag".to_string());
    let mut reporter = Reporter::default();
    let options = ValidationOptions {
        strict_code_index: true,
    };

    check_effect_contexts(path, text, Some(&index), options, &mut reporter);
    check_trigger_contexts(path, text, Some(&index), options, &mut reporter);

    let errors = reporter.errors.join("\n");
    assert!(
        !errors.contains("unknown effect `button_close_click`"),
        "{errors}"
    );
    assert!(
        !errors.contains("unknown trigger `button_close_click_enabled`"),
        "{errors}"
    );
    assert!(reporter.errors.is_empty(), "{errors}");
}

#[test]
fn validate_repair_context_emits_ai_repair_items_for_bad_effect() {
    let workspace = unique_temp_dir("validate-repair-context");
    let root = workspace.join("sub mod");
    let game = workspace.join("Hearts of Iron IV");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = {\n  name = tst.1.a\n  add_politicalpower = 25\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "l_simp_chinese:\n tst.1.t:0 \"测试事件\"\n tst.1.d:0 \"测试描述\"\n tst.1.a:0 \"确认\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game.join("events").join("good_events.txt"),
        "add_namespace = good\ncountry_event = {\n id = good.1\n title = good.1.t\n desc = good.1.d\n is_triggered_only = yes\n option = {\n  name = good.1.a\n  add_political_power = 25\n }\n}\n",
    )
    .unwrap();
    let output = root.join("repair.json");

    cmd_validate_repair_context(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.validation_repair_context.v1\""));
    assert!(json.contains("\"status\": \"needs_repair\""));
    assert!(json.contains("\"category\": \"unindexed_code_symbol\""));
    assert!(json.contains("\"kind\": \"effect\""));
    assert!(json.contains("\"symbol\": \"add_politicalpower\""));
    assert!(json.contains("\"symbol\": \"add_political_power\""));
    assert!(json.contains("\"code_example_retrieval\": {\"status\": \"ok\""));
    assert!(json.contains("\"repair_queries\""));
    assert!(json.contains("\"retrieved_code_examples\""));
    assert!(!json.contains("good_events.txt"));
    assert!(!json.contains("add_political_power = 25"));
    assert!(json.contains("do not invent a Clausewitz key"));
    assert!(json.contains("check-code-symbol --game-root"));
    assert!(json.contains("Hearts of Iron IV\\\""));
    assert!(json.contains("sub mod\\\""));
    assert!(json.contains("--kind effect --symbol add_politicalpower"));
}

#[test]
fn validate_strict_auto_writes_repair_context_with_semantic_evidence() {
    let workspace = unique_temp_dir("validate-auto-repair-context");
    let root = workspace.join("sub mod");
    let game = workspace.join("Hearts of Iron IV");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Auto Repair Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = {\n  name = tst.1.a\n  add_politicalpower = 25\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "l_simp_chinese:\n tst.1.t:0 \"测试事件\"\n tst.1.d:0 \"测试描述\"\n tst.1.a:0 \"确认\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game.join("events").join("good_events.txt"),
        "add_namespace = good\ncountry_event = {\n id = good.1\n title = good.1.t\n desc = good.1.d\n is_triggered_only = yes\n option = { name = good.1.a add_political_power = 25 }\n}\n",
    )
    .unwrap();
    let validation_output = root.join(".hoi4skill").join("validation.json");

    let err = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        validation_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let repair_json =
        read_utf8_lossy(&root.join(".hoi4skill").join("ai_repair_context.json")).unwrap();
    let repair_md = read_utf8_lossy(&root.join(".hoi4skill").join("ai_repair_context.md")).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(err.contains("validation failed"));
    assert!(repair_json.contains("\"schema\": \"hoi4skill.validation_repair_context.v1\""));
    assert!(repair_json.contains("\"status\": \"needs_repair\""));
    assert!(repair_json.contains("\"symbol\": \"add_politicalpower\""));
    assert!(repair_json.contains("\"symbol\": \"add_political_power\""));
    assert!(!repair_json.contains("good_events.txt"));
    assert!(!repair_json.contains("add_political_power = 25"));
    assert!(repair_md.contains("# Validation Repair Context"));
    assert!(repair_md.contains("Related indexed code"));
    assert!(repair_md.contains("`effects` / `effect`: `add_political_power`"));
    assert!(!repair_md.contains("Retrieved local examples"));
    assert!(repair_md.contains("Do not fix by"));
    assert!(repair_md.contains("do not invent a Clausewitz key"));
    assert!(repair_md.contains("Anti Hallucination Rule"));
}

#[test]
fn validate_repair_context_markdown_output_is_ai_consumable() {
    let workspace = unique_temp_dir("validate-repair-context-md");
    let root = workspace.join("sub mod");
    let game = workspace.join("Hearts of Iron IV");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Context Markdown Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n trigger = { haswar = yes }\n option = { name = tst.1.a }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "l_simp_chinese:\n tst.1.t:0 \"测试事件\"\n tst.1.d:0 \"测试描述\"\n tst.1.a:0 \"确认\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("triggers_documentation.md"),
        "## Triggers\n\n## has_war\n\n## has_idea\n",
    )
    .unwrap();
    fs::write(
        game.join("events").join("good_events.txt"),
        "add_namespace = good\ncountry_event = {\n id = good.1\n is_triggered_only = yes\n trigger = { has_war = yes }\n option = { name = good.1.a }\n}\n",
    )
    .unwrap();
    let output = root.join("repair.json");
    let markdown = root.join("repair.md");

    cmd_validate_repair_context(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"symbol\": \"haswar\""));
    assert!(json.contains("\"symbol\": \"has_war\""));
    assert!(md.contains("# Validation Repair Context"));
    assert!(md.contains("- kind: `trigger`"));
    assert!(md.contains("- symbol: `haswar`"));
    assert!(md.contains("`triggers` / `trigger`: `has_war`"));
    assert!(!md.contains("good_events.txt"));
    assert!(!md.contains("has_war = yes"));
    assert!(md.contains("If a symbol, syntax, scope, picture, idea, or modifier is absent"));
}

#[test]
fn validate_repair_context_questions_localisation_token_mappings() {
    let root = unique_temp_dir("validate-repair-context-loc-token");
    let game = unique_temp_dir("validate-repair-context-loc-token-game");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Context Loc Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_bad_icon:0 \"£missing_icon\"\n TST_bad_tag:0 \"[BAD.GetName]\"\n TST_bad_scope:0 \"[中华人民共和国.GetLeader]\"\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    let output = root.join("repair_loc.json");

    cmd_validate_repair_context(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(json.contains("\"category\": \"localisation_token_mapping\""));
    assert!(json.contains("\"symbol\": \"missing_icon\""));
    assert!(json.contains("\"symbol\": \"BAD\""));
    assert!(json.contains("\"symbol\": \"中华人民共和国\""));
    assert!(
        json.contains("Does localisation icon `missing_icon` already have an existing GFX sprite?")
    );
    assert!(json.contains("Which indexed country or cosmetic tag should `BAD` refer to?"));
    assert!(
        json.contains("The scope `中华人民共和国` is not valid final HOI4 scripted localisation")
    );
    assert!(json.contains("check-code-symbol --game-root"));
    assert!(json.contains("--kind resource_id --symbol missing_icon"));
}

#[test]
fn validate_repair_context_classifies_dynamic_modifier_misuse() {
    let workspace = unique_temp_dir("validate-repair-context-dynamic-misuse");
    let root = workspace.join("submod");
    let game = workspace.join("game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Dynamic Misuse Repair\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = dyn_bad\ncountry_event = {\n id = dyn_bad.1\n title = dyn_bad.1.t\n desc = dyn_bad.1.d\n is_triggered_only = yes\n option = {\n  name = dyn_bad.1.a\n  add_ideas = CHI_made_in_china\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("dyn_bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n dyn_bad.1.t:0 \"动态修正误用\"\n dyn_bad.1.d:0 \"测试描述。\"\n dyn_bad.1.a:0 \"确认\"\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("dynamic_modifiers")
            .join("chi_dynamic.txt"),
        "CHI_made_in_china = { production_speed_buildings_factor = CHI_made_in_china7 }\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_ideas\n\n## add_dynamic_modifier\n\n## remove_dynamic_modifier\n",
    )
    .unwrap();
    let output = root.join("repair_dynamic.json");

    cmd_validate_repair_context(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"category\": \"dynamic_modifier_misuse\""));
    assert!(json.contains("\"kind\": \"dynamic_modifier\""));
    assert!(json.contains("\"symbol\": \"CHI_made_in_china\""));
    assert!(json.contains("--kind dynamic_modifier --symbol CHI_made_in_china"));
    assert!(json.contains("dynamic_modifier_scripted_effect_protocol"));
    assert!(json.contains("do not convert a dynamic modifier into a national spirit"));
    assert!(json.contains("Should `CHI_made_in_china` be applied as a dynamic modifier"));
}

#[test]
fn validator_accepts_event_option_hidden_effect_wrapper() {
    let root = unique_temp_dir("validate-event-hidden-effect-wrapper");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Event Hidden Effect Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("chain_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = {\n  name = tst.1.a\n  hidden_effect = {\n   news_event = { id = tst.2 }\n  }\n }\n}\nnews_event = {\n id = tst.2\n title = tst.2.t\n desc = tst.2.d\n is_triggered_only = yes\n option = { name = tst.2.a }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("news_event".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    let warnings = report.warnings.join("\n");
    assert!(
        !errors.contains("unknown effect `hidden_effect`"),
        "{errors}"
    );
    assert!(!errors.contains("unknown effect `news_event`"), "{errors}");
    assert!(
        !warnings.contains("event block should include is_triggered_only"),
        "{warnings}"
    );
}

#[test]
fn validator_checks_event_option_effect_tooltip_effects() {
    let root = unique_temp_dir("validate-event-effect-tooltip");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Event Effect Tooltip Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("tooltip_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = {\n  name = tst.1.a\n  effect_tooltip = {\n   add_politicalpower = 50\n  }\n }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("effect context `effect_tooltip`"));
    assert!(errors.contains("unknown effect `add_politicalpower`"));
    assert!(errors.contains("related indexed code: effects/effect `add_political_power`"));
}

#[test]
fn validator_rejects_unknown_trigger_keys_against_indexed_docs() {
    let root = unique_temp_dir("validate-unknown-triggers");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("bad_trigger.txt"),
        "focus_tree = {\n id = tst_focus\n country = { factor = 0 modifier = { add = 10 tag = KOR } }\n focus = {\n  id = KOR_bad_trigger\n  icon = GFX_goal_unknown\n  x = 0\n  y = 0\n  cost = 10\n  ai_will_do = { factor = 100 }\n  available = { has_war = yes haswar = yes has_fake_condition = yes OR = { has_idea = test_idea has_fake_nested = yes } }\n  bypass = { }\n  cancel_if_invalid = yes\n  continue_if_invalid = no\n  available_if_capitulated = no\n  completion_reward = { }\n }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.triggers.insert("has_war".to_string());
    index.triggers.insert("has_idea".to_string());

    let report = validate_mod(&root, Some(&index)).unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("unknown trigger `haswar`"));
    assert!(errors.contains("related indexed code: triggers/trigger `has_war`"));
    assert!(errors.contains("unknown trigger `has_fake_condition`"));
    assert!(errors.contains("unknown trigger `has_fake_nested`"));
    assert!(!errors.contains("unknown trigger `has_war`"));
    assert!(!errors.contains("unknown trigger `has_idea`"));
}

#[test]
fn strict_validator_rejects_dynamic_modifier_used_as_national_spirit() {
    let root = unique_temp_dir("validate-dynamic-modifier-as-idea");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Dynamic Modifier Misuse\"\nsupported_version=\"1.*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("bad_focus.txt"),
        "focus_tree = {\n id = tst_focus\n country = { factor = 0 modifier = { add = 10 tag = CHI } }\n focus = {\n  id = CHI_bad_dynamic_idea\n  icon = GFX_goal_unknown\n  x = 0\n  y = 0\n  cost = 10\n  completion_reward = { add_ideas = CHI_made_in_china }\n  available = { has_idea = CHI_made_in_china }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("bad_events.txt"),
        "add_namespace = dyn_bad\ncountry_event = {\n id = dyn_bad.1\n title = dyn_bad.1.t\n desc = dyn_bad.1.d\n is_triggered_only = yes\n option = {\n  name = dyn_bad.1.a\n  swap_ideas = { remove_idea = CHI_made_in_china add_idea = CHI_other_dynamic }\n }\n}\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("CHI".to_string());
    index.effects.insert("add_ideas".to_string());
    index.effects.insert("swap_ideas".to_string());
    index.triggers.insert("has_idea".to_string());
    index
        .dynamic_modifiers
        .insert("CHI_made_in_china".to_string());
    index
        .dynamic_modifiers
        .insert("CHI_other_dynamic".to_string());

    let reporter = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = reporter.errors.join("\n");
    assert!(errors.contains(
        "dynamic modifier CHI_made_in_china is used as a national spirit/idea reference"
    ));
    assert!(errors.contains(
        "dynamic modifier CHI_other_dynamic is used as a national spirit/idea reference"
    ));
    assert!(errors.contains("dynamic_modifier_scripted_effect_protocol"));
    assert!(errors.contains("not add_ideas/remove_ideas/has_idea/swap_ideas"));
}

#[test]
fn validate_strict_rejects_unknown_effect_inside_scripted_effect_file_with_related_code() {
    let root = unique_temp_dir("validate-scripted-effect-unknown");
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("bad_effects.txt"),
        "bad_ai_effect = {\n add_politicalpower = 50\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("scripted_effect `bad_ai_effect`"));
    assert!(errors.contains("unknown effect `add_politicalpower`"));
    assert!(errors.contains("related indexed code: effects/effect `add_political_power`"));
}

#[test]
fn validate_strict_rejects_unknown_trigger_inside_scripted_trigger_file_with_related_code() {
    let root = unique_temp_dir("validate-scripted-trigger-unknown");
    fs::create_dir_all(root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        root.join("common")
            .join("scripted_triggers")
            .join("bad_triggers.txt"),
        "bad_ai_trigger = {\n haswar = yes\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.triggers.insert("has_war".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("scripted_trigger `bad_ai_trigger`"));
    assert!(errors.contains("unknown trigger `haswar`"));
    assert!(errors.contains("related indexed code: triggers/trigger `has_war`"));
}

#[test]
fn validate_strict_rejects_unknown_event_picture_with_related_code() {
    let root = unique_temp_dir("validate-strict-event-picture");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Event Picture Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("cpc_events.txt"),
        "add_namespace = cpc_rectification\ncountry_event = { id = cpc_rectification.1 title = cpc_rectification.1.t desc = cpc_rectification.1.d picture = GFX_report_event_cpc_rectificaton is_triggered_only = yes option = { name = cpc_rectification.1.a } }\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index
        .event_pictures
        .insert("GFX_report_event_cpc_rectification".to_string());
    index
        .sprites
        .insert("GFX_report_event_cpc_rectification".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("event picture GFX_report_event_cpc_rectificaton"));
    assert!(errors.contains("GFX_report_event_cpc_rectification"));
}

#[test]
fn validate_strict_rejects_unknown_effect_inside_state_effect_helper_with_related_code() {
    let root = unique_temp_dir("validate-state-effect-helper-unknown");
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("bad_state_effects.txt"),
        "bad_state_effect = {\n 64 = {\n  add_politicalpower = 50\n }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("scripted_effect `bad_state_effect`"));
    assert!(errors.contains("unknown effect `add_politicalpower`"));
    assert!(errors.contains("related indexed code: effects/effect `add_political_power`"));
}

#[test]
fn validate_strict_rejects_unknown_code_inside_scripted_gui_effects_and_triggers() {
    let root = unique_temp_dir("validate-scripted-gui-unknown");
    fs::create_dir_all(root.join("common").join("scripted_guis")).unwrap();
    fs::write(
        root.join("common")
            .join("scripted_guis")
            .join("bad_guis.txt"),
        "scripted_gui = {\n bad_ai_gui = {\n  triggers = { haswar = yes }\n  effects = { add_politicalpower = 50 }\n }\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());
    index.triggers.insert("has_war".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains(
        "effect context `scripted_gui effects` uses unknown effect `add_politicalpower`"
    ));
    assert!(errors.contains("related indexed code: effects/effect `add_political_power`"));
    assert!(
        errors.contains("trigger context `scripted_gui triggers` uses unknown trigger `haswar`")
    );
    assert!(errors.contains("related indexed code: triggers/trigger `has_war`"));
}

#[test]
fn validate_strict_accepts_large_mod_scopes_control_blocks_and_local_helpers() {
    let root = unique_temp_dir("validate-large-mod-legal-scopes");
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(root.join("common").join("game_rules")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Large Mod Legal Scopes\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("local_effects.txt"),
        "local_gain_effect = {\n if = { limit = { has_war = no } add_political_power = 50 }\n else = { add_political_power = 25 }\n CHN = { add_political_power = 5 }\n overlord = { add_political_power = 5 }\n 64 = { add_political_power = 1 }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_triggers")
            .join("local_triggers.txt"),
        "local_check_trigger = {\n if = { limit = { has_war = no } CHN = { has_war = no } }\n else = { 608 = { has_war = no } }\n OVERLORD = { original_tag = CPC }\n controller = { has_war = no }\n CHN = { has_war = no }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("decisions").join("local_decisions.txt"),
        "local_category = { visible = { local_check_trigger = yes } local_decision = { visible = { local_check_trigger = yes } complete_effect = { local_gain_effect = yes } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("game_rules").join("local_rules.txt"),
        "game_rules = { local_rule = { option = { name = local_rule_default text = local_rule_default_text allow_achievements = yes } } }\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.country_tags.insert("CHN".to_string());
    index.country_tags.insert("CPC".to_string());
    index.effects.insert("add_political_power".to_string());
    index.triggers.insert("has_war".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(report.errors.is_empty(), "{errors}");
    assert!(!errors.contains("unknown effect `if`"), "{errors}");
    assert!(!errors.contains("unknown effect `else`"), "{errors}");
    assert!(!errors.contains("unknown trigger `OVERLORD`"), "{errors}");
    assert!(!errors.contains("unknown trigger `controller`"), "{errors}");
    assert!(!errors.contains("unknown trigger `else`"), "{errors}");
    assert!(!errors.contains("unknown trigger `608`"), "{errors}");
    assert!(!errors.contains("unknown effect `overlord`"), "{errors}");
    assert!(
        !errors.contains("unknown effect `local_gain_effect`"),
        "{errors}"
    );
    assert!(
        !errors.contains("unknown trigger `local_check_trigger`"),
        "{errors}"
    );
    assert!(!errors.contains("unknown effect `text`"), "{errors}");
    assert!(
        !errors.contains("unknown effect `allow_achievements`"),
        "{errors}"
    );
}

#[test]
fn strict_code_index_rejects_unresolved_ai_mapping_markers() {
    let root = unique_temp_dir("strict-unresolved-ai-markers");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "决议：神秘工业动员\n目标：KOR\n效果：外星工厂+5\n描述：这条效果无法映射。",
        &["决议", "民族精神"],
    );
    apply_feature_cards_to_mod(&root, &cards, "KOR", "kor_ai").unwrap();

    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.triggers.insert("always".to_string());
    index.effects.insert("add_political_power".to_string());
    index.modifiers.insert("stability_factor".to_string());
    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("unresolved generated code marker"));
    assert!(errors.contains("Needs Codex mapping before final code"));
}

#[test]
fn strict_code_index_rejects_generic_todo_generation_markers() {
    let root = unique_temp_dir("strict-generic-todo-markers");
    fs::create_dir_all(root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Generic TODO\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("scripted_effects")
            .join("todo_effects.txt"),
        "kor_demo_effect = {\n\t# TODO: resolve state name `莫斯科` to a state id before using a fixed wrapper\n}\n",
    )
    .unwrap();

    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());
    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("unresolved generated code marker"));
    assert!(errors.contains("TODO generated code marker"));
}

#[test]
fn strict_code_index_requires_game_root_before_final_check() {
    let root = unique_temp_dir("strict-code-index-requires-root");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Code Index\"\nsupported_version=\"*\"\n",
    )
    .unwrap();

    let report = validate_mod_with_options(
        &root,
        None,
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report
        .errors
        .iter()
        .any(|error| { error.contains("strict code index validation requires --game-root") }));
}

#[test]
fn strict_code_index_rejects_unverified_generated_code_refs() {
    let root = unique_temp_dir("strict-code-index-unverified-refs");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Code Refs\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("bad_focus.txt"),
        "focus_tree = {\n id = tst_focus\n country = { factor = 0 modifier = { add = 10 tag = KOR } }\n focus = {\n  id = KOR_strict_test\n  icon = GFX_goal_generic_fake_socialism\n  x = 0\n  y = 0\n  cost = 10\n  ai_will_do = { factor = 100 }\n  available = { }\n  bypass = { }\n  cancel_if_invalid = yes\n  continue_if_invalid = no\n  available_if_capitulated = no\n  completion_reward = { add_political_power = 50 }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideas").join("bad_ideas.txt"),
        "ideas = { country = { tst_strict_idea = { picture = generic_production_bonus modifier = { stability_factor = 0.05 } } } }\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());

    let report = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let errors = report.errors.join("\n");
    assert!(errors.contains("GFX key GFX_goal_generic_fake_socialism"));
    assert!(errors.contains("idea picture generic_production_bonus"));
    assert!(errors.contains("effect-like key `add_political_power`"));
    assert!(errors.contains("modifier stability_factor cannot be verified"));
}

#[test]
fn apply_commands_final_check_runs_post_apply_validation() {
    let root = unique_temp_dir("apply-final-check");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Apply Final Check\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let input = root.join("cards.txt");
    fs::write(&input, "民族精神：测试精神\n效果：稳定度+5%\n").unwrap();

    let err = cmd_apply_feature_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "KOR".to_string(),
        "--prefix".to_string(),
        "kor_test".to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict feature-card generation requires --game-root"));
}

#[test]
fn strict_feature_card_gate_blocks_unresolved_mapping_before_write() {
    let root = unique_temp_dir("strict-feature-card-prewrite");
    let game = unique_temp_dir("strict-feature-card-game");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "KOR = \"countries/Korea.txt\"\n",
    )
    .unwrap();
    let input = root.join("cards.txt");
    fs::write(
        &input,
        "决议：神秘工业动员\n目标：KOR\n效果：外星工厂+5\n描述：无法映射的效果。",
    )
    .unwrap();

    let err = cmd_apply_feature_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "KOR".to_string(),
        "--prefix".to_string(),
        "kor_ai".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("外星工厂+5"));
    assert!(!common_exists);
}

#[test]
fn strict_feature_card_gate_accepts_indexed_raw_trigger_assignment() {
    let root = unique_temp_dir("strict-feature-card-raw-trigger");
    let game = unique_temp_dir("strict-feature-card-raw-trigger-game");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Raw Trigger Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CPC = \"countries/CPC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("triggers_documentation.md"),
        "## tag\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## add_political_power\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("sprites.gfx"),
        "spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/category.png\" }\nspriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decision.png\" }\n",
    )
    .unwrap();
    let input = root.join("cards.txt");
    fs::write(
        &input,
        "决议：召开支部整风会\n目标：CPC\n条件：tag = CPC\n效果：政治点+25\n描述：测试 raw trigger assignment。",
    )
    .unwrap();

    cmd_apply_feature_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_raw".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--final-check".to_string(),
    ])
    .unwrap();
    let decisions = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("cpc_raw_decisions.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(decisions.contains("available = {"));
    assert!(decisions.contains("tag = CPC"));
    assert!(decisions.contains("add_political_power = 25"));
}

#[test]
fn strict_feature_card_gate_rejects_unindexed_raw_trigger_assignment() {
    let cards = parse_cards(
        "决议：错误条件\n目标：CPC\n条件：fake_trigger = yes\n效果：政治点+25",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("CPC".to_string());
    index.triggers.insert("tag".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "CPC",
        "cpc_raw",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("fake_trigger"));
    assert!(err.contains("unindexed trigger `fake_trigger`"));
}

#[test]
fn strict_feature_card_gate_blocks_unindexed_semantic_modifier_before_write() {
    let cards = parse_cards(
        "民族精神：短期战争宣传\n目标：KOR\n效果：战争正当化 = -10%",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.modifiers.insert("stability_factor".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed modifier `justify_war_goal_time`"));
    assert!(err.contains("check-code-symbol --kind modifier"));
}

#[test]
fn strict_feature_card_gate_blocks_missing_effect_index_category_before_write() {
    let cards = parse_cards(
        "决议：政治动员\n目标：KOR\n效果：政治点+50",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("strict code index has no indexed effects"));
    assert!(err.contains("documentation/effects_documentation.md"));
}

#[test]
fn strict_feature_card_gate_blocks_unindexed_resource_inside_effect() {
    let cards = parse_cards(
        "决议：开发钢矿\n目标：KOR\n效果：钢+8",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.effects.insert("add_resource".to_string());
    index.resources.insert("oil".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed resource `steel`"));
    assert!(err.contains("check-code-symbol --kind resource"));
}

#[test]
fn strict_feature_card_gate_blocks_unindexed_scripted_effect_inner_effect_before_write() {
    let cards = parse_cards(
        "脚本效果：政治动员脚本\n目标：KOR\n效果：政治点+50",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.effects.insert("add_stability".to_string());
    index
        .effects
        .insert("add_scaled_political_power".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("related indexed code: effects/effect `add_scaled_political_power`"));
}

#[test]
fn strict_feature_card_gate_blocks_unresolved_scripted_trigger_inner_trigger_before_write() {
    let cards = parse_cards(
        "脚本触发：坏战争条件\n目标：KOR\n条件：haswar = yes",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.triggers.insert("has_war".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("haswar = yes"));
    assert!(err.contains("related indexed code: triggers/trigger `has_war`"));
}

#[test]
fn strict_feature_card_gate_blocks_unindexed_state_effect_inner_building_before_write() {
    let cards = parse_cards(
        "州效果：建设军工\n目标：KOR\n州ID：64\n建筑：军工+2",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index
        .effects
        .insert("add_building_construction".to_string());
    index.buildings.insert("industrial_complex".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed building `arms_factory`"));
    assert!(err.contains("check-code-symbol --kind building"));
}

#[test]
fn strict_feature_card_gate_blocks_unmapped_scripted_gui_effect_before_write() {
    let cards = parse_cards(
        "特殊GUI：铁路运力面板\n目标：KOR\n用途：显示铁路运力。\n效果：政治点+50",
        FEATURE_CARD_HEADERS,
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "KOR",
        "kor_ai",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("raw_effect"));
    assert!(err.contains("related indexed code: effects/effect `add_political_power`"));
}

#[test]
fn strict_parse_feature_cards_blocks_unindexed_semantic_modifier() {
    let root = unique_temp_dir("strict-parse-feature-cards");
    let game = root.join("game");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "KOR = \"countries/Korea.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n",
    )
    .unwrap();
    let input = root.join("cards.txt");
    let output = root.join("plan.json");
    fs::write(
        &input,
        "民族精神：短期战争宣传\n目标：KOR\n效果：战争正当化 = -10%",
    )
    .unwrap();

    let err = cmd_parse_feature_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "KOR".to_string(),
        "--prefix".to_string(),
        "kor_ai".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed modifier `justify_war_goal_time`"));
    assert!(!output_exists);
}

#[test]
fn strict_event_card_gate_blocks_unresolved_mapping_before_write() {
    let root = unique_temp_dir("strict-event-card-prewrite");
    let game = unique_temp_dir("strict-event-card-game");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "事件：未知动员\n目标：SOV\n命名空间：sov_ai\n触发：神秘局势\n选项A：继续\n效果A：外星能量+50",
    )
    .unwrap();

    let err = cmd_apply_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_ai".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let events_exists = root.join("events").exists();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("神秘局势"));
    assert!(err.contains("外星能量+50"));
    assert!(!events_exists);
}

#[test]
fn apply_event_cards_rejects_event_like_text_without_event_header_before_write() {
    let root = unique_temp_dir("apply-event-like-without-header");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "标题：陈独秀归来\n目标：CPC\n命名空间：cpc_chain\n选项A：召开扩大会议\n后续事件A：cpc_chain.17",
    )
    .unwrap();

    let err = cmd_apply_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let events_exists = root.join("events").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("blocked malformed event cards"));
    assert!(err.contains("no event cards were parsed"));
    assert!(err.contains("事件：<标题>"));
    assert!(!events_exists);
}

#[test]
fn strict_event_card_gate_blocks_unindexed_semantic_trigger_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：战争中\n选项A：继续\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.triggers.insert("has_idea".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed trigger `has_war`"));
    assert!(err.contains("check-code-symbol --kind trigger"));
}

#[test]
fn strict_event_card_gate_checks_trigger_condition_alias_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发条件：战争中\n选项A：继续\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.triggers.insert("has_idea".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed trigger `has_war`"));
    assert!(err.contains("check-code-symbol --kind trigger"));
}

#[test]
fn strict_event_card_gate_checks_option_trigger_conditions_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续\n选项A条件：战争中\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.triggers.insert("has_idea".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("option a trigger"));
    assert!(err.contains("unindexed trigger `has_war`"));
    assert!(err.contains("check-code-symbol --kind trigger"));
}

#[test]
fn strict_event_card_gate_accepts_indexed_raw_trigger_assignments() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：tag = SOV\n选项A：苏联路线\n选项A条件：tag = SOV\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.triggers.insert("tag".to_string());
    index.effects.insert("add_political_power".to_string());

    enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap();
}

#[test]
fn strict_event_card_gate_accepts_indexed_scoped_raw_trigger_assignments() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：SOV = { has_war = yes }\n选项A：苏联参战\n选项A条件：SOV = { has_war = yes }\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.triggers.insert("has_war".to_string());
    index.effects.insert("add_political_power".to_string());

    enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap();
}

#[test]
fn strict_event_card_gate_rejects_unindexed_raw_option_trigger_assignment() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续\n选项A条件：fake_trigger = yes\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.triggers.insert("tag".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("option a trigger"));
    assert!(err.contains("fake_trigger"));
    assert!(err.contains("unindexed trigger `fake_trigger`"));
    assert!(err.contains("check-code-symbol --kind trigger"));
}

#[test]
fn strict_event_card_gate_rejects_unindexed_nested_raw_option_trigger_assignment() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续\n选项A条件：SOV = { haswar = yes }\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.triggers.insert("has_war".to_string());
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("option a trigger"));
    assert!(err.contains("haswar"));
    assert!(err.contains("unindexed trigger `haswar`"));
    assert!(err.contains("related indexed code: triggers/trigger `has_war`"));
}

#[test]
fn strict_event_card_gate_checks_immediate_effects_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n立即效果：政治点+50\n选项A：继续",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("add_stability".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("事件 `战时会议` immediate"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("check-code-symbol --kind effect"));
}

#[test]
fn strict_event_card_gate_checks_after_hidden_effects_before_write() {
    let cards = parse_cards(
        "事件：战后清理\n目标：SOV\n命名空间：sov_ai\n收尾隐藏效果：政治点+50\n选项A：继续",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("add_stability".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("事件 `战后清理` after hidden_effect"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("check-code-symbol --kind effect"));
}

#[test]
fn strict_event_card_gate_checks_option_effect_tooltip_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：展示\n效果预览A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("add_stability".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("option a effect_tooltip"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("check-code-symbol --kind effect"));
}

#[test]
fn strict_event_card_gate_blocks_missing_trigger_index_category_before_write() {
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：战争中\n选项A：继续\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("strict code index has no indexed triggers"));
    assert!(err.contains("documentation/triggers_documentation.md"));
}

#[test]
fn strict_event_card_gate_rejects_unindexed_explicit_event_picture() {
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_rectification\n图片：GFX_report_event_cpc_rectificaton\n选项A：继续\n效果A：政治点+50",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());
    index
        .event_pictures
        .insert("GFX_report_event_cpc_rectification".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed event picture"));
    assert!(err.contains("GFX_report_event_cpc_rectificaton"));
    assert!(err.contains("check-code-symbol --kind event_picture"));
    assert!(err.contains("GFX_report_event_cpc_rectification"));
}

#[test]
fn strict_parse_event_cards_blocks_unindexed_semantic_trigger() {
    let root = unique_temp_dir("strict-parse-event-cards");
    let game = root.join("game");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("triggers_documentation.md"),
        "## Triggers\n\n## has_idea\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    let output = root.join("events.json");
    fs::write(
        &input,
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：战争中\n选项A：继续\n效果A：政治点+50",
    )
    .unwrap();

    let err = cmd_parse_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_ai".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed trigger `has_war`"));
    assert!(!output_exists);
}

#[test]
fn text_alignment_reports_missing_user_titles() {
    let root = unique_temp_dir("text-alignment-missing-title");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_localisation_path(&root, "KOR"),
        "\u{feff}l_simp_chinese:\n  KOR_industry:0 \"工业复兴\"\n  kor_event.1.t:0 \"工人大会\"\n  kor_event.1.a:0 \"召开大会\"\n",
    )
    .unwrap();
    let input = root.join("input.txt");
    fs::write(
        &input,
        "国策树：\n工业复兴 | kor_industry\n\n事件：工人大会\n选项A：召开大会\n\n民族精神：革命遗产\n",
    )
    .unwrap();

    let mut map = ArgMap {
        flags: BTreeSet::new(),
        values: HashMap::new(),
        value_lists: HashMap::new(),
        positionals: Vec::new(),
    };
    map.value_lists
        .insert("text-source".to_string(), vec![input.display().to_string()]);
    let report = text_alignment_report_from_args(&root, &map).unwrap();
    let json = text_alignment_report_json(&report);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(report.expected.len(), 4);
    assert_eq!(report.matched_count(), 3);
    assert_eq!(report.missing().len(), 1);
    assert!(json.contains("\"text\": \"革命遗产\""));
    assert!(json.contains("\"missing_count\": 1"));
}

#[test]
fn text_alignment_ignores_event_option_code_intent_fields() {
    let root = unique_temp_dir("text-alignment-event-option-code-intent");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_localisation_path(&root, "SOV"),
        "\u{feff}l_simp_chinese:\n  sov_ai.1.t:0 \"战时会议\"\n  sov_ai.1.a:0 \"继续战争\"\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续战争\n选项A条件：战争中\n效果A：政治点+25\n后续事件A：后续会议\n",
    )
    .unwrap();

    let mut map = ArgMap {
        flags: BTreeSet::new(),
        values: HashMap::new(),
        value_lists: HashMap::new(),
        positionals: Vec::new(),
    };
    map.value_lists
        .insert("text-source".to_string(), vec![input.display().to_string()]);
    let report = text_alignment_report_from_args(&root, &map).unwrap();
    let missing = report
        .missing()
        .into_iter()
        .map(|item| item.expected.text.clone())
        .collect::<Vec<_>>();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(report.expected.len(), 2);
    assert_eq!(report.matched_count(), 2);
    assert!(missing.is_empty());
    assert!(!missing.iter().any(|text| text == "战争中"));
    assert!(!missing.iter().any(|text| text == "政治点+25"));
    assert!(!missing.iter().any(|text| text == "后续会议"));
}

#[test]
fn text_alignment_tracks_event_option_tooltip_text() {
    let root = unique_temp_dir("text-alignment-event-option-tooltip");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_localisation_path(&root, "SOV"),
        "\u{feff}l_simp_chinese:\n  sov_ai.1.t:0 \"战时会议\"\n  sov_ai.1.a:0 \"继续战争\"\n  sov_ai.1.a.tt:0 \"该选项会推动战时委员会扩大权力。\"\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续战争\n提示A：该选项会推动战时委员会扩大权力。\n效果A：政治点+25\n",
    )
    .unwrap();

    let mut map = ArgMap {
        flags: BTreeSet::new(),
        values: HashMap::new(),
        value_lists: HashMap::new(),
        positionals: Vec::new(),
    };
    map.value_lists
        .insert("text-source".to_string(), vec![input.display().to_string()]);
    let report = text_alignment_report_from_args(&root, &map).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(report.expected.len(), 3);
    assert_eq!(report.matched_count(), 3);
    assert!(report.missing().is_empty());
}

#[test]
fn text_alignment_tracks_workflow_localisation_entry_values() {
    let root = unique_temp_dir("text-alignment-workflow-localisation-entry");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_localisation_path(&root, "CHI"),
        "\u{feff}l_simp_chinese:\n  chi_table_tt:0 \"§R中华人民共和国成立§!\"\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    fs::write(&input, "本地化：chi_table_tt = §R中华人民共和国成立§!\n").unwrap();

    let mut map = ArgMap {
        flags: BTreeSet::new(),
        values: HashMap::new(),
        value_lists: HashMap::new(),
        positionals: Vec::new(),
    };
    map.value_lists
        .insert("text-source".to_string(), vec![input.display().to_string()]);
    let report = text_alignment_report_from_args(&root, &map).unwrap();
    let expected = report
        .expected
        .iter()
        .map(|item| item.expected.text.as_str())
        .collect::<Vec<_>>();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(expected, vec!["§R中华人民共和国成立§!"]);
    assert_eq!(report.matched_count(), 1);
    assert!(report.missing().is_empty());
}

#[test]
fn text_alignment_localisation_entry_uses_visible_value_not_key() {
    let expected = expected_texts_from_workflow_input(
        "本地化：chi_aux_tt = 【红色：建国大会】宣布召开\n",
        None,
    );

    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].text, "【红色：建国大会】宣布召开");
    assert_eq!(expected[0].source, "localisation_entry");
    assert!(!expected.iter().any(|item| item.text.contains("chi_aux_tt")));
}

#[test]
fn workflow_localisation_visible_value_accepts_key_value_and_bare_text() {
    assert_eq!(
        workflow_localisation_visible_value("chi_aux_tt = §R建国§!").unwrap(),
        "§R建国§!"
    );
    assert_eq!(
        workflow_localisation_visible_value("chi_aux_tt: 【红色：建国】").unwrap(),
        "【红色：建国】"
    );
    assert_eq!(
        workflow_localisation_visible_value("【国民党图标】训政开始").unwrap(),
        "【国民党图标】训政开始"
    );
}

#[test]
fn validate_can_fail_on_text_alignment_source() {
    let root = unique_temp_dir("validate-text-alignment");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_localisation_path(&root, "KOR"),
        "\u{feff}l_simp_chinese:\n  KOR_industry:0 \"工业复兴\"\n",
    )
    .unwrap();
    let input = root.join("input.txt");
    fs::write(&input, "国策：工业复兴\n事件：缺失事件\n").unwrap();

    let map = parse_args(&[
        root.display().to_string(),
        "--text-source".to_string(),
        input.display().to_string(),
    ]);
    let mut reporter = validate_mod(&root, None).unwrap();
    check_text_alignment_from_validate_args(&root, &map, &mut reporter).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter.errors.iter().any(|error| {
        error.contains("text alignment missing user-provided text `缺失事件`")
    }));
    assert!(!reporter
        .errors
        .iter()
        .any(|error| error.contains("`工业复兴`")));
}

#[test]
fn clausewitz_reference_table_marks_indexed_primitives() {
    let mut index = GameIndex::default();
    index.effects.insert("add_opinion_modifier".to_string());
    index.effects.insert("create_unit".to_string());
    index.effects.insert("add_political_power".to_string());
    index.triggers.insert("has_war".to_string());
    index.triggers.insert("has_completed_focus".to_string());
    index.modifiers.insert("stability_factor".to_string());
    index
        .focus_goal_sprites
        .insert("GFX_goal_workers".to_string());
    index.idea_pictures.insert("workers_council".to_string());

    let markdown = render_clausewitz_reference_table(Some(&index));

    assert!(markdown.contains("add_opinion_modifier (indexed)"));
    assert!(markdown.contains("create_unit (indexed)"));
    assert!(markdown.contains("has_war (indexed)"));
    assert!(markdown.contains("stability_factor (indexed)"));
    assert!(markdown.contains("USA = { add_opinion = KOR = 20 }"));
    assert!(markdown.contains("picture = bare_name_for_GFX_idea_bare_name"));
}

#[test]
fn render_focus_tree_uses_unknown_icon_and_empty_reward_by_default() {
    let layout = parse_focus_layout("根国策\n子国策\n", "CPC", "cpc_demo");
    let tree = render_focus_tree(&layout, "CPC");

    assert!(tree.contains("icon = GFX_goal_unknown"));
    assert!(!tree.contains("<parent focus id>"));
    assert!(!tree.contains("<focus id for relative placement>"));
    assert!(tree.contains("ai_will_do = {\n\t\t\tfactor = 100\n\t\t}"));
    assert!(tree.contains("completion_reward = {\n\t\t}\n"));
    assert!(!tree.contains("add_political_power = 50"));
}

#[test]
fn validator_accepts_all_engine_supported_idea_picture_reference_forms() {
    let root = unique_temp_dir("validate-idea-picture");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Idea Picture Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_democratic_planned_economy" texturefile = "gfx/interface/ideas/democratic_planned_economy.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideas").join("ideas.txt"),
        "ideas = { country = { bare = { picture = democratic_planned_economy } prefixed = { picture = idea_democratic_planned_economy } full = { picture = GFX_idea_democratic_planned_economy } } }\n",
    )
    .unwrap();

    let report = validate_mod(&root, None).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.errors.is_empty(), "{}", report.errors.join("\n"));
}

#[test]
fn validator_errors_for_incomplete_focus_template() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus.txt");
    let text = r#"
focus = {
    id = BAD_focus
    icon = GFX_goal_unknown
    x = 0
    y = 0
}
"#;
    let mut reporter = Reporter::default();

    check_national_focus_fields(path, &strip_comments(text), &mut reporter);

    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg.contains("missing required template field `cost`")));
    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg.contains("missing required template field `completion_reward`")));
    assert!(reporter
        .warnings
        .iter()
        .any(|msg| msg.contains("missing recommended generated-template field `ai_will_do`")));
    assert!(!reporter
        .errors
        .iter()
        .any(|msg| msg.contains("missing required template field `available`")));
}

#[test]
fn project_check_skips_authoring_template_rules_but_keeps_field_typos() {
    let path = Path::new("M:\\mod\\common\\national_focus\\project_focus.txt");
    let text = r#"
focus_tree = {
    id = project_tree
    country = SOV
    focus = {
        id = SOV_project_focus
        costs = 10
    }
}
"#;
    let mut reporter = Reporter::default();

    check_national_focus_fields_for_purpose(
        path,
        &strip_comments(text),
        ValidationPurpose::ProjectCheck,
        &mut reporter,
    );

    assert!(reporter.errors.iter().any(|message| message
        .contains("unknown near-match field `costs`")
        && message.contains("exact HOI4 field `cost`")));
    assert!(!reporter.errors.iter().any(|message| {
        message.contains("country selector")
            || message.contains("missing required template field")
            || message.contains("relative_position_id")
    }));
    assert!(reporter.warnings.is_empty());
}

#[test]
fn project_check_ignores_internal_workspace_files() {
    let root = unique_temp_dir("project-check-internal-files");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join(".hoi4skill").join("gui_staging")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Project Check\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("clean.txt"),
        "add_namespace = clean\n",
    )
    .unwrap();
    let internal = root
        .join(".hoi4skill")
        .join("gui_staging")
        .join("broken.txt");
    fs::write(&internal, "country_event = {\n").unwrap();

    let report = validate_mod_with_options_and_purpose(
        &root,
        None,
        ValidationOptions::default(),
        ValidationPurpose::ProjectCheck,
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(!report
        .errors
        .iter()
        .chain(report.warnings.iter())
        .any(|message| message.contains("gui_staging") || message.contains("broken.txt")));
}

#[test]
fn cosmetic_tags_are_not_country_tag_references() {
    let path = Path::new("M:\\mod\\common\\national_focus\\focus.txt");
    let mut refs = BTreeMap::new();
    collect_country_tag_refs(path, "tag = SOV\nset_cosmetic_tag = SOC\n", &mut refs);

    assert!(refs.contains_key("SOV"));
    assert!(!refs.contains_key("SOC"));
}

#[test]
fn project_check_deduplicates_identical_diagnostics() {
    let mut reporter = Reporter::default();
    reporter.error("same error".to_string());
    reporter.error("same error".to_string());
    reporter.warn("same warning".to_string());
    reporter.warn("same warning".to_string());

    reporter.deduplicate();

    assert_eq!(reporter.errors, ["same error"]);
    assert_eq!(reporter.warnings, ["same warning"]);
}

#[test]
fn project_check_accepts_exact_raw_gfx_definitions_when_structured_parsing_has_a_gap() {
    let path = PathBuf::from("M:\\mod\\events\\pictures.txt");
    let mut gfx_refs = BTreeMap::new();
    gfx_refs.insert("GFX_raw_focus".to_string(), BTreeSet::from([path.clone()]));
    let mut idea_refs = BTreeMap::new();
    idea_refs.insert("legacy_idea".to_string(), BTreeSet::from([path.clone()]));
    let mut event_refs = BTreeMap::new();
    event_refs.insert("GFX_legacy_event".to_string(), BTreeSet::from([path]));
    let raw_names = BTreeSet::from([
        "GFX_raw_focus".to_string(),
        "GFX_idea_legacy_idea".to_string(),
        "GFX_legacy_event".to_string(),
    ]);

    let project_report = report_picture_refs(
        &gfx_refs,
        &idea_refs,
        &event_refs,
        &BTreeSet::new(),
        &raw_names,
        None,
        ValidationOptions {
            strict_code_index: true,
        },
        ValidationPurpose::ProjectCheck,
    );
    let authoring_report = report_picture_refs(
        &gfx_refs,
        &idea_refs,
        &event_refs,
        &BTreeSet::new(),
        &raw_names,
        None,
        ValidationOptions {
            strict_code_index: true,
        },
        ValidationPurpose::Authoring,
    );

    assert!(project_report.errors.is_empty());
    assert_eq!(authoring_report.errors.len(), 2);
    assert!(!authoring_report
        .errors
        .iter()
        .any(|error| error.contains("idea picture legacy_idea")));
}

#[test]
fn overlord_is_a_trigger_scope_not_an_unknown_trigger() {
    let mut index = GameIndex::default();
    index.triggers.insert("exists".to_string());
    let mut reporter = Reporter::default();

    check_unknown_trigger_keys(
        Path::new("M:\\mod\\common\\scripted_localisation\\scope.txt"),
        "trigger",
        "overlord = { exists = yes }",
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );

    assert!(reporter.errors.is_empty(), "{:?}", reporter.errors);
}

#[test]
fn validator_errors_for_position_fallback_focus_id() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus.txt");
    let text = r#"
focus = {
    id = SOV_focus_3_0
    icon = GFX_goal_unknown
    x = 0
    y = 0
    cost = 10
    ai_will_do = { factor = 100 }
    available = { }
    bypass = { }
    cancel_if_invalid = yes
    continue_if_invalid = no
    available_if_capitulated = no
    completion_reward = { }
}
"#;
    let mut reporter = Reporter::default();

    check_national_focus_fields(path, &strip_comments(text), &mut reporter);

    assert!(reporter
        .errors
        .iter()
        .any(|msg| { msg.contains("focus SOV_focus_3_0 uses a generated position fallback id") }));
}

#[test]
fn validator_rejects_parent_relative_focus_coordinates() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_anchor.txt");
    let text = r#"
focus_tree = {
    id = krc_tree
    country = { factor = 0 modifier = { add = 10 tag = KOR } }
    focus = {
        id = krc_uprising
        icon = GFX_goal_unknown
        x = 0
        y = 0
        cost = 10
        ai_will_do = { factor = 100 }
        available = { }
        bypass = { }
        cancel_if_invalid = yes
        continue_if_invalid = no
        available_if_capitulated = no
        completion_reward = { }
    }
    focus = {
        id = krc_unite_people
        icon = GFX_goal_unknown
        x = -2
        y = 1
        prerequisite = { focus = krc_uprising }
        relative_position_id = krc_uprising
        cost = 10
        ai_will_do = { factor = 100 }
        available = { }
        bypass = { }
        cancel_if_invalid = yes
        continue_if_invalid = no
        available_if_capitulated = no
        completion_reward = { }
    }
    focus = {
        id = krc_consolidate_power
        icon = GFX_goal_unknown
        x = -4
        y = 2
        prerequisite = { focus = krc_unite_people }
        relative_position_id = krc_unite_people
        cost = 10
        ai_will_do = { factor = 100 }
        available = { }
        bypass = { }
        cancel_if_invalid = yes
        continue_if_invalid = no
        available_if_capitulated = no
        completion_reward = { }
    }
}
"#;
    let mut reporter = Reporter::default();

    check_national_focus_fields(path, &strip_comments(text), &mut reporter);

    assert!(reporter.errors.iter().any(|error| {
        error.contains("focus krc_consolidate_power uses relative_position_id = krc_unite_people")
            && error.contains("opening focus krc_uprising")
    }));
}

#[test]
fn validator_errors_for_unknown_indexed_focus_and_symbols() {
    let root = unique_temp_dir("validate-indexed-focus-refs");
    let focus_dir = root.join("common").join("national_focus");
    fs::create_dir_all(&focus_dir).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Test\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    fs::write(
        focus_dir.join("bad_focus.txt"),
        "focus_tree = {\n\tid = bad_tree\n\tcountry = { factor = 0 modifier = { add = 10 tag = SOV } }\n\tfocus = {\n\t\tid = SOV_real_focus\n\t\ticon = GFX_missing_icon\n\t\tx = 0\n\t\ty = 0\n\t\tprerequisite = { focus = SOV_missing_parent }\n\t\trelative_position_id = SOV_missing_relative\n\t\tcost = 10\n\t\tai_will_do = { factor = 100 }\n\t\tavailable = { ideology = mystery_ideology has_government = known_subideology }\n\t\tbypass = { has_idea = mystery_idea }\n\t\tcancel_if_invalid = yes\n\t\tcontinue_if_invalid = no\n\t\tavailable_if_capitulated = no\n\t\tcompletion_reward = { set_technology = { mystery_tech = 1 } }\n\t}\n}\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.focus_ids.insert("SOV_dependency_focus".to_string());
    index.ideologies.insert("democratic".to_string());
    index.ideology_types.insert("known_subideology".to_string());
    index.technologies.insert("infantry_weapons".to_string());

    let reporter = validate_mod(&root, Some(&index)).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg.contains("GFX key GFX_missing_icon is referenced but not defined")));
    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg.contains("focus id SOV_missing_parent is referenced but not present")));
    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg.contains("focus id SOV_missing_relative is referenced but not present")));
    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg
            .contains("ideology mystery_ideology is referenced but not present in game index")));
    assert!(!reporter
        .errors
        .iter()
        .any(|msg| msg.contains("known_subideology")));
    assert!(reporter
        .errors
        .iter()
        .any(|msg| msg
            .contains("technology mystery_tech is referenced but not present in game index")));
}

#[test]
fn validator_accepts_indexed_ideologies_and_observed_advisor_slots_as_trait_tags() {
    let root = unique_temp_dir("validate-advisor-trait-tags");
    let characters_dir = root.join("common").join("characters");
    fs::create_dir_all(&characters_dir).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Test\"\nsupported_version=\"1.18.*\"\n",
    )
    .unwrap();
    fs::write(
        characters_dir.join("TST.txt"),
        "characters = { TST_advisor = { advisor = { slot = theorist traits = { paternalism theorist known_trait mystery_trait } } } }\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.ideologies.insert("paternalism".to_string());
    index.traits.insert("known_trait".to_string());

    let reporter = validate_mod(&root, Some(&index)).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(!reporter
        .errors
        .iter()
        .any(|message| message.contains("trait paternalism")));
    assert!(!reporter
        .errors
        .iter()
        .any(|message| message.contains("trait theorist")));
    assert!(!reporter
        .errors
        .iter()
        .any(|message| message.contains("trait known_trait")));
    assert!(reporter
        .errors
        .iter()
        .any(|message| message.contains("trait mystery_trait")));
}

#[test]
fn validator_warns_for_duplicate_yaml_and_jsonl_keys() {
    let path = Path::new("M:\\mod\\feature.yml");
    let mut reporter = Reporter::default();

    check_yaml_duplicate_keys(
        path,
        "feature:\n  id: one\n  title: A\n  id: two\nother:\n  id: ok\n",
        &mut reporter,
    );

    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("duplicate YAML key `feature.id`")));

    let mut list_reporter = Reporter::default();
    check_yaml_duplicate_keys(
        path,
        "countries:\n  - id: rus\n    name: Russia\n  - id: ger\n    name: Germany\n",
        &mut list_reporter,
    );

    assert!(list_reporter.warnings.is_empty());

    let mut block_reporter = Reporter::default();
    check_yaml_duplicate_keys(
        path,
        "name: Outer\nsummary: |-\n  name: Inner prose\n  countries: RUS\ncountries:\n  - id: rus\n    name: Russia\n",
        &mut block_reporter,
    );

    assert!(block_reporter.warnings.is_empty());

    let jsonl_path = Path::new("M:\\mod\\feature.jsonl");
    let mut jsonl_reporter = Reporter::default();
    check_jsonl_duplicate_keys(
        jsonl_path,
        "{\"id\":\"one\",\"title\":\"A\",\"id\":\"two\",\"nested\":{\"id\":\"ok\"}}\n",
        &mut jsonl_reporter,
    );

    assert!(jsonl_reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("duplicate JSONL key `id`")));
}

#[test]
fn validator_warns_for_mod_name_localisation_keys() {
    let root = unique_temp_dir("mod-name-loc-warning");
    let loc_dir = root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&loc_dir).unwrap();
    let path = loc_dir.join("bad_l_simp_chinese.yml");
    fs::write(
        &path,
        "\u{feff}l_simp_chinese:\n  chinaprc_1979_mod_name:0 \"共和国一九七九：委员会民主\"\n",
    )
    .unwrap();
    let mut reporter = Reporter::default();

    check_localisation(&path, &mut reporter);
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter.warnings.iter().any(|warning| {
        warning.contains("_mod_name")
            && warning.contains("descriptor.mod")
            && warning.contains("launcher .mod")
    }));
}

#[test]
fn validator_errors_for_localisation_without_utf8_bom() {
    let root = unique_temp_dir("loc-missing-bom-error");
    let loc_dir = root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&loc_dir).unwrap();
    let path = loc_dir.join("bad_l_simp_chinese.yml");
    fs::write(&path, "l_simp_chinese:\n  TST:0 \"测试\"\n").unwrap();
    let mut reporter = Reporter::default();

    check_localisation(&path, &mut reporter);
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter.errors.iter().any(|error| {
        error.contains("localisation file has no UTF-8 BOM")
            && error.contains("HOI4 may fail to load it")
    }));
    assert!(reporter.warnings.is_empty());
}

#[test]
fn validator_errors_for_bad_localisation_tokens() {
    let root = unique_temp_dir("loc-bad-token-error");
    let loc_dir = root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&loc_dir).unwrap();
    let path = loc_dir.join("bad_l_simp_chinese.yml");
    fs::write(
        &path,
        "\u{feff}l_simp_chinese:\n TST_bad:0 \"§Y没有闭合的颜色\"\n TST_orphan:0 \"孤立重置§!\"\n",
    )
    .unwrap();
    let mut reporter = Reporter::default();

    check_localisation(&path, &mut reporter);
    fs::remove_dir_all(&root).unwrap();

    let errors = reporter.errors.join("\n");
    assert!(errors.contains("localisation key `TST_bad` has invalid HOI4 token"));
    assert!(errors.contains("colour code is missing `§!`"));
    assert!(errors.contains("localisation key `TST_orphan` has invalid HOI4 token"));
    assert!(errors.contains("has no preceding colour code"));
}

#[test]
fn strict_validator_errors_for_unindexed_localisation_icons_and_country_scopes() {
    let root = unique_temp_dir("loc-indexed-token-error");
    let loc_dir = root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&loc_dir).unwrap();
    let path = loc_dir.join("bad_l_simp_chinese.yml");
    let text = "\u{feff}l_simp_chinese:\n TST_good:0 \"£pol_power[CHI.GetLeader]\"\n TST_bad_icon:0 \"£missing_icon\"\n TST_bad_tag:0 \"[BAD.GetName]\"\n TST_bad_scope:0 \"[中华人民共和国.GetLeader]\"\n";
    fs::write(&path, text).unwrap();
    let mut index = GameIndex::default();
    index.sprites.insert("GFX_pol_power".to_string());
    index.country_tags.insert("CHI".to_string());
    let mut reporter = Reporter::default();

    check_indexed_localisation_tokens(
        &path,
        text,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
        &mut reporter,
    );
    fs::remove_dir_all(&root).unwrap();

    let errors = reporter.errors.join("\n");
    assert!(!errors.contains("TST_good"));
    assert!(errors.contains("localisation key `TST_bad_icon` uses unindexed icon `£missing_icon`"));
    assert!(errors.contains("localisation key `TST_bad_tag` uses unindexed country scope `BAD`"));
    assert!(errors
        .contains("localisation key `TST_bad_scope` uses non-ASCII scripted localisation scope"));
}

#[test]
fn workflow_validation_json_marks_warnings_as_not_ok() {
    let mut reporter = Reporter::default();
    reporter.warn("localisation key is referenced but not defined".to_string());

    let json = workflow_validation_json(Some(&reporter));

    assert!(json.contains("\"ran\": true"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"status\": \"warnings\""));
    assert!(json.contains("referenced but not defined"));
}

#[test]
fn focus_copy_prompt_scans_focus_localisation() {
    let root = unique_temp_dir("focus-copy-prompt");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("localisation")).unwrap();
    fs::write(
        root.join("common").join("national_focus").join("sample.txt"),
        "focus_tree = { id = sample_tree\nfocus = { id = TAG_new_order }\nfocus = { id = TAG_army_reform }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n TAG_new_order:0 \"确立新秩序\"\n TAG_new_order_desc:0 \"旧制度留下的裂痕已经无法继续掩盖。我们必须重新组织国家、群众与军队，让新的路线成为共和国前进的基础。\"\n TAG_army_reform:0 \"整顿军队\"\n",
    )
    .unwrap();

    let entries = scan_focus_copy_entries(&root).unwrap();
    let options = FocusCopyPromptOptions {
        title_examples: 1,
        sample_keys: 1,
        style: FocusCopyPromptStyle::Full,
    };
    let prompt = render_focus_copy_prompt(std::slice::from_ref(&root), &entries, &options);
    let compact_options = FocusCopyPromptOptions {
        title_examples: 1,
        sample_keys: 0,
        style: FocusCopyPromptStyle::Compact,
    };
    let compact_prompt =
        render_focus_copy_prompt(std::slice::from_ref(&root), &entries, &compact_options);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|entry| entry.id == "TAG_new_order"
        && entry.title.as_deref() == Some("确立新秩序")
        && entry.desc.is_some()));
    assert!(prompt.contains("Matched focus localisation entries: 2"));
    assert!(prompt.contains("TAG_new_order"));
    assert!(prompt.contains("历史矛盾/现实困境"));
    assert!(prompt.contains("长期修正"));
    assert!(prompt.contains("add_ideas"));
    assert!(prompt.contains("可校验 demo"));
    assert!(prompt.contains("保守脚本骨架"));
    assert!(prompt.contains("内部第一视角"));
    assert!(prompt.contains("第三方视角"));
    assert!(prompt.contains("## Learned Style Guide"));
    assert!(compact_prompt.contains("Matched focus localisation entries: 2"));
    assert!(!compact_prompt.contains("## Learned Style Guide"));
    assert!(!compact_prompt.contains("## Sample Focus Keys"));
}

#[test]
fn idea_copy_prompt_scans_national_spirits_separately() {
    let root = unique_temp_dir("idea-copy-prompt");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common").join("ideas").join("sample_ideas.txt"),
        "ideas = { country = { tst_recovery = { picture = GFX_idea_recovery modifier = { stability_factor = 0.05 } } } hidden_ideas = { tst_hidden_wound = { picture = GFX_idea_wound modifier = { war_support_factor = -0.05 } } } political_advisor = { tst_advisor = { cost = 100 } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n tst_recovery:0 \"复苏的铁路经济\"\n tst_recovery_desc:0 \"铁路重新把边疆的粮食、煤炭与劳动力连接起来，国家机器也因此恢复了最基本的呼吸。\"\n tst_hidden_wound:0 \"军阀割据的余痛\"\n tst_hidden_wound_desc:0 \"旧军阀留下的地方网络仍在阴影中活动，任何中央命令都必须先穿过层层旧关系。\"\n tst_advisor:0 \"某位顾问\"\n tst_advisor_desc:0 \"这不是民族精神。\"\n",
    )
    .unwrap();

    let entries = scan_idea_copy_entries(&root, false).unwrap();
    let all_entries = scan_idea_copy_entries(&root, true).unwrap();
    let options = FocusCopyPromptOptions {
        title_examples: 8,
        sample_keys: 8,
        style: FocusCopyPromptStyle::Full,
    };
    let prompt = render_idea_copy_prompt(std::slice::from_ref(&root), &entries, &options, false);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(entries.len(), 2);
    assert_eq!(all_entries.len(), 3);
    assert!(entries.iter().any(|entry| entry.id == "tst_recovery"));
    assert!(entries.iter().any(|entry| entry.id == "tst_hidden_wound"));
    assert!(!entries.iter().any(|entry| entry.id == "tst_advisor"));
    assert!(prompt.contains("HOI4 Chinese National Spirit Copywriting Prompt"));
    assert!(prompt.contains("民族精神是“国家长期状态"));
    assert!(prompt.contains("不要把民族精神写成"));
    assert!(prompt.contains("add_ideas"));
    assert!(prompt.contains("remove_ideas"));
    assert!(prompt.contains("tst_recovery"));
    assert!(prompt.contains("复苏的铁路经济"));
    assert!(!prompt.contains("某位顾问"));
}

#[test]
fn event_copy_prompt_scans_event_localisation_and_options() {
    let root = unique_temp_dir("event-copy-prompt");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("events").join("sample_events.txt"),
        "add_namespace = cpc_test\ncountry_event = {\n id = cpc_test.1\n title = cpc_test.1.t\n desc = cpc_test.1.d\n picture = GFX_report_event_CHI_vote\n is_triggered_only = yes\n option = { name = cpc_test.1.a }\n option = { name = cpc_test.1.b }\n}\nnews_event = {\n id = cpc_test.2\n title = cpc_test.2.t\n desc = cpc_test.2.d\n picture = GFX_report_event_CHI_victory\n is_triggered_only = yes\n option = { name = cpc_test.2.a }\n}\ncountry_event = {\n id = cpc_test.3\n title = cpc_test.3.t\n desc = cpc_test.3.d\n picture = GFX_report_event_CHI_vote\n is_triggered_only = yes\n option = { name = cpc_test.3.a }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n cpc_test.1.t:0 \"整风会议召开\"\n cpc_test.1.d:0 \"各地支部代表在街头会场汇集一堂，讨论如何把基层纪律、宣传工作和群众动员重新拧成一股绳。\"\n cpc_test.1.a:0 \"继续整顿\"\n cpc_test.1.b:0 \"暂缓决定\"\n cpc_test.2.t:0 \"新中国成立\"\n cpc_test.2.d:0 \"广场上的人群在广播声中抬起头来，新的共和国向世界宣告自己已经站稳脚跟。\"\n cpc_test.2.a:0 \"历史翻开新页\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("Sample Country l_english.yml"),
        "l_english:\n cpc_test.3.t:0 \"A Telegram from Paris\"\n cpc_test.3.d:0 \"A coded message has reached the committee, forcing the delegates to choose whether caution or resolve will define the coming days.\"\n cpc_test.3.a:0 \"Read it aloud\"\n",
    )
    .unwrap();

    let entries = scan_event_copy_entries(&root).unwrap();
    let english_entries = scan_event_copy_entries_with_language(&root, "english").unwrap();
    let options = FocusCopyPromptOptions {
        title_examples: 4,
        sample_keys: 4,
        style: FocusCopyPromptStyle::Full,
    };
    let prompt = render_event_copy_prompt(
        std::slice::from_ref(&root),
        &entries,
        &options,
        "simp_chinese",
        "political_drama",
    );
    let compact_options = FocusCopyPromptOptions {
        title_examples: 4,
        sample_keys: 0,
        style: FocusCopyPromptStyle::Compact,
    };
    let compact_prompt = render_event_copy_prompt(
        std::slice::from_ref(&root),
        &entries,
        &compact_options,
        "simp_chinese",
        "auto",
    );
    let style_profile = render_event_style_profile(
        std::slice::from_ref(&root),
        &entries,
        "simp_chinese",
        "political_drama",
        "markdown",
    );
    let style_profile_json = render_event_style_profile(
        std::slice::from_ref(&root),
        &entries,
        "simp_chinese",
        "political_drama",
        "json",
    );
    let style_output = root.join("event_style_profile.json");
    cmd_event_style_profile(&[
        root.to_string_lossy().to_string(),
        "--language".to_string(),
        "simp_chinese".to_string(),
        "--template".to_string(),
        "political_drama".to_string(),
        "--format".to_string(),
        "json".to_string(),
        "--output".to_string(),
        style_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let style_cmd_json = read_utf8_lossy(&style_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(entries.len(), 2);
    assert_eq!(english_entries.len(), 1);
    assert_eq!(
        english_entries[0].title.as_deref(),
        Some("A Telegram from Paris")
    );
    assert!(entries.iter().any(|entry| entry.id == "cpc_test.1"
        && entry.event_type == "country_event"
        && entry.title.as_deref() == Some("整风会议召开")
        && entry.picture.as_deref() == Some("GFX_report_event_CHI_vote")
        && entry.option_names.len() == 2));
    assert!(prompt.contains("HOI4 Chinese Event Copywriting Prompt"));
    assert!(prompt.contains("## Style Sample Mods"));
    assert!(prompt.contains("Matched event localisation entries: 2"));
    assert!(prompt.contains("Localisation language filter: `simp_chinese`"));
    assert!(prompt.contains("Built-in template: `political_drama`"));
    assert!(prompt.contains("## Learned Event Style Profile"));
    assert!(
        prompt.contains("desc_length_profile: short_0_120=2 standard_121_260=0 long_261_plus=0")
    );
    assert!(prompt.contains("title_shape: matched=2"));
    assert!(prompt.contains("option_shape: matched=3"));
    assert!(prompt.contains("avg_options_per_event=1.5"));
    assert!(prompt.contains("voice_markers: quoted_descs=0"));
    assert!(prompt.contains("scene_cues:"));
    assert!(prompt.contains("`meeting`=1"));
    assert!(prompt.contains("`street`="));
    assert!(prompt.contains("Built-in Event Templates"));
    assert!(prompt.contains("样例只用于风格学习"));
    assert!(prompt.contains("风格画像里的长度、按钮数、场景来源和语气标记是约束信号"));
    assert!(prompt.contains("用户指定 mod"));
    assert!(prompt.contains("historical_report"));
    assert!(prompt.contains("political_drama"));
    assert!(prompt.contains("weird_route"));
    assert!(prompt.contains("`country_event`=1"));
    assert!(prompt.contains("`news_event`=1"));
    assert!(prompt.contains("整风会议召开"));
    assert!(prompt.contains("继续整顿"));
    assert!(prompt.contains("事件不是国策说明"));
    assert!(prompt.contains("check-code-symbol --kind event_picture"));
    assert!(prompt.contains("apply-event-cards --final-check"));
    assert!(prompt.contains("## Learned Event Style Guide"));
    assert!(!prompt.contains("KX/KR/KXC"));
    assert!(!prompt.contains("kr_historical"));
    assert!(!prompt.contains("kxc_political_drama"));
    assert!(!prompt.contains("kx_weird_route"));
    assert!(compact_prompt.contains("Matched event localisation entries: 2"));
    assert!(compact_prompt.contains("Built-in template: `auto`"));
    assert!(!compact_prompt.contains("## Learned Event Style Guide"));
    assert!(!compact_prompt.contains("## Sample Event Keys"));
    assert!(style_profile.contains("schema: `hoi4skill.event_style_profile.v1`"));
    assert!(style_profile.contains("selected_template: `political_drama`"));
    assert!(style_profile.contains("description_lengths: short_0_120=`2`"));
    assert!(style_profile.contains("Use built-in templates as the event skeleton"));
    assert!(style_profile.contains("Do not copy event descriptions"));
    assert!(!style_profile.contains("各地支部代表在街头会场"));
    assert!(!style_profile.contains("广场上的人群在广播声中"));
    assert!(style_profile_json.contains("\"schema\": \"hoi4skill.event_style_profile.v1\""));
    assert!(style_profile_json.contains("\"selected_template\": \"political_drama\""));
    assert!(style_profile_json.contains("\"anti_copy_rule\""));
    assert!(!style_profile_json.contains("各地支部代表在街头会场"));
    assert!(style_cmd_json.contains("\"schema\": \"hoi4skill.event_style_profile.v1\""));
    assert!(style_cmd_json.contains("\"built_in_templates\""));
}

#[test]
fn work_package_style_context_combines_focus_idea_and_event_profiles() {
    let root = unique_temp_dir("work-package-style-context");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("sample_focus.txt"),
        "focus_tree = { id = sample_tree focus = { id = TST_party_congress } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideas").join("sample_ideas.txt"),
        "ideas = { country = { TST_party_unity_idea = { picture = generic_political_reform modifier = { stability_factor = 0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("sample_events.txt"),
        "add_namespace = tst\ncountry_event = { id = tst.1 title = tst.1.t desc = tst.1.d is_triggered_only = yes option = { name = tst.1.a } }\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_party_congress:0 \"召开党代会\"\n TST_party_congress_desc:0 \"漫长的派系争论终于被推到会场中央，代表们必须在纪律、路线和群众组织之间重新确立国家的方向。\"\n TST_party_unity_idea:0 \"党的团结\"\n TST_party_unity_idea_desc:0 \"干部系统暂时停止内斗，中央命令得以重新抵达基层组织。\"\n tst.1.t:0 \"代表抵达会场\"\n tst.1.d:0 \"清晨的会场外已经聚满代表，电报、报告与口号交织在一起，所有人都明白这场会议将改变国家的方向。\"\n tst.1.a:0 \"会议开始\"\n",
    )
    .unwrap();
    let output = root.join("style_context.md");

    cmd_work_package_style_context(&[
        "--style-mod".to_string(),
        root.to_string_lossy().to_string(),
        "--language".to_string(),
        "simp_chinese".to_string(),
        "--template".to_string(),
        "political_drama".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let context = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("hoi4skill.work_package_style_context.v1"));
    assert!(context.contains("selected_event_template: `political_drama`"));
    assert!(context.contains("matched_focuses: `1`"));
    assert!(context.contains("matched_ideas: `1`"));
    assert!(context.contains("matched_events: `1`"));
    assert!(context.contains("country_event"));
    assert!(context.contains("If an icon, tag, cosmetic tag"));
    assert!(!context.contains("漫长的派系争论终于被推到会场中央"));
    assert!(!context.contains("清晨的会场外已经聚满代表"));
}

#[test]
fn translate_localisation_prompt_reads_source_and_skips_existing_target_keys() {
    let root = unique_temp_dir("translate-localisation-prompt");
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("sample_l_english.yml"),
        "l_english:\n TST_name:0 \"New Order\"\n TST_desc:0 \"We must protect $STATE|Y$ and [ROOT.GetName].\"\n TST_existing:0 \"Already done\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_existing:0 \"已经完成\"\n",
    )
    .unwrap();

    let map = parse_args(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "english".to_string(),
        "--to".to_string(),
        "simp_chinese".to_string(),
    ]);
    let from = normalise_localisation_language(value(&map, "from").unwrap()).unwrap();
    let to = normalise_localisation_language(value(&map, "to").unwrap()).unwrap();
    let source_roots = source_localisation_roots(&map, Some(&root), &from).unwrap();
    let existing = target_existing_keys(Some(&root), &to).unwrap();
    let files =
        collect_localisation_source_files(Some(&root), &source_roots, &[], &existing, 100).unwrap();
    let prompt = render_localisation_translation_prompt_with_glossary(
        &from,
        &to,
        &files,
        &LocalisationGlossary::default(),
        None,
    );
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(all_translation_entries(&files).len(), 2);
    assert!(prompt.contains("l_simp_chinese:"));
    assert!(prompt.contains("TST_name:0 \"New Order\""));
    assert!(prompt.contains("$STATE|Y$"));
    assert!(prompt.contains("[ROOT.GetName]"));
    assert!(prompt.contains("Do not translate tokens"));
    assert!(!prompt.contains("TST_existing:0"));
}

#[test]
fn localisation_glossary_persists_first_decision_and_injects_relevant_terms() {
    let root = unique_temp_dir("localisation-glossary-prompt");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("events_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.t:0 \"人民委员会召开会议\"\n",
    )
    .unwrap();

    cmd_localisation_glossary(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--set".to_string(),
        "人民委员会=People's Commissariat".to_string(),
        "--set".to_string(),
        "中央委员会=Central Committee".to_string(),
    ])
    .unwrap();
    let glossary_path = root.join(DEFAULT_LOCALISATION_GLOSSARY);
    let glossary = load_localisation_glossary(Some(&glossary_path)).unwrap();
    let prompt_path = root.join("translation_prompt.md");
    cmd_translate_localisation(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--format".to_string(),
        "prompt".to_string(),
        "--output".to_string(),
        prompt_path.display().to_string(),
    ])
    .unwrap();
    let prompt = read_utf8_lossy(&prompt_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(glossary.entries.len(), 2);
    assert!(prompt.contains("## Global Terminology"));
    assert!(prompt.contains("人民委员会"));
    assert!(prompt.contains("People's Commissariat"));
    assert!(!prompt.contains("Central Committee"));
    assert!(prompt.contains("do not introduce literary synonyms"));
}

#[test]
fn translate_localisation_apply_blocks_glossary_mismatch_before_any_write() {
    let root = unique_temp_dir("localisation-glossary-apply-block");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("events_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.t:0 \"人民委员会召开会议\"\n evt.1.a:0 \"继续\"\n",
    )
    .unwrap();
    cmd_localisation_glossary(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--set".to_string(),
        "人民委员会=People's Commissariat".to_string(),
    ])
    .unwrap();
    let translated = root.join("translated_l_english.yml");
    fs::write(
        &translated,
        "l_english:\n evt.1.t:0 \"The People's Committee convenes\"\n evt.1.a:0 \"Continue\"\n",
    )
    .unwrap();

    let error = cmd_translate_localisation(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--translated-input".to_string(),
        translated.display().to_string(),
        "--apply".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let target_dir = root.join("localisation").join("english");
    let target_exists = target_dir.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(error.contains("localisation glossary mismatch blocked translation apply"));
    assert!(error.contains("evt.1.t"));
    assert!(error.contains("People's Commissariat"));
    assert!(!target_exists);
}

#[test]
fn localisation_glossary_check_audits_existing_target_files() {
    let root = unique_temp_dir("localisation-glossary-existing-check");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("events_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.t:0 \"人民委员会召开会议\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("events_l_english.yml"),
        "l_english:\n evt.1.t:0 \"The People's Committee convenes\"\n",
    )
    .unwrap();
    cmd_localisation_glossary(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--set".to_string(),
        "人民委员会=People's Commissariat".to_string(),
    ])
    .unwrap();
    let report_path = root.join("glossary_check.json");

    let error = cmd_localisation_glossary(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "simp_chinese".to_string(),
        "--to".to_string(),
        "english".to_string(),
        "--check".to_string(),
        "--output".to_string(),
        report_path.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&report_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(error.contains("localisation glossary check failed"));
    assert!(report.contains("\"violation_count\": 1"));
    assert!(report.contains("\"source_term\": \"人民委员会\""));
    assert!(report.contains("\"required_target\": \"People's Commissariat\""));
}

#[test]
fn localisation_glossary_prefers_longest_nested_term_without_hiding_independent_matches() {
    let glossary = LocalisationGlossary {
        schema: LOCALISATION_GLOSSARY_SCHEMA.to_string(),
        entries: vec![
            LocalisationGlossaryEntry {
                from: "simp_chinese".to_string(),
                to: "english".to_string(),
                source: "委员会".to_string(),
                target: "Committee".to_string(),
                note: String::new(),
            },
            LocalisationGlossaryEntry {
                from: "simp_chinese".to_string(),
                to: "english".to_string(),
                source: "人民委员会".to_string(),
                target: "People's Commissariat".to_string(),
                note: String::new(),
            },
        ],
    };
    let nested_only = LocalisationTranslationEntry {
        key: "evt.1.t".to_string(),
        value: "人民委员会召开会议".to_string(),
        source_file: "events.yml".to_string(),
    };
    let nested_terms = applicable_localisation_glossary_entries(
        &glossary,
        "simp_chinese",
        "english",
        std::slice::from_ref(&nested_only),
    );
    let nested_violations = check_localisation_glossary_value(
        &nested_only,
        "The People's Commissariat convenes",
        &nested_terms,
    );

    let independent = LocalisationTranslationEntry {
        key: "evt.2.t".to_string(),
        value: "委员会与人民委员会举行联席会议".to_string(),
        source_file: "events.yml".to_string(),
    };
    let independent_terms = applicable_localisation_glossary_entries(
        &glossary,
        "simp_chinese",
        "english",
        std::slice::from_ref(&independent),
    );
    let independent_violations = check_localisation_glossary_value(
        &independent,
        "The People's Commissariat convenes",
        &independent_terms,
    );

    assert_eq!(nested_terms.len(), 1);
    assert_eq!(nested_terms[0].source, "人民委员会");
    assert!(nested_violations.is_empty());
    assert_eq!(independent_terms.len(), 2);
    assert_eq!(independent_violations.len(), 1);
    assert_eq!(independent_violations[0].source_term, "委员会");
}

#[test]
fn localisation_tokens_classify_hoi4_control_fragments() {
    let (tokens, issues) = extract_localisation_tokens(
        "§Y$STATE|Y$§! belongs to [ROOT.GetName] [?ROOT.power|Y0%] £pol_power \\n ^",
    );

    assert!(issues.is_empty());
    assert!(tokens
        .iter()
        .any(|token| token.kind == "color" && token.text == "§Y"));
    assert!(tokens
        .iter()
        .any(|token| token.kind == "color_reset" && token.text == "§!"));
    assert!(tokens
        .iter()
        .any(|token| token.kind == "variable" && token.text == "$STATE|Y$"));
    assert!(tokens
        .iter()
        .any(|token| token.kind == "scripted_loc" && token.text == "[ROOT.GetName]"));
    assert!(tokens
        .iter()
        .any(|token| token.kind == "numeric_variable" && token.text == "[?ROOT.power|Y0%]"));
    assert!(tokens
        .iter()
        .any(|token| token.kind == "icon" && token.text == "£pol_power"));
    assert!(tokens.iter().any(|token| token.kind == "newline"));
    assert!(tokens.iter().any(|token| token.kind == "control"));

    let (_, colour_switch_issues) = extract_localisation_tokens("§Y黄色转§G绿色§!");
    assert!(colour_switch_issues.is_empty());
}

#[test]
fn localisation_tokens_flag_uncompiled_author_placeholders() {
    let (tokens, issues) = extract_localisation_tokens("【中华民国领导人】已经发表声明。");

    assert!(tokens.iter().any(|token| {
        token.kind == "author_placeholder" && token.text == "【中华民国领导人】"
    }));
    assert!(issues
        .iter()
        .any(|issue| issue.kind == "unresolved_author_placeholder"));
}

#[test]
fn localisation_token_report_lists_tokens_and_issues() {
    let root = unique_temp_dir("localisation-token-report");
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("sample_l_english.yml"),
        "l_english:\n TST_good:0 \"§Y$STATE|Y$§! [ROOT.GetName] £pol_power\"\n TST_bad:0 \"§YUnclosed colour\"\n",
    )
    .unwrap();
    let output = root.join("tokens.json");

    cmd_localisation_token_report(&[
        "--input".to_string(),
        root.join("localisation").display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.localisation_tokens.v1\""));
    assert!(json.contains("\"kind\": \"variable\""));
    assert!(json.contains("\"text\": \"$STATE|Y$\""));
    assert!(json.contains("\"kind\": \"scripted_loc\""));
    assert!(json.contains("\"kind\": \"icon\""));
    assert!(json.contains("\"kind\": \"unclosed_color\""));
    assert!(json.contains("\"issues_total\": 1"));
}

#[test]
fn localisation_token_check_compares_source_and_translation_by_key() {
    let root = unique_temp_dir("localisation-token-check");
    fs::create_dir_all(root.join("source")).unwrap();
    fs::create_dir_all(root.join("translated")).unwrap();
    fs::write(
        root.join("source").join("sample_l_english.yml"),
        "l_english:\n TST_good:0 \"§Y$STATE|Y$§! [ROOT.GetName]\"\n TST_missing:0 \"£pol_power\"\n TST_bad:0 \"§GPower§!\"\n",
    )
    .unwrap();
    fs::write(
        root.join("translated").join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_good:0 \"§Y$STATE|Y$§! [ROOT.GetName]\"\n TST_bad:0 \"力量\"\n TST_extra:0 \"额外\"\n",
    )
    .unwrap();
    let output = root.join("check.json");

    cmd_localisation_token_check(&[
        "--source".to_string(),
        root.join("source").display().to_string(),
        "--translated".to_string(),
        root.join("translated").display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.localisation_token_check.v1\""));
    assert!(json.contains("\"status\": \"blocked\""));
    assert!(json.contains("\"mismatch_count\": 1"));
    assert!(json.contains("\"missing_translation_count\": 1"));
    assert!(json.contains("\"extra_translation_count\": 1"));
    assert!(json.contains("\"key\": \"TST_bad\""));
    assert!(json.contains("\"text\": \"§G\""));

    let strict_output = root.join("strict_check.json");
    let strict = cmd_localisation_token_check(&[
        "--source".to_string(),
        root.join("source").display().to_string(),
        "--translated".to_string(),
        root.join("translated").display().to_string(),
        "--output".to_string(),
        strict_output.display().to_string(),
        "--strict".to_string(),
    ]);
    fs::remove_dir_all(&root).unwrap();

    assert!(strict.is_err());
    assert!(strict
        .unwrap_err()
        .to_string()
        .contains("localisation token check failed"));
}

#[test]
fn translate_localisation_apply_blocks_missing_control_tokens() {
    let root = unique_temp_dir("translate-localisation-token-block");
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("events_l_english.yml"),
        "l_english:\n evt.1.d:0 \"§Y$STATE|Y$§! is held by [ROOT.GetName] £pol_power\"\n",
    )
    .unwrap();
    fs::write(
        root.join("translated_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.d:0 \"§Y该地区§! 属于我们\"\n",
    )
    .unwrap();

    let err = cmd_translate_localisation(&[
        "--mod-root".to_string(),
        root.display().to_string(),
        "--from".to_string(),
        "english".to_string(),
        "--to".to_string(),
        "simp_chinese".to_string(),
        "--translated-input".to_string(),
        root.join("translated_l_simp_chinese.yml")
            .display()
            .to_string(),
        "--apply".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("localisation token mismatch blocked translation apply"));
    assert!(err.contains("$STATE|Y$"));
    assert!(err.contains("[ROOT.GetName]"));
    assert!(err.contains("£pol_power"));
}

#[test]
fn translate_localisation_yml_writes_target_named_files() {
    let root = unique_temp_dir("translate-localisation-yml");
    let output_dir = root.join("out").join("simp_chinese");
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("events_l_english.yml"),
        "l_english:\n evt.1.t:0 \"A New Dawn\"\n evt.1.d:0 \"The cabinet meets again.\"\n",
    )
    .unwrap();

    let source_roots = vec![root.join("localisation").join("english")];
    let files =
        collect_localisation_source_files(Some(&root), &source_roots, &[], &BTreeSet::new(), 100)
            .unwrap();
    let report =
        write_translation_yml_files(&files, "english", "simp_chinese", &output_dir, false).unwrap();
    let written = fs::read_to_string(output_dir.join("events_l_simp_chinese.yml")).unwrap();
    let second_report =
        write_translation_yml_files(&files, "english", "simp_chinese", &output_dir, false).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("events_l_simp_chinese.yml"));
    assert!(written.starts_with('\u{feff}'));
    assert!(written.contains("l_simp_chinese:"));
    assert!(written.contains("evt.1.t:0 \"A New Dawn\""));
    assert!(written.contains("translate value before release"));
    assert!(second_report.contains("skipped_existing_files"));
    assert!(second_report.contains("events_l_simp_chinese.yml"));
}

#[test]
fn translate_localisation_supports_non_english_non_chinese_language_pairs() {
    let root = unique_temp_dir("translate-localisation-arbitrary-language");
    let output_dir = root.join("localisation").join("german");
    fs::create_dir_all(root.join("localisation").join("french")).unwrap();
    fs::write(
        root.join("localisation")
            .join("french")
            .join("events_l_french.yml"),
        "l_french:\n evt.2.t:0 \"Aube nouvelle\"\n evt.2.d:0 \"Le cabinet se réunit.\"\n",
    )
    .unwrap();

    let source_roots = vec![root.join("localisation").join("french")];
    let files =
        collect_localisation_source_files(Some(&root), &source_roots, &[], &BTreeSet::new(), 100)
            .unwrap();
    let prompt = render_localisation_translation_prompt_with_glossary(
        "french",
        "german",
        &files,
        &LocalisationGlossary::default(),
        None,
    );
    let report =
        write_translation_yml_files(&files, "french", "german", &output_dir, false).unwrap();
    let written = fs::read_to_string(output_dir.join("events_l_german.yml")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(prompt.contains("Source language: `french`"));
    assert!(prompt.contains("Target language: `german`"));
    assert!(prompt.contains("l_german:"));
    assert!(prompt.contains("do not hard-code `l_simp_chinese:`"));
    assert!(report.contains("events_l_german.yml"));
    assert!(written.contains("l_german:"));
    assert!(written.contains("evt.2.t:0 \"Aube nouvelle\""));
}

#[test]
fn translate_localisation_apply_injects_translated_values_and_reports_omissions() {
    let root = unique_temp_dir("translate-localisation-apply");
    fs::create_dir_all(root.join("localisation").join("english")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("english")
            .join("events_l_english.yml"),
        "l_english:\n evt.1.t:0 \"A New Dawn\"\n evt.1.d:0 \"The cabinet meets again.\"\n evt.1.a:0 \"Continue\"\n evt.1.b:0 \"Missing translation\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("events_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.a:0 \"继续\"\n",
    )
    .unwrap();
    fs::write(
        root.join("translated_l_simp_chinese.yml"),
        "l_simp_chinese:\n evt.1.t:0 \"新的黎明\"\n evt.1.d:0 \"内阁再次召开会议。\"\n unused.key:0 \"多余条目\"\n",
    )
    .unwrap();

    let source_roots = vec![root.join("localisation").join("english")];
    let source_files =
        collect_localisation_source_files(Some(&root), &source_roots, &[], &BTreeSet::new(), 100)
            .unwrap();
    let translations =
        collect_translated_localisation_map(&[root.join("translated_l_simp_chinese.yml")]).unwrap();
    let report = apply_localisation_translations_with_glossary(
        &root,
        &source_files,
        "english",
        "simp_chinese",
        &translations,
        false,
        false,
        &LocalisationGlossary::default(),
        None,
    )
    .unwrap();
    let target = fs::read_to_string(
        root.join("localisation")
            .join("simp_chinese")
            .join("events_l_simp_chinese.yml"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(target.contains("evt.1.a:0 \"继续\""));
    assert!(target.contains("evt.1.t:0 \"新的黎明\""));
    assert!(target.contains("evt.1.d:0 \"内阁再次召开会议。\""));
    assert!(!target.contains("evt.1.b:0"));
    assert!(report.contains("\"schema\": \"hoi4skill.localisation_translate.apply.v1\""));
    assert!(report.contains("\"existing_keys\": [\"evt.1.a\"]"));
    assert!(report.contains("\"missing_keys\": [\"evt.1.b\"]"));
    assert!(report.contains("\"missing_after_apply\": [\"evt.1.b\"]"));
    assert!(report.contains("\"translated_unused_keys\": [\"unused.key\"]"));
}

#[test]
fn focus_copy_cards_render_prompt_batch() {
    let cards = parse_focus_copy_cards(
        "国策：整顿军队\n国策ID：PRC_army_rectification\n国家/势力：PRC\n时间线背景：中国内战结束后\n所属路线：群众路线\n国策作用：整顿旧军队残余，确立人民军队纪律\n前置矛盾：地方部队仍保留旧军阀习气\n关键词：人民军队，纪律，群众\n长度：中\n\n---\n\n国策：第二次文化革命\nID：PRC_second_cultural_revolution\n国家：PRC\n路线：继续革命\n作用：发动路线斗争，批判官僚主义\n关键词：继续革命，官僚主义\n",
    );
    let markdown = render_focus_copy_card_prompts(&cards);

    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].focus_id, "PRC_army_rectification");
    assert_eq!(cards[0].tone, "revolutionary_mobilisation");
    assert_eq!(cards[1].tone, "ideological_debate");
    assert!(markdown.contains("国策ID：PRC_army_rectification"));
    assert!(markdown.contains("PRC_second_cultural_revolution_desc:0 \"描述\""));
    assert!(markdown.contains("历史矛盾/现实困境"));
    assert!(markdown.contains("长期修正"));
    assert!(markdown.contains("add_ideas"));
    assert!(markdown.contains("可校验 demo"));
    assert!(markdown.contains("保守脚本骨架"));
    assert!(markdown.contains("内部第一视角"));
    assert!(markdown.contains("第三方观察者"));
    assert!(markdown.contains("完整国策骨架"));
    assert!(markdown.contains("focus = {"));
    assert!(markdown.contains("relative_position_id =  #基于某个国策位置的相对位置"));
    assert!(markdown.contains("country = { factor = 0 modifier = { add = 10 tag = <TAG> } }"));
    assert!(markdown.contains("y=0 一个开篇国策 x=0"));
    assert!(markdown.contains("真实国策图标 sprite"));
    assert!(markdown.contains("icon = <verified focus icon sprite from interface/goals*.gfx"));
}

#[test]
fn emit_hoi4yaml_from_focus_layout_uses_full_chinese_localisation() {
    let yaml = emit_hoi4yaml(
        "整顿军队\n工业计划   互斥       农业改革\n",
        EmitHoi4YamlKind::FocusLayout,
        "SOV",
        "sov_alt",
    );

    assert!(yaml.contains("national_focus:"));
    assert!(yaml.contains("_file: \"sov_alt_SOV_focus\""));
    assert!(yaml.contains("id: \"sov_alt_SOV_focus_tree\""));
    assert!(yaml.contains("prereq: \"SOV_"));
    assert!(yaml.contains("mutually_exclusive: \"SOV_"));
    assert!(yaml.contains("localisation:\n  simp_chinese:"));
    assert!(yaml.contains("整顿军队"));
}

#[test]
fn emit_hoi4yaml_from_feature_cards_outputs_decisions_ideas_and_loc() {
    let yaml = emit_hoi4yaml(
        "决议：鼓励投资\n目标：SOV\n分类：经济政策\n效果：政治点+50\n\n民族精神：新经济政策\n图标：GFX_idea_democratic_planned_economy\n效果：稳定度+5%，消费品工厂-3%\n移除：不可手动移除\n",
        EmitHoi4YamlKind::FeatureCards,
        "SOV",
        "sov_nep",
    );

    assert!(yaml.contains("decisions_categories:"));
    assert!(yaml.contains("decisions:"));
    assert!(yaml.contains("ideas:"));
    assert!(yaml.contains("add_political_power: 50"));
    assert!(yaml.contains("stability_factor: 0.05"));
    assert!(yaml.contains("consumer_goods_factor: -0.03"));
    assert!(yaml.contains("removal_cost: -1"));
    assert!(yaml.contains("picture: \"democratic_planned_economy\""));
    assert!(!yaml.contains("picture: \"GFX_idea_democratic_planned_economy\""));
    assert!(yaml.contains("localisation:\n  simp_chinese:"));
}

#[test]
fn emit_hoi4yaml_from_feature_cards_outputs_technology_and_gui() {
    let yaml = emit_hoi4yaml(
        "独有科技：铁路调度算法\n目标：FER\n分类：engineering\n\n特殊GUI：铁路运力面板\n目标：FER\n用途：显示铁路运力。",
        EmitHoi4YamlKind::FeatureCards,
        "FER",
        "fer_rail",
    );

    assert!(yaml.contains("technologies:"));
    assert!(yaml.contains("fer_rail_technology_0_tech:"));
    assert!(yaml.contains("scripted_guis:"));
    assert!(yaml.contains("fer_rail_gui_1_gui:"));
    assert!(yaml.contains("interface:"));
    assert!(yaml.contains("fer_rail_gui_1_gui_window"));
    assert!(yaml.contains("fer_rail_technology_0_tech: \"铁路调度算法\""));
    assert!(yaml.contains("fer_rail_gui_1_gui: \"铁路运力面板\""));
}

#[test]
fn emit_hoi4yaml_from_feature_cards_outputs_scripted_helpers() {
    let yaml = emit_hoi4yaml(
        "脚本效果：铁路管制奖励\n效果：政治点+15\n\n脚本触发：战时铁路管制可用\n条件：战争中",
        EmitHoi4YamlKind::FeatureCards,
        "FER",
        "fer_rail",
    );

    assert!(yaml.contains("scripted_effects:"));
    assert!(yaml.contains("fer_rail_scripted_effect_0_effect:"));
    assert!(yaml.contains("_scope: \"country\""));
    assert!(yaml.contains("add_political_power: 15"));
    assert!(yaml.contains("scripted_triggers:"));
    assert!(yaml.contains("fer_rail_scripted_trigger_1_trigger:"));
    assert!(yaml.contains("has_war: true"));
}

#[test]
fn emit_hoi4yaml_from_feature_cards_outputs_state_effects() {
    let yaml = emit_hoi4yaml(
        "州效果：莫斯科工业修复\n州ID：64\n目标：FER\n建筑：军工+2\n资源：钢+8\n核心：FER",
        EmitHoi4YamlKind::FeatureCards,
        "FER",
        "fer_rail",
    );

    assert!(yaml.contains("scripted_effects:"));
    assert!(yaml.contains("_file: \"fer_rail_state_effects\""));
    assert!(yaml.contains("fer_rail_state_effect_0_state_effect:"));
    assert!(yaml.contains("_state_id: 64"));
    assert!(yaml.contains("add_core_of: \"FER\""));
    assert!(yaml.contains("TODO raw HOI4 block: add_resource = { type = steel amount = 8 }"));
}

#[test]
fn strict_emit_hoi4yaml_requires_game_root_before_output() {
    let root = unique_temp_dir("strict-emit-hoi4yaml");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("cards.txt");
    let output = root.join("mod.yaml");
    fs::write(
        &input,
        "州效果：莫斯科工业修复\n州ID：64\n目标：FER\n资源：钢+8",
    )
    .unwrap();

    let err = cmd_emit_hoi4yaml(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--kind".to_string(),
        "feature-cards".to_string(),
        "--tag".to_string(),
        "FER".to_string(),
        "--prefix".to_string(),
        "fer_rail".to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict emit-hoi4yaml requires --game-root"));
    assert!(!output.exists());
}

#[test]
fn strict_emit_hoi4yaml_focus_layout_reports_related_code_for_unindexed_reward() {
    let text = "工业复兴\n# completion_reward: 政治点+50\n";
    let yaml = emit_hoi4yaml(text, EmitHoi4YamlKind::FocusLayout, "SOV", "sov_ctx");
    let mut index = GameIndex::default();
    index
        .effects
        .insert("add_scaled_political_power".to_string());

    let err = enforce_strict_emit_hoi4yaml_gate(
        text,
        EmitHoi4YamlKind::FocusLayout,
        "SOV",
        "sov_ctx",
        &yaml,
        &index,
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict emit-hoi4yaml blocked unresolved focus mappings"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("related indexed code: effects/effect `add_scaled_political_power`"));
}

#[test]
fn strict_emit_hoi4yaml_accepts_indexed_event_effects() {
    let root = unique_temp_dir("strict-emit-hoi4yaml-indexed");
    let game = root.join("game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    let output = root.join("events.yaml");
    fs::write(
        &input,
        "事件：铁路预算\n命名空间：fer_rail\n选项A：通过\n效果A：政治点+25\n",
    )
    .unwrap();

    cmd_emit_hoi4yaml(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--kind".to_string(),
        "event-cards".to_string(),
        "--tag".to_string(),
        "FER".to_string(),
        "--prefix".to_string(),
        "fer_rail".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let yaml = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(yaml.contains("events:"));
    assert!(yaml.contains("add_political_power: 25"));
}

#[test]
fn strict_emit_hoi4yaml_blocks_unresolved_yaml_markers() {
    let text = "州效果：莫斯科工业修复\n州ID：64\n目标：FER\n资源：钢+8";
    let yaml = emit_hoi4yaml(text, EmitHoi4YamlKind::FeatureCards, "FER", "fer_rail");
    let mut index = GameIndex::default();
    index.effects.insert("add_resource".to_string());
    index.resources.insert("steel".to_string());

    let err = enforce_strict_emit_hoi4yaml_gate(
        text,
        EmitHoi4YamlKind::FeatureCards,
        "FER",
        "fer_rail",
        &yaml,
        &index,
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict emit-hoi4yaml blocked unresolved generated YAML markers"));
    assert!(err.contains("TODO raw HOI4 block"));
}

#[test]
fn strict_emit_hoi4yaml_blocks_unresolved_event_triggers_before_output() {
    let text = "事件：铁路争论\n触发：铁路委员会批准\n选项A：通过\n效果A：政治点+25\n";
    let yaml = emit_hoi4yaml(text, EmitHoi4YamlKind::EventCards, "FER", "fer_rail");
    let mut index = GameIndex::default();
    index.effects.insert("add_political_power".to_string());
    let err = enforce_strict_emit_hoi4yaml_gate(
        text,
        EmitHoi4YamlKind::EventCards,
        "FER",
        "fer_rail",
        &yaml,
        &index,
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("strict event-card generation blocked unresolved AI mappings"));
    assert!(err.contains("铁路委员会批准"));
    assert!(err.contains("raw_trigger"));
}

#[test]
fn emit_hoi4yaml_from_event_cards_groups_event_types() {
    let yaml = emit_hoi4yaml(
        "事件：新政策争论\n类型：国家事件\n命名空间：sov_nep\n标题：新政策争论\n描述：党内出现争论。\n选项A：继续试验\n效果A：政治点+50\n\n事件：改革消息\n类型：新闻事件\n命名空间：sov_nep\n选项A：知道了\n隐藏效果A：设置旗标 nep_news_seen\n",
        EmitHoi4YamlKind::EventCards,
        "SOV",
        "sov_nep",
    );

    assert!(yaml.contains("events:"));
    assert!(yaml.contains("_namespace: \"sov_nep\""));
    assert!(yaml.contains("country_event:\n      - id: \"sov_nep.1\""));
    assert!(yaml.contains("news_event:\n      - id: \"sov_nep.2\""));
    assert_eq!(yaml.matches("country_event:").count(), 1);
    assert_eq!(yaml.matches("news_event:").count(), 1);
    assert!(yaml.contains("add_political_power: 50"));
    assert!(yaml.contains("set_country_flag: \"nep_news_seen\""));
    assert!(yaml.contains("sov_nep.2.a"));
}

#[test]
fn emit_hoi4yaml_from_event_cards_keeps_multiple_namespaces_in_one_file() {
    let yaml = emit_hoi4yaml(
        "事件：铁路会议\n类型：国家事件\n命名空间：fer_rail\n选项A：通过\n\n事件：边境新闻\n类型：新闻事件\n命名空间：fer_news\n选项A：知道了\n\n事件：铁路复会\n类型：国家事件\n命名空间：fer_rail\n选项A：继续\n",
        EmitHoi4YamlKind::EventCards,
        "FER",
        "fer_rail",
    );

    assert_eq!(yaml.matches("_file: \"fer_rail_events\"").count(), 1);
    assert!(yaml.contains("_namespaces:\n      - \"fer_news\"\n      - \"fer_rail\""));
    assert!(yaml.contains("country_event:\n      - id: \"fer_rail.1\""));
    assert!(yaml.contains("news_event:\n      - id: \"fer_news.1\""));
    assert!(yaml.contains("      - id: \"fer_rail.2\""));
}

#[test]
fn validator_warns_for_script_semantic_misuse() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus.txt");
    let text = r#"
focus = {
	id = BAD_focus
	completion_reward = {
		news_event = { id = bad.1 title = bad.1.t desc = bad.1.d }
		modifier = { stability_factor = 0.05 }
		has_war = no
		add_building_construction = { type = arms_factory level = 1 }
	}
	available = {
		add_political_power = 50
	}
	limit = {
		add_stability = 0.05
	}
}
add_core_of = 123
add_core = SOV
capital = 64
"#;
    let mut reporter = Reporter::default();

    check_script_semantics(path, text, None, &mut reporter);

    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("news_event definition appears inside")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("modifier = { ... } appears inside")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("add_ideas")));
    assert!(reporter.warnings.iter().any(
        |warning| warning.contains("trigger-like condition `has_war` appears directly inside")
    ));
    assert!(reporter.warnings.iter().any(|warning| warning
        .contains("effect-like command `add_political_power` appears directly inside")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("add_core_of usually expects a country tag")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("check add_core/add_core_of direction")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("enter a state scope first")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning
            .contains("effect-like command `add_stability` appears directly inside")));
    assert!(!reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("capital = 64")));

    let mut index = GameIndex::default();
    index.state_ids.insert(64);
    index.province_ids.insert(123);
    let mut indexed_reporter = Reporter::default();
    check_script_semantics(path, text, Some(&index), &mut indexed_reporter);
    assert!(!indexed_reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("capital = 64 matches a known state id")));
    assert!(!indexed_reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("cannot be verified")));

    let mut province_reporter = Reporter::default();
    check_script_semantics(path, "capital = 999", Some(&index), &mut province_reporter);
    assert!(!province_reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("capital = 999")));
}

#[test]
fn validator_errors_for_misspelled_focus_mutually_exclusive_field() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus.txt");
    let text = r#"
focus = {
	id = BAD_left_branch
	mutual_exclusion = { focus = BAD_right_branch }
}
focus = {
	id = BAD_right_branch
	mutually_exclusive = { focus = BAD_left_branch }
}
"#;
    let mut reporter = Reporter::default();

    check_script_semantics(path, text, None, &mut reporter);

    assert!(reporter.errors.iter().any(|error| {
        error.contains("focus BAD_left_branch")
            && error.contains("unknown near-match field `mutual_exclusion`")
            && error.contains("exact HOI4 field `mutually_exclusive`")
    }));
}

#[test]
fn validator_rejects_scalar_focus_country_and_default_focus() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus_tree.txt");
    let text = r#"
focus_tree = {
	id = kor_spring_focus
	country = KOR
	default_focus = KOR_people_uprising
	focus = {
		id = KOR_people_uprising
		icon = GFX_goal_unknown
		x = 0
		y = 0
		cost = 10
		ai_will_do = { factor = 100 }
		available = { }
		bypass = { }
		cancel_if_invalid = yes
		continue_if_invalid = no
		available_if_capitulated = no
		completion_reward = { }
	}
}
"#;
    let mut reporter = Reporter::default();

    check_script_semantics(path, text, None, &mut reporter);

    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("scalar `country = KOR` is not loadable")));
    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("unsupported `default_focus`")));
}

#[test]
fn validator_accepts_fixed_focus_country_selector() {
    let path = Path::new("M:\\mod\\common\\national_focus\\good_focus_tree.txt");
    let text = r#"
focus_tree = {
	id = kor_spring_focus
	country = {
		factor = 0
		modifier = {
			add = 10
			tag = KOR
		}
	}
}
"#;
    let mut reporter = Reporter::default();

    check_script_semantics(path, text, None, &mut reporter);

    assert!(reporter.errors.is_empty(), "{:?}", reporter.errors);
}

#[test]
fn validator_errors_for_other_near_match_focus_fields() {
    let path = Path::new("M:\\mod\\common\\national_focus\\bad_focus.txt");
    let text = r#"
focus = {
	id = BAD_focus
	prerequisites = { focus = BAD_parent }
	relative_position = BAD_parent
	completion_rewards = { add_political_power = 50 }
	ai_willdo = { factor = 1 }
	cancel_if_invald = yes
}
"#;
    let mut reporter = Reporter::default();

    check_script_semantics(path, text, None, &mut reporter);

    for (actual, expected) in [
        ("prerequisites", "prerequisite"),
        ("relative_position", "relative_position_id"),
        ("completion_rewards", "completion_reward"),
        ("ai_willdo", "ai_will_do"),
        ("cancel_if_invald", "cancel_if_invalid"),
    ] {
        assert!(reporter.errors.iter().any(|error| {
            error.contains(&format!("`{actual}`")) && error.contains(&format!("`{expected}`"))
        }));
    }
}

#[test]
fn validator_errors_for_event_namespace_and_near_match_fields() {
    let path = Path::new("M:\\mod\\events\\bad_events.txt");
    let text = r#"
namespace = bad
country_event = {
	id = bad.1
	is_trigger_only = yes
	fire_only_ones = yes
	mean_time_to_hapen = { days = 1 }
}
"#;
    let mut reporter = Reporter::default();
    let mut ids = BTreeMap::new();
    let mut namespaces = BTreeMap::new();

    collect_ids_and_namespaces(path, text, &mut ids, &mut namespaces, &mut reporter);
    check_script_semantics(path, text, None, &mut reporter);

    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("use add_namespace")));
    for (actual, expected) in [
        ("is_trigger_only", "is_triggered_only"),
        ("fire_only_ones", "fire_only_once"),
        ("mean_time_to_hapen", "mean_time_to_happen"),
    ] {
        assert!(reporter.errors.iter().any(|error| {
            error.contains(&format!("`{actual}`")) && error.contains(&format!("`{expected}`"))
        }));
    }
}

#[test]
fn focus_layout_infers_branch_parents_before_mutation() {
    let json = parse_focus_layout_json(
        "斯大林宪法\n第一个五年计划   互斥       继续新经济政策\n快速工业化  强化国家       发财吧农民   奈普曼入党\n",
        "SOV",
        "sov_alt",
    );

    assert!(json.contains("\"schema\": \"hoi4skill.focus_layout.v1\""));
    assert!(json.contains("\"focus_blocking_safety_count\": 0"));
    assert!(json.contains(
        "\"title\": \"快速工业化\", \"id\": \"SOV_rapid_industry\", \"icon\": null, \"x\": -3, \"y\": 2, \"worksheet_x\": -3, \"worksheet_y\": 2, \"relative_position_id\": \"SOV_stalin_constitution\", \"row\": 2, \"column\": 0, \"prerequisite\": [\"SOV_first_five_year_plan\"]"
    ));
    assert!(json.contains(
        "\"title\": \"发财吧农民\", \"id\": \"SOV_prosper_peasants\", \"icon\": null, \"x\": 1, \"y\": 2, \"worksheet_x\": 1, \"worksheet_y\": 2, \"relative_position_id\": \"SOV_stalin_constitution\", \"row\": 2, \"column\": 2, \"prerequisite\": [\"SOV_continue_new_economic_policy\"]"
    ));
    assert!(json.contains(
        "\"title\": \"奈普曼入党\", \"id\": \"SOV_nepman_join_party\", \"icon\": null, \"x\": 3, \"y\": 2"
    ) || json.contains("\"title\": \"奈普曼入党\"") && json.contains("\"x\": 3, \"y\": 2"));
}

#[test]
fn focus_layout_json_marks_unresolved_rewards_as_blocked() {
    let json = parse_focus_layout_json(
        "整训舰队\n# completion_reward: 获得民族精神 舰队整训\n",
        "SOV",
        "sov_alt",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"schema\": \"hoi4skill.focus_layout.v1\""));
    assert!(json.contains("\"focus_blocking_safety_count\": 1"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("<idea id for 舰队整训>"));
    assert!(json.contains("completion_reward contains unresolved marker"));
}

#[test]
fn history_edit_plan_blocks_unverified_direct_state_edits() {
    let root = unique_temp_dir("history-plan-blocked");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"History Plan\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let map = parse_args(&[
        "--state-id".to_string(),
        "64".to_string(),
        "--direct-history-edit".to_string(),
        "--tag".to_string(),
        "GER".to_string(),
    ]);

    let json = render_history_edit_plan(
        &root,
        &[],
        None,
        &map,
        "edit history/states owner for state_id 64",
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.history_edit_plan.v1\""));
    assert!(json.contains("\"recommended_strategy\": \"blocked_until_state_file_verified\""));
    assert!(json.contains("\"direct_history_edit_allowed\": false"));
    assert!(json.contains("\"safe_generated_targets\": []"));
    assert!(json.contains("local state/province facts are unknown"));
    assert!(
        json.contains("direct edit requested but no local target history/states file was verified")
    );
    assert!(json.contains("capital in history/countries is a province id"));
}

#[test]
fn history_edit_plan_allows_verified_local_state_file() {
    let root = unique_temp_dir("history-plan-verified");
    fs::create_dir_all(root.join("history").join("states")).unwrap();
    fs::create_dir_all(root.join("map")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"History Plan\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("history").join("states").join("64-Test.txt"),
        "state = { id = 64 name = \"STATE_64\" history = { owner = GER controller = GER add_core_of = GER victory_points = { 123 5 } buildings = { infrastructure = 3 } } provinces = { 123 456 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("map").join("definition.csv"),
        "123;1;2;3;land;false;plains;1\n456;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    let map = parse_args(&[
        "--state-id".to_string(),
        "64".to_string(),
        "--province-id".to_string(),
        "123".to_string(),
        "--capital".to_string(),
        "123".to_string(),
        "--direct-history-edit".to_string(),
        "--tag".to_string(),
        "GER".to_string(),
    ]);

    let json = render_history_edit_plan(
        &root,
        &[],
        None,
        &map,
        "edit history/states owner for state_id 64 province_id 123",
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"recommended_strategy\": \"direct_local_history_state_edit\""));
    assert!(json.contains("\"direct_history_edit_allowed\": true"));
    assert!(json.contains("\"state_file_local\": \"history/states/64-Test.txt\""));
    assert!(json.contains("\"province_id_known\": true"));
    assert!(json.contains("\"capital_province_id_known\": true"));
    assert!(json.contains("\"capital_value_also_state_id\": false"));
}

#[test]
fn layered_source_plan_prunes_replace_path_before_descending() {
    let workspace = unique_temp_dir("replace-path-pruning");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    fs::create_dir_all(game.join("common/technologies/deep")).unwrap();
    fs::create_dir_all(game.join("common/ideas")).unwrap();
    fs::create_dir_all(parent.join("common/technologies")).unwrap();
    fs::write(
        game.join("common/technologies/deep/vanilla.txt"),
        "technologies = { vanilla_hidden = {} }\n",
    )
    .unwrap();
    fs::write(game.join("common/ideas/visible.txt"), "ideas = {}\n").unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "name=\"Parent\"\nreplace_path=\"common/technologies\"\n",
    )
    .unwrap();
    fs::write(
        parent.join("common/technologies/parent.txt"),
        "technologies = { parent_visible = {} }\n",
    )
    .unwrap();

    let plan = LayeredSourcePlan::from_roots(&[game.clone(), parent.clone()]).unwrap();
    let hidden = plan.collect_files(0, "common/technologies").unwrap();
    let visible = plan.collect_files(0, "common/ideas").unwrap();
    let parent_files = plan.collect_files(1, "common/technologies").unwrap();
    let report = plan.report(LayeredScanOptions::effective()).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(hidden.is_empty());
    assert_eq!(visible.len(), 1);
    assert_eq!(parent_files.len(), 1);
    assert_eq!(report.pruned_subtrees, 1);
    assert_eq!(report.diagnostic_files_total, 0);
    assert_eq!(report.mode, "effective");
}

#[test]
fn replace_path_matching_uses_path_segment_boundaries() {
    let workspace = unique_temp_dir("replace-path-boundary");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    fs::create_dir_all(game.join("common/idea")).unwrap();
    fs::create_dir_all(game.join("common/ideas")).unwrap();
    fs::create_dir_all(&parent).unwrap();
    fs::write(game.join("common/idea/hidden.txt"), "hidden = yes\n").unwrap();
    fs::write(game.join("common/ideas/visible.txt"), "visible = yes\n").unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "replace_path = \"common/idea\"\n",
    )
    .unwrap();

    let plan = LayeredSourcePlan::from_roots(&[game, parent]).unwrap();
    assert!(plan.collect_files(0, "common/idea").unwrap().is_empty());
    assert_eq!(plan.collect_files(0, "common/ideas").unwrap().len(), 1);
    fs::remove_dir_all(&workspace).unwrap();
}

#[test]
fn launcher_descriptor_replace_path_is_honoured() {
    let workspace = unique_temp_dir("launcher-replace-path");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    fs::create_dir_all(game.join("events")).unwrap();
    fs::create_dir_all(&parent).unwrap();
    fs::write(game.join("events/vanilla.txt"), "country_event = {}\n").unwrap();
    fs::write(
        workspace.join("parent.mod"),
        format!(
            "path=\"{}\"\nreplace_path=\"events\"\n",
            parent.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();

    let plan = LayeredSourcePlan::from_roots(&[game, parent]).unwrap();
    assert!(plan.collect_files(0, "events").unwrap().is_empty());
    assert_eq!(
        plan.report(LayeredScanOptions::effective())
            .unwrap()
            .declarations
            .len(),
        1
    );
    fs::remove_dir_all(&workspace).unwrap();
}

#[test]
fn game_index_diagnostic_reads_hidden_files_without_indexing_them() {
    let workspace = unique_temp_dir("replace-path-diagnostics");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    fs::create_dir_all(game.join("common/technologies")).unwrap();
    fs::create_dir_all(parent.join("common/technologies")).unwrap();
    fs::write(
        game.join("common/technologies/vanilla.txt"),
        "technologies = { vanilla_hidden = {} }\n",
    )
    .unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "replace_path=\"common/technologies\"\n",
    )
    .unwrap();
    fs::write(
        parent.join("common/technologies/parent.txt"),
        "technologies = { parent_visible = {} }\n",
    )
    .unwrap();

    let index = build_game_index_with_profile_options(
        &game,
        &[parent],
        GameIndexProfile::CodeCatalog,
        LayeredScanOptions {
            replace_path_diagnostics: true,
            max_replaced_files: 10,
            use_index_cache: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(!index.technologies.contains("vanilla_hidden"));
    assert!(index.technologies.contains("parent_visible"));
    assert_eq!(index.layered_scan.mode, "replace_path_diagnostics");
    assert_eq!(index.layered_scan.diagnostic_files_total, 1);
    assert_eq!(index.layered_scan.diagnostic_files.len(), 1);
    assert!(!index.layered_scan.diagnostic_files[0]
        .content_hash
        .is_empty());
}

#[test]
fn replace_path_interface_also_hides_virtual_dlc_interface_files() {
    let workspace = unique_temp_dir("replace-path-dlc-interface");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    fs::create_dir_all(game.join("dlc/test_dlc/interface")).unwrap();
    fs::create_dir_all(parent.join("interface")).unwrap();
    fs::write(
        game.join("dlc/test_dlc/interface/dlc.gfx"),
        "spriteType = { name = \"GFX_hidden_dlc_sprite\" texturefile = \"gfx/hidden.dds\" }\n",
    )
    .unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "replace_path=\"interface\"\n",
    )
    .unwrap();
    fs::write(
        parent.join("interface/parent.gfx"),
        "spriteType = { name = \"GFX_parent_sprite\" texturefile = \"gfx/parent.dds\" }\n",
    )
    .unwrap();

    let index =
        build_game_index_with_profile(&game, &[parent], GameIndexProfile::CodeCatalog).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(!index.sprites.contains("GFX_hidden_dlc_sprite"));
    assert!(index.sprites.contains("GFX_parent_sprite"));
}

#[test]
fn target_replace_path_removes_lower_technology_from_strict_validation() {
    let workspace = unique_temp_dir("replace-path-validation");
    let game = workspace.join("game");
    let target = workspace.join("target");
    fs::create_dir_all(game.join("common/technologies")).unwrap();
    fs::create_dir_all(target.join("common/technologies")).unwrap();
    fs::create_dir_all(target.join("events")).unwrap();
    fs::write(
        game.join("common/technologies/vanilla.txt"),
        "technologies = { vanilla_hidden = {} }\n",
    )
    .unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target\"\nreplace_path=\"common/technologies\"\n",
    )
    .unwrap();
    fs::write(
        target.join("common/technologies/target.txt"),
        "technologies = { target_visible = {} }\n",
    )
    .unwrap();
    fs::write(
        target.join("events/test.txt"),
        "add_namespace = tst\ncountry_event = { id = tst.1 is_triggered_only = yes immediate = { set_technology = { vanilla_hidden = 1 popup = no } } }\n",
    )
    .unwrap();

    let base = build_game_index_with_profile(&game, &[], GameIndexProfile::Validation).unwrap();
    let report = validate_mod_with_options(
        &target,
        Some(&base),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(report
        .errors
        .iter()
        .any(|error| error.contains("technology vanilla_hidden")
            && error.contains("not present in game index")));
    assert!(!report
        .errors
        .iter()
        .any(|error| error.contains("technology `popup`")));
}

#[test]
fn replace_path_hides_lower_texture_from_validation_lookup() {
    let workspace = unique_temp_dir("replace-path-texture");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    let target = workspace.join("target");
    fs::create_dir_all(game.join("gfx/interface")).unwrap();
    fs::create_dir_all(&parent).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(game.join("gfx/interface/hidden.dds"), "texture").unwrap();
    fs::write(parent.join("descriptor.mod"), "replace_path=\"gfx\"\n").unwrap();
    let index = GameIndex {
        game_root: game.clone(),
        indexed_roots: vec![game, parent],
        ..Default::default()
    };

    let resolved =
        resolve_texture_in_indexed_roots(&target, "gfx/interface/hidden.dds", Some(&index));
    fs::remove_dir_all(&workspace).unwrap();
    assert!(resolved.is_none());
}

#[test]
fn clausewitz_library_excludes_replaced_lower_examples() {
    let workspace = unique_temp_dir("replace-path-clausewitz-library");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    let output = workspace.join("library");
    fs::create_dir_all(game.join("common/scripted_effects")).unwrap();
    fs::create_dir_all(parent.join("common/scripted_effects")).unwrap();
    fs::write(
        game.join("common/scripted_effects/base.txt"),
        "vanilla_hidden_effect = {\n add_political_power = 1\n}\n",
    )
    .unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "replace_path=\"common/scripted_effects\"\n",
    )
    .unwrap();
    fs::write(
        parent.join("common/scripted_effects/parent.txt"),
        "parent_visible_effect = {\n add_political_power = 2\n}\n",
    )
    .unwrap();

    build_clausewitz_library(&[game, parent], &output).unwrap();
    let index = read_utf8_lossy(&output.join("index.tsv")).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(!index.contains("vanilla_hidden_effect"));
    assert!(index.contains("parent_visible_effect"));
}

#[test]
fn map_data_audit_reports_replaced_map_files_only_in_diagnostics() {
    let workspace = unique_temp_dir("replace-path-map-audit");
    let game = workspace.join("game");
    let target = workspace.join("target");
    fs::create_dir_all(game.join("map/strategicregions")).unwrap();
    fs::create_dir_all(target.join("map/strategicregions")).unwrap();
    fs::write(
        game.join("map/strategicregions/vanilla.txt"),
        "strategic_region = { id = 1 provinces = { 1 } }\n",
    )
    .unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "replace_path=\"map/strategicregions\"\n",
    )
    .unwrap();
    fs::write(
        target.join("map/strategicregions/target.txt"),
        "strategic_region = { id = 2 provinces = { 2 } }\n",
    )
    .unwrap();

    let (roots, report) = map_data_roots(
        &target,
        Some(&game),
        &[],
        LayeredScanOptions {
            replace_path_diagnostics: true,
            max_replaced_files: 10,
            use_index_cache: true,
        },
    )
    .unwrap();
    let game_root = roots.iter().find(|root| root.layer == "game").unwrap();
    let target_root = roots.iter().find(|root| root.layer == "target").unwrap();
    assert!(map_data_globbed_files(game_root, "map/strategicregions")
        .unwrap()
        .is_empty());
    assert_eq!(
        map_data_globbed_files(target_root, "map/strategicregions")
            .unwrap()
            .len(),
        1
    );
    assert_eq!(report.diagnostic_files_total, 1);
    fs::remove_dir_all(&workspace).unwrap();
}

#[test]
fn interactive_validation_flags_preserve_checks_without_cache_or_fuzzy_search() {
    let args = vec![
        "--no-index-cache".to_string(),
        "--compact-report".to_string(),
    ];
    let map = parse_args(&args);
    let options = layered_scan_options_from_args(&map).unwrap();
    assert!(!options.use_index_cache);

    let mut index = GameIndex::default();
    index.effects.insert("known_effect".to_string());
    assert!(!related_code_symbol_matches(&index, "known", Some("effect"), 5).is_empty());
    index.suppress_related_symbol_search = map.flags.contains("compact-report");
    assert!(related_code_symbol_matches(&index, "known", Some("effect"), 5).is_empty());
    assert!(index.effects.contains("known_effect"));
}
