#[allow(unused_imports)]
use super::*;

#[test]
fn install_doctor_preserves_cross_tool_and_source_checkouts() {
    let root = unique_temp_dir("opt-install-doctor");
    let codex_keep = root.join(".codex/skills/hoi4-mod-maker");
    let codex_old = root.join(".codex/skills/backup/hoi4-mod-maker");
    let claude_other = root.join(".claude/skills/hoi4-mod-maker");
    let repo_copy = root.join(".codex/skills/repo-copy/hoi4-mod-maker");

    write_test_skill(&codex_keep, "hoi4-mod-maker");
    write_test_skill(&codex_old, "hoi4-mod-maker");
    write_test_skill(&claude_other, "hoi4-mod-maker");
    write_test_skill(&repo_copy, "hoi4-mod-maker");
    fs::write(
        repo_copy.join("Cargo.toml"),
        "[package]\nname = \"dummy\"\n",
    )
    .unwrap();

    // Cross-tool installs are preserved and source checkouts refuse deletion unless forced.
    let err = repair_installed_skill_copies_with_options(
        &[
            codex_keep.clone(),
            codex_old.clone(),
            claude_other.clone(),
            repo_copy.clone(),
        ],
        Some(&codex_keep),
        true,
        false,
        false,
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("Cargo") || err.contains("repository") || err.contains("git"));
    assert!(claude_other.join("SKILL.md").is_file());
    assert!(repo_copy.join("SKILL.md").is_file());

    // Without the repo copy, cross-tool install is reported separately and preserved.
    let repaired = repair_installed_skill_copies_with_options(
        &[codex_keep.clone(), codex_old.clone(), claude_other.clone()],
        Some(&codex_keep),
        true,
        false,
        false,
    )
    .unwrap();
    assert_eq!(repaired.kept.as_deref(), Some(codex_keep.as_path()));
    assert_eq!(repaired.removed, vec![codex_old.clone()]);
    assert_eq!(repaired.cross_tool_installs, vec![claude_other.clone()]);
    assert!(!codex_old.exists());
    assert!(claude_other.join("SKILL.md").is_file());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn args_boolean_flags_do_not_swallow_positionals_and_suggest_typos() {
    let args = vec![
        "--strict-code-index".to_string(),
        "my_mod".to_string(),
        "--output=report.json".to_string(),
        "--version".to_string(),
        "0.2.0".to_string(),
    ];
    assert!(validate_known_options(&args).is_ok());
    let parsed = parse_args(&args);
    assert!(parsed.flags.contains("strict-code-index"));
    assert_eq!(parsed.positionals, vec!["my_mod"]);
    assert_eq!(value(&parsed, "output"), Some("report.json"));
    assert_eq!(value(&parsed, "version"), Some("0.2.0"));

    let bad = vec!["--strcit-code-index".to_string(), "my_mod".to_string()];
    let err = validate_known_options(&bad).unwrap_err().to_string();
    assert!(err.contains("unknown option"));
    assert!(err.contains("--strict-code-index"));
}

#[test]
fn clausewitz_ast_and_script_handle_comments_depth_and_double_slashes() {
    let script = r#"# don't { break "quotes" in comments
focus_tree = {
    id = test_tree
    # id = commented_out_id
    country = {
        factor = 0
        modifier = {
            add = 10
            tag = SOV
        }
    }
    focus = {
        id = SOV_first_focus
        x = 0
        y = 0
    }
}
"#;
    let ast = crate::clausewitz_ast::ClausewitzAst::parse(script).unwrap();
    let tree_blocks = ast.top_level_blocks("focus_tree");
    assert_eq!(tree_blocks.len(), 1);
    let tree_val = crate::clausewitz_ast::ClausewitzVal::Object(tree_blocks[0].to_vec());
    assert_eq!(tree_val.field_str("id"), Some("test_tree"));

    assert_eq!(block_assignment(script, "id").as_deref(), Some("test_tree"));
    assert_eq!(focus_tree_country_tag(script).as_deref(), Some("SOV"));

    let root = unique_temp_dir("opt-resolve-texture");
    let tex = root.join("gfx/interface/goals/test_goal.png");
    fs::create_dir_all(tex.parent().unwrap()).unwrap();
    fs::write(&tex, b"PNG").unwrap();

    let resolved = resolve_texture(&root, "gfx//interface//goals//test_goal.png");
    assert_eq!(resolved.as_deref(), Some(tex.as_path()));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn large_mod_serde_json_status_parser_avoids_substring_false_positives() {
    let clean_report = serde_json::json!({
        "schema": "hoi4skill.large_mod_capability_audit.v1",
        "ok": true,
        "selected_package_count": 3,
        "note": "no errors: 0; never failed",
        "tags": ["errors", "warnings"],
        "errors": [],
        "blocking_count": 0
    })
    .to_string();

    assert_eq!(
        crate::large_mod::status_json_shape_error(&clean_report),
        None
    );
    let mut summary = Vec::new();
    assert!(!crate::large_mod::report_json_needs_review(
        &clean_report,
        &mut summary
    ));
    assert!(
        !summary
            .iter()
            .any(|s| s.contains("nonempty") || s.contains("errors")),
        "unexpected blocking summary items: {:?}",
        summary
    );

    assert_eq!(
        crate::large_mod::status_json_shape_error("{\"ok\": true").as_deref(),
        Some("malformed_json_report=unclosed_delimiter")
    );
    assert_eq!(
        crate::large_mod::status_json_shape_error("{\"ok\": true} trailing").as_deref(),
        Some("malformed_json_report=trailing_content")
    );
    assert_eq!(
        crate::large_mod::status_json_shape_error("{\"ok\": tru}").as_deref(),
        Some("malformed_json_report=invalid_syntax")
    );
}

#[test]
fn focus_engine_supports_or_prerequisites_recursive_y_header_and_country_match() {
    let sketch = "\
开局整顿|id=SOV_opt_root
左翼路线|id=SOV_opt_left_path\t互斥\t右翼路线|id=SOV_opt_right_path
汇合改革|id=SOV_opt_merge
";
    let layout = parse_focus_layout(sketch, "SOV", "sov_opt");
    let rendered = render_focus_tree(&layout, "SOV");
    assert!(rendered.contains("default = no"));
    assert!(rendered.contains("continuous_focus_position = { x = 50 y = "));
    assert!(
        rendered.contains("prerequisite = {\n\t\t\tfocus = SOV_opt_left_path\n\t\t\tfocus = SOV_opt_right_path\n\t\t}")
            || rendered.contains("prerequisite = { focus = SOV_opt_left_path focus = SOV_opt_right_path }"),
        "expected combined OR prerequisite block in rendered tree:\n{rendered}"
    );

    // Excel mutual marker runs before parent inference so downstream cells get OR prerequisites.
    let imported = ExcelFocusImport {
        cells: vec![
            ExcelFocusCell {
                row: 0,
                column: 1,
                title: "Start".to_string(),
                id_hint: Some("SOV_xl_start".to_string()),
                icon: None,
                completion_reward: vec![],
            },
            ExcelFocusCell {
                row: 1,
                column: 0,
                title: "Branch A".to_string(),
                id_hint: Some("SOV_xl_a".to_string()),
                icon: None,
                completion_reward: vec![],
            },
            ExcelFocusCell {
                row: 1,
                column: 2,
                title: "Branch B".to_string(),
                id_hint: Some("SOV_xl_b".to_string()),
                icon: None,
                completion_reward: vec![],
            },
            ExcelFocusCell {
                row: 2,
                column: 1,
                title: "Merge".to_string(),
                id_hint: Some("SOV_xl_merge".to_string()),
                icon: None,
                completion_reward: vec![],
            },
        ],
        mutual_markers: vec![(1, 1)],
    };
    let xl_layout = focus_layout_from_excel_cells(imported, "SOV", "sov_xl").unwrap();
    let merge = xl_layout
        .focuses
        .iter()
        .find(|f| f.id == "SOV_xl_merge")
        .unwrap();
    assert!(
        merge.prerequisite_groups.iter().any(|g| g.len() == 2),
        "expected mutually exclusive parents to converge into one OR group: {:?}",
        merge.prerequisite_groups
    );

    let chain_tree = r#"focus_tree = {
    id = chain_tree
    focus = { id = F1 x = 0 y = 0 }
    focus = { id = F2 relative_position_id = F1 x = 0 y = 1 }
    focus = { id = F3 relative_position_id = F2 x = 0 y = 2 }
}"#;
    assert_eq!(focus_tree_max_y(chain_tree), 3);

    assert!(semantic_reference_country_match(
        "苏联工业",
        "GFX_focus_sov_five_year_plan"
    ));
    assert!(!semantic_reference_country_match(
        "苏联工业",
        "GFX_focus_ger_reichstag"
    ));
}

#[test]
fn vfs_localisation_path_language_detection_and_shadowing_warning() {
    let root = unique_temp_dir("opt-vfs-loc");
    let submod = root.join("submod");
    let standalone = root.join("standalone");
    let base_layer = root.join("base_layer");

    fs::create_dir_all(&submod).unwrap();
    fs::write(
        submod.join("descriptor.mod"),
        "name = \"Submod\"\ndependencies = {\n\t\"Base Mod\"\n}\n",
    )
    .unwrap();
    let submod_loc = resolve_safe_localisation_path(&submod, "SOV", Some("my_sub"), None);
    assert_eq!(
        slash_path(submod_loc.strip_prefix(&submod).unwrap()),
        "localisation/simp_chinese/my_sub_SOV_l_simp_chinese.yml"
    );

    fs::create_dir_all(standalone.join("localisation/english")).unwrap();
    assert_eq!(infer_mod_localisation_language(&standalone), "english");
    let standalone_loc = resolve_safe_localisation_path(&standalone, "SOV", Some("my_mod"), None);
    assert_eq!(
        slash_path(standalone_loc.strip_prefix(&standalone).unwrap()),
        "localisation/english/SOV_l_english.yml"
    );

    // Lower-layer collision outside replace/ triggers VFS shadowing warning.
    fs::create_dir_all(base_layer.join("common/country_tags")).unwrap();
    fs::create_dir_all(base_layer.join("localisation/simp_chinese")).unwrap();
    fs::write(base_layer.join("hoi4.exe"), "").unwrap();
    fs::write(
        base_layer.join("common/country_tags/00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    fs::write(
        base_layer.join("localisation/simp_chinese/SOV_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n BASE_KEY:0 \"Base\"\n",
    )
    .unwrap();

    let shadow_mod = root.join("shadow_mod");
    fs::create_dir_all(shadow_mod.join("localisation/simp_chinese")).unwrap();
    fs::write(shadow_mod.join("descriptor.mod"), "name = \"Shadow\"\n").unwrap();
    fs::write(
        shadow_mod.join("localisation/simp_chinese/SOV_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n NEW_KEY:0 \"New\"\n",
    )
    .unwrap();

    let game_index = build_game_index_with_mod_paths(&base_layer, &[]).unwrap();
    let report = validate_mod_with_options(
        &shadow_mod,
        Some(&game_index),
        ValidationOptions {
            strict_code_index: false,
        },
    )
    .unwrap();
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("shadows lower-layer") || w.contains("replace/")),
        "expected VFS shadowing warning in {:?}",
        report.warnings
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn consumer_goods_expected_value_tga_preview_and_gfx_renames_work() {
    let expected = suggest_common("idea", "消费品预期-5%", None, None, None, None);
    assert!(
        expected
            .iter()
            .any(|s| s.code.contains("consumer_goods_expected_value = -0.05")),
        "expected consumer_goods_expected_value in {:?}",
        expected.iter().map(|s| &s.code).collect::<Vec<_>>()
    );
    let factor = suggest_common("idea", "消费品工厂-3%", None, None, None, None);
    assert!(
        factor
            .iter()
            .any(|s| s.code.contains("consumer_goods_factor = -0.03")),
        "expected consumer_goods_factor in {:?}",
        factor.iter().map(|s| &s.code).collect::<Vec<_>>()
    );

    // TGA decoding into PNG preview + explicit --rename map.
    let root = unique_temp_dir("opt-gfx-tga");
    let mod_root = root.join("mod");
    let preview_out = root.join("preview");
    let goals_dir = mod_root.join("gfx/interface/goals");
    fs::create_dir_all(&goals_dir).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name = \"Gfx\"\n").unwrap();

    let tga_path = goals_dir.join("自定义图标.tga");
    write_test_rgb_image_format(&tga_path, image::ImageFormat::Tga);

    cmd_register_gfx_icons(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--prefix".to_string(),
        "test_gfx".to_string(),
        "--category".to_string(),
        "focus".to_string(),
        "--rename".to_string(),
        "自定义图标=custom_banner".to_string(),
    ])
    .unwrap();
    assert!(goals_dir.join("custom_banner.tga").is_file());

    cmd_icon_preview(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        preview_out.to_string_lossy().to_string(),
    ])
    .unwrap();
    let html = read_utf8_lossy(&preview_out.join("index.html")).unwrap();
    assert!(html.contains("tga converted to png preview"));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn author_ir_schema_end_to_end_and_strict_validation() {
    let schema_val: serde_json::Value =
        serde_json::from_str(&authoring_ir_schema_json()).expect("valid JSON schema");
    assert_eq!(schema_val["schema"], "hoi4skill.authoring_ir.v1");

    let root = unique_temp_dir("opt-author-ir");
    let game_root = root.join("game");
    let dep_root = root.join("dep_kxc");
    let mod_root = root.join("mod");
    write_minimal_hoi4_game_root_fixture(&game_root);
    write_kxc_like_target_profile_fixture(&dep_root);
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name = \"IR Test Mod\"\ndependencies = {\n\t\"Dep\"\n}\n",
    )
    .unwrap();

    let game_index = build_game_index_with_mod_paths(&game_root, &[dep_root]).unwrap();

    let ir = AuthoringIr {
        schema: AUTHORING_IR_SCHEMA.to_string(),
        tag: "CHI".to_string(),
        prefix: "chi_ir".to_string(),
        language: Some("simp_chinese".to_string()),
        preserve_idea_ids: true,
        asset_renames: BTreeMap::new(),
        focus_tree: Some(FocusTreeIr {
            tree_id: Some("chi_ir_tree".to_string()),
            focuses: vec![
                FocusIr {
                    id: "CHI_ir_root".to_string(),
                    title: "重建工业".to_string(),
                    description: "我们必须立刻重组战时工业体系。".to_string(),
                    icon: "GFX_goal_generic_political_pressure".to_string(),
                    x: 0,
                    y: 0,
                    relative_position_id: None,
                    cost: 10.0,
                    prerequisites: vec![],
                    mutually_exclusive: vec![],
                    allow_branch: vec![],
                    available: vec![],
                    bypass: vec![],
                    select_effect: vec![],
                    completion_reward: vec![ClausewitzStmt::Assign {
                        key: "add_political_power".to_string(),
                        cmp: "=".to_string(),
                        value: serde_json::json!(50),
                    }],
                    ai_factor: Some(10.0),
                    cancel_if_invalid: true,
                    continue_if_invalid: false,
                    available_if_capitulated: false,
                },
                FocusIr {
                    id: "CHI_ir_left".to_string(),
                    title: "国家统筹".to_string(),
                    description: "一切资源归于统一调度。".to_string(),
                    icon: "GFX_goal_generic_political_pressure".to_string(),
                    x: -1,
                    y: 1,
                    relative_position_id: Some("CHI_ir_root".to_string()),
                    cost: 10.0,
                    prerequisites: vec![vec!["CHI_ir_root".to_string()]],
                    mutually_exclusive: vec!["CHI_ir_right".to_string()],
                    allow_branch: vec![],
                    available: vec![],
                    bypass: vec![],
                    select_effect: vec![],
                    completion_reward: vec![ClausewitzStmt::Assign {
                        key: "add_stability".to_string(),
                        cmp: "=".to_string(),
                        value: serde_json::json!(0.05),
                    }],
                    ai_factor: None,
                    cancel_if_invalid: true,
                    continue_if_invalid: false,
                    available_if_capitulated: false,
                },
                FocusIr {
                    id: "CHI_ir_right".to_string(),
                    title: "地方自治".to_string(),
                    description: "授予地方商会自主调度权。".to_string(),
                    icon: "GFX_goal_generic_political_pressure".to_string(),
                    x: 1,
                    y: 1,
                    relative_position_id: Some("CHI_ir_root".to_string()),
                    cost: 10.0,
                    prerequisites: vec![vec!["CHI_ir_root".to_string()]],
                    mutually_exclusive: vec!["CHI_ir_left".to_string()],
                    allow_branch: vec![],
                    available: vec![],
                    bypass: vec![],
                    select_effect: vec![],
                    completion_reward: vec![ClausewitzStmt::Assign {
                        key: "add_political_power".to_string(),
                        cmp: "=".to_string(),
                        value: serde_json::json!(75),
                    }],
                    ai_factor: None,
                    cancel_if_invalid: true,
                    continue_if_invalid: false,
                    available_if_capitulated: false,
                },
                FocusIr {
                    id: "CHI_ir_converge".to_string(),
                    title: "工业决胜".to_string(),
                    description: "无论是统制还是放权，最终都为了胜利。".to_string(),
                    icon: "GFX_goal_generic_political_pressure".to_string(),
                    x: 0,
                    y: 2,
                    relative_position_id: Some("CHI_ir_root".to_string()),
                    cost: 10.0,
                    prerequisites: vec![vec![
                        "CHI_ir_left".to_string(),
                        "CHI_ir_right".to_string(),
                    ]],
                    mutually_exclusive: vec![],
                    allow_branch: vec![],
                    available: vec![],
                    bypass: vec![],
                    select_effect: vec![],
                    completion_reward: vec![ClausewitzStmt::Assign {
                        key: "add_political_power".to_string(),
                        cmp: "=".to_string(),
                        value: serde_json::json!(100),
                    }],
                    ai_factor: None,
                    cancel_if_invalid: true,
                    continue_if_invalid: false,
                    available_if_capitulated: false,
                },
            ],
        }),
        ideas: vec![IdeaIr {
            id: "CHI_wartime_production".to_string(),
            name: "战时生产体制".to_string(),
            description: "全国工厂正转入战时满负荷运转。".to_string(),
            picture: "GFX_idea_generic_production_bonus".to_string(),
            removal_cost: Some(-1),
            allowed: vec![],
            allowed_civil_war: vec![],
            cancel: vec![],
            modifier: BTreeMap::from([("stability_factor".to_string(), 0.05)]),
            targeted_modifier: vec![],
            on_add: vec![],
            on_remove: vec![],
        }],
        decisions: vec![DecisionCategoryIr {
            id: "chi_ir_cat".to_string(),
            name: "工业改革事务".to_string(),
            description: Some("协调工业改组与生产指标。".to_string()),
            icon: Some("GFX_decision_category_generic_political_reform".to_string()),
            picture: None,
            priority: Some(10),
            allowed: vec![],
            visible: vec![],
            decisions: vec![DecisionIr {
                id: "chi_ir_mobilize".to_string(),
                name: "征召工程队".to_string(),
                description: Some("抽调技术人员充实后勤部门。".to_string()),
                icon: Some("GFX_decision_generic_political_reform".to_string()),
                cost: Some(25),
                days_remove: Some(30),
                days_re_enable: None,
                fire_only_once: Some(true),
                allowed: vec![],
                visible: vec![],
                available: vec![],
                complete_effect: vec![ClausewitzStmt::Assign {
                    key: "add_political_power".to_string(),
                    cmp: "=".to_string(),
                    value: serde_json::json!(30),
                }],
                remove_effect: vec![],
                modifier: BTreeMap::new(),
                ai_factor: Some(5.0),
            }],
        }],
        events: vec![EventIr {
            namespace: "chi_ir_ev".to_string(),
            id: "chi_ir_ev.1".to_string(),
            kind: "country_event".to_string(),
            title: "改革法令颁布".to_string(),
            description: "新的工业委员会正式挂牌运作。".to_string(),
            picture: Some("GFX_report_event_asian_politicians".to_string()),
            is_triggered_only: true,
            fire_only_once: true,
            hidden: false,
            major: false,
            trigger: vec![],
            immediate: vec![],
            options: vec![EventOptionIr {
                name: "立刻执行".to_string(),
                trigger: vec![],
                effects: vec![ClausewitzStmt::Assign {
                    key: "add_political_power".to_string(),
                    cmp: "=".to_string(),
                    value: serde_json::json!(15),
                }],
                ai_chance_factor: Some(10.0),
            }],
        }],
        scripted_effects: vec![],
        scripted_triggers: vec![],
        modifier_definitions: vec![],
        dynamic_modifiers: vec![],
        on_actions: vec![],
        scripted_localisation: vec![],
        opinion_modifiers: vec![],
    };

    let strict = ValidationOptions {
        strict_code_index: true,
    };
    let report =
        apply_authoring_ir_to_mod(&mod_root, &ir, Some(&game_index), strict, false, false).unwrap();
    assert!(report.ok, "unexpected IR errors: {:?}", report.errors);
    assert_eq!(report.generated_idea_ids, vec!["CHI_wartime_production"]);
    assert_eq!(
        report.localisation_file,
        "localisation/simp_chinese/chi_ir_CHI_l_simp_chinese.yml"
    );

    let focus_text =
        read_utf8_lossy(&mod_root.join("common/national_focus/chi_ir_CHI_focus.txt")).unwrap();
    assert!(focus_text.contains("default = no"));
    assert!(focus_text.contains("continuous_focus_position"));
    assert!(focus_text.contains("focus = CHI_ir_left"));
    assert!(focus_text.contains("focus = CHI_ir_right"));

    let idea_text = read_utf8_lossy(&mod_root.join("common/ideas/chi_ir_ideas.txt")).unwrap();
    assert!(idea_text.contains("picture = generic_production_bonus"));
    assert!(!idea_text.contains("picture = GFX_idea_generic_production_bonus"));

    let val = validate_mod_with_options(&mod_root, Some(&game_index), strict).unwrap();
    assert!(val.errors.is_empty(), "validation errors: {:?}", val.errors);

    // Reject unindexed effect & dynamic_modifier passed to add_ideas under strict_code_index.
    let mut bad_ir = ir.clone();
    bad_ir.focus_tree.as_mut().unwrap().focuses[0].completion_reward = vec![
        ClausewitzStmt::Assign {
            key: "nonexistent_fake_effect".to_string(),
            cmp: "=".to_string(),
            value: serde_json::json!(1),
        },
        ClausewitzStmt::Assign {
            key: "add_ideas".to_string(),
            cmp: "=".to_string(),
            value: serde_json::json!("CHI_made_in_china"),
        },
    ];
    let bad_report =
        apply_authoring_ir_to_mod(&mod_root, &bad_ir, Some(&game_index), strict, true, false)
            .unwrap();
    assert!(!bad_report.ok);
    assert!(bad_report
        .errors
        .iter()
        .any(|e| e.contains("nonexistent_fake_effect")));
    assert!(bad_report
        .errors
        .iter()
        .any(|e| e.contains("CHI_made_in_china") && e.contains("dynamic_modifier")));

    let _ = fs::remove_dir_all(&root);
}
