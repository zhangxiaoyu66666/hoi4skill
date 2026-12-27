use super::*;

#[test]
fn modifier_definitions_follow_replace_path_and_are_visible_to_query_and_context() {
    let workspace = unique_temp_dir("modifier-layers");
    let game = workspace.join("game");
    let parent = workspace.join("parent");
    let target = workspace.join("target");
    for root in [&game, &parent, &target] {
        fs::create_dir_all(root.join("common/modifier_definitions")).unwrap();
        fs::create_dir_all(root.join("common/modifiers")).unwrap();
    }
    fs::write(
        game.join("common/modifiers/g.txt"),
        "hidden_direct = {} modifiers = { hidden_wrapped = {} }",
    )
    .unwrap();
    fs::write(
        game.join("common/modifier_definitions/g.txt"),
        "game_key = { precision = 2 }",
    )
    .unwrap();
    fs::write(
        parent.join("descriptor.mod"),
        "name=\"Parent\"\nreplace_path=\"common/modifiers\"\n",
    )
    .unwrap();
    fs::write(
        parent.join("common/modifiers/p.txt"),
        "from_parent = {} modifiers = { parent_wrapped = {} }",
    )
    .unwrap();
    fs::write(
        parent.join("common/modifier_definitions/p.txt"),
        "parent_key = { value_type = number } shared_key = { category = state precision = 1 }",
    )
    .unwrap();
    fs::write(target.join("descriptor.mod"), "name=\"Target\"\n").unwrap();
    fs::write(
        target.join("common/modifiers/t.txt"),
        "from_target = {} static_modifiers = { target_wrapped = {} }",
    )
    .unwrap();
    fs::write(
        target.join("common/modifier_definitions/t.txt"),
        "shared_key = { category = country color_type = good } local_only = {}",
    )
    .unwrap();
    fs::create_dir_all(target.join("localisation/simp_chinese")).unwrap();
    fs::write(
        target.join("localisation/simp_chinese/values_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n shared_key_other:0 \"其他\"\n shared_key:0 \"统筹度\"\n",
    )
    .unwrap();
    fs::create_dir_all(target.join("localisation/spanish")).unwrap();
    fs::write(
        target.join("localisation/spanish/values_l_spanish.yml"),
        "\u{feff}l_spanish:\n shared_key:0 \"Coordinación\"\n",
    )
    .unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation/effects_documentation.md"),
        "## set_variable\n## add_dynamic_modifier\n",
    )
    .unwrap();

    let deps = std::slice::from_ref(&parent);
    let base = build_game_index_with_profile(&game, deps, GameIndexProfile::Full).unwrap();
    let context = render_indexed_resource_summary(&base, 2);
    let line = context
        .lines()
        .find(|line| line.contains("modifier_definitions"))
        .unwrap();
    assert!(line.contains("3 total, 2 shown") && line.ends_with("game_key, parent_key"));
    let ir: AuthoringIr = serde_json::from_str(r#"{
        "tag":"TST","prefix":"demo",
        "dynamic_modifiers":[{"id":"growth","name":"发展","scripted_effect":"init_growth",
            "entries":[{"modifier":"local_only","variable":"rate"},{"modifier":"parent_key","variable":"base_rate"}]}]
    }"#).unwrap();
    let strict = ValidationOptions {
        strict_code_index: true,
    };
    let preview = apply_authoring_ir_to_mod(&target, &ir, Some(&base), strict, true, true).unwrap();
    assert!(preview.ok, "{:?}", preview.errors);
    fs::create_dir_all(target.join("common/ideas")).unwrap();
    fs::write(
        target.join("common/ideas/idea.txt"),
        "ideas = { country = { test_idea = { modifier = { shared_key = 1 parent_key = 2 } } } }",
    )
    .unwrap();
    let report = validate_mod_with_options(&target, Some(&base), strict).unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let output = workspace.join("query.json");
    let args = [
        "--game-root".into(),
        game.display().to_string(),
        "--mod-path".into(),
        parent.display().to_string(),
        "--mod-root".into(),
        target.display().to_string(),
        "--no-auto-mod-paths".into(),
        "--symbol".into(),
        "shared_key".into(),
        "--kind".into(),
        "modifier".into(),
        "--output".into(),
        output.display().to_string(),
    ];
    // Repeat the query through the persistent CodeCatalog cache.
    for _ in 0..2 {
        cmd_check_code_symbol(&args).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        let d = &json["modifier_definition"];
        assert_eq!(d["categories"], serde_json::json!(["country"]));
        assert_eq!(d["color_type"], "good");
        assert_eq!(d["display_name"], "统筹度");
        assert!(d["precision"].is_null());
    }
    let build = || {
        build_game_index_with_profile_for_target(
            &game,
            deps,
            &target,
            GameIndexProfile::CodeCatalog,
            LayeredScanOptions::effective(),
        )
        .unwrap()
    };
    let index = build();
    for id in [
        "from_parent",
        "parent_wrapped",
        "from_target",
        "target_wrapped",
    ] {
        assert!(index.modifiers.contains(id));
    }
    for id in [
        "hidden_direct",
        "hidden_wrapped",
        "modifiers",
        "static_modifiers",
    ] {
        assert!(!index.modifiers.contains(id));
    }
    fs::write(target.join("descriptor.mod"),
        "name=\"Target\"\nreplace_path=\"common/modifiers\"\nreplace_path=\"common/modifier_definitions\"\n").unwrap();
    let masked = build();
    assert_eq!(masked.modifier_definitions.len(), 2);
    assert!(masked.modifier_definitions.contains_key("shared_key"));
    assert!(
        masked.modifiers.contains("from_target") && masked.modifiers.contains("target_wrapped")
    );
    for id in ["from_parent", "parent_wrapped", "game_key", "parent_key"] {
        assert!(!masked.modifiers.contains(id));
    }
    fs::remove_dir_all(workspace).unwrap();
}
