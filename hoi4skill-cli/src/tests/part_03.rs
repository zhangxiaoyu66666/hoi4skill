#[allow(unused_imports)]
use super::*;

#[test]
fn apply_gui_intent_blocks_icon_widget_without_indexed_sprite() {
    let root = unique_temp_dir("apply-gui-intent-icon-missing-sprite");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: icon_missing_gui\nscripted_gui_id: icon_missing_gui_main\nwindow_name: icon_missing_gui_window\ntitle: 缺图标界面\ndescription: 图标控件必须有资源\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_icon_missing_gui\n  close_button: close_icon_missing_gui_click\nscripted_effects:\n  open_effect: open_icon_missing_gui\n  close_effect: close_icon_missing_gui\nwidgets:\n  - id: missing_icon\n    type: icon\n    localisation: 缺失图标\n  - id: refresh_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_icon_missing_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target
        .join("interface")
        .join("icon_missing_gui_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("missing_widget_sprite:missing_icon"));
    assert!(report.contains("\"executed\": false"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn apply_gui_intent_final_check_rolls_back_changed_error_log_diagnostics() {
    let root = unique_temp_dir("apply-gui-intent-error-log-rollback");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let error_log = root.join("error.log");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();
    fs::write(
        &error_log,
        "[23:00:02][gui.cpp:211]: Could not find window in file: \"interface/test_gui_window.gui\" near line: 5\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt")
        .exists());
    assert!(!target
        .join("interface")
        .join("test_gui_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"error_log_ok\": false"));
    assert!(report.contains("error_log_diagnostics_effective:1"));
    assert!(report.contains("\"rollback\""));
    assert!(report.contains("\"executed\": false"));
}

#[test]
fn apply_gui_intent_learns_parent_gui_style_from_style_mod_without_template_file() {
    let root = unique_temp_dir("apply-gui-intent-auto-style");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let effects_dir = style.join("common").join("scripted_effects");
    let interface_dir = style.join("interface");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  parent_panel_gui = { context_type = player_context parent_window_token = top_bar window_name = \"parent_panel_window\" visible = { has_country_flag = open_parent_panel } effects = { close_parent_panel_click = { clr_country_flag = open_parent_panel } } }\n}\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("style_gui_effects.txt"),
        "open_parent_panel = { set_country_flag = open_parent_panel }\nclose_parent_panel = { clr_country_flag = open_parent_panel }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"parent_panel_window\" instantTextBoxType = { name = \"parent_title\" font = \"hoi_30header\" text = \"parent_title\" } buttonType = { name = \"close_parent_panel\" quadTextureSprite = \"GFX_crt_closebutton\" buttonFont = \"Main_14_black\" } buttonType = { name = \"parent_button\" spriteType = \"GFX_button_123x34\" buttonFont = \"Main_14_black\" } } }\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: auto_style_gui\nscripted_gui_id: auto_style_gui_main\nwindow_name: auto_style_gui_window\ntitle: 自动风格界面\ndescription: 不传模板文件也要学习父mod风格\nstate_protocol:\n  open_flag: open_auto_style_gui\n  close_button: close_auto_style_gui_click\nscripted_effects:\n  open_effect: open_auto_style_gui\n  close_effect: close_auto_style_gui\nwidgets:\n  - id: auto_style_button\n    type: button\n    localisation: 自动按钮\n    click_effect: refresh_auto_style_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target.join("common").exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"style_source\": \"style_mod_auto_learned\""));
    assert!(report.contains("\"style_evidence\""));
    assert!(report.contains("\"style_token_evidence\""));
    assert!(report.contains("scripted_gui_file:"));
    assert!(report.contains("common/scripted_guis/style_gui.txt"));
    assert!(report.contains("interface_gui_file:"));
    assert!(report.contains("interface/style_gui.gui"));
    assert!(report.contains("scripted_effect_file:"));
    assert!(report.contains("common/scripted_effects/style_gui_effects.txt"));
    assert!(report.contains("scripted_gui_entry:parent_panel_gui:"));
    assert!(report.contains("parent_window_token:top_bar:"));
    assert!(report.contains("font:hoi_30header:"));
    assert!(report.contains("button_font:Main_14_black:"));
    assert!(report.contains("button_sprite:GFX_button_123x34:"));
    assert!(report.contains("close_sprite:GFX_crt_closebutton:"));
    assert!(report.contains("\"hoi_30header\""));
    assert!(report.contains("\"GFX_button_123x34\""));
    assert!(report.contains("\"button_sprites\": [\"GFX_button_123x34\"]"));
    assert!(report.contains("\"close_sprites\": [\"GFX_crt_closebutton\"]"));
    assert!(report.contains("parent_window_token = top_bar"));
    assert!(report.contains("font = \\\"hoi_30header\\\""));
    assert!(report.contains("quadTextureSprite = \\\"GFX_crt_closebutton\\\""));
    assert!(report.contains("buttonFont = \\\"Main_14_black\\\""));
    assert!(report.contains("spriteType = \\\"GFX_button_123x34\\\""));
}

#[test]
fn apply_gui_intent_filters_parent_style_sprites_to_strict_code_index_before_write() {
    let root = unique_temp_dir("apply-gui-intent-filter-style-sprites");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let interface_dir = style.join("interface");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  tno_style_gui = { context_type = player_context parent_window_token = top_bar window_name = \"tno_style_window\" visible = { has_country_flag = open_tno_style } effects = { close_tno_style_click = { clr_country_flag = open_tno_style } } }\n}\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"tno_style_window\" instantTextBoxType = { name = \"style_title\" font = \"hoi_30header\" text = \"style_title\" } buttonType = { name = \"style_close\" quadTextureSprite = \"GFX_tno_close_button\" buttonFont = \"Main_14_black\" } buttonType = { name = \"style_refresh_button\" spriteType = \"GFX_button_123x34\" buttonFont = \"Main_14_black\" text = \"style_refresh_text\" } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("vanilla_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/closebutton.dds\" }\n spriteType = { name = \"GFX_button_123x34\" texturefile = \"gfx/interface/button_123x34.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();

    cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let interface = read_utf8_lossy(&target.join("interface").join("test_gui_window.gui")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"strict_code_index\": true"));
    assert!(interface.contains("quadTextureSprite = \"GFX_closebutton\""));
    assert!(interface.contains("spriteType = \"GFX_button_123x34\""));
    assert!(!interface.contains("GFX_tno_close_button"));
}

#[test]
fn apply_gui_intent_final_check_blocks_without_game_root() {
    let root = unique_temp_dir("apply-gui-intent-final-check-no-game-root");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let final_check_dir = target
        .join(".hoi4skill")
        .join("gui_final_checks")
        .join("test_gui_main");
    let generated_scripted_gui = target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt");
    let generated_effects = target
        .join("common")
        .join("scripted_effects")
        .join("test_gui_main.txt");
    let generated_interface = target.join("interface").join("test_gui_window.gui");
    let generated_loc = target
        .join("localisation")
        .join("simp_chinese")
        .join("test_gui_gui_l_simp_chinese.yml");
    assert!(!generated_scripted_gui.exists());
    assert!(!generated_effects.exists());
    assert!(!generated_interface.exists());
    assert!(!generated_loc.exists());
    assert!(!final_check_dir.exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"rollback_ok\": true"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"recommended_code\""));
    assert!(report.contains("hoi4skill apply-gui-intent --mod-root <mod-root>"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(report.contains("\"must_rerun_final_check\": true"));
    assert!(report.contains("\"relative_path\": \"common/scripted_guis/test_gui_main.txt\""));
    assert!(report.contains("final_check_requires_game_root_for_strict_code_index"));
}

#[test]
fn apply_gui_intent_prewrite_final_check_preserves_existing_files_without_game_root() {
    let root = unique_temp_dir("apply-gui-intent-final-check-restore");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    let existing_scripted_gui = target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(existing_scripted_gui.parent().unwrap()).unwrap();
    fs::write(&existing_scripted_gui, "original scripted gui\n").unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--force".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let restored = read_utf8_lossy(&existing_scripted_gui).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert_eq!(restored, "original scripted gui\n");
    assert!(report.contains("\"rollback_ok\": true"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("final_check_requires_game_root_for_strict_code_index"));
}

#[test]
fn apply_gui_intent_prewrite_blocks_unknown_decision_category_without_writing() {
    let root = unique_temp_dir("apply-gui-intent-prewrite-unknown-decision-category");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("decision_gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let interface_dir = style.join("interface");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_decision_gui.txt"),
        "scripted_gui = {\n  style_decision_gui = { context_type = decision_category window_name = \"style_decision_window\" }\n}\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_decision_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"style_decision_window\" } }\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: decision_attached\nid_prefix: missing_category_gui\nscripted_gui_id: missing_category_gui_main\nwindow_name: missing_category_gui_window\ntitle: 缺失分类界面\ndescription: 应该写前阻断\nmount:\n  decision_category: invented_decision_category\nstate_protocol:\n  open_flag: open_missing_category_gui\n  close_button: close_missing_category_gui_click\nscripted_effects:\n  open_effect: open_missing_category_gui\n  close_effect: close_missing_category_gui\nwidgets:\n  - id: missing_category_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_missing_category_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("missing_category_gui_main.txt")
        .exists());
    assert!(!target
        .join("common")
        .join("decisions")
        .join("categories")
        .join("missing_category_gui_gui_mount.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("unknown_decision_category_mount:invented_decision_category"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("apply_gui_evidence_required"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn apply_gui_intent_prewrite_blocks_unknown_parent_window_token_without_writing() {
    let root = unique_temp_dir("apply-gui-intent-prewrite-unknown-parent");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("parent_gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: topbar_mount\nid_prefix: unknown_parent_gui\nscripted_gui_id: unknown_parent_gui_main\nwindow_name: unknown_parent_gui_window\ntitle: 未知挂载界面\ndescription: 应该写前阻断\nmount:\n  parent_window_token: invented_tab\nstate_protocol:\n  open_flag: open_unknown_parent_gui\n  close_button: close_unknown_parent_gui_click\nscripted_effects:\n  open_effect: open_unknown_parent_gui\n  close_effect: close_unknown_parent_gui\nwidgets:\n  - id: unknown_parent_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_unknown_parent_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("unknown_parent_gui_main.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("unknown_parent_window_token_mount:invented_tab"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("apply_gui_evidence_required"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn apply_gui_intent_prewrite_blocks_unknown_map_window_without_writing() {
    let root = unique_temp_dir("apply-gui-intent-prewrite-unknown-map");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("map_gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let interface_dir = style.join("interface");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_map_gui.txt"),
        "scripted_gui = {\n  style_map_gui = { context_type = player_context parent_window_token = top_bar window_name = \"style_map_window\" visible = { has_country_flag = open_style_map } effects = { close_style_map_click = { close_style_map = yes } } }\n}\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("TDR_map_GUI.gui"),
        "guiTypes = { containerWindowType = { name = \"style_map_window\" } }\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: map_window\nid_prefix: unknown_map_gui\nscripted_gui_id: unknown_map_gui_main\nwindow_name: unknown_map_gui_window\ntitle: 未知地图界面\ndescription: 应该写前阻断\nmount:\n  map_window: invented_map_window\nstate_protocol:\n  open_flag: open_unknown_map_gui\n  close_button: close_unknown_map_gui_click\nscripted_effects:\n  open_effect: open_unknown_map_gui\n  close_effect: close_unknown_map_gui\nwidgets:\n  - id: unknown_map_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_unknown_map_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("unknown_map_gui_main.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("unknown_map_window_mount:invented_map_window"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("apply_gui_evidence_required"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn gui_request_workflow_blocks_unknown_placeholders_without_writing_intent() {
    let root = unique_temp_dir("gui-request-workflow-placeholder-block");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个顶部栏工业界面，显示【国民党图标】和【中华民国国旗】，tag: PRC，scripted_gui = { bad = {} }".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let syntax_safety_gate =
        read_utf8_lossy(&output_dir.join("gui_syntax_safety_gate.json")).unwrap();
    let style_reuse_gate = read_utf8_lossy(&output_dir.join("gui_style_reuse_gate.json")).unwrap();
    let kind_template_gate =
        read_utf8_lossy(&output_dir.join("gui_kind_template_gate.json")).unwrap();
    let resource_resolution_gate =
        read_utf8_lossy(&output_dir.join("gui_resource_resolution_gate.json")).unwrap();
    let text_alignment_gate =
        read_utf8_lossy(&output_dir.join("gui_text_alignment_gate.json")).unwrap();
    let blocked_context_gate =
        read_utf8_lossy(&output_dir.join("gui_blocked_context_gate.json")).unwrap();
    let unknown_blockers_gate =
        read_utf8_lossy(&output_dir.join("gui_unknown_blockers_gate.json")).unwrap();
    let explicit_syntax_gate = root.join("explicit_gui_syntax_safety_gate.json");
    cmd_gui_syntax_safety_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_syntax_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let explicit_syntax_gate = read_utf8_lossy(&explicit_syntax_gate).unwrap();
    let explicit_resource_resolution_gate = root.join("explicit_gui_resource_resolution_gate.json");
    cmd_gui_resource_resolution_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_resource_resolution_gate
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();
    let explicit_resource_resolution_gate =
        read_utf8_lossy(&explicit_resource_resolution_gate).unwrap();
    let explicit_blocked_context_gate = root.join("explicit_gui_blocked_context_gate.json");
    cmd_gui_blocked_context_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_blocked_context_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let explicit_blocked_context_gate = read_utf8_lossy(&explicit_blocked_context_gate).unwrap();
    let explicit_unknown_blockers_gate = root.join("explicit_gui_unknown_blockers_gate.json");
    cmd_gui_unknown_blockers_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_unknown_blockers_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let explicit_unknown_blockers_gate = read_utf8_lossy(&explicit_unknown_blockers_gate).unwrap();
    let goal_gate = read_utf8_lossy(&output_dir.join("gui_goal_gate.json")).unwrap();
    let require_generated_output = root.join("goal_gate_require_generated.json");
    let require_generated_err = cmd_gui_goal_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        require_generated_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_request_workflow.v1\""));
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("unresolved_gui_placeholder:国民党图标"));
    assert!(report.contains("unresolved_gui_placeholder:中华民国国旗"));
    assert!(report.contains("raw_gui_code_in_natural_language_request"));
    assert!(report.contains("unresolved_country_or_cosmetic_tag_reference"));
    assert!(report.contains("\"intent_generated\": false"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("buttonType ="));
    assert!(!report.contains("<verified_GFX_button_sprite>"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(report.contains("\"must_rerun_final_check\": true"));
    assert!(report.contains("\"gui_syntax_safety_gate\""));
    assert!(report.contains("\"gui_kind_template_gate\""));
    assert!(report.contains("\"gui_unknown_blockers_gate\""));
    assert!(syntax_safety_gate.contains("\"schema\": \"hoi4skill.gui_syntax_safety_gate.v1\""));
    assert!(syntax_safety_gate.contains("\"status\": \"raw_syntax_blocked\""));
    assert!(syntax_safety_gate.contains("\"raw_syntax_detected\": true"));
    assert!(syntax_safety_gate.contains("\"raw_syntax_blocked\": true"));
    assert!(explicit_syntax_gate.contains("\"ok\": true"));
    assert!(explicit_syntax_gate.contains("\"status\": \"raw_syntax_blocked\""));
    assert!(report.contains("\"gui_style_reuse_gate\""));
    assert!(style_reuse_gate.contains("\"schema\": \"hoi4skill.gui_style_reuse_gate.v1\""));
    assert!(style_reuse_gate.contains("\"status\": \"style_reuse_ready\""));
    assert!(style_reuse_gate.contains("\"ok\": true"));
    assert!(kind_template_gate.contains("\"schema\": \"hoi4skill.gui_kind_template_gate.v1\""));
    assert!(kind_template_gate.contains("\"kind_template_ready\": true"));
    assert!(report.contains("\"gui_text_alignment_gate\""));
    assert!(text_alignment_gate.contains("\"schema\": \"hoi4skill.gui_text_alignment_gate.v1\""));
    assert!(text_alignment_gate.contains("\"status\": \"text_alignment_not_required_blocked\""));
    assert!(text_alignment_gate.contains("\"blocked_text_safe\": true"));
    assert!(report.contains("\"gui_resource_resolution_gate\""));
    assert!(resource_resolution_gate
        .contains("\"schema\": \"hoi4skill.gui_resource_resolution_gate.v1\""));
    assert!(resource_resolution_gate.contains("\"status\": \"resources_blocked_with_context\""));
    assert!(resource_resolution_gate.contains("\"blocked_resources_ready\": true"));
    assert!(resource_resolution_gate.contains("\"blocking_count\":"));
    assert!(resource_resolution_gate.contains("\"changed_files\": []"));
    assert!(explicit_resource_resolution_gate.contains("\"ok\": true"));
    assert!(explicit_resource_resolution_gate
        .contains("\"status\": \"resources_blocked_with_context\""));
    assert!(report.contains("\"gui_blocked_context_gate\""));
    assert!(blocked_context_gate.contains("\"schema\": \"hoi4skill.gui_blocked_context_gate.v1\""));
    assert!(blocked_context_gate.contains("\"status\": \"blocked_context_ready\""));
    assert!(blocked_context_gate.contains("\"blocked_context_ready\": true"));
    assert!(blocked_context_gate.contains("\"ai_contract_ready\": true"));
    assert!(blocked_context_gate.contains("\"related_context_ready\": true"));
    assert!(blocked_context_gate.contains("\"recommended_code_safe\": true"));
    assert!(blocked_context_gate.contains("\"no_guessed_code_saved\": true"));
    assert!(explicit_blocked_context_gate.contains("\"ok\": true"));
    assert!(explicit_blocked_context_gate.contains("\"status\": \"blocked_context_ready\""));
    assert!(
        unknown_blockers_gate.contains("\"schema\": \"hoi4skill.gui_unknown_blockers_gate.v1\"")
    );
    assert!(unknown_blockers_gate.contains("\"unknown_blockers_ready\": true"));
    assert!(unknown_blockers_gate.contains("\"no_guessed_code_saved\": true"));
    assert!(explicit_unknown_blockers_gate.contains("\"ok\": true"));
    assert!(explicit_unknown_blockers_gate
        .contains("\"status\": \"unknown_blockers_have_safe_context\""));
    assert!(goal_gate.contains("\"schema\": \"hoi4skill.gui_goal_gate.v1\""));
    assert!(goal_gate.contains("\"status\": \"safe_blocked\""));
    assert!(goal_gate.contains("\"safe_blocked\": true"));
    assert!(goal_gate.contains("\"generated_ready\": false"));
    assert!(goal_gate.contains("\"syntax_safety_ready\": true"));
    assert!(goal_gate.contains("\"style_reuse_ready\": true"));
    assert!(goal_gate.contains("\"kind_template_ready\": true"));
    assert!(goal_gate.contains("\"resource_resolution_ready\": true"));
    assert!(goal_gate.contains("\"unknown_blockers_ready\": true"));
    assert!(goal_gate.contains("\"text_alignment_ready\": true"));
    assert!(goal_gate.contains("\"blocked_context_ready\": true"));
    assert!(goal_gate.contains("\"recommended_code_safe\": true"));
    assert_eq!(require_generated_err, "gui-goal-gate did not pass");
}

#[test]
fn gui_request_workflow_blocks_compact_raw_gui_code_without_writing_intent() {
    let root = unique_temp_dir("gui-request-workflow-compact-raw-gui");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let text_only_syntax_gate = root.join("text_only_syntax_gate.json");
    let text_only_err = cmd_gui_syntax_safety_gate(&[
        "--text".to_string(),
        "guiTypes={containerWindowType={name=\"bad_window\" buttonType={name=\"bad\"}}}"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        text_only_syntax_gate.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业GUI\n```txt\nguiTypes={containerWindowType={name=\"bad_window\" buttonType={name=\"bad\"}}}\n```\n".to_string(),
        "--prefix".to_string(),
        "compact_raw_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let syntax_gate = read_utf8_lossy(&output_dir.join("gui_syntax_safety_gate.json")).unwrap();
    let text_only_syntax_gate = read_utf8_lossy(&text_only_syntax_gate).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("interface").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("raw_gui_code_in_natural_language_request"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("<verified_GFX_button_sprite>"));
    assert_eq!(text_only_err, "gui-syntax-safety-gate did not pass");
    assert!(text_only_syntax_gate.contains("\"status\": \"raw_syntax_requires_workflow_block\""));
    assert!(syntax_gate.contains("\"status\": \"raw_syntax_blocked\""));
    assert!(syntax_gate.contains("\"raw_syntax_blocked\": true"));
}

#[test]
fn gui_request_workflow_blocks_progressbar_without_style_evidence() {
    let root = unique_temp_dir("gui-request-workflow-unsupported-control");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业进度条GUI，显示生产进度，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "progress_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let style_reuse_gate = read_utf8_lossy(&output_dir.join("gui_style_reuse_gate.json")).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"control_support_matrix\""));
    assert!(report.contains("\"requested_control_support\""));
    assert!(report.contains("\"intent_type\": \"progressbar\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("\"status\": \"blocking_missing_style_control_evidence\""));
    assert!(report.contains("\"repair_rule\": \"Provide indexed parent-mod or vanilla `progressbarType` evidence, then rerun gui-request-workflow; do not fallback to button/text.\""));
    assert!(report.contains("missing_style_control_evidence:progressbar"));
    assert!(report.contains("\"kind\": \"gui_control_type\""));
    assert!(report.contains("supported_widget_type:progressbar"));
    assert!(report.contains("writer_control_type:progressbarType"));
    assert!(report.contains("\"intent_generated\": false"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("buttonType ="));
    assert!(!report.contains("<verified_GFX_button_sprite>"));
    assert!(style_reuse_gate.contains("\"requested_control_support_summary\""));
    assert!(style_reuse_gate.contains("\"requested_control_blockers\": 1"));
    assert!(style_reuse_gate.contains("\"requested_controls\": [\"progressbar\"]"));
    assert!(style_reuse_gate.contains("blocking_missing_style_control_evidence"));
    assert!(style_reuse_gate.contains("\"requested_control_style_ready\": true"));
}

#[test]
fn gui_request_workflow_writes_progressbar_when_style_evidence_exists() {
    let root = unique_temp_dir("gui-request-workflow-control-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("progress_style.gui"),
        "guiTypes = { containerWindowType = { name = \"progress_style_window\" progressbarType = { name = \"industrial_progress\" } buttonType = { name = \"progress_refresh_button\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业进度条GUI，显示生产进度，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "progress_evidence_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let style_reuse_gate = read_utf8_lossy(&output_dir.join("gui_style_reuse_gate.json")).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("progress_evidence_panel_window.gui"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("component:progress_action"));
    assert!(report.contains("\"control_support_matrix\""));
    assert!(report.contains("\"requested_control_support\""));
    assert!(report.contains("\"status\": \"resolved_same_control_style_evidence\""));
    assert!(report.contains("control_type:progressbar:"));
    assert!(report.contains("interface/progress_style.gui:line1"));
    assert!(style_reuse_gate.contains("\"requested_control_support_summary\""));
    assert!(style_reuse_gate.contains("\"requested_control_blockers\": 0"));
    assert!(style_reuse_gate.contains("\"requested_controls\": [\"progressbar\"]"));
    assert!(style_reuse_gate.contains("resolved_same_control_style_evidence"));
    assert!(style_reuse_gate.contains("\"requested_control_style_ready\": true"));
    assert!(!report.contains("missing_style_control_evidence:progressbar"));
    assert!(intent.contains("type: progressbar"));
    assert!(interface.contains("progressbarType"));
    assert!(interface.contains("name = \"progress_evidence_panel_progress\""));
}

#[test]
fn gui_request_workflow_blocks_missing_parent_component_template() {
    let root = unique_temp_dir("gui-request-workflow-missing-component-template");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("list_only_style.gui"),
        "guiTypes = { containerWindowType = { name = \"list_only_window\" listboxType = { name = \"style_list\" } scrollbarType = { name = \"style_scroll\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业项目独立GUI：左侧列表：工业项目，右侧详情面板：选择项目后显示详情，需要分页上一页下一页，并带刷新按钮"
            .to_string(),
        "--prefix".to_string(),
        "missing_component_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"component_template_plan\""));
    assert!(report.contains("\"status\": \"requested_components_missing_parent_style\""));
    assert!(report.contains("missing_parent_gui_component_template:component:list_detail"));
    assert!(report.contains("missing_parent_gui_component_template:component:list_detail_scroll"));
    assert!(report.contains("missing_parent_gui_component_template:component:pagination_buttons"));
    assert!(report.contains("\"kind\": \"gui_component_template\""));
    assert!(report.contains("available_component_template:component:list_scroll"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
}

#[test]
fn gui_request_workflow_blocks_nested_localisation_placeholder_inside_color() {
    let root = unique_temp_dir("gui-request-workflow-nested-loc-placeholder");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个公告独立GUI，文案：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国成立，并带刷新按钮"
            .to_string(),
        "--prefix".to_string(),
        "nested_loc_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("unresolved_gui_placeholder:中共旗子"));
    assert!(report.contains("unresolved_gui_placeholder:中华人民共和国"));
    assert!(report.contains("unresolved_gui_placeholder:中共领导人"));
    assert!(report.contains("country/cosmetic tag alias evidence"));
    assert!(report.contains("\"kind\": \"placeholder\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
}

#[test]
fn gui_request_workflow_blocks_slider_with_style_evidence_until_writer_exists() {
    let root = unique_temp_dir("gui-request-workflow-slider-writer-missing");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("slider_style.gui"),
        "guiTypes = { containerWindowType = { name = \"slider_style_window\" sliderType = { name = \"tax_slider\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个经济GUI，滑块：税率，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "slider_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let related = read_utf8_lossy(&output_dir.join("gui_related_code_context.json")).unwrap();
    let contract = read_utf8_lossy(&output_dir.join("gui_ai_context_contract.json")).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("interface").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"requested_control_support\""));
    assert!(report.contains("\"intent_type\": \"slider\""));
    assert!(report.contains("\"clausewitz_type\": \"sliderType\""));
    assert!(report.contains("\"writer_supported\": false"));
    assert!(report.contains("\"status\": \"blocking_writer_missing\""));
    assert!(report.contains("unsupported_gui_control_request:slider"));
    assert!(report.contains("control_type:slider:"));
    assert!(report.contains("interface/slider_style.gui:line1"));
    assert!(report.contains("\"rule\": \"writer_missing_do_not_fallback_to_button\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("sliderType ="));
    assert!(related.contains("\"kind\": \"gui_control_type\""));
    assert!(related.contains("\"retrieval_status\": \"source_snippets_ready\""));
    assert!(related.contains("parent_mod_gui_control_type:slider"));
    assert!(contract.contains("\"requested_control_support\""));
    assert!(contract.contains("Add a dedicated `slider` writer"));
}

#[test]
fn gui_request_workflow_blocks_checkbox_without_style_evidence() {
    let root = unique_temp_dir("gui-request-workflow-checkbox-no-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业设置GUI，复选框：启用工业动员，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "checkbox_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("missing_style_control_evidence:checkbox"));
    assert!(report.contains("writer_control_type:checkboxType"));
    assert!(report.contains("\"intent_type\": \"checkbox\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("checkboxType ="));
}

#[test]
fn gui_request_workflow_writes_checkbox_when_style_evidence_exists() {
    let root = unique_temp_dir("gui-request-workflow-checkbox-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("checkbox_style.gui"),
        "guiTypes = { containerWindowType = { name = \"checkbox_style_window\" checkboxType = { name = \"industrial_checkbox\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业设置GUI，复选框：启用工业动员，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "checkbox_evidence_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("checkbox_evidence_panel_window.gui"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("control_type:checkbox:"));
    assert!(report.contains("interface/checkbox_style.gui:line1"));
    assert!(intent.contains("type: checkbox"));
    assert!(intent.contains("localisation: 启用工业动员，并带一个刷新按钮"));
    assert!(interface.contains("checkboxType"));
    assert!(interface.contains("name = \"checkbox_evidence_panel_checkbox\""));
}

#[test]
fn gui_request_workflow_blocks_listbox_without_style_evidence() {
    let root = unique_temp_dir("gui-request-workflow-listbox-no-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业项目GUI，列表：工业项目，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "listbox_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("missing_style_control_evidence:listbox"));
    assert!(report.contains("writer_control_type:listboxType"));
    assert!(report.contains("\"intent_type\": \"listbox\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("listboxType ="));
}

#[test]
fn gui_request_workflow_writes_listbox_and_scrollbar_when_style_evidence_exists() {
    let root = unique_temp_dir("gui-request-workflow-listbox-scrollbar-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("listbox_style.gui"),
        "guiTypes = { containerWindowType = { name = \"listbox_style_window\" listboxType = { name = \"industrial_list\" } scrollbarType = { name = \"industrial_scroll\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业项目GUI\n列表：工业项目\n滚动条：项目滚动\n并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "listbox_scroll_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("listbox_scroll_panel_window.gui"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(apply_report.contains("\"interface_layout_issue_count\": 0"));
    assert!(report.contains("control_type:listbox:"));
    assert!(report.contains("control_type:scrollbar:"));
    assert!(report.contains("interface/listbox_style.gui:line1"));
    assert!(intent.contains("type: listbox"));
    assert!(intent.contains("type: scrollbar"));
    assert!(intent.contains("localisation: 工业项目"));
    assert!(intent.contains("localisation: 项目滚动"));
    assert!(interface.contains("listboxType"));
    assert!(interface.contains("scrollbarType"));
    assert!(interface.contains("name = \"listbox_scroll_panel_listbox\""));
    assert!(interface.contains("name = \"listbox_scroll_panel_scrollbar\""));
}

#[test]
fn gui_request_workflow_generates_list_detail_pagination_intent_from_user_text() {
    let root = unique_temp_dir("gui-request-workflow-list-detail-pagination");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("list_detail_style.gui"),
        "guiTypes = { containerWindowType = { name = \"list_detail_style_window\" listboxType = { name = \"style_list\" } scrollbarType = { name = \"style_scroll\" } instantTextBoxType = { name = \"style_detail_text\" } buttonType = { name = \"style_prev_page_button\" } buttonType = { name = \"style_next_page_button\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个工业项目独立GUI：左侧列表：工业项目，右侧详情面板：选择项目后显示详情，需要分页上一页下一页，并带刷新按钮"
            .to_string(),
        "--prefix".to_string(),
        "list_detail_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("list_detail_panel_window.gui"),
    )
    .unwrap();
    let effects = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_effects")
            .join("list_detail_panel_gui.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"component_template_plan\""));
    assert!(report.contains("\"status\": \"selected_parent_component_templates\""));
    assert!(report.contains("component:list_detail_scroll"));
    assert!(report.contains("component:pagination_buttons"));
    assert!(report.contains("control_type:listbox:"));
    assert!(report.contains("control_type:scrollbar:"));
    assert!(apply_report.contains("\"interface_layout_issue_count\": 0"));
    assert!(intent.contains("type: listbox"));
    assert!(intent.contains("type: scrollbar"));
    assert!(intent.contains("type: text"));
    assert!(intent.contains("id: list_detail_panel_detail_text"));
    assert!(intent.contains("id: list_detail_panel_prev_page_button"));
    assert!(intent.contains("id: list_detail_panel_next_page_button"));
    assert!(intent.contains("x: 350"));
    assert!(intent.contains("width: 220"));
    assert!(intent.contains("y: 330"));
    assert!(intent.contains("height: 220"));
    assert!(interface.contains("name = \"list_detail_panel_listbox\""));
    assert!(interface.contains("name = \"list_detail_panel_scrollbar\""));
    assert!(interface.contains("name = \"list_detail_panel_detail_text\""));
    assert!(interface.contains("name = \"list_detail_panel_prev_page_button\""));
    assert!(interface.contains("name = \"list_detail_panel_next_page_button\""));
    assert!(interface.contains("maxWidth = 220"));
    assert!(interface.contains("maxHeight = 220"));
    assert!(interface.contains("position = { x = 40 y = 330 }"));
    assert!(effects.contains("prev_list_detail_panel_page = {"));
    assert!(effects.contains("next_list_detail_panel_page = {"));
    assert!(!interface.contains("\n\t\t\trows ="));
}

#[test]
fn gui_request_workflow_blocks_editbox_without_style_evidence() {
    let root = unique_temp_dir("gui-request-workflow-editbox-no-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个搜索GUI，输入框：搜索关键词，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "editbox_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("missing_style_control_evidence:editbox"));
    assert!(report.contains("writer_control_type:editBoxType"));
    assert!(report.contains("\"intent_type\": \"editbox\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("editBoxType ="));
}

#[test]
fn gui_request_workflow_writes_editbox_gridbox_and_dropdown_when_style_evidence_exists() {
    let root = unique_temp_dir("gui-request-workflow-form-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("form_style.gui"),
        "guiTypes = { containerWindowType = { name = \"form_style_window\" editBoxType = { name = \"search_box\" } gridBoxType = { name = \"result_grid\" } dropDownBoxType = { name = \"filter_dropdown\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个搜索筛选GUI\n输入框：搜索关键词\n网格：搜索结果\n下拉框：筛选类型\n并带一个刷新按钮"
            .to_string(),
        "--prefix".to_string(),
        "form_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let interface =
        read_utf8_lossy(&target.join("interface").join("form_panel_window.gui")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("control_type:editbox:"));
    assert!(report.contains("control_type:gridbox:"));
    assert!(report.contains("control_type:dropdown:"));
    assert!(report.contains("interface/form_style.gui:line1"));
    assert!(intent.contains("type: editbox"));
    assert!(intent.contains("type: gridbox"));
    assert!(intent.contains("type: dropdown"));
    assert!(intent.contains("localisation: 搜索关键词"));
    assert!(intent.contains("localisation: 搜索结果"));
    assert!(intent.contains("localisation: 筛选类型"));
    assert!(interface.contains("editBoxType"));
    assert!(interface.contains("gridBoxType"));
    assert!(interface.contains("dropDownBoxType"));
    assert!(interface.contains("name = \"form_panel_editbox\""));
    assert!(interface.contains("name = \"form_panel_gridbox\""));
    assert!(interface.contains("name = \"form_panel_dropdown\""));
}

#[test]
fn gui_request_workflow_blocks_overlapping_without_style_evidence() {
    let root = unique_temp_dir("gui-request-workflow-overlap-no-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个层叠GUI，重叠元素：政策卡片，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "overlap_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("missing_style_control_evidence:overlapping"));
    assert!(report.contains("writer_control_type:overlappingElementsBoxType"));
    assert!(report.contains("\"intent_type\": \"overlapping\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("overlappingElementsBoxType ="));
}

#[test]
fn gui_request_workflow_writes_overlapping_when_style_evidence_exists() {
    let root = unique_temp_dir("gui-request-workflow-overlap-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("overlap_style.gui"),
        "guiTypes = { containerWindowType = { name = \"overlap_style_window\" overlappingElementsBoxType = { name = \"policy_cards\" } } }\n",
    )
    .unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个层叠GUI，重叠元素：政策卡片，并带一个刷新按钮".to_string(),
        "--prefix".to_string(),
        "overlap_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let interface =
        read_utf8_lossy(&target.join("interface").join("overlap_panel_window.gui")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("control_type:overlapping:"));
    assert!(report.contains("interface/overlap_style.gui:line1"));
    assert!(intent.contains("type: overlapping"));
    assert!(intent.contains("localisation: 政策卡片，并带一个刷新按钮"));
    assert!(interface.contains("overlappingElementsBoxType"));
    assert!(interface.contains("name = \"overlap_panel_overlapping\""));
}

#[test]
fn gui_request_workflow_blocks_unsupported_button_effect_without_silent_refresh() {
    let root = unique_temp_dir("gui-request-workflow-unsupported-button-effect");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面\n按钮效果：add_political_power = 50\n刷新工业数据".to_string(),
        "--prefix".to_string(),
        "button_effect_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_effects").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"action_intent\""));
    assert!(report.contains("\"status\": \"blocking_requires_scripted_effect_evidence\""));
    assert!(report.contains("\"id\": \"action_intent\""));
    assert!(report.contains("unsupported_gui_action_request"));
    assert!(report.contains("\"kind\": \"gui_action_effect\""));
    assert!(report.contains("supported_action_shell:open_close_refresh_only"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("refresh_button_effect_panel_gui"));
}

#[test]
fn gui_request_workflow_blocks_unknown_gui_kind_without_generic_candidates() {
    let root = unique_temp_dir("gui-request-workflow-unknown-kind");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "alien_panel".to_string(),
        "--prefix".to_string(),
        "unknown_kind_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"objective_acceptance\""));
    assert!(report.contains("\"id\": \"structured_intent\""));
    assert!(report.contains("\"id\": \"structured_intent\", \"requirement\": \"Natural-language GUI request produced hoi4skill.gui_intent.v1 fields.\", \"ok\": false"));
    assert!(report.contains("\"id\": \"ai_context_contract\""));
    assert!(report.contains("\"id\": \"no_guessed_code_saved\""));
    assert!(report.contains("\"id\": \"blocking_report\""));
    assert!(report.contains("unknown_gui_kind:alien_panel"));
    assert!(report.contains("\"role\": \"gui_kind_candidate\""));
    assert!(report.contains("unknown_gui_kind_requires_supported_writer"));
    assert!(report.contains("standalone, topbar_mount, decision_attached, or map_window"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(!report.contains("\"role\": \"scripted_gui\""));
    assert!(!report.contains("\"role\": \"interface_gui\""));
    assert!(!report.contains("buttonType ="));
}

#[test]
fn gui_request_workflow_blocks_missing_style_family_without_generic_candidates() {
    let root = unique_temp_dir("gui-request-workflow-missing-style-family");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(
        game_root
            .join("common")
            .join("decisions")
            .join("categories"),
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("decisions")
            .join("categories")
            .join("cats.txt"),
        "known_decision_category = { icon = GFX_decision_generic_industry }\n",
    )
    .unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议附属工业面板，决议分类：known_decision_category，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--prefix".to_string(),
        "missing_style_family_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    assert!(output_dir.join("gui_intent.md").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"apply_blocked\""));
    assert!(report.contains("\"role\": \"apply_gui_evidence_required\""));
    assert!(apply_report.contains("style_context_missing_decision_attached_gui_pattern"));
    assert!(!report.contains("\"role\": \"scripted_gui\""));
    assert!(!report.contains("\"role\": \"interface_gui\""));
    assert!(!report.contains("buttonType ="));
}

#[test]
fn gui_request_workflow_blocks_missing_mount_without_generic_candidates() {
    let root = unique_temp_dir("gui-request-workflow-missing-mount");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(style.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(style.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        style
            .join("common")
            .join("scripted_guis")
            .join("decision_style_gui.txt"),
        "scripted_gui = {\n\tstyle_decision_gui = {\n\t\tcontext_type = decision_category\n\t\twindow_name = \"style_decision_window\"\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        style.join("interface").join("decision_style.gui"),
        "guiTypes = { containerWindowType = { name = \"style_decision_window\" } }\n",
    )
    .unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议附属工业面板，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--prefix".to_string(),
        "missing_mount_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("unknown_decision_category_mount"));
    assert!(report.contains("\"role\": \"mount_evidence_required\""));
    assert!(report.contains("missing_gui_mount_blocks_final_code"));
    assert!(!report.contains("\"role\": \"scripted_gui\""));
    assert!(!report.contains("\"role\": \"interface_gui\""));
    assert!(!report.contains("buttonType ="));
}

#[test]
fn gui_request_workflow_blocks_unknown_widget_sprite_without_generic_gui_candidate() {
    let root = unique_temp_dir("gui-request-workflow-unknown-widget-sprite");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面，按钮图标 GFX_ai_fake_button，刷新工业数据".to_string(),
        "--prefix".to_string(),
        "unknown_sprite_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("interface").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"asset_pipeline\""));
    assert!(report.contains("\"status\": \"questions_and_todo_ready\""));
    assert!(report.contains("\"missing_sprite_count\": 1"));
    assert!(report.contains("\"id\": \"asset_pipeline\""));
    assert!(report.contains("unresolved_gui_widget_sprite:GFX_ai_fake_button"));
    assert!(report.contains("\"asset_question_count\": 1"));
    assert!(report.contains("\"asset_questions\""));
    assert!(report.contains("Provide indexed GUI button sprite `GFX_ai_fake_button`"));
    assert!(report.contains("\"asset_todo\""));
    assert!(report.contains("\"sprite\": \"GFX_ai_fake_button\""));
    assert!(report.contains("\"suggested_texturefile\": \"gfx/interface/gui/ai_fake_button.dds\""));
    assert!(report.contains("\"suggested_gfx_file\": \"interface/generated_gui_assets.gfx\""));
    assert!(report.contains("\"transparent_background\": true"));
    assert!(report.contains("\"register_command\": \"hoi4skill register-gui-asset"));
    assert!(report.contains("--sprite GFX_ai_fake_button"));
    assert!(report.contains("--texturefile gfx/interface/gui/ai_fake_button.dds"));
    assert!(report.contains("\"kind\": \"widget_sprite\""));
    assert!(report.contains("\"role\": \"gui_asset_registration_candidate\""));
    assert!(report.contains("texturefile = \\\"gfx/interface/gui/ai_fake_button.dds\\\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("buttonType ="));
    assert!(!report.contains("<verified_GFX_button_sprite>"));
}

#[test]
fn gui_request_workflow_blocks_untrusted_gui_identity_overrides_without_writing() {
    let root = unique_temp_dir("gui-request-workflow-identity-overrides");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面\nscripted_gui_id: ai_fake_gui\nwindow_name: ai_fake_window\nopen_flag: ai_fake_flag\n刷新工业数据".to_string(),
        "--prefix".to_string(),
        "identity_guard_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let resource_gate =
        read_utf8_lossy(&output_dir.join("gui_resource_resolution_gate.json")).unwrap();
    let blocked_context_gate =
        read_utf8_lossy(&output_dir.join("gui_blocked_context_gate.json")).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    assert!(!target.join("interface").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("untrusted_gui_identity_override:scripted_gui_id:ai_fake_gui"));
    assert!(report.contains("untrusted_gui_identity_override:window_name:ai_fake_window"));
    assert!(report.contains("untrusted_gui_identity_override:open_flag:ai_fake_flag"));
    assert!(report.contains("\"kind\": \"gui_generated_identity\""));
    assert!(report.contains("trusted_identity_source:--prefix"));
    assert!(report.contains("rust_writer_generates:scripted_gui_id"));
    assert!(report.contains("rust_writer_generates:window_name"));
    assert!(report.contains("rust_writer_generates:open_flag"));
    assert!(report.contains("\"role\": \"gui_identity_evidence_required\""));
    assert!(report.contains("user_or_ai_supplied_generated_gui_identity_blocks_final_code"));
    assert!(report.contains("rerun with --prefix <safe_slug>"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(!report.contains("\"role\": \"scripted_gui\""));
    assert!(!report.contains("\"role\": \"interface_gui\""));
    assert!(!report.contains("buttonType ="));
    assert!(resource_gate.contains("\"status\": \"resources_blocked_with_context\""));
    assert!(resource_gate.contains("\"blocked_resources_ready\": true"));
    assert!(blocked_context_gate.contains("\"status\": \"blocked_context_ready\""));
    assert!(blocked_context_gate.contains("\"recommended_code_safe\": true"));
}

#[test]
fn gui_request_workflow_related_context_includes_apply_blocker_source_snippets() {
    let root = unique_temp_dir("gui-request-workflow-apply-blocker-related-code");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(style.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(style.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::write(
        style
            .join("common")
            .join("scripted_guis")
            .join("style_gui.txt"),
        "scripted_gui = {\n\tstyle_standalone_gui = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"style_window\"\n\t\tvisible = { has_country_flag = open_style_gui }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        style.join("interface").join("style.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"style_window\"\n\t\tbuttonType = { name = \"style_close_button\" quadTextureSprite = \"GFX_closebutton\" buttonFont = \"Main_14_black\" }\n\t\tbuttonType = { name = \"style_refresh_button\" spriteType = \"GFX_button_123x34\" buttonFont = \"Main_14_black\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("known_buttons.gfx"),
        "spriteTypes = {\n\tspriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n\tspriteType = { name = \"GFX_other_button\" texturefile = \"gfx/interface/other_button.dds\" }\n}\n",
    )
    .unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "顶部工业面板，挂载点: top_bar，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--prefix".to_string(),
        "apply_blocker_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let related_context =
        read_utf8_lossy(&output_dir.join("gui_related_code_context.json")).unwrap();
    assert!(!target
        .join("interface")
        .join("apply_blocker_panel_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"apply_blocked\""));
    assert!(report.contains("\"role\": \"apply_gui_evidence_required\""));
    assert!(report.contains("apply_or_final_check_blockers_prevent_top_level_gui_code_candidates"));
    assert!(report.contains("gui_related_code_context.json"));
    assert!(report.contains("apply_gui_intent.json"));
    assert!(!report.contains("\"role\": \"scripted_gui\""));
    assert!(!report.contains("\"role\": \"interface_gui\""));
    assert!(!report.contains("buttonType ="));
    assert!(!report.contains("<verified_GFX_button_sprite>"));
    assert!(apply_report.contains("unknown_gui_sprite_ref:GFX_button_123x34"));
    assert!(related_context.contains("\"query\": \"GFX_button_123x34\""));
    assert!(related_context.contains("\"source\": \"apply_or_final_check_blocker\""));
    assert!(related_context.contains("\"retrieval_status\": \"source_snippets_ready\""));
    assert!(related_context.contains("sprite:GFX_other_button"));
    assert!(related_context.contains("\"relative_path\": \"interface/known_buttons.gfx\""));
    assert!(related_context.contains("\"snippet\": \"spriteType = { name = \\\"GFX_other_button\\\" texturefile = \\\"gfx/interface/other_button.dds\\\" }\""));
}

#[test]
fn gui_request_workflow_blocks_unknown_icon_widget_sprite_without_intent() {
    let root = unique_temp_dir("gui-request-workflow-unknown-icon-widget-sprite");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面\n显示图标：GFX_ai_fake_icon\n显示文本：当前状态稳定\n刷新工业数据"
            .to_string(),
        "--prefix".to_string(),
        "unknown_icon_widget_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("interface").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("unresolved_gui_widget_sprite:GFX_ai_fake_icon"));
    assert!(report.contains("Provide indexed GUI icon sprite `GFX_ai_fake_icon`"));
    assert!(report.contains("\"asset_todo\""));
    assert!(report.contains("\"sprite\": \"GFX_ai_fake_icon\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("iconType ="));
}

#[test]
fn gui_request_workflow_blocks_unknown_target_tag_without_writing_intent() {
    let root = unique_temp_dir("gui-request-workflow-unknown-target-tag");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面\n目标：ZZZ\n刷新工业数据".to_string(),
        "--prefix".to_string(),
        "unknown_target_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("unresolved_country_or_cosmetic_tag_reference:ZZZ"));
    assert!(report.contains("\"kind\": \"country_tag\""));
    assert!(report.contains("Country/cosmetic tag `ZZZ` is not indexed"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(!report.contains("buttonType ="));
}

#[test]
fn gui_request_workflow_generates_intent_and_rolls_back_failed_apply() {
    let root = unique_temp_dir("gui-request-workflow-rollback");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据".to_string(),
        "--prefix".to_string(),
        "industry_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("industry_panel_gui.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_request_workflow.v1\""));
    assert!(report.contains("\"intent_generated\": true"));
    assert!(report.contains("\"apply_error\": \"apply-gui-intent did not pass\""));
    assert!(intent.contains("schema: hoi4skill.gui_intent.v1"));
    assert!(intent.contains("id_prefix: industry_panel"));
    assert!(intent.contains("localisation: 刷新"));
    assert!(apply_report.contains("\"rollback_ok\": true"));
    assert!(apply_report.contains("\"recommended_game_code\""));
}

#[test]
fn gui_request_workflow_writes_gui_files_when_final_check_passes() {
    let root = unique_temp_dir("gui-request-workflow-success");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_success_button\" texturefile = \"gfx/interface/success_button.dds\" }\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("success_button.dds"),
        "",
    )
    .unwrap();
    fs::write(target.join("gfx").join("interface").join("close.dds"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("test_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据\n目标：TST\n按钮图标：GFX_success_button".to_string(),
        "--prefix".to_string(),
        "success_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let syntax_safety_gate =
        read_utf8_lossy(&output_dir.join("gui_syntax_safety_gate.json")).unwrap();
    let style_reuse_gate = read_utf8_lossy(&output_dir.join("gui_style_reuse_gate.json")).unwrap();
    let kind_template_gate =
        read_utf8_lossy(&output_dir.join("gui_kind_template_gate.json")).unwrap();
    let resource_resolution_gate =
        read_utf8_lossy(&output_dir.join("gui_resource_resolution_gate.json")).unwrap();
    let text_alignment_gate =
        read_utf8_lossy(&output_dir.join("gui_text_alignment_gate.json")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let blocked_context_gate =
        read_utf8_lossy(&output_dir.join("gui_blocked_context_gate.json")).unwrap();
    let unknown_blockers_gate =
        read_utf8_lossy(&output_dir.join("gui_unknown_blockers_gate.json")).unwrap();
    let visual_smoke_plan =
        read_utf8_lossy(&output_dir.join("gui_visual_smoke_plan.json")).unwrap();
    let runtime_collect_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_evidence_collect_plan.json")).unwrap();
    let goal_gate = read_utf8_lossy(&output_dir.join("gui_goal_gate.json")).unwrap();
    let explicit_goal_gate = root.join("explicit_gui_goal_gate.json");
    cmd_gui_goal_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_goal_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let explicit_resource_resolution_gate = root.join("explicit_gui_resource_resolution_gate.json");
    cmd_gui_resource_resolution_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_resource_resolution_gate
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();
    let explicit_text_alignment_gate = root.join("explicit_gui_text_alignment_gate.json");
    cmd_gui_text_alignment_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_text_alignment_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let explicit_goal_gate = read_utf8_lossy(&explicit_goal_gate).unwrap();
    let explicit_resource_resolution_gate =
        read_utf8_lossy(&explicit_resource_resolution_gate).unwrap();
    let explicit_text_alignment_gate = read_utf8_lossy(&explicit_text_alignment_gate).unwrap();
    let interface =
        read_utf8_lossy(&target.join("interface").join("success_panel_window.gui")).unwrap();
    let scripted_gui = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_guis")
            .join("success_panel_gui.txt"),
    )
    .unwrap();
    let scripted_effects = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_effects")
            .join("success_panel_gui.txt"),
    )
    .unwrap();
    let localisation = read_utf8_lossy(
        &target
            .join("localisation")
            .join("simp_chinese")
            .join("success_panel_gui_l_simp_chinese.yml"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"gui_syntax_safety_gate\""));
    assert!(report.contains("\"gui_style_reuse_gate\""));
    assert!(report.contains("\"gui_kind_template_gate\""));
    assert!(report.contains("\"gui_resource_resolution_gate\""));
    assert!(report.contains("\"gui_text_alignment_gate\""));
    assert!(report.contains("\"gui_blocked_context_gate\""));
    assert!(report.contains("\"gui_unknown_blockers_gate\""));
    assert!(report.contains("\"runtime_text_fit_matrix\""));
    assert!(report.contains("\"gui_kind\": \"standalone\""));
    assert!(report.contains("\"gui_goal_gate\""));
    assert!(report.contains("\"intent_generated\": true"));
    assert!(report.contains("\"apply_error\": null"));
    assert!(report.contains("indexed_country_tag:TST"));
    assert!(report.contains("indexed_sprite:GFX_success_button"));
    assert!(apply_report.contains("\"status\": \"applied\""));
    assert!(apply_report.contains("\"executed\": true"));
    assert!(apply_report.contains("\"output_audit_ok\": true"));
    assert!(apply_report.contains("\"output_plan_audit_ready\": true"));
    assert!(apply_report.contains("\"final_check_ok\": true"));
    assert!(apply_report.contains("\"require_ai_context_contract\": true"));
    assert!(apply_report.contains("\"ai_context_contract_report_available\": true"));
    assert!(apply_report.contains("\"ai_context_contract_ready\": true"));
    assert!(apply_report.contains("\"require_user_text_source\": true"));
    assert!(apply_report.contains("\"user_text_source_explicit\": true"));
    assert!(apply_report.contains("\"user_text_source_ready\": true"));
    assert!(apply_report.contains("\"gfx_audit_ok\": true"));
    assert!(apply_report.contains("\"text_alignment_ok\": true"));
    assert!(apply_report.contains("\"expected_visible_text_count\": 3"));
    assert!(apply_report.contains("\"text_alignment_missing_count\": 0"));
    assert!(apply_report.contains("\"strict_validation_ok\": true"));
    assert!(apply_report.contains("\"changed_files\": [\"common/scripted_guis/success_panel_gui.txt\", \"common/scripted_effects/success_panel_gui.txt\", \"interface/success_panel_window.gui\", \"localisation/simp_chinese/success_panel_gui_l_simp_chinese.yml\"]"));
    assert!(scripted_gui.contains("success_panel_gui"));
    assert!(scripted_gui.contains("parent_window_token = top_bar"));
    assert!(scripted_effects.contains("set_country_flag = open_success_panel"));
    assert!(interface.contains("spriteType = \"GFX_success_button\""));
    assert!(localisation.contains("success_panel_title:0 \"工业统计界面：刷新工业数据\""));
    assert!(localisation.contains("success_panel_desc:0"));
    assert!(localisation.contains("工业统计界面：刷新工业数据"));
    assert!(localisation.contains(":0 \"刷新\""));
    assert!(goal_gate.contains("\"schema\": \"hoi4skill.gui_goal_gate.v1\""));
    assert!(goal_gate.contains("\"status\": \"generated_ready\""));
    assert!(goal_gate.contains("\"generated_ready\": true"));
    assert!(goal_gate.contains("\"safe_blocked\": false"));
    assert!(goal_gate.contains("\"syntax_safety_ready\": true"));
    assert!(goal_gate.contains("\"apply_output_plan_audit_ready\": true"));
    assert!(goal_gate.contains("\"style_reuse_ready\": true"));
    assert!(goal_gate.contains("\"kind_template_ready\": true"));
    assert!(goal_gate.contains("\"resource_resolution_ready\": true"));
    assert!(goal_gate.contains("\"unknown_blockers_ready\": true"));
    assert!(goal_gate.contains("\"text_alignment_ready\": true"));
    assert!(goal_gate.contains("\"style_package_valid\": true"));
    assert!(syntax_safety_gate.contains("\"schema\": \"hoi4skill.gui_syntax_safety_gate.v1\""));
    assert!(syntax_safety_gate.contains("\"status\": \"syntax_safe\""));
    assert!(syntax_safety_gate.contains("\"raw_syntax_detected\": false"));
    assert!(style_reuse_gate.contains("\"schema\": \"hoi4skill.gui_style_reuse_gate.v1\""));
    assert!(style_reuse_gate.contains("\"status\": \"style_reuse_ready\""));
    assert!(style_reuse_gate.contains("\"ok\": true"));
    assert!(kind_template_gate.contains("\"schema\": \"hoi4skill.gui_kind_template_gate.v1\""));
    assert!(kind_template_gate.contains("\"kind_template_ready\": true"));
    assert!(kind_template_gate.contains("\"package_ready\": true"));
    assert!(resource_resolution_gate
        .contains("\"schema\": \"hoi4skill.gui_resource_resolution_gate.v1\""));
    assert!(resource_resolution_gate.contains("\"status\": \"resources_resolved\""));
    assert!(resource_resolution_gate.contains("\"generated_resources_ready\": true"));
    assert!(resource_resolution_gate.contains("\"blocking_count\": 0"));
    assert!(text_alignment_gate.contains("\"schema\": \"hoi4skill.gui_text_alignment_gate.v1\""));
    assert!(text_alignment_gate.contains("\"status\": \"text_aligned\""));
    assert!(text_alignment_gate.contains("\"generated_text_aligned\": true"));
    assert!(text_alignment_gate.contains("\"text_alignment_missing_count\": 0"));
    assert!(
        unknown_blockers_gate.contains("\"schema\": \"hoi4skill.gui_unknown_blockers_gate.v1\"")
    );
    assert!(unknown_blockers_gate.contains("\"unknown_blockers_ready\": true"));
    assert!(unknown_blockers_gate.contains("\"unknown_count\": 0"));
    assert!(visual_smoke_plan.contains("\"text_fit_matrix_command\""));
    assert!(visual_smoke_plan.contains("gui-runtime-text-fit-matrix"));
    assert!(runtime_collect_plan.contains("gui_runtime_text_fit_matrix.json"));
    assert!(explicit_resource_resolution_gate.contains("\"ok\": true"));
    assert!(explicit_resource_resolution_gate.contains("\"status\": \"resources_resolved\""));
    assert!(explicit_text_alignment_gate.contains("\"ok\": true"));
    assert!(explicit_text_alignment_gate.contains("\"status\": \"text_aligned\""));
    assert!(blocked_context_gate.contains("\"schema\": \"hoi4skill.gui_blocked_context_gate.v1\""));
    assert!(blocked_context_gate.contains("\"status\": \"not_required_generated_workflow\""));
    assert!(blocked_context_gate.contains("\"ok\": true"));
    assert!(explicit_goal_gate.contains("\"require_generated\": true"));
    assert!(explicit_goal_gate.contains("\"ok\": true"));
}

#[test]
fn gui_one_shot_gate_generates_gui_files_when_required() {
    let root = unique_temp_dir("gui-one-shot-gate-success");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("one_shot.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_success_button\" texturefile = \"gfx/interface/success_button.dds\" }\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("success_button.dds"),
        "",
    )
    .unwrap();
    fs::write(target.join("gfx").join("interface").join("close.dds"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("test_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(game_root.join("hoi4.exe"), "").unwrap();

    cmd_gui_one_shot_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据\n目标：TST\n按钮图标：GFX_success_button".to_string(),
        "--prefix".to_string(),
        "one_shot_panel".to_string(),
        "--country-tag".to_string(),
        "TST".to_string(),
        "--open-flag".to_string(),
        "open_one_shot_panel".to_string(),
        "--expect-log-token".to_string(),
        "one_shot_panel_window".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let delivery_report_path = output_dir.join("gui_delivery_report.json");
    let delivery_markdown_path = output_dir.join("gui_delivery_report.md");
    let report = read_utf8_lossy(&output).unwrap();
    let workflow = read_utf8_lossy(&output_dir.join("gui_request_workflow.json")).unwrap();
    let goal_gate = read_utf8_lossy(&output_dir.join("gui_goal_gate.json")).unwrap();
    let runtime_open_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_open_plan.json")).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("gui_repair_context.json")).unwrap();
    let repair_markdown = read_utf8_lossy(&output_dir.join("gui_repair_context.md")).unwrap();
    let delivery_report = read_utf8_lossy(&delivery_report_path).unwrap();
    let delivery_markdown = read_utf8_lossy(&delivery_markdown_path).unwrap();
    let runtime_runbook =
        read_utf8_lossy(&output_dir.join("gui_runtime_evidence_runbook.json")).unwrap();
    let interface =
        read_utf8_lossy(&target.join("interface").join("one_shot_panel_window.gui")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_one_shot_gate.v1\""));
    assert!(report.contains("\"status\": \"generated_ready\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"require_generated\": true"));
    assert!(report.contains("\"generated_ready\": true"));
    assert!(report.contains("\"safe_blocked\": false"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": false"));
    assert!(report.contains("\"repair_status\": \"no_repair_needed\""));
    assert!(report.contains("gui_repair_context.json"));
    assert!(report.contains("gui_repair_context.md"));
    assert!(report.contains("\"delivery_report\""));
    assert!(report.contains("gui_delivery_report.json"));
    assert!(report.contains("gui_delivery_report.md"));
    assert!(report.contains("\"user_input_contract\""));
    assert!(report.contains("\"only_user_inputs_required\": true"));
    assert!(report.contains("\"style_source_count\": 1"));
    assert!(report.contains("\"raw_clausewitz_input_authorized\": false"));
    assert!(report.contains("\"four_input_contract_audit\""));
    assert!(report.contains("\"all_four_inputs_ready\": true"));
    assert!(report.contains("\"missing_inputs\": []"));
    assert!(report.contains("\"parent_style_source_audit\""));
    assert!(report.contains("\"status\": \"parent_style_source_reusable\""));
    assert!(report.contains("\"style_template_package_valid\": true"));
    assert!(report.contains("\"style_reuse_ready\": true"));
    assert!(report.contains("\"kind_template_ready\": true"));
    assert!(report.contains("\"style_token_evidence_count\":"));
    assert!(report.contains("\"write_policy\""));
    assert!(report.contains("\"decision\": \"write_verified_generated_files\""));
    assert!(report.contains("\"final_write_permitted\": true"));
    assert!(report.contains("\"candidate_code_safe\": true"));
    assert!(report.contains("\"candidate_count\": 0"));
    assert!(report.contains("\"next_action_summary\""));
    assert!(report.contains("\"action\": \"collect_runtime_evidence\""));
    assert!(report.contains("\"candidate_code_summary\""));
    assert!(report.contains("\"status\": \"none\""));
    assert!(report.contains("\"safe_for_ai_selection\": true"));
    assert!(report.contains("\"required_sidecar_audit\""));
    assert!(report.contains("\"required_count\": 14"));
    assert!(report.contains("\"missing_count\": 0"));
    assert!(report.contains("\"invalid_count\": 0"));
    assert!(report.contains("\"id\": \"goal_gate\""));
    assert!(report.contains("\"id\": \"ai_context_contract\""));
    assert!(report.contains("\"id\": \"related_code_context\""));
    assert!(report.contains("\"id\": \"repair_context\""));
    assert!(report.contains("\"apply_summary\""));
    assert!(report.contains("\"output_audit_ok\": true"));
    assert!(report.contains("\"output_plan_audit_ready\": true"));
    assert!(report.contains("\"final_check_ok\": true"));
    assert!(report.contains("\"text_alignment_ok\": true"));
    assert!(report.contains("\"strict_validation_ok\": true"));
    assert!(report.contains("\"changed_file_count\":"));
    assert!(report.contains("common/scripted_guis/one_shot_panel_gui.txt"));
    assert!(report.contains("interface/one_shot_panel_window.gui"));
    assert!(report.contains("\"generated_file_manifest\""));
    assert!(report.contains("\"status\": \"generated_file_manifest_ready\""));
    assert!(report.contains("\"generated_manifest_ready\": true"));
    assert!(report.contains("\"scripted_gui_count\": 1"));
    assert!(report.contains("\"interface_gui_count\": 1"));
    assert!(report.contains("\"localisation_count\": 1"));
    assert!(report.contains("\"scripted_effect_count\": 1"));
    assert!(report.contains("\"action_or_mount_count\": 1"));
    assert!(report.contains("\"unclassified_count\": 0"));
    assert!(report.contains("\"written_after_final_check\": true"));
    assert!(report.contains("\"static_validation_trace\""));
    assert!(report.contains("\"decision\": \"static_gates_passed_for_generated_code\""));
    assert!(report.contains("\"generated_trace_ready\": true"));
    assert!(report.contains("\"failed_checks\": []"));
    assert!(report.contains("\"delivery_artifact_bundle\""));
    assert!(report.contains("\"status\": \"code_artifacts_ready\""));
    assert!(report.contains("\"code_artifacts_ready\": true"));
    assert!(report.contains("\"repair_artifacts_ready\": false"));
    assert!(report.contains("\"name\": \"intent\""));
    assert!(report.contains("\"name\": \"apply_report\""));
    assert!(report.contains("\"one_shot_delivery_decision\""));
    assert!(report.contains("\"status\": \"code_delivery_ready\""));
    assert!(report.contains("\"action\": \"deliver_code_and_collect_runtime_evidence\""));
    assert!(report.contains("\"code_delivery_ready\": true"));
    assert!(report.contains("\"safe_block_delivery_ready\": false"));
    assert!(report.contains("\"parent_style_ready\": true"));
    assert!(report.contains("\"runtime_mount_ready\": true"));
    assert!(report.contains("\"unknown_symbol_safety_ready\": true"));
    assert!(report.contains("\"blocking_reasons\": []"));
    assert!(report.contains("\"final_acceptance\""));
    assert!(report.contains("\"release_code_ready\": true"));
    assert!(report.contains("\"gui_output_plan_audit_ready\": true"));
    assert!(report.contains("\"safe_blocking_ready\": false"));
    assert!(report.contains("\"structured_intent_generated\": true"));
    assert!(report.contains("\"gui_files_written\": true"));
    assert!(report.contains("\"acceptance_summary\""));
    assert!(report.contains("\"decision\": \"generated_verified_code\""));
    assert!(report.contains("\"generated_file_count\": 4"));
    assert!(report.contains("\"must_not_write_guess_code\": true"));
    assert!(report.contains("\"playability_boundary\""));
    assert!(report.contains("\"status\": \"code_verified_runtime_not_proven\""));
    assert!(report.contains("\"must_not_claim_playable_without_runtime_evidence\": true"));
    assert!(report.contains("\"runtime_open_plan_summary\""));
    assert!(report.contains("\"open_plan_ready\": true"));
    assert!(report.contains("\"country_tag\": \"TST\""));
    assert!(report.contains("\"open_flag\": \"open_one_shot_panel\""));
    assert!(report.contains("\"runtime_evidence_runbook_summary\""));
    assert!(report.contains("\"runtime_automation_pack_summary\""));
    assert!(report.contains("gui_runtime_automation_pack.json"));
    assert!(report.contains("click_evidence_missing"));
    assert!(report.contains("\"runtime_command_chain_ready\": true"));
    assert!(report.contains("\"runtime_input_blocking_count\": 0"));
    assert!(report.contains("gui_runtime_evidence_runbook.json"));
    assert!(report.contains("one_shot_panel_window"));
    assert!(report.contains("open_one_shot_panel"));
    assert!(report.contains("\"runtime_mount_entry_audit\""));
    assert!(report.contains("\"status\": \"runtime_mount_entry_ready\""));
    assert!(report.contains("\"generated_mount_ready\": true"));
    assert!(report.contains("\"mount_entry_named\": true"));
    assert!(report.contains("\"open_route_named\": true"));
    assert!(report.contains("\"requested_control_support_summary\""));
    assert!(report.contains("\"requested_count\": 0"));
    assert!(report.contains("\"gate_readiness_summary\""));
    assert!(report.contains("\"decision\": \"final_code_verified_static_write\""));
    assert!(report.contains("\"final_code_write_allowed\": true"));
    assert!(report.contains("\"missing_required_sidecars\": []"));
    assert!(report.contains("\"invalid_required_sidecars\": []"));
    assert!(report.contains("\"must_not_save_guess_code\": false"));
    assert!(report.contains("\"objective_requirement_matrix\""));
    assert!(report.contains("\"static_generation_ready\": true"));
    assert!(report.contains("\"safe_block_ready\": false"));
    assert!(report.contains("\"blocking_count\": 0"));
    assert!(report.contains("\"id\": \"structured_intent\""));
    assert!(report.contains("\"id\": \"gui_files_written\""));
    assert!(report.contains("\"id\": \"style_reuse\""));
    assert!(report.contains("\"id\": \"resource_resolution\""));
    assert!(report.contains("\"id\": \"strict_code_index\""));
    assert!(report.contains("\"id\": \"gui_output_audit\""));
    assert!(report.contains("\"id\": \"runtime_boundary\""));
    assert!(report.contains("\"evidence_paths\""));
    assert!(report.contains("gui_runtime_launch_plan.json"));
    assert!(report.contains("gui_runtime_open_plan.json"));
    assert!(report.contains("gui_runtime_runner.json"));
    assert!(report.contains("gui_runtime_evidence_collect_plan.json"));
    assert!(report.contains("\"name\": \"style_template_package\""));
    assert!(report.contains(
        "\"schema\": \"hoi4skill.gui_style_template_package.v1\", \"status\": \"written\", \"ok\": true"
    ));
    assert!(report.contains("\"name\": \"kind_template\""));
    assert!(report.contains("\"name\": \"unknown_blockers\""));
    assert!(report.contains("\"name\": \"delivery_report_markdown\""));
    assert!(report.contains("\"schema\": \"markdown\""));
    assert!(report.contains("\"status\": \"written\""));
    assert!(report.contains("\"name\": \"runtime_evidence_runbook\""));
    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_runbook.v1\""));
    assert!(report.contains("\"name\": \"runtime_launch_plan\""));
    assert!(report.contains("\"name\": \"runtime_open_plan\""));
    assert!(report.contains("\"name\": \"runtime_runner\""));
    assert!(runtime_runbook.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_runbook.v1\""));
    assert!(runtime_runbook.contains("\"status\": \"runtime_evidence_optional\""));
    assert!(runtime_runbook.contains("\"runtime_evidence_ready\": false"));
    assert!(runtime_runbook.contains("gui-runtime-smoke-executor"));
    assert!(runtime_runbook.contains("gui-runtime-automation-pack"));
    assert!(runtime_runbook.contains("gui-runtime-evidence-collect"));
    assert!(runtime_runbook.contains("gui-runtime-one-shot-gate"));
    assert!(runtime_runbook.contains("gui-delivery-report"));
    assert!(
        runtime_runbook.contains("This runbook is an execution plan; it is not runtime evidence.")
    );
    assert!(report.contains("\"goal_checks\""));
    assert!(report.contains("\"apply_output_plan_audit_ready\": true"));
    assert!(report.contains("\"apply_written_after_final_check\": true"));
    assert!(report.contains("\"mount_audit_ok\": true"));
    assert!(report.contains("\"resource_resolution_ready\": true"));
    assert!(report.contains("\"goal_changed_files\""));
    assert!(report.contains("\"next_commands\""));
    assert!(report.contains("gui-goal-gate --workflow-dir"));
    assert!(report.contains("gui-delivery-report --workflow-dir"));
    assert!(report.contains("--one-shot"));
    assert!(report.contains("one_shot.json"));
    assert!(report.contains("--require-generated --require-passed"));
    assert!(report.contains("apply_gui_intent.json"));
    assert!(report.contains("gui_mount_audit.json"));
    assert!(report.contains("gui_ai_context_contract.json"));
    assert!(report.contains("gui_related_code_context.json"));
    assert!(report.contains("gui_style_reuse_gate.json"));
    assert!(report.contains("gui_resource_resolution_gate.json"));
    assert!(report.contains("gui_text_alignment_gate.json"));
    assert!(report.contains("gui_blocked_context_gate.json"));
    assert!(report.contains("gui-repair-loop --workflow-dir"));
    assert!(report.contains("\"resource_resolution\""));
    assert!(report.contains("indexed_country_tag:TST"));
    assert!(report.contains("indexed_sprite:GFX_success_button"));
    assert!(workflow.contains("\"status\": \"applied\""));
    assert!(runtime_open_plan.contains("\"schema\": \"hoi4skill.gui_runtime_open_plan.v1\""));
    assert!(runtime_open_plan.contains("\"open_plan_ready\": true"));
    assert!(runtime_open_plan.contains("\"mount_index_ready\": true"));
    assert!(runtime_open_plan.contains("\"country_tag\": \"TST\""));
    assert!(runtime_open_plan.contains("\"open_flag\": \"open_one_shot_panel\""));
    assert!(runtime_open_plan.contains("one_shot_panel_window"));
    assert!(runtime_open_plan.contains("open_one_shot_panel"));
    assert!(goal_gate.contains("\"require_generated\": true"));
    assert!(goal_gate.contains("\"generated_ready\": true"));
    assert!(goal_gate.contains("\"apply_output_plan_audit_ready\": true"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(repair_context.contains("\"status\": \"no_repair_needed\""));
    assert!(repair_context.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(repair_markdown.contains("AI output forbidden"));
    assert!(delivery_report.contains("\"schema\": \"hoi4skill.gui_delivery_report.v1\""));
    assert!(delivery_report.contains("\"status\": \"code_delivery_ready\""));
    assert!(delivery_report.contains("\"delivery_ready\": true"));
    assert!(delivery_report.contains("\"code_delivery_ready\": true"));
    assert!(delivery_report.contains("\"static_hard_gates_ready\": true"));
    assert!(delivery_report.contains("\"style_reuse_ready\": true"));
    assert!(delivery_report.contains("\"resource_resolution_ready\": true"));
    assert!(delivery_report.contains("\"text_alignment_ready\": true"));
    assert!(delivery_report.contains("\"output_plan_audit_ready\": true"));
    assert!(delivery_report.contains("\"strict_code_index_ready\": true"));
    assert!(delivery_report.contains("\"playable_delivery_ready\": false"));
    assert!(delivery_report.contains("\"must_not_claim_playable\": true"));
    assert!(delivery_markdown.contains("code_delivery_ready: `true`"));
    assert!(delivery_markdown.contains("static_hard_gates_ready: `true`"));
    assert!(delivery_markdown.contains("output_plan_audit_ready: `true`"));
    assert!(interface.contains("spriteType = \"GFX_success_button\""));
}

#[test]
fn gui_one_shot_gate_require_playable_blocks_without_runtime_evidence() {
    let fixture = write_gui_one_shot_success_fixture("gui-one-shot-require-playable-blocks");
    let mut args = gui_one_shot_success_args(&fixture);
    args.push("--require-playable".to_string());
    args.push("--require-passed".to_string());

    let err = cmd_gui_one_shot_gate(&args).unwrap_err().to_string();
    let report = read_utf8_lossy(&fixture.output).unwrap();
    let delivery = read_utf8_lossy(&fixture.output_dir.join("gui_delivery_report.json")).unwrap();
    let runtime_runbook =
        read_utf8_lossy(&fixture.output_dir.join("gui_runtime_evidence_runbook.json")).unwrap();
    fs::remove_dir_all(&fixture.root).unwrap();

    assert_eq!(err, "gui-one-shot-gate did not pass");
    assert!(report.contains("\"require_playable\": true"));
    assert!(report.contains("\"status\": \"runtime_delivery_not_ready\""));
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"delivery_ready\": false"));
    assert!(report.contains("runtime_delivery_ready_required"));
    assert!(report.contains("\"runtime_evidence_runbook_summary\""));
    assert!(report.contains("\"runtime_command_chain_ready\": true"));
    assert!(delivery.contains("\"require_playable\": true"));
    assert!(delivery.contains("\"delivery_ready\": false"));
    assert!(delivery.contains("runtime_one_shot_required_for_playable_delivery"));
    assert!(runtime_runbook.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_runbook.v1\""));
    assert!(runtime_runbook.contains("\"status\": \"runtime_evidence_required\""));
    assert!(runtime_runbook.contains("\"require_playable\": true"));
    assert!(runtime_runbook.contains("\"runtime_evidence_ready\": false"));
    assert!(runtime_runbook.contains("\"runtime_command_chain_ready\": true"));
    assert!(runtime_runbook.contains("gui-runtime-one-shot-gate"));
    assert!(runtime_runbook.contains("gui-delivery-report"));
    assert!(runtime_runbook
        .contains("Do not claim playable_delivery_ready until gui-runtime-one-shot-gate passes."));
}

#[test]
fn gui_one_shot_gate_require_playable_accepts_ready_runtime_one_shot() {
    let fixture = write_gui_one_shot_success_fixture("gui-one-shot-require-playable-ready");
    let runtime_dir = fixture.root.join("runtime");
    fs::create_dir_all(&runtime_dir).unwrap();
    let runtime_one_shot = runtime_dir.join("gui_runtime_one_shot_gate.json");
    fs::write(
        &runtime_one_shot,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"status\": \"playable_ready\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"open_plan_gate_ready\": true,\n  \"text_fit_matrix_ready\": true,\n  \"repair_context_ready\": false\n}\n",
    )
    .unwrap();
    let mut args = gui_one_shot_success_args(&fixture);
    args.push("--require-playable".to_string());
    args.push("--runtime-one-shot".to_string());
    args.push(runtime_one_shot.to_string_lossy().to_string());
    args.push("--require-passed".to_string());

    cmd_gui_one_shot_gate(&args).unwrap();
    let report = read_utf8_lossy(&fixture.output).unwrap();
    let delivery = read_utf8_lossy(&fixture.output_dir.join("gui_delivery_report.json")).unwrap();
    fs::remove_dir_all(&fixture.root).unwrap();

    assert!(report.contains("\"require_playable\": true"));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"delivery_ready\": true"));
    assert!(report.contains("\"playable_delivery_ready\": true"));
    assert!(delivery.contains("\"status\": \"playable_delivery_ready\""));
    assert!(delivery.contains("\"delivery_ready\": true"));
    assert!(delivery.contains("\"playable_delivery_ready\": true"));
}

#[test]
fn gui_one_shot_gate_probe_cleanup_restores_existing_and_deletes_probe_files() {
    let fixture = write_gui_one_shot_success_fixture("gui-one-shot-probe-cleanup");
    let existing_interface = fixture
        .target
        .join("interface")
        .join("one_shot_panel_window.gui");
    fs::write(&existing_interface, "preexisting user gui\n").unwrap();
    let mut args = gui_one_shot_success_args(&fixture);
    args.push("--probe-cleanup".to_string());
    args.push("--force".to_string());
    args.push("--require-passed".to_string());

    cmd_gui_one_shot_gate(&args).unwrap();

    let report = read_utf8_lossy(&fixture.output).unwrap();
    let cleanup = read_utf8_lossy(&fixture.output_dir.join("gui_probe_cleanup.json")).unwrap();
    let restored_interface = read_utf8_lossy(&existing_interface).unwrap();
    let scripted_gui = fixture
        .target
        .join("common")
        .join("scripted_guis")
        .join("one_shot_panel_gui.txt");
    let scripted_effect = fixture
        .target
        .join("common")
        .join("scripted_effects")
        .join("one_shot_panel_gui.txt");
    let loc = fixture
        .target
        .join("localisation")
        .join("simp_chinese")
        .join("one_shot_panel_gui_l_simp_chinese.yml");
    let staging = fixture
        .target
        .join(".hoi4skill")
        .join("gui_staging")
        .join("one_shot_panel_gui");

    assert!(report.contains("\"probe_cleanup_summary\""));
    assert!(report.contains("\"status\": \"cleaned\""));
    assert!(report.contains("\"requested\": true"));
    assert!(report.contains("\"blocker_count\": 0"));
    assert!(cleanup.contains("\"schema\": \"hoi4skill.gui_probe_cleanup.v1\""));
    assert!(cleanup.contains("\"ok\": true"));
    assert!(cleanup.contains("\"skipped_count\": 0"));
    assert!(cleanup.contains("interface/one_shot_panel_window.gui"));
    assert!(cleanup.contains("common/scripted_guis/one_shot_panel_gui.txt"));
    assert_eq!(restored_interface, "preexisting user gui\n");
    assert!(!scripted_gui.exists());
    assert!(!scripted_effect.exists());
    assert!(!loc.exists());
    assert!(!staging.exists());
    fs::remove_dir_all(&fixture.root).unwrap();
}

#[test]
fn gui_runtime_evidence_runbook_writes_runtime_command_chain() {
    let root = unique_temp_dir("gui-runtime-evidence-runbook");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("custom_runbook.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"window_name\": \"chen_duxiu_window\",\n  \"country_tag\": \"CHI\",\n  \"open_flag\": \"open_chen_duxiu_window\",\n  \"click_target\": \"chen_duxiu_confirm_button\"\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_evidence_runbook(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_runbook.v1\""));
    assert!(report.contains("\"status\": \"runtime_evidence_required\""));
    assert!(report.contains("\"require_playable\": true"));
    assert!(report.contains("\"runtime_evidence_ready\": false"));
    assert!(report.contains("\"runtime_command_chain_ready\": true"));
    assert!(report.contains("\"runtime_input_blocking_count\": 0"));
    assert!(report.contains("\"window_name\": \"chen_duxiu_window\""));
    assert!(report.contains("\"country_tag\": \"CHI\""));
    assert!(report.contains("\"open_flag\": \"open_chen_duxiu_window\""));
    assert!(report.contains("\"click_target\": \"chen_duxiu_confirm_button\""));
    assert!(report.contains("\"runtime_evidence_manifest\""));
    assert!(report.contains("gui-runtime-smoke-executor"));
    assert!(report.contains("gui-runtime-evidence-collect"));
    assert!(report.contains("gui-runtime-evidence-manifest"));
    assert!(report.contains("gui-runtime-one-shot-gate"));
    assert!(report.contains("gui-delivery-report"));
    assert!(report.contains("gui_runtime_evidence_manifest.json"));
    assert!(report.contains("This runbook is an execution plan; it is not runtime evidence."));
}

#[test]
fn gui_runtime_evidence_runbook_keeps_null_open_plan_fields_as_placeholders() {
    let root = unique_temp_dir("gui-runtime-evidence-runbook-null-fields");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"country_tag\": null,\n  \"window_name\": \"probe_window\",\n  \"open_flag\": null,\n  \"click_target\": \"probe_button\",\n  \"candidate_country_tags\": [\"CHI@history/countries/CHI.txt\"],\n  \"objective_acceptance\": [{\"id\": \"country_context\", \"evidence\": \"country_tag\"}]\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_evidence_runbook(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&workflow_dir.join("gui_runtime_evidence_runbook.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"runtime_command_chain_ready\": true"));
    assert!(report.contains("\"runtime_input_blocking_count\": 0"));
    assert!(report.contains("\"country_tag\": null"));
    assert!(report.contains("\"open_flag\": null"));
    assert!(report.contains("gui-runtime-evidence-manifest"));
    assert!(!report.contains("--country-tag <TAG>"));
    assert!(!report.contains("--open-flag <opened flag>"));
    assert!(!report.contains("--country-tag country_tag"));
    assert!(!report.contains("--country-tag window_name"));
    assert!(!report.contains("--country-tag CHI@history/countries/CHI.txt"));
}

#[test]
fn gui_runtime_evidence_runbook_require_passed_blocks_missing_runtime_route() {
    let root = unique_temp_dir("gui-runtime-evidence-runbook-blocks-route");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"require_country\": true,\n  \"country_tag\": null,\n  \"window_name\": \"probe_window\",\n  \"open_flag\": null,\n  \"click_target\": null\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_evidence_runbook(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&workflow_dir.join("gui_runtime_evidence_runbook.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(
        err,
        "gui-runtime-evidence-runbook command chain is not ready"
    );
    assert!(report.contains("\"status\": \"runtime_evidence_inputs_blocked\""));
    assert!(report.contains("\"runtime_command_chain_ready\": false"));
    assert!(report.contains("country_tag_required_missing"));
    assert!(report.contains("open_route_missing"));
    assert!(report.contains("click_target_missing"));
    assert!(report.contains("\"country_tag\": null"));
    assert!(!report.contains("--country-tag <TAG>"));
}

#[test]
fn gui_runtime_automation_pack_blocks_without_click_evidence() {
    let root = unique_temp_dir("gui-runtime-automation-pack-blocked");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_runtime_automation_pack.json");
    let script = workflow_dir.join("gui_runtime_automation_pack.ps1");
    let evidence_input = workflow_dir.join("gui_runtime_evidence_input.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_launch_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"window_name\": \"test_window\",\n  \"open_flag\": \"open_test_window\",\n  \"click_target\": \"test_button\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_runner.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_automation_pack(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--script-output".to_string(),
        script.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let script_text = read_utf8_lossy(&script).unwrap();
    let evidence_template = read_utf8_lossy(&evidence_input).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-automation-pack did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_automation_pack.v1\""));
    assert!(report.contains("\"status\": \"automation_blocked\""));
    assert!(report.contains("\"automation_ready\": false"));
    assert!(report.contains("\"evidence_input_ready\": false"));
    assert!(report.contains("gui_runtime_evidence_input.json"));
    assert!(report.contains("click_evidence_missing"));
    assert!(script_text.contains("automation_ready=false"));
    assert!(script_text.contains("evidence-input-template"));
    assert!(script_text.contains("# blocker: click_evidence_missing"));
    assert!(evidence_template.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_input.v1\""));
    assert!(evidence_template.contains("\"status\": \"needs_evidence\""));
    assert!(evidence_template.contains("\"click_evidence\": \"\""));
}

#[test]
fn gui_runtime_automation_pack_writes_ready_command_chain_and_script() {
    let root = unique_temp_dir("gui-runtime-automation-pack-ready");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    let runtime_dir = workflow_dir.join("runtime");
    let output = workflow_dir.join("gui_runtime_automation_pack.json");
    let script = workflow_dir.join("gui_runtime_automation_pack.ps1");
    let evidence_input_template = workflow_dir.join("gui_runtime_evidence_input.json");
    let screenshot = runtime_dir.join("gui.png");
    let baseline = runtime_dir.join("baseline.log");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_launch_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"window_name\": \"test_window\",\n  \"country_tag\": \"TST\",\n  \"open_flag\": \"open_test_window\",\n  \"click_target\": \"test_button\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_runner.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_automation_pack(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-output-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--click-evidence".to_string(),
        "test_button clicked and state changed".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--script-output".to_string(),
        script.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let script_text = read_utf8_lossy(&script).unwrap();
    let evidence_template = read_utf8_lossy(&evidence_input_template).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"automation_ready\""));
    assert!(report.contains("\"automation_ready\": true"));
    assert!(report.contains("\"command_chain_ready\": true"));
    assert!(report.contains("\"evidence_input_ready\": true"));
    assert!(report.contains("\"click_evidence_supplied\": true"));
    assert!(report.contains("\"blocker_count\": 0"));
    assert!(report.contains("gui-runtime-smoke-executor"));
    assert!(report.contains("gui-runtime-evidence-collect"));
    assert!(report.contains("gui-runtime-evidence-manifest"));
    assert!(report.contains("gui-runtime-one-shot-gate"));
    assert!(report.contains("gui-delivery-report"));
    assert!(report.contains("gui_runtime_evidence_manifest.json"));
    assert!(report.contains("gui_runtime_evidence_input.json"));
    assert!(script_text.contains("& $Hoi4skill 'gui-runtime-smoke-executor'"));
    assert!(script_text.contains("'--click-evidence' 'test_button clicked and state changed'"));
    assert!(script_text.contains("if ($LASTEXITCODE -ne 0)"));
    assert!(evidence_template.contains("\"status\": \"ready\""));
    assert!(
        evidence_template.contains("\"click_evidence\": \"test_button clicked and state changed\"")
    );
}

#[test]
fn gui_runtime_automation_pack_accepts_evidence_input_file() {
    let root = unique_temp_dir("gui-runtime-automation-pack-evidence-input");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let workflow_dir = root.join("workflow");
    let runtime_dir = workflow_dir.join("runtime");
    let evidence_input = workflow_dir.join("filled_evidence.json");
    let output = workflow_dir.join("gui_runtime_automation_pack.json");
    let script = workflow_dir.join("gui_runtime_automation_pack.ps1");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_launch_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"window_name\": \"test_window\",\n  \"open_flag\": \"open_test_window\",\n  \"click_target\": \"test_button\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_runner.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &evidence_input,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_runtime_evidence_input.v1",
            "baseline": runtime_dir.join("before.log").to_string_lossy(),
            "screenshot": runtime_dir.join("screen.png").to_string_lossy(),
            "click_evidence": "test_button clicked from evidence file"
        })),
    )
    .unwrap();

    cmd_gui_runtime_automation_pack(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-output-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--evidence-input".to_string(),
        evidence_input.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--script-output".to_string(),
        script.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let script_text = read_utf8_lossy(&script).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"automation_ready\": true"));
    assert!(report.contains("\"evidence_input_ready\": true"));
    assert!(report.contains("\"evidence_input\":"));
    assert!(report.contains("filled_evidence.json"));
    assert!(script_text.contains("before.log"));
    assert!(script_text.contains("screen.png"));
    assert!(script_text.contains("test_button clicked from evidence file"));
}

#[test]
fn gui_runtime_evidence_manifest_accepts_machine_runtime_evidence() {
    let root = unique_temp_dir("gui-runtime-evidence-manifest-ready");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        output_dir.join("gui_runtime_evidence_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"status\": \"runtime_evidence_ready\",\n  \"runtime_evidence_ready\": true,\n  \"checks\": {\"log_probe_ready\": true, \"visual_passed\": true, \"game_smoke_passed\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_evidence_bundle.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\",\n  \"status\": \"bundle_ready\",\n  \"bundle_ready\": true,\n  \"click_probe_ready\": true,\n  \"state_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_playability_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"status\": \"playable_ready\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_screenshot.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"status\": \"screenshot_ready\",\n  \"screenshot_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_log_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"status\": \"log_probe_ready\",\n  \"log_probe_ready\": true\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_evidence_manifest(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_manifest.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\""));
    assert!(report.contains("\"status\": \"runtime_manifest_ready\""));
    assert!(report.contains("\"runtime_manifest_ready\": true"));
    assert!(report.contains("\"machine_runtime_evidence_ready\": true"));
    assert!(report.contains("\"playable_ready\": true"));
    assert!(report.contains("\"name\": \"bundle\""));
    assert!(report.contains("\"name\": \"screenshot\""));
}

#[test]
fn gui_runtime_evidence_manifest_blocks_missing_click_or_state_evidence() {
    let root = unique_temp_dir("gui-runtime-evidence-manifest-blocked");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        output_dir.join("gui_runtime_evidence_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true,\n  \"checks\": {\"log_probe_ready\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_playability_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_screenshot.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_log_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"log_probe_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_evidence_manifest(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_manifest.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-evidence-manifest did not pass");
    assert!(report.contains("\"runtime_manifest_ready\": false"));
    assert!(report.contains("\"machine_runtime_evidence_ready\": false"));
    assert!(report.contains("click_or_state_machine_evidence_required"));
}

#[test]
fn gui_one_shot_gate_allows_safe_blocked_without_writing_guess_code() {
    let root = unique_temp_dir("gui-one-shot-gate-safe-blocked");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = output_dir.join("gui_one_shot_gate.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_one_shot_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--parent-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个顶部栏工业界面，显示【国民党图标】和【中华民国国旗】，tag: PRC，scripted_gui = { bad = {} }".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let workflow = read_utf8_lossy(&output_dir.join("gui_request_workflow.json")).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("gui_repair_context.json")).unwrap();
    let repair_markdown = read_utf8_lossy(&output_dir.join("gui_repair_context.md")).unwrap();
    let delivery_report = read_utf8_lossy(&output_dir.join("gui_delivery_report.json")).unwrap();
    let delivery_markdown = read_utf8_lossy(&output_dir.join("gui_delivery_report.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_one_shot_gate.v1\""));
    assert!(report.contains("\"status\": \"safe_blocked\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"generated_ready\": false"));
    assert!(report.contains("\"safe_blocked\": true"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": true"));
    assert!(report.contains("\"repair_status\": \"repair_context_ready\""));
    assert!(report.contains("gui_repair_context.json"));
    assert!(report.contains("gui_repair_context.md"));
    assert!(report.contains("\"blockers\": []"));
    assert!(report.contains("\"user_input_contract\""));
    assert!(report.contains("\"only_user_inputs_required\": true"));
    assert!(report.contains("\"style_source_count\": 1"));
    assert!(report.contains("\"four_input_contract_audit\""));
    assert!(report.contains("\"all_four_inputs_ready\": true"));
    assert!(report.contains("\"parent_style_source_audit\""));
    assert!(report.contains("\"status\": \"parent_style_source_reusable\""));
    assert!(report.contains("\"style_template_package_valid\": true"));
    assert!(report.contains("\"write_policy\""));
    assert!(report.contains("\"decision\": \"block_without_writing_guess_code\""));
    assert!(report.contains("\"blocked_without_write\": true"));
    assert!(report.contains("\"candidate_code_safe\": true"));
    assert!(report.contains("\"candidate_written_count\": 0"));
    assert!(report.contains("\"next_action_summary\""));
    assert!(report.contains("\"action\": \"ask_user_or_choose_indexed_evidence\""));
    assert!(report.contains("\"evidence_candidate_count\":"));
    assert!(report.contains("\"candidate_selection_allowed\": true"));
    assert!(report.contains("\"candidate_code_summary\""));
    assert!(report.contains("\"status\": \"candidate_only_not_written\""));
    assert!(report.contains("\"written_count\": 0"));
    assert!(report.contains("\"must_rerun_final_check\": true"));
    assert!(report.contains("\"generated_file_manifest\""));
    assert!(report.contains("\"status\": \"safe_blocked_no_generated_files\""));
    assert!(report.contains("\"blocked_manifest_ready\": true"));
    assert!(report.contains("\"changed_file_count\": 0"));
    assert!(report.contains("\"static_validation_trace\""));
    assert!(report.contains("\"decision\": \"safe_blocked_static_write_forbidden\""));
    assert!(report.contains("\"safe_block_trace_ready\": true"));
    assert!(report.contains("\"delivery_artifact_bundle\""));
    assert!(report.contains("\"status\": \"repair_artifacts_ready\""));
    assert!(report.contains("\"code_artifacts_ready\": false"));
    assert!(report.contains("\"repair_artifacts_ready\": true"));
    assert!(report.contains("\"one_shot_delivery_decision\""));
    assert!(report.contains("\"status\": \"safe_blocked_repair_ready\""));
    assert!(report.contains("\"action\": \"ask_user_or_select_indexed_evidence\""));
    assert!(report.contains("\"code_delivery_ready\": false"));
    assert!(report.contains("\"safe_block_delivery_ready\": true"));
    assert!(report.contains("\"parent_style_ready\": true"));
    assert!(report.contains("\"runtime_mount_ready\": true"));
    assert!(report.contains("\"unknown_symbol_safety_ready\": true"));
    assert!(report.contains("\"unknown_symbol_safety_summary\""));
    assert!(report.contains("\"decision\": \"safe_blocked_choose_indexed_evidence_or_ask_user\""));
    assert!(report.contains("\"raw_syntax_count\": 1"));
    assert!(report.contains("\"sprite_or_placeholder_unknown_count\": 2"));
    assert!(report.contains("\"candidate_selection_allowed\": true"));
    assert!(report.contains("\"changed_file_count\": 0"));
    assert!(report.contains("\"required_sidecar_audit\""));
    assert!(report.contains("\"missing_count\": 0"));
    assert!(report.contains("\"invalid_count\": 0"));
    assert!(report.contains("\"apply_summary\""));
    assert!(report.contains("\"final_acceptance\""));
    assert!(report.contains("\"release_code_ready\": false"));
    assert!(report.contains("\"safe_blocking_ready\": true"));
    assert!(report.contains("\"acceptable\": true"));
    assert!(report.contains("\"acceptance_summary\""));
    assert!(report.contains("\"decision\": \"safe_blocked_ask_user_or_repair\""));
    assert!(report.contains("\"must_ask_user\": true"));
    assert!(report.contains("\"must_not_write_guess_code\": true"));
    assert!(report.contains("\"playability_boundary\""));
    assert!(report.contains("\"must_not_claim_playable_without_runtime_evidence\": true"));
    assert!(report.contains("\"runtime_mount_entry_audit\""));
    assert!(report.contains("\"status\": \"runtime_mount_entry_safe_blocked\""));
    assert!(report.contains("\"generated_mount_ready\": false"));
    assert!(report.contains("\"safe_block_mount_ready\": true"));
    assert!(report.contains("\"questions\""));
    assert!(report.contains("unresolved_gui_placeholder:国民党图标"));
    assert!(report.contains("unresolved_gui_placeholder:中华民国国旗"));
    assert!(report.contains("raw_gui_code_in_natural_language_request"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("gui_evidence_required"));
    assert!(report.contains("\"resource_resolution\""));
    assert!(report.contains("\"requested_control_support_summary\""));
    assert!(report.contains("\"gate_readiness_summary\""));
    assert!(report.contains("\"decision\": \"safe_blocked_ask_or_repair\""));
    assert!(report.contains("\"final_code_write_allowed\": false"));
    assert!(report.contains("\"safe_block_chain_ready\": true"));
    assert!(report.contains("\"must_not_save_guess_code\": true"));
    assert!(report.contains("\"invalid_required_sidecars\": []"));
    assert!(report.contains("\"objective_requirement_matrix\""));
    assert!(report.contains("\"static_generation_ready\": false"));
    assert!(report.contains("\"safe_block_ready\": true"));
    assert!(report.contains("\"id\": \"unknown_blocking_context\""));
    assert!(report.contains("\"id\": \"no_guessed_code_saved\""));
    assert!(report.contains("\"id\": \"blocking_questions_or_candidates\""));
    assert!(report.contains("\"id\": \"repair_context\""));
    assert!(report.contains("\"generated_blocking_requirements\""));
    assert!(report.contains("\"gui_files_written\""));
    assert!(report.contains("\"goal_checks\""));
    assert!(report.contains("\"no_guessed_code_saved_when_blocked\": true"));
    assert!(report.contains("\"blocking_questions_ready\": true"));
    assert!(report.contains("\"goal_changed_files\": []"));
    assert!(report.contains("\"next_commands\""));
    assert!(report.contains("gui-repair-loop --workflow-dir"));
    assert!(workflow.contains("\"status\": \"intent_blocked\""));
    assert!(workflow.contains("raw_gui_code_in_natural_language_request"));
    assert!(workflow.contains("\"written_to_mod\": false"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(repair_context.contains("\"repair_context_ready\": true"));
    assert!(repair_context.contains("\"repair_needed\": true"));
    assert!(repair_context.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(repair_context.contains("\"evidence_request_summary\""));
    assert!(repair_context.contains("\"unknown_blockers\""));
    assert!(repair_context.contains("\"resource_resolution\""));
    assert!(repair_context.contains("\"recommended_game_code\""));
    assert!(repair_context.contains("\"source\": \"unknown_blockers_gate\""));
    assert!(repair_context.contains("raw_gui_code_in_natural_language_request"));
    assert!(repair_markdown.contains("## Repair Items"));
    assert!(repair_markdown.contains("unresolved_gui_placeholder:国民党图标"));
    assert!(repair_markdown.contains("Do not paste final Clausewitz GUI code"));
    assert!(delivery_report.contains("\"schema\": \"hoi4skill.gui_delivery_report.v1\""));
    assert!(delivery_report.contains("\"status\": \"safe_blocked_repair_ready\""));
    assert!(delivery_report.contains("\"delivery_ready\": true"));
    assert!(delivery_report.contains("\"code_delivery_ready\": false"));
    assert!(delivery_report.contains("\"safe_blocked_ready\": true"));
    assert!(delivery_report.contains("\"must_not_claim_playable\": true"));
    assert!(delivery_markdown.contains("safe_blocked_repair_ready"));
    assert!(!target.join("interface").exists());
}

#[test]
fn gui_one_shot_gate_require_generated_rejects_safe_blocked_workflow() {
    let root = unique_temp_dir("gui-one-shot-gate-require-generated-block");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("one_shot.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_one_shot_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个顶部栏工业界面，显示【国民党图标】和【中华民国国旗】，tag: PRC，scripted_gui = { bad = {} }".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let goal_gate = read_utf8_lossy(&output_dir.join("gui_goal_gate.json")).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("gui_repair_context.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-one-shot-gate did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_one_shot_gate.v1\""));
    assert!(report.contains("\"status\": \"failed\""));
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"require_generated\": true"));
    assert!(report.contains("\"generated_ready\": false"));
    assert!(report.contains("\"safe_blocked\": true"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": true"));
    assert!(report.contains("generated_ready_required"));
    assert!(report.contains("\"final_acceptance\""));
    assert!(report.contains("\"acceptable\": false"));
    assert!(report.contains("\"release_code_ready\": false"));
    assert!(report.contains("\"safe_blocking_ready\": true"));
    assert!(report.contains("\"decision\": \"safe_blocked_ask_user_or_repair\""));
    assert!(report.contains("\"user_input_contract\""));
    assert!(report.contains("\"only_user_inputs_required\": true"));
    assert!(report.contains("\"four_input_contract_audit\""));
    assert!(report.contains("\"all_four_inputs_ready\": true"));
    assert!(report.contains("\"parent_style_source_audit\""));
    assert!(report.contains("\"status\": \"parent_style_source_reusable\""));
    assert!(report.contains("\"style_template_package_valid\": true"));
    assert!(report.contains("\"write_policy\""));
    assert!(report.contains("\"decision\": \"block_without_writing_guess_code\""));
    assert!(report.contains("\"require_generated\": true"));
    assert!(report.contains("\"candidate_code_safe\": true"));
    assert!(report.contains("\"candidate_written_count\": 0"));
    assert!(report.contains("\"next_action_summary\""));
    assert!(report.contains("\"action\": \"repair_then_rerun_require_generated\""));
    assert!(report.contains("\"candidate_selection_allowed\": true"));
    assert!(report.contains("\"candidate_code_summary\""));
    assert!(report.contains("\"safe_for_ai_selection\": true"));
    assert!(report.contains("\"required_sidecar_audit\""));
    assert!(report.contains("\"missing_count\": 0"));
    assert!(report.contains("\"invalid_count\": 0"));
    assert!(report.contains("\"gate_readiness_summary\""));
    assert!(report.contains("\"decision\": \"generation_required_but_safe_blocked\""));
    assert!(report.contains("\"final_code_write_allowed\": false"));
    assert!(report.contains("\"safe_block_chain_ready\": true"));
    assert!(report.contains("\"must_not_save_guess_code\": true"));
    assert!(report.contains("\"objective_requirement_matrix\""));
    assert!(report.contains("\"ready\": false"));
    assert!(report.contains("\"static_generation_ready\": false"));
    assert!(report.contains("\"safe_block_ready\": true"));
    assert!(report.contains("\"require_generated\": true"));
    assert!(report.contains("\"blocking_requirements\""));
    assert!(report.contains("\"structured_intent\""));
    assert!(report.contains("\"gui_files_written\""));
    assert!(report.contains("\"one_shot_delivery_decision\""));
    assert!(report.contains("\"status\": \"safe_blocked_repair_ready\""));
    assert!(report.contains("\"action\": \"repair_then_rerun_require_generated\""));
    assert!(report.contains("\"ready\": false"));
    assert!(report.contains("\"safe_block_delivery_ready\": true"));
    assert!(report.contains("\"parent_style_ready\": true"));
    assert!(report.contains("\"runtime_mount_ready\": true"));
    assert!(report.contains("\"unknown_symbol_safety_ready\": true"));
    assert!(report.contains("\"runtime_mount_entry_audit\""));
    assert!(report.contains("\"status\": \"runtime_mount_entry_safe_blocked\""));
    assert!(report.contains("require_generated_needs_code_delivery"));
    assert!(goal_gate.contains("\"require_generated\": true"));
    assert!(goal_gate.contains("\"ok\": false"));
    assert!(goal_gate.contains("\"safe_blocked\": true"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(repair_context.contains("\"repair_context_ready\": true"));
}

#[test]
fn gui_one_shot_gate_blocks_style_template_package_parent_mismatch_before_write() {
    let root = unique_temp_dir("gui-one-shot-style-package-parent-mismatch");
    let target = root.join("target_mod");
    let style_a = root.join("style_a");
    let style_b = root.join("style_b");
    let game_root = root.join("game_root");
    let package_dir = root.join("style_package");
    let package_report = root.join("style_package_report.json");
    let output_dir = root.join("workflow");
    let output = root.join("one_shot.json");
    write_gui_intent_test_style_mod(&style_a);
    write_gui_intent_test_style_mod(&style_b);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_style_template(&[
        "--parent-mod".to_string(),
        style_a.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        package_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        package_report.to_string_lossy().to_string(),
    ])
    .unwrap();

    let err = cmd_gui_one_shot_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style_b.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-one-shot-gate did not pass");
    assert!(report.contains("\"status\": \"workflow_command_failed\""));
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("style-template-package parent_mods do not match"));
    assert!(report.contains("\"parent_style_source_audit\""));
    assert!(report.contains("\"status\": \"parent_style_source_not_ready\""));
    assert!(report.contains("parent_style_source_missing"));
    assert!(report.contains("\"one_shot_delivery_decision\""));
    assert!(report.contains("\"status\": \"delivery_not_ready\""));
    assert!(report.contains("four_inputs_not_ready"));
    assert!(!target.join("interface").exists());
}

#[test]
fn gui_one_shot_runtime_mount_safe_block_requires_runtime_repair_context() {
    let root = unique_temp_dir("gui-one-shot-runtime-empty-safe-block");
    let output_dir = root.join("workflow");
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        output_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"status\": \"blocked_until_open_trigger\",\n  \"open_plan_ready\": false,\n  \"blockers\": [],\n  \"questions\": []\n}\n",
    )
    .unwrap();
    let workflow_text = "{\n  \"runtime_open_plan\": \"gui_runtime_open_plan.json\"\n}\n";
    let goal_report = "{\n  \"checks\": {\"runtime_contract_written\": true}\n}\n";
    let audit = gui_one_shot_runtime_mount_entry_audit_json(
        &output_dir,
        workflow_text,
        goal_report,
        false,
        true,
    );
    fs::remove_dir_all(&root).unwrap();

    assert!(audit.contains("\"status\": \"runtime_mount_entry_not_ready\""));
    assert!(audit.contains("\"safe_block_mount_ready\": false"));
    assert!(audit.contains("\"runtime_repair_context_ready\": false"));
    assert!(audit.contains("runtime_repair_context_missing"));
}

#[test]
fn gui_one_shot_unknown_symbol_safety_blocks_when_unknowns_wrote_files() {
    let root = unique_temp_dir("gui-one-shot-unknowns-wrote-files");
    fs::create_dir_all(&root).unwrap();
    let workflow_text = "{\n  \"blockers\": [\"unresolved_gui_placeholder:国民党图标\"],\n  \"questions\": [\"which sprite?\"],\n  \"recommended_game_code\": [\n    {\"role\": \"gui_evidence_required\", \"status\": \"blocked_no_clausewitz_candidate\", \"written_to_mod\": false}\n  ]\n}\n";
    let goal_report = "{\n  \"changed_files\": [\"interface/guessed.gui\"]\n}\n";
    let summary = gui_one_shot_unknown_symbol_safety_summary_json(
        &root,
        workflow_text,
        goal_report,
        false,
        true,
    );
    fs::remove_dir_all(&root).unwrap();

    assert!(summary.contains("\"ready\": false"));
    assert!(summary.contains("\"decision\": \"blocked_guess_code_was_written\""));
    assert!(summary.contains("\"changed_file_count\": 1"));
    assert!(summary.contains("\"must_not_write_final_code\": true"));
}

#[test]
fn gui_one_shot_delivery_decision_ignores_nested_false_positive_bools() {
    let decision = gui_one_shot_delivery_decision_json(
        "{\"ready\": true}",
        "{\"ready\": true}",
        "{\"generated_manifest_ready\": false, \"nested\": {\"generated_manifest_ready\": true}}",
        "{\"generated_trace_ready\": false, \"nested\": {\"generated_trace_ready\": true}}",
        "{\"code_artifacts_ready\": false, \"nested\": {\"code_artifacts_ready\": true}}",
        "{\"generated_mount_ready\": false, \"nested\": {\"generated_mount_ready\": true}}",
        "{\"ready\": false, \"nested\": {\"ready\": true}}",
        false,
        false,
        true,
        false,
        true,
    );

    assert!(decision.contains("\"ready\": false"));
    assert!(decision.contains("\"status\": \"delivery_not_ready\""));
    assert!(decision.contains("\"manifest_ready\": false"));
    assert!(decision.contains("\"static_trace_ready\": false"));
    assert!(decision.contains("\"code_bundle_ready\": false"));
    assert!(decision.contains("\"runtime_mount_ready\": false"));
    assert!(decision.contains("\"unknown_symbol_safety_ready\": false"));
    assert!(decision.contains("generated_file_manifest_not_ready"));
    assert!(decision.contains("runtime_mount_entry_not_ready"));
}

#[test]
fn gui_one_shot_delivery_decision_reads_safe_block_top_level_bundle_bool() {
    let decision = gui_one_shot_delivery_decision_json(
        "{\"ready\": true}",
        "{\"ready\": true}",
        "{\"generated_manifest_ready\": false, \"blocked_manifest_ready\": true}",
        "{\"generated_trace_ready\": false, \"safe_block_trace_ready\": true}",
        "{\"ready\": true, \"status\": \"repair_artifacts_ready\", \"code_artifacts_ready\": false, \"repair_artifacts_ready\": true, \"artifacts\": [{\"name\": \"repair_context\", \"exists\": true}]}",
        "{\"generated_mount_ready\": false, \"safe_block_mount_ready\": true}",
        "{\"ready\": true}",
        true,
        true,
        false,
        true,
        false,
    );

    assert!(decision.contains("\"status\": \"safe_blocked_repair_ready\""));
    assert!(decision.contains("\"safe_block_delivery_ready\": true"));
    assert!(decision.contains("\"repair_bundle_ready\": true"));
    assert!(decision.contains("\"blocking_reasons\": []"));
}

#[test]
fn gui_one_shot_runtime_mount_generated_requires_open_route() {
    let root = unique_temp_dir("gui-one-shot-runtime-no-open-route");
    let output_dir = root.join("workflow");
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        output_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"status\": \"blocked_until_open_trigger\",\n  \"open_plan_ready\": false,\n  \"mount_index_ready\": true,\n  \"window_name\": \"test_window\",\n  \"parent_window_token\": \"top_bar\",\n  \"blockers\": [\"missing_runtime_open_trigger\"],\n  \"questions\": [\"How does this GUI open?\"]\n}\n",
    )
    .unwrap();
    let workflow_text = "{\n  \"runtime_open_plan\": \"gui_runtime_open_plan.json\"\n}\n";
    let goal_report = "{\n  \"checks\": {\"runtime_contract_written\": true}\n}\n";
    let audit = gui_one_shot_runtime_mount_entry_audit_json(
        &output_dir,
        workflow_text,
        goal_report,
        true,
        false,
    );
    fs::remove_dir_all(&root).unwrap();

    assert!(audit.contains("\"status\": \"runtime_mount_entry_not_ready\""));
    assert!(audit.contains("\"generated_mount_ready\": false"));
    assert!(audit.contains("\"mount_entry_named\": true"));
    assert!(audit.contains("\"open_route_named\": false"));
    assert!(audit.contains("runtime_open_plan_not_ready"));
    assert!(audit.contains("runtime_open_route_missing"));
}

#[test]
fn gui_one_shot_unknown_symbol_safety_requires_question_or_candidate() {
    let root = unique_temp_dir("gui-one-shot-unknown-no-question");
    fs::create_dir_all(&root).unwrap();
    let workflow_text =
        "{\n  \"blockers\": [\"unknown_parent_window_token_mount:invented_tab\"]\n}\n";
    let goal_report = "{\n  \"changed_files\": []\n}\n";
    let summary = gui_one_shot_unknown_symbol_safety_summary_json(
        &root,
        workflow_text,
        goal_report,
        false,
        true,
    );
    fs::remove_dir_all(&root).unwrap();

    assert!(summary.contains("\"ready\": false"));
    assert!(summary.contains("\"decision\": \"blocked_missing_questions_or_candidates\""));
    assert!(summary.contains("\"must_ask_user\": true"));
    assert!(summary.contains("\"candidate_selection_allowed\": false"));
}

pub(super) fn write_gui_objective_context_sidecars(workflow_dir: &Path) {
    fs::write(
        workflow_dir.join("gui_ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": \"final_gui_written_after_checks\",\n  \"ok\": true,\n  \"related_code_context\": \"gui_related_code_context.json\",\n  \"intent_authoring_allowed\": true,\n  \"final_clausewitz_write_allowed\": true,\n  \"allowed_ai_output\": [\"hoi4skill.gui_intent.v1 markdown fields only\", \"never direct Clausewitz scripted_gui/interface/decision code\"],\n  \"allowed_edit_surface\": [\"common/scripted_guis/test_window.txt\", \"interface/test_window.gui\"],\n  \"required_gates\": [\"apply-gui-intent --execute --final-check\", \"validate --strict-code-index\"],\n  \"forbidden_ai_output\": [\"raw scripted_gui blocks\", \"raw interface .gui blocks\"],\n  \"blocking_count\": 0,\n  \"blocked_until_verified\": [],\n  \"stop_conditions\": [\"Do not accept final GUI code directly from the AI; accept only hoi4skill.gui_intent.v1 fields.\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_related_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": \"no_blocking_related_code_queries\",\n  \"query_count\": 0,\n  \"indexed_root_count\": 1,\n  \"related_code\": [],\n  \"anti_hallucination_rule\": \"If a required symbol is absent from candidates, ask the user for evidence; do not invent final GUI code.\"\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"status\": \"no_repair_needed\",\n  \"ok\": true,\n  \"repair_context_ready\": true,\n  \"repair_needed\": false,\n  \"repair_item_count\": 0,\n  \"ai_output_constrained\": true,\n  \"final_clausewitz_write_allowed\": false,\n  \"allowed_ai_output\": [\"corrected hoi4skill.gui_intent.v1 markdown only\"],\n  \"forbidden_ai_output\": [\"raw scripted_gui/scripted_effect/interface .gui code\"]\n}\n",
    )
    .unwrap();
}

#[test]
fn gui_one_shot_required_sidecar_audit_rejects_weak_ai_context_sidecars() {
    let root = unique_temp_dir("gui-one-shot-weak-ai-sidecars");
    fs::create_dir_all(&root).unwrap();
    let sidecars = [
        (
            "gui_syntax_safety_gate.json",
            "hoi4skill.gui_syntax_safety_gate.v1",
        ),
        (
            "gui_style_reuse_gate.json",
            "hoi4skill.gui_style_reuse_gate.v1",
        ),
        (
            "gui_kind_template_gate.json",
            "hoi4skill.gui_kind_template_gate.v1",
        ),
        (
            "gui_resource_resolution_gate.json",
            "hoi4skill.gui_resource_resolution_gate.v1",
        ),
        (
            "gui_text_alignment_gate.json",
            "hoi4skill.gui_text_alignment_gate.v1",
        ),
        (
            "gui_blocked_context_gate.json",
            "hoi4skill.gui_blocked_context_gate.v1",
        ),
        (
            "gui_unknown_blockers_gate.json",
            "hoi4skill.gui_unknown_blockers_gate.v1",
        ),
        ("gui_goal_gate.json", "hoi4skill.gui_goal_gate.v1"),
        (
            "gui_ai_context_contract.json",
            "hoi4skill.gui_ai_context_contract.v1",
        ),
        (
            "gui_related_code_context.json",
            "hoi4skill.gui_related_code_context.v1",
        ),
        ("gui_repair_context.json", "hoi4skill.gui_repair_loop.v1"),
        (
            "gui_delivery_report.json",
            "hoi4skill.gui_delivery_report.v1",
        ),
        (
            "gui_runtime_evidence_runbook.json",
            "hoi4skill.gui_runtime_evidence_runbook.v1",
        ),
    ];
    for (file, schema) in sidecars {
        let path = root.join(file);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let text = match file {
            "gui_ai_context_contract.json" => "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": \"final_gui_written_after_checks\",\n  \"ok\": true,\n  \"final_clausewitz_write_allowed\": true,\n  \"allowed_ai_output\": [\"raw gui ok\"],\n  \"forbidden_ai_output\": []\n}\n".to_string(),
            "gui_related_code_context.json" => "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": \"no_blocking_related_code_queries\",\n  \"query_count\": 0,\n  \"related_code\": []\n}\n".to_string(),
            "gui_repair_context.json" => "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"status\": \"no_repair_needed\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n".to_string(),
            _ => fixture_report(serde_json::json!({
                "schema": schema,
                "status": "ok",
                "ok": true
            })),
        };
        fs::write(&path, text).unwrap();
    }
    fs::write(root.join("gui_delivery_report.md"), "# delivery\n").unwrap();

    let audit = gui_one_shot_required_sidecar_audit_json(&root);
    let invalid = gui_one_shot_invalid_required_sidecars(&root);
    fs::remove_dir_all(&root).unwrap();

    assert!(audit.contains("\"ready\": false"));
    assert!(audit.contains("\"missing_count\": 0"));
    assert!(audit.contains("\"invalid_count\": 0"));
    assert!(audit.contains("\"gate_failed_count\": 3"));
    assert!(audit.contains("\"blocking_gate_failed_count\": 3"));
    assert!(audit.contains(
        "\"gate_failed\": [\"gui_ai_context_contract.json\", \"gui_related_code_context.json\", \"gui_repair_context.json\"]"
    ));
    assert!(audit.contains("\"id\": \"ai_context_contract\""));
    assert!(audit.contains("\"id\": \"related_code_context\""));
    assert!(audit.contains("\"id\": \"repair_context\""));
    assert!(invalid.contains(&"gui_ai_context_contract.json".to_string()));
    assert!(invalid.contains(&"gui_related_code_context.json".to_string()));
    assert!(invalid.contains(&"gui_repair_context.json".to_string()));
}

#[test]
fn gui_objective_audit_accepts_complete_gui_gfx_and_script_bundle() {
    let root = unique_temp_dir("gui-objective-audit-complete");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    let one_shot = workflow_dir.join("gui_one_shot_gate.json");
    let workflow = workflow_dir.join("gui_request_workflow.json");
    let goal = workflow_dir.join("gui_goal_gate.json");
    let runtime_open_plan = workflow_dir.join("gui_runtime_open_plan.json");
    let runtime_contract = workflow_dir.join("gui_runtime_evidence_contract.json");
    fs::write(
        &one_shot,
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"all_four_inputs_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        &workflow,
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &goal,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_goal_gate.v1",
            "generated_ready": true,
            "runtime_open_plan": runtime_open_plan.to_string_lossy(),
            "runtime_evidence_contract": runtime_contract.to_string_lossy(),
            "checks": {
                "style_reuse_ready": true,
                "resource_resolution_ready": true,
                "text_alignment_ready": true,
                "apply_final_check_ok": true,
                "apply_output_audit_ok": true,
                "unknown_blockers_ready": true,
                "no_guessed_code_saved_when_blocked": true,
                "runtime_contract_written": true
            },
            "changed_files": [
                "interface/test_window.gui",
                "interface/test_window.gfx",
                "common/scripted_guis/test_window.txt",
                "common/scripted_effects/test_window.txt"
            ]
        })),
    )
    .unwrap();
    fs::write(
        &runtime_open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"ok\": true,\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true, \"open_trigger_ready\": true, \"window_ready\": true, \"window_index_ready\": true},\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &runtime_contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"ok\": false,\n  \"runtime_evidence_ready\": false,\n  \"checks\": {\"code_passed\": true, \"open_plan_ready\": true},\n  \"forbidden_ai_output\": [\"claims that generated GUI is playable while runtime_evidence_ready=false\"]\n}\n",
    )
    .unwrap();
    write_gui_objective_context_sidecars(&workflow_dir);
    let final_checks = workflow_dir.join("final_checks");
    fs::create_dir_all(&final_checks).unwrap();
    let final_gfx_audit = final_checks.join("gfx_audit.json");
    let final_text_alignment = final_checks.join("text_alignment.json");
    let final_strict_validation = final_checks.join("validation_strict_code_index.json");
    fs::write(
        &final_gfx_audit,
        "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0,\n  \"missing_textures_count\": 0,\n  \"orphan_sprites_count\": 0,\n  \"unregistered_images_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        &final_text_alignment,
        "{\n  \"schema\": \"hoi4skill.text_alignment.v1\",\n  \"missing_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        &final_strict_validation,
        "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true,\n  \"strict_code_index\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        fixture_report(serde_json::json!({
            "output_audit_ok": true,
            "final_check": {
                "gui_output_ok": true,
                "text_alignment_ok": true,
                "text_alignment_missing_count": 0,
                "strict_validation_ok": true,
                "artifacts": [
                    final_gfx_audit.to_string_lossy(),
                    final_text_alignment.to_string_lossy(),
                    final_strict_validation.to_string_lossy()
                ]
            }
        })),
    )
    .unwrap();
    let output = root.join("audit.json");

    cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_objective_audit.v1\""));
    assert!(report.contains("\"status\": \"output_bundle_ready\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"input_contract_ready\": true"));
    assert!(report.contains("\"gui_file_ready\": true"));
    assert!(report.contains("\"gfx_file_ready\": true"));
    assert!(report.contains("\"gfx_audit_ready\": true"));
    assert!(report.contains("\"gfx_audit_report_available\": true"));
    assert!(report.contains("\"gfx_audit_problem_count\": 0"));
    assert!(report.contains(&json::report_json(&final_gfx_audit.to_string_lossy())));
    assert!(report.contains("\"related_code_context_ready\": true"));
    assert!(report.contains("\"related_code_context_query_count\": 0"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": false"));
    assert!(report.contains("\"repair_item_count\": 0"));
    assert!(report.contains("\"gui_output_audit_ready\": true"));
    assert!(report.contains("\"gui_output_audit_ok_from_apply_report\": true"));
    assert!(report.contains("\"text_alignment_ready\": true"));
    assert!(report.contains("\"text_alignment_report_available\": true"));
    assert!(report.contains("\"text_alignment_missing_count\": 0"));
    assert!(report.contains(&json::report_json(&final_text_alignment.to_string_lossy())));
    assert!(report.contains("\"strict_code_index_ready\": true"));
    assert!(report.contains("\"strict_validation_report_available\": true"));
    assert!(report.contains(&json::report_json(
        &final_strict_validation.to_string_lossy()
    )));
    assert!(report.contains("\"runtime_open_plan_ready\": true"));
    assert!(report.contains("\"runtime_mount_index_ready\": true"));
    assert!(report.contains("\"runtime_open_trigger_ready\": true"));
    assert!(report.contains("\"runtime_contract_ready\": true"));
    assert!(report.contains("\"runtime_evidence_ready\": false"));
    assert!(report.contains("\"runtime_contract_forbids_playable_claim\": true"));
    assert!(report.contains("\"require_playable\": false"));
    assert!(report.contains("\"playable_ready\": false"));
    assert!(report.contains("\"playability_gate_report_available\": false"));
    assert!(report.contains("\"runtime_manifest_report_available\": false"));
    assert!(report.contains(&json::report_json(&runtime_open_plan.to_string_lossy())));
    assert!(report.contains(&json::report_json(&runtime_contract.to_string_lossy())));
    assert!(report.contains("\"script_file_ready\": true"));
    assert!(report.contains("\"completion_percent\": 100"));

    let playable_output = root.join("audit_require_playable_missing.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        playable_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing_playable = read_utf8_lossy(&playable_output).unwrap();
    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(missing_playable.contains("\"require_playable\": true"));
    assert!(missing_playable.contains("\"playable_ready\": false"));
    assert!(missing_playable.contains("\"playable_evidence_not_ready\""));
    assert!(missing_playable.contains("Run gui-playability-gate"));
    assert!(missing_playable.contains("Run gui-runtime-evidence-manifest"));

    let playability_gate = workflow_dir.join("gui_playability_gate.json");
    let runtime_manifest = workflow_dir.join("gui_runtime_evidence_manifest.json");
    fs::write(
        &playability_gate,
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"status\": \"playable_ready\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &runtime_manifest,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\",\n  \"runtime_manifest_ready\": true,\n  \"machine_runtime_evidence_ready\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    let playable_output = root.join("audit_require_playable_ready.json");
    cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        playable_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let playable_report = read_utf8_lossy(&playable_output).unwrap();
    assert!(playable_report.contains("\"require_playable\": true"));
    assert!(playable_report.contains("\"playable_ready\": true"));
    assert!(playable_report.contains("\"playability_gate_ready\": true"));
    assert!(playable_report.contains("\"runtime_manifest_ready\": true"));
    assert!(playable_report.contains("\"machine_runtime_evidence_ready\": true"));
    assert!(playable_report.contains("\"playable_evidence\""));
    assert!(playable_report.contains("\"completion_percent\": 100"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn gui_objective_audit_accepts_safe_blocked_with_questions_and_recommended_syntax() {
    let root = unique_temp_dir("gui-objective-audit-safe-blocked");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": false,\n  \"safe_blocked\": true,\n  \"code_delivery_ready\": false,\n  \"all_four_inputs_ready\": true,\n  \"playability_boundary\": {\"status\": \"runtime_evidence_missing\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"intent_blocked\",\n  \"ok\": false,\n  \"blockers\": [\"unknown_parent_window_token_mount:invented_tab\"],\n  \"questions\": [\"Choose an indexed parent_window_token\"],\n  \"recommended_game_code\": [{\"role\": \"parent_window_token_candidate\", \"status\": \"evidence_required\", \"written_to_mod\": false}]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"safe_blocked\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": false, \"apply_output_audit_ok\": false, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": []\n}\n",
    )
    .unwrap();
    write_gui_objective_context_sidecars(&workflow_dir);
    let output = root.join("audit.json");

    cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"safe_blocked_with_diagnostics\""));
    assert!(report.contains("\"safe_blocked\": true"));
    assert!(report.contains("\"syntax_and_file_error_diagnostics_ready\": true"));
    assert!(report.contains("\"related_code_context_ready\": true"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"recommended_syntax_ready\": true"));
    assert!(report.contains("Use an indexed parent_window_token"));
    assert!(report.contains("\"no_guessed_code_saved\": true"));
}

#[test]
fn gui_objective_audit_rejects_generated_gui_without_ai_context_sidecars() {
    let root = unique_temp_dir("gui-objective-audit-missing-ai-context");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"all_four_inputs_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": true, \"apply_output_audit_ok\": true, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": [\"interface/test_window.gui\", \"interface/test_window.gfx\", \"common/scripted_guis/test_window.txt\", \"common/scripted_effects/test_window.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"output_audit_ok\": true,\n  \"final_check\": {\"gui_output_ok\": true, \"gfx_audit_ok\": true, \"text_alignment_ok\": true, \"text_alignment_missing_count\": 0, \"strict_validation_ok\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"ok\": true,\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true, \"open_trigger_ready\": true, \"window_ready\": true},\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_evidence_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"checks\": {\"code_passed\": true, \"open_plan_ready\": true},\n  \"forbidden_ai_output\": [\"claims that generated GUI is playable while runtime_evidence_ready=false\"]\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"ai_context_contract_ready\": false"));
    assert!(report.contains("\"related_code_context_ready\": false"));
    assert!(report.contains("\"repair_context_ready\": false"));
    assert!(report.contains("\"ai_context_contract_not_ready\""));
    assert!(report.contains("\"related_code_context_not_ready\""));
    assert!(report.contains("\"repair_context_not_ready\""));
    assert!(report.contains("Run gui-request-workflow so gui_ai_context_contract.json"));
    assert!(report.contains("Run gui-request-related-code-context"));
    assert!(report.contains("Run gui-repair-loop --workflow-dir"));
}

#[test]
fn gui_objective_audit_rejects_generated_gui_without_four_required_inputs() {
    let root = unique_temp_dir("gui-objective-audit-missing-four-inputs");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": true, \"apply_output_audit_ok\": true, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": [\"interface/test_window.gui\", \"interface/test_window.gfx\", \"common/scripted_guis/test_window.txt\", \"common/scripted_effects/test_window.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"output_audit_ok\": true,\n  \"final_check\": {\"gui_output_ok\": true, \"gfx_audit_ok\": true, \"text_alignment_ok\": true, \"text_alignment_missing_count\": 0, \"strict_validation_ok\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"ok\": true,\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true, \"open_trigger_ready\": true, \"window_ready\": true},\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_evidence_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"checks\": {\"code_passed\": true, \"open_plan_ready\": true},\n  \"forbidden_ai_output\": [\"claims that generated GUI is playable while runtime_evidence_ready=false\"]\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"input_contract_ready\": false"));
    assert!(report.contains("\"target_mod_ready\": false"));
    assert!(report.contains("\"game_root_ready\": false"));
    assert!(report.contains("\"parent_style_source_ready\": false"));
    assert!(report.contains("\"gui_request_ready\": false"));
    assert!(report.contains("\"four_input_contract_not_ready\""));
    assert!(report.contains("target_mod_root"));
    assert!(report.contains("parent_style_source"));
    assert!(report.contains("game_root"));
    assert!(report.contains("gui_request_text_or_input"));
    assert!(report.contains("Rerun the GUI workflow with --mod-root"));
    assert!(report.contains("Rerun the GUI workflow with --style-mod/--parent-mod"));
    assert!(report.contains("Rerun the GUI workflow with --game-root"));
    assert!(report.contains("Provide the original user GUI request"));
}

#[test]
fn gui_objective_audit_rejects_generated_gui_missing_gfx_and_script_registration() {
    let root = unique_temp_dir("gui-objective-audit-missing-registration");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"action_intent\": {\"requested\": true},\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": false, \"text_alignment_ready\": true, \"apply_final_check_ok\": true, \"apply_output_audit_ok\": false, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": [\"interface/test_window.gui\"]\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"status\": \"objective_incomplete\""));
    assert!(report.contains("\"gui_file_ready\": true"));
    assert!(report.contains("\"gfx_file_ready\": false"));
    assert!(report.contains("\"script_file_ready\": false"));
    assert!(report.contains("Register GUI sprites in interface"));
    assert!(report.contains("Register the window in common/scripted_guis"));
    assert!(report.contains("Register click behavior in common/scripted_effects"));
}

#[test]
fn gui_objective_audit_rejects_dirty_gfx_audit_with_recommended_syntax() {
    let root = unique_temp_dir("gui-objective-audit-dirty-gfx");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": true, \"apply_output_audit_ok\": true, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": [\"interface/test_window.gui\", \"interface/test_window.gfx\", \"common/scripted_guis/test_window.txt\", \"common/scripted_effects/test_window.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gfx_audit.json"),
        "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 1,\n  \"missing_textures_count\": 2,\n  \"orphan_sprites_count\": 3,\n  \"unregistered_images_count\": 4\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"gfx_audit_ready\": false"));
    assert!(report.contains("\"gfx_audit_problem_count\": 10"));
    assert!(report.contains("\"gfx_missing_sprites_count\": 1"));
    assert!(report.contains("\"gfx_missing_textures_count\": 2"));
    assert!(report.contains("\"gfx_orphan_sprites_count\": 3"));
    assert!(report.contains("\"gfx_unregistered_images_count\": 4"));
    assert!(report.contains("\"gfx_output_not_ready\""));
    assert!(report.contains("\"gfx_audit_not_ready\""));
    assert!(report.contains("For every missing GUI sprite reference"));
    assert!(report.contains("For every missing GUI texturefile"));
    assert!(report.contains("For every loose GUI image file"));
    assert!(report.contains("For every orphan GUI spriteType"));
}

#[test]
fn gui_objective_audit_rejects_apply_final_check_failures_even_when_goal_claims_ready() {
    let root = unique_temp_dir("gui-objective-audit-apply-final-check-failures");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": true, \"apply_output_audit_ok\": true, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": [\"interface/test_window.gui\", \"interface/test_window.gfx\", \"common/scripted_guis/test_window.txt\", \"common/scripted_effects/test_window.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("apply_gui_intent.json"),
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"output_audit_ok\": false,\n  \"final_check\": {\"gui_output_ok\": false, \"text_alignment_ok\": false, \"text_alignment_missing_count\": 2, \"strict_validation_ok\": false, \"artifacts\": [\"missing/text_alignment.json\", \"missing/validation_strict_code_index.json\"]}\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"gui_output_audit_ready\": false"));
    assert!(report.contains("\"gui_output_audit_ok_from_apply_report\": false"));
    assert!(report.contains("\"text_alignment_ready\": false"));
    assert!(report.contains("\"text_alignment_ok_from_apply_report\": false"));
    assert!(report.contains("\"text_alignment_missing_count\": 2"));
    assert!(report.contains("\"strict_code_index_ready\": false"));
    assert!(report.contains("\"strict_validation_ok_from_apply_report\": false"));
    assert!(report.contains("\"gui_output_audit_not_ready\""));
    assert!(report.contains("\"text_alignment_not_ready\""));
    assert!(report.contains("\"strict_code_index_not_ready\""));
    assert!(report.contains("Open gui-output-audit blockers before saving generated GUI code"));
    assert!(report.contains("Preserve every user-provided visible GUI text"));
    assert!(report.contains("Open validation_strict_code_index.json"));
}

#[test]
fn gui_objective_audit_rejects_generated_gui_without_runtime_open_path_and_contract() {
    let root = unique_temp_dir("gui-objective-audit-runtime-missing");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    let runtime_open_plan = workflow_dir.join("gui_runtime_open_plan.json");
    let runtime_contract = workflow_dir.join("gui_runtime_evidence_contract.json");
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": true,\n  \"code_delivery_ready\": true,\n  \"playability_boundary\": {\"status\": \"code_verified_runtime_not_proven\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"intent_generated\": true,\n  \"recommended_game_code\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_goal_gate.v1",
            "generated_ready": true,
            "runtime_open_plan": runtime_open_plan.to_string_lossy(),
            "runtime_evidence_contract": runtime_contract.to_string_lossy(),
            "checks": {
                "style_reuse_ready": true,
                "resource_resolution_ready": true,
                "text_alignment_ready": true,
                "apply_final_check_ok": true,
                "apply_output_audit_ok": true,
                "unknown_blockers_ready": true,
                "no_guessed_code_saved_when_blocked": true,
                "runtime_contract_written": true
            },
            "changed_files": [
                "interface/test_window.gui",
                "interface/test_window.gfx",
                "common/scripted_guis/test_window.txt",
                "common/scripted_effects/test_window.txt"
            ]
        })),
    )
    .unwrap();
    fs::write(
        &runtime_open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"ok\": false,\n  \"open_plan_ready\": false,\n  \"checks\": {\"mount_index_ready\": false, \"open_trigger_ready\": false, \"window_ready\": true},\n  \"blockers\": [\"missing_runtime_open_trigger\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &runtime_contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": false,\n  \"checks\": {\"code_passed\": true, \"open_plan_ready\": false},\n  \"missing_evidence\": [\"gui_runtime_open_plan.open_plan_ready=true\"]\n}\n",
    )
    .unwrap();
    let output = root.join("audit.json");
    let err = cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-objective-audit did not pass");
    assert!(report.contains("\"runtime_open_plan_ready\": false"));
    assert!(report.contains("\"runtime_mount_index_ready\": false"));
    assert!(report.contains("\"runtime_open_trigger_ready\": false"));
    assert!(report.contains("\"runtime_contract_ready\": false"));
    assert!(report.contains("\"runtime_open_plan_not_ready\""));
    assert!(report.contains("\"runtime_evidence_contract_not_ready\""));
    assert!(report.contains("Write gui_runtime_open_plan.json"));
    assert!(report.contains("Do not claim the GUI can open until"));
    assert!(report.contains("Resolve the runtime mount route"));
    assert!(report.contains("Write gui_runtime_evidence_contract.json"));
}

#[test]
fn gui_objective_audit_includes_output_audit_registration_syntax() {
    let root = unique_temp_dir("gui-objective-audit-output-syntax");
    let workflow_dir = root.join("workflow");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"generated_ready\": false,\n  \"safe_blocked\": true,\n  \"code_delivery_ready\": false,\n  \"all_four_inputs_ready\": true,\n  \"playability_boundary\": {\"status\": \"runtime_evidence_missing\"}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"apply_blocked\",\n  \"ok\": false,\n  \"questions\": [\"Fix output registration\"],\n  \"recommended_game_code\": [{\"role\":\"gui_evidence_required\",\"status\":\"evidence_required\",\"written_to_mod\":false}]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"safe_blocked\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"apply_final_check_ok\": false, \"apply_output_audit_ok\": false, \"unknown_blockers_ready\": true, \"no_guessed_code_saved_when_blocked\": true, \"runtime_contract_written\": true},\n  \"changed_files\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_output_audit.json"),
        "{\n  \"schema\": \"hoi4skill.gui_output_audit.v1\",\n  \"ok\": false,\n  \"blockers\": [\"scripted_gui_click_handler_missing_interface_button:test_gui:refresh_click\", \"interface_window_unregistered_in_scripted_guis:lonely_window\"],\n  \"recommended_syntax\": [\"For every scripted_gui click handler, add a matching interface buttonType name or change the structured widget id; do not leave a click target that has no button.\", \"Pair common/scripted_guis/<id>.txt with interface/<window>.gui: scripted_gui = { window_name = <existing_containerWindowType_name> } and keep the same window_name in the interface container.\"]\n}\n",
    )
    .unwrap();
    write_gui_objective_context_sidecars(&workflow_dir);
    let output = root.join("audit.json");

    cmd_gui_objective_audit(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"safe_blocked_with_diagnostics\""));
    assert!(report.contains("\"syntax_and_file_error_diagnostics_ready\": true"));
    assert!(report.contains("For every scripted_gui click handler"));
    assert!(report.contains("Pair common/scripted_guis/<id>.txt with interface/<window>.gui"));
}

#[test]
fn gui_one_shot_gate_blocks_unknown_tag_and_mount_with_indexed_context() {
    let root = unique_temp_dir("gui-one-shot-gate-unknown-tag-mount");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("one_shot.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();

    cmd_gui_one_shot_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "顶部栏工业界面，目标：ZZZ，挂载点：invented_tab，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--parent-window-token".to_string(),
        "invented_tab".to_string(),
        "--prefix".to_string(),
        "unknown_symbol_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let workflow = read_utf8_lossy(&output_dir.join("gui_request_workflow.json")).unwrap();
    let related_context =
        read_utf8_lossy(&output_dir.join("gui_related_code_context.json")).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("gui_repair_context.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"safe_blocked\""));
    assert!(report.contains("\"generated_ready\": false"));
    assert!(report.contains("\"safe_blocked\": true"));
    assert!(report.contains("\"unknown_symbol_safety_summary\""));
    assert!(report.contains("\"tag_unknown_count\": 1"));
    assert!(report.contains("\"mount_unknown_count\": 1"));
    assert!(report.contains("\"candidate_selection_allowed\": true"));
    assert!(report.contains("\"must_not_write_final_code\": true"));
    assert!(report.contains("\"changed_file_count\": 0"));
    assert!(report.contains("tag:unresolved_country_or_cosmetic_tag_reference:ZZZ"));
    assert!(report.contains("mount:unknown_parent_window_token_mount:invented_tab"));
    assert!(report.contains("\"country_or_cosmetic_tag_candidate\""));
    assert!(report.contains("\"parent_window_token_candidate\""));
    assert!(report.contains("\"safe_block_ready\": true"));
    assert!(report.contains("\"static_generation_ready\": false"));
    assert!(workflow.contains("unresolved_country_or_cosmetic_tag_reference:ZZZ"));
    assert!(workflow.contains("unknown_parent_window_token_mount:invented_tab"));
    assert!(workflow.contains("candidate_parent_window_token:top_bar"));
    assert!(workflow.contains("\"written_to_mod\": false"));
    assert!(workflow.contains("No final tag-scoped GUI code is recommended for `ZZZ`"));
    assert!(related_context.contains("\"kind\": \"country_or_cosmetic_tag\""));
    assert!(related_context.contains("\"candidate_evidence\""));
    assert!(related_context.contains("\"value\": \"CHI\""));
    assert!(related_context.contains("\"kind\": \"parent_window_token\""));
    assert!(related_context.contains("\"candidate_count\": 1"));
    assert!(repair_context.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(!target.join("interface").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
}

#[test]
fn gui_request_workflow_calls_indexed_scripted_effect_action() {
    let root = unique_temp_dir("gui-request-workflow-indexed-action");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(target.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_effects")
            .join("existing_gui_actions.txt"),
        "existing_gui_bonus_effect = {\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_action_button\" texturefile = \"gfx/interface/action_button.dds\" }\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("action_button.dds"),
        "",
    )
    .unwrap();
    fs::write(target.join("gfx").join("interface").join("close.dds"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据\n按钮图标：GFX_action_button\n点击调用 scripted_effect: existing_gui_bonus_effect".to_string(),
        "--prefix".to_string(),
        "action_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let scripted_gui = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_guis")
            .join("action_panel_gui.txt"),
    )
    .unwrap();
    let scripted_effects = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_effects")
            .join("action_panel_gui.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"action_intent\""));
    assert!(report.contains("\"status\": \"verified_scripted_effect\""));
    assert!(report.contains("\"verified_scripted_effect\": \"existing_gui_bonus_effect\""));
    assert!(report.contains("\"id\": \"action_intent\""));
    assert!(report.contains("indexed_scripted_effect:existing_gui_bonus_effect"));
    assert!(intent.contains("click_effect: action_panel_button_action"));
    assert!(intent.contains("call_scripted_effect: existing_gui_bonus_effect"));
    assert!(apply_report.contains("\"final_check_ok\": true"));
    assert!(apply_report.contains("\"strict_validation_ok\": true"));
    assert!(scripted_gui.contains("action_panel_button_action = yes"));
    assert!(scripted_effects.contains("action_panel_button_action = {"));
    assert!(scripted_effects.contains("existing_gui_bonus_effect = yes"));
    assert!(!scripted_effects.contains("existing_gui_bonus_effect = {"));
}

#[test]
fn gui_request_workflow_generates_text_and_icon_widgets_from_request() {
    let root = unique_temp_dir("gui-request-workflow-text-icon-widgets");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("gui_icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_status_icon\" texturefile = \"gfx/interface/status_icon.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        target.join("gfx").join("interface").join("status_icon.dds"),
        "",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面\n显示文本：当前状态稳定\n显示图标：GFX_status_icon\n刷新工业数据".to_string(),
        "--prefix".to_string(),
        "workflow_mixed_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("workflow_mixed_panel_window.gui"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("indexed_sprite:GFX_status_icon"));
    assert!(intent.contains("type: text"));
    assert!(intent.contains("localisation: 当前状态稳定"));
    assert!(intent.contains("type: icon"));
    assert!(intent.contains("sprite: GFX_status_icon"));
    assert!(apply_report.contains("\"output_audit_ok\": true"));
    assert!(apply_report.contains("\"final_code_safety_status\": \"written_after_final_check\""));
    assert!(apply_report.contains("\"final_code_safety_status\": \"passed_strict_code_index\""));
    assert!(interface.contains("instantTextBoxType"));
    assert!(interface.contains("iconType"));
    assert!(interface.contains("spriteType = \"GFX_status_icon\""));
}

#[test]
fn gui_request_workflow_final_check_uses_original_request_text_source() {
    let root = unique_temp_dir("gui-request-workflow-original-text-source");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "标题：原始请求标题\n工业统计界面：刷新工业数据".to_string(),
        "--prefix".to_string(),
        "source_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let request_source = read_utf8_lossy(&output_dir.join("user_request.txt")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let text_alignment_gate =
        read_utf8_lossy(&output_dir.join("gui_text_alignment_gate.json")).unwrap();
    let explicit_text_alignment_gate = root.join("explicit_gui_text_alignment_gate.json");
    let explicit_text_alignment_err = cmd_gui_text_alignment_gate(&[
        "--workflow-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        explicit_text_alignment_gate.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let explicit_text_alignment_gate = read_utf8_lossy(&explicit_text_alignment_gate).unwrap();
    let text_alignment = read_utf8_lossy(
        &target
            .join(".hoi4skill")
            .join("gui_staging")
            .join("source_text_panel_gui")
            .join(".hoi4skill")
            .join("gui_final_checks")
            .join("source_text_panel_gui")
            .join("text_alignment.json"),
    )
    .unwrap();
    assert!(!target
        .join("common")
        .join("scripted_guis")
        .join("source_text_panel_gui.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"intent_generated\": true"));
    assert!(report.contains("\"apply_error\": \"apply-gui-intent did not pass\""));
    assert!(request_source.contains("原始请求标题"));
    assert!(apply_report.contains("final_check:text_alignment_failed:text alignment failed"));
    assert!(apply_report.contains("\"text_alignment_missing_count\": 1"));
    assert!(apply_report.contains("\"expected_visible_texts\""));
    assert!(apply_report.contains("\"rollback\": null"));
    assert_eq!(
        explicit_text_alignment_err,
        "gui-text-alignment-gate did not pass"
    );
    assert!(text_alignment_gate.contains("\"schema\": \"hoi4skill.gui_text_alignment_gate.v1\""));
    assert!(text_alignment_gate.contains("\"status\": \"text_alignment_incomplete\""));
    assert!(text_alignment_gate.contains("\"ok\": false"));
    assert!(text_alignment_gate.contains("\"text_alignment_missing_count\": 1"));
    assert!(explicit_text_alignment_gate.contains("\"ok\": false"));
    assert!(explicit_text_alignment_gate.contains("missing_count_zero"));
    assert!(text_alignment.contains("user_request.txt"));
    assert!(text_alignment.contains("原始请求标题"));
    assert!(text_alignment.contains("\"missing_count\": 1"));
}

#[test]
fn gui_request_workflow_passes_error_log_to_apply_final_check() {
    let root = unique_temp_dir("gui-request-workflow-error-log");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    let error_log = root.join("error.log");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "[23:00:02][gui.cpp:211]: Could not find window in file: \"interface/workflow_log_panel_window.gui\" near line: 5\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据".to_string(),
        "--prefix".to_string(),
        "workflow_log_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    assert!(!target
        .join("interface")
        .join("workflow_log_panel_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"apply_error\": \"apply-gui-intent did not pass\""));
    assert!(apply_report.contains("\"error_log_ok\": false"));
    assert!(apply_report.contains("\"error_log_gui_diagnostic_count\": 1"));
    assert!(apply_report.contains("Could not find window"));
    assert!(apply_report.contains("error_log_gui_diagnostics_effective:1"));
    assert!(apply_report.contains("error_log_diagnostics_effective:1"));
}

#[test]
fn gui_error_regression_blocks_new_gui_error_log_diagnostics() {
    let root = unique_temp_dir("gui-error-regression-blocks");
    let mod_root = root.join("mod");
    let interface_dir = mod_root.join("interface");
    let error_log = root.join("error.log");
    let output = root.join("gui_error_regression.json");
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        interface_dir.join("bad_window.gui"),
        "guiTypes = { containerWindowType = { name = \"bad_window\" } }\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "[23:00:00][gui.cpp:100]: Could not find spriteType \"GFX_missing\" in file: \"interface/bad_window.gui\" near line: 2\n",
    )
    .unwrap();

    let err = cmd_gui_error_regression(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        error_log.to_string_lossy().to_string(),
        "--changed".to_string(),
        "interface/bad_window.gui".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-error-regression did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_error_regression.v1\""));
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"gui_error_diagnostic_count\": 1"));
    assert!(report.contains("\"id\": \"no_new_gui_errors\""));
    assert!(report.contains("interface/bad_window.gui"));
}

#[test]
fn gui_error_regression_filters_baseline_gui_errors() {
    let root = unique_temp_dir("gui-error-regression-baseline");
    let mod_root = root.join("mod");
    let interface_dir = mod_root.join("interface");
    let error_log = root.join("error.log");
    let baseline = root.join("baseline_error_log_report.json");
    let output = root.join("gui_error_regression.json");
    let line = "[23:00:00][gui.cpp:100]: Could not find spriteType \"GFX_old\" in file: \"interface/old_window.gui\" near line: 2\n";
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(interface_dir.join("old_window.gui"), "guiTypes = {}\n").unwrap();
    fs::write(&error_log, line).unwrap();
    fs::write(
        &baseline,
        json::report_json(&serde_json::json!({
            "schema": "hoi4skill.error_log_report.v1",
            "diagnostics": [
                {
                    "raw": line.trim()
                }
            ]
        })),
    )
    .unwrap();

    cmd_gui_error_regression(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        error_log.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--changed".to_string(),
        "interface/old_window.gui".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"passed\""));
    assert!(report.contains("\"gui_error_diagnostic_count\": 0"));
    assert!(report.contains("\"baseline_filtered\": 1"));
}

#[test]
fn gui_visual_smoke_requires_visual_evidence_after_code_passes() {
    let root = unique_temp_dir("gui-visual-smoke-requires-evidence");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let output = root.join("gui_visual_smoke.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_visual_smoke(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-visual-smoke did not pass");
    assert!(report.contains("\"status\": \"code_only_needs_visual_evidence\""));
    assert!(report.contains("\"code_passed\": true"));
    assert!(report.contains("\"visual_passed\": false"));
    assert!(report.contains("\"id\": \"window_open_evidence\""));
}

#[test]
fn gui_visual_smoke_uses_top_level_apply_ok_not_nested_ok() {
    let root = unique_temp_dir("gui-visual-smoke-top-level-ok");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let screenshot = root.join("gui.png");
    let output = root.join("gui_visual_smoke.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": false,\n  \"final_check_ok\": true,\n  \"final_check\": {\"strict_validation_ok\": true},\n  \"objective_acceptance\": [{\"id\": \"nested\", \"ok\": true}]\n}\n",
    )
    .unwrap();
    fs::write(&screenshot, "fake screenshot evidence").unwrap();

    let err = cmd_gui_visual_smoke(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--resolution".to_string(),
        "1920x1080".to_string(),
        "--ui-scale".to_string(),
        "1.0".to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "button clicked".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-visual-smoke did not pass");
    assert!(report.contains("\"status\": \"blocked_until_code_passes\""));
    assert!(report.contains("\"code_passed\": false"));
    assert!(report.contains("\"visual_passed\": false"));
}

#[test]
fn gui_visual_smoke_passes_with_window_screenshot_text_and_click_evidence() {
    let root = unique_temp_dir("gui-visual-smoke-passes");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let screenshot = root.join("gui.png");
    let output = root.join("gui_visual_smoke.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(&screenshot, "fake screenshot evidence").unwrap();

    cmd_gui_visual_smoke(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--resolution".to_string(),
        "1920x1080".to_string(),
        "--ui-scale".to_string(),
        "1.0".to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "refresh button clicked without new GUI error.log diagnostics".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"passed\""));
    assert!(report.contains("\"visual_passed\": true"));
    assert!(report.contains("\"id\": \"click_evidence\""));
}

#[test]
fn gui_visual_smoke_strict_image_blocks_fake_screenshot_and_hashes_real_image() {
    let root = unique_temp_dir("gui-visual-smoke-strict-image");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let screenshot = root.join("gui.png");
    let blocked_output = root.join("blocked_gui_visual_smoke.json");
    let passed_output = root.join("passed_gui_visual_smoke.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(&screenshot, "fake screenshot evidence").unwrap();

    let err = cmd_gui_visual_smoke(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--resolution".to_string(),
        "120x80".to_string(),
        "--ui-scale".to_string(),
        "1.0".to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "button clicked".to_string(),
        "--strict-image".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-visual-smoke did not pass");
    assert!(blocked.contains("\"strict_image_required\": true"));
    assert!(blocked.contains("\"strict_screenshot_ready\": false"));
    assert!(blocked.contains("\"visual_passed\": false"));

    let pixels = vec![255u8; 120 * 80 * 4];
    write_test_png_rgba(&screenshot, 120, 80, &pixels);
    cmd_gui_visual_smoke(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--resolution".to_string(),
        "120x80".to_string(),
        "--ui-scale".to_string(),
        "1.0".to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "button clicked".to_string(),
        "--strict-image".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"visual_passed\": true"));
    assert!(passed.contains("\"strict_screenshot_ready\": true"));
    assert!(passed.contains("\"screenshot_hash\": \""));
    assert!(passed.contains("\"image_probe\": {\"format\": \"png\""));
}

#[test]
fn gui_playability_gate_blocks_without_visual_smoke_report() {
    let root = unique_temp_dir("gui-playability-gate-missing-visual");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let output = root.join("gui_playability_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &error_report,
        "{\n  \"schema\": \"hoi4skill.gui_error_regression.v1\",\n  \"ok\": true,\n  \"gui_error_diagnostic_count\": 0\n}\n",
    )
    .unwrap();

    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-playability-gate did not pass");
    assert!(report.contains("\"status\": \"blocked_visual_smoke\""));
    assert!(report.contains("\"code_passed\": true"));
    assert!(report.contains("\"error_regression_passed\": true"));
    assert!(report.contains("\"visual_passed\": false"));
    assert!(report.contains("gui-visual-smoke report"));
    assert!(report.contains("\"blocking_details\""));
    assert!(report.contains("\"id\": \"visual_smoke\", \"status\": \"missing_report\""));
    assert!(report.contains("hoi4skill gui-visual-smoke"));
}

#[test]
fn gui_playability_gate_passes_with_code_error_and_visual_evidence() {
    let root = unique_temp_dir("gui-playability-gate-passes");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let output = root.join("gui_playability_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &error_report,
        "{\n  \"schema\": \"hoi4skill.gui_error_regression.v1\",\n  \"ok\": true,\n  \"gui_error_diagnostic_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_report,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"ok\": true,\n  \"code_passed\": true,\n  \"visual_passed\": true\n}\n",
    )
    .unwrap();

    cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_playability_gate.v1\""));
    assert!(report.contains("\"status\": \"playable_ready\""));
    assert!(report.contains("\"playable_ready\": true"));
    assert!(report.contains("\"id\": \"code_final_check\""));
    assert!(report.contains("\"id\": \"gui_error_regression\""));
    assert!(report.contains("\"id\": \"visual_smoke\""));
}

#[test]
fn gui_playability_gate_requires_runtime_text_fit_matrix_when_requested() {
    let root = unique_temp_dir("gui-playability-gate-text-fit");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let text_fit_matrix = root.join("gui_runtime_text_fit_matrix.json");
    let blocked_output = root.join("blocked_gate.json");
    let passed_output = root.join("passed_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &error_report,
        "{\n  \"schema\": \"hoi4skill.gui_error_regression.v1\",\n  \"ok\": true,\n  \"gui_error_diagnostic_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_report,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-playability-gate did not pass");
    assert!(blocked.contains("\"status\": \"blocked_text_fit_matrix\""));
    assert!(blocked.contains("\"text_fit_matrix_required\": true"));
    assert!(blocked.contains("\"text_fit_matrix_ready\": false"));
    assert!(blocked.contains("\"id\": \"runtime_text_fit_matrix\""));
    assert!(blocked.contains("hoi4skill gui-runtime-text-fit-matrix"));

    fs::write(
        &text_fit_matrix,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_text_fit_matrix.v1\",\n  \"text_fit_matrix_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix.to_string_lossy().to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"playable_ready\""));
    assert!(passed.contains("\"playable_ready\": true"));
    assert!(passed.contains("\"text_fit_matrix_ready\": true"));
}

#[test]
fn gui_playability_gate_can_require_game_runtime_smoke() {
    let root = unique_temp_dir("gui-playability-gate-runtime");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let game_smoke = root.join("gui_game_smoke.json");
    let blocked_output = root.join("blocked_gate.json");
    let passed_output = root.join("passed_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_report, "{\n  \"ok\": true\n}\n").unwrap();
    fs::write(&visual_report, "{\n  \"visual_passed\": true\n}\n").unwrap();

    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--require-game-smoke".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-playability-gate did not pass");
    assert!(blocked.contains("\"game_smoke_required\": true"));
    assert!(blocked.contains("\"game_smoke_passed\": false"));
    assert!(blocked.contains("\"id\": \"game_runtime_smoke\", \"status\": \"missing_report\""));

    fs::write(
        &game_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-game-smoke".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let weak_blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-playability-gate did not pass");
    assert!(weak_blocked.contains("\"game_smoke_report_passed\": true"));
    assert!(weak_blocked.contains("\"game_smoke_launch_plan_passed\": false"));
    assert!(weak_blocked.contains("launch-plan evidence"));

    fs::write(
        &game_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true,\n  \"launch_plan_passed\": true\n}\n",
    )
    .unwrap();
    cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-game-smoke".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"playable_ready\": true"));
    assert!(passed.contains("\"game_smoke_passed\": true"));
    assert!(passed.contains("\"game_smoke_launch_plan_passed\": true"));
}

#[test]
fn gui_runtime_log_probe_checks_window_and_gui_errors() {
    let root = unique_temp_dir("gui-runtime-log-probe");
    let mod_root = root.join("mod");
    let error_log = root.join("error.log");
    let blocked_output = root.join("blocked_log_probe.json");
    let passed_output = root.join("passed_log_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &error_log,
        "[gui.cpp:1]: Could not find spriteType GFX_missing_button\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_log_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-log-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_log_probe.v1\""));
    assert!(blocked.contains("\"log_probe_ready\": false"));
    assert!(blocked.contains("could not find spritetype"));

    fs::write(&error_log, "opened test_gui_window\nchanged_state_token\n").unwrap();
    cmd_gui_runtime_log_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"log_probe_ready\": true"));
    assert!(passed.contains("\"window_evidence\": true"));
    assert!(passed.contains("\"gui_error_free\": true"));
}

#[test]
fn gui_runtime_screenshot_requires_nonempty_file() {
    let root = unique_temp_dir("gui-runtime-screenshot");
    let mod_root = root.join("mod");
    let screenshot = root.join("gui.png");
    let blocked_output = root.join("blocked_screenshot.json");
    let passed_output = root.join("passed_screenshot.json");
    let strict_blocked_output = root.join("blocked_strict_screenshot.json");
    let strict_passed_output = root.join("passed_strict_screenshot.json");
    fs::create_dir_all(&mod_root).unwrap();

    let err = cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-screenshot did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_screenshot.v1\""));
    assert!(blocked.contains("\"screenshot_ready\": false"));
    assert!(blocked.contains("\"status\": \"blocked_missing_screenshot\""));

    fs::write(&screenshot, "fake screenshot").unwrap();
    cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();

    let err = cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--strict-image".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        strict_blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let strict_blocked = read_utf8_lossy(&strict_blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-screenshot did not pass");
    assert!(strict_blocked.contains("\"strict_image_required\": true"));
    assert!(strict_blocked.contains("\"strict_image_ready\": false"));
    assert!(strict_blocked.contains("screenshot_image_header_unreadable"));

    let pixels = vec![255u8; 320 * 180 * 4];
    write_test_png_rgba(&screenshot, 320, 180, &pixels);
    cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--strict-image".to_string(),
        "--min-width".to_string(),
        "300".to_string(),
        "--min-height".to_string(),
        "160".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        strict_passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let strict_passed = read_utf8_lossy(&strict_passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"screenshot_ready\": true"));
    assert!(passed.contains("\"screenshot_nonempty\": true"));
    assert!(strict_passed.contains("\"screenshot_ready\": true"));
    assert!(strict_passed.contains("\"strict_image_ready\": true"));
    assert!(strict_passed.contains("\"image_header_ready\": true"));
    assert!(strict_passed.contains("\"width\": 320"));
    assert!(strict_passed.contains("\"height\": 180"));
}

#[test]
fn gui_runtime_visual_probe_requires_targets_and_dimensions() {
    let root = unique_temp_dir("gui-runtime-visual-probe");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let screenshot_report = root.join("gui_runtime_screenshot.json");
    let screenshot = root.join("gui.png");
    let blocked_output = root.join("blocked_visual_probe.json");
    let passed_output = root.join("passed_visual_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &screenshot_report,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &screenshot,
        [
            0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0,
            0, 3, 0, 0, 0, 2, 0, 8, 6, 0, 0, 0, 0, 0, 0, 0,
        ],
    )
    .unwrap();

    let err = cmd_gui_runtime_visual_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--resolution".to_string(),
        "1920x1080".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-visual-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\""));
    assert!(blocked.contains("\"visual_probe_ready\": false"));
    assert!(blocked.contains("missing_expected_widget_targets"));

    cmd_gui_runtime_visual_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--expected-widget".to_string(),
        "refresh_button".to_string(),
        "--resolution".to_string(),
        "640x360".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"visual_probe_ready\": true"));
    assert!(passed.contains("\"width\": 768"));
    assert!(passed.contains("refresh_button"));
}

#[test]
fn gui_runtime_visual_matrix_requires_resolution_scale_and_hash_evidence() {
    let root = unique_temp_dir("gui-runtime-visual-matrix");
    let mod_root = root.join("mod");
    let visual_smoke = root.join("gui_visual_smoke.json");
    let visual_probe = root.join("gui_runtime_visual_probe.json");
    let screenshot_report = root.join("gui_runtime_screenshot.json");
    let blocked_resolution_output = root.join("blocked_resolution_matrix.json");
    let blocked_hash_output = root.join("blocked_hash_matrix.json");
    let passed_output = root.join("passed_visual_matrix.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &visual_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true,\n  \"resolution\": \"1920x1080\",\n  \"ui_scale\": \"1.0\",\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\",\n  \"visual_probe_ready\": true,\n  \"resolution\": \"1920x1080\"\n}\n",
    )
    .unwrap();
    fs::write(
        &screenshot_report,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_visual_matrix(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--visual-smoke".to_string(),
        visual_smoke.to_string_lossy().to_string(),
        "--require-resolution".to_string(),
        "1366x768".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_resolution_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_resolution = read_utf8_lossy(&blocked_resolution_output).unwrap();
    assert_eq!(err, "gui-runtime-visual-matrix did not pass");
    assert!(blocked_resolution.contains("\"visual_matrix_ready\": false"));
    assert!(blocked_resolution.contains("missing_required_resolution:1366x768"));

    fs::write(
        &visual_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true,\n  \"resolution\": \"1920x1080\",\n  \"ui_scale\": \"1.0\"\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_visual_matrix(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--visual-smoke".to_string(),
        visual_smoke.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--require-resolution".to_string(),
        "1920x1080".to_string(),
        "--require-ui-scale".to_string(),
        "1.0".to_string(),
        "--require-visual-probe".to_string(),
        "--require-runtime-screenshot".to_string(),
        "--require-screenshot-hash".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_hash_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_hash = read_utf8_lossy(&blocked_hash_output).unwrap();
    assert_eq!(err, "gui-runtime-visual-matrix did not pass");
    assert!(blocked_hash.contains("\"require_screenshot_hash\": true"));
    assert!(blocked_hash.contains("visual_smoke_not_ready"));

    fs::write(
        &visual_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true,\n  \"resolution\": \"1920x1080\",\n  \"ui_scale\": \"1.0\",\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_visual_matrix(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--visual-smoke".to_string(),
        visual_smoke.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--require-resolution".to_string(),
        "1920x1080".to_string(),
        "--require-ui-scale".to_string(),
        "1.0".to_string(),
        "--require-visual-probe".to_string(),
        "--require-runtime-screenshot".to_string(),
        "--require-screenshot-hash".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"schema\": \"hoi4skill.gui_runtime_visual_matrix.v1\""));
    assert!(passed.contains("\"visual_matrix_ready\": true"));
    assert!(passed.contains("\"available_resolutions\": [\"1920x1080\"]"));
    assert!(passed.contains("\"available_ui_scales\": [\"1.0\"]"));
    assert!(passed.contains("\"screenshot_hashes\": [\"hash-a\"]"));
}

#[test]
fn gui_runtime_text_fit_matrix_blocks_overflow_and_accepts_report_matrix() {
    let root = unique_temp_dir("gui-runtime-text-fit-matrix");
    let mod_root = root.join("mod");
    let visual_smoke = root.join("gui_visual_smoke.json");
    let text_fit_report = root.join("gui_text_fit_report.json");
    let blocked_output = root.join("blocked_text_fit_matrix.json");
    let passed_output = root.join("passed_text_fit_matrix.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &visual_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true,\n  \"resolution\": \"1920x1080\",\n  \"ui_scale\": \"1.0\",\n  \"checks\": {\"text_fit_ok\": false}\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_text_fit_matrix(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--visual-smoke".to_string(),
        visual_smoke.to_string_lossy().to_string(),
        "--require-resolution".to_string(),
        "1920x1080".to_string(),
        "--require-ui-scale".to_string(),
        "1.0".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-text-fit-matrix did not pass");
    assert!(blocked.contains("\"text_fit_matrix_ready\": false"));
    assert!(blocked.contains("text_fit_overflow"));

    fs::write(
        &visual_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true,\n  \"resolution\": \"1920x1080\",\n  \"ui_scale\": \"1.0\",\n  \"checks\": {\"text_fit_ok\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        &text_fit_report,
        "{\n  \"schema\": \"hoi4skill.gui_text_fit_report.v1\",\n  \"ok\": true,\n  \"text_fit_ok\": true,\n  \"summary\": \"no overflow\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_text_fit_matrix(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--visual-smoke".to_string(),
        visual_smoke.to_string_lossy().to_string(),
        "--text-fit-report".to_string(),
        text_fit_report.to_string_lossy().to_string(),
        "--require-resolution".to_string(),
        "1920x1080".to_string(),
        "--require-ui-scale".to_string(),
        "1.0".to_string(),
        "--require-text-fit-report".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"schema\": \"hoi4skill.gui_runtime_text_fit_matrix.v1\""));
    assert!(passed.contains("\"text_fit_matrix_ready\": true"));
    assert!(passed.contains("\"available_resolutions\": [\"1920x1080\"]"));
    assert!(passed.contains("\"available_ui_scales\": [\"1.0\"]"));
    assert!(passed.contains("\"ready_text_fit_reports\": 1"));
}

#[test]
fn gui_runtime_click_probe_requires_targeted_click_evidence() {
    let root = unique_temp_dir("gui-runtime-click-probe");
    let mod_root = root.join("mod");
    let before_log = root.join("before.log");
    let after_log = root.join("after.log");
    let click_plan = root.join("gui_runtime_click_plan.json");
    let blocked_output = root.join("blocked_click_probe.json");
    let blocked_plan_output = root.join("blocked_plan_click_probe.json");
    let passed_output = root.join("passed_click_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(&before_log, "before\n").unwrap();
    fs::write(&after_log, "before\nrefresh_button clicked\n").unwrap();
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"executed\": false,\n  \"target_widget\": \"refresh_button\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_click_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "button clicked".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-click-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_click_probe.v1\""));
    assert!(blocked.contains("\"click_probe_ready\": false"));
    assert!(blocked.contains("click_evidence_must_name_target_widget"));

    let err = cmd_gui_runtime_click_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--require-executed-click".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked and no new GUI errors".to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_plan_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_plan = read_utf8_lossy(&blocked_plan_output).unwrap();
    assert_eq!(err, "gui-runtime-click-probe did not pass");
    assert!(blocked_plan.contains("\"require_executed_click\": true"));
    assert!(blocked_plan.contains("\"click_plan_executed\": false"));
    assert!(blocked_plan.contains("click_plan_executed_required"));
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"executed\": true,\n  \"target_widget\": \"refresh_button\"\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_click_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--require-executed-click".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked and no new GUI errors".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--require-log-change".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"click_probe_ready\": true"));
    assert!(passed.contains("\"executed_click_ready\": true"));
    assert!(passed.contains("\"log_change_ok\": true"));
}

#[test]
fn gui_runtime_layout_probe_extracts_widget_rectangles() {
    let root = unique_temp_dir("gui-runtime-layout-probe");
    let mod_root = root.join("mod");
    let interface_dir = mod_root.join("interface");
    let blocked_output = root.join("blocked_layout_probe.json");
    let passed_output = root.join("passed_layout_probe.json");
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        interface_dir.join("test_gui.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"refresh_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_layout_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--expected-widget".to_string(),
        "missing_button".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-layout-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\""));
    assert!(blocked.contains("\"layout_probe_ready\": false"));
    assert!(blocked.contains("missing_widget_layout:missing_button"));

    cmd_gui_runtime_layout_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--expected-widget".to_string(),
        "refresh_button".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"layout_probe_ready\": true"));
    assert!(passed.contains("\"name\": \"refresh_button\""));
    assert!(passed.contains("\"click_x\": 160"));
    assert!(passed.contains("\"click_y\": 100"));
}

#[test]
fn gui_runtime_click_plan_uses_layout_probe_coordinates() {
    let root = unique_temp_dir("gui-runtime-click-plan");
    let mod_root = root.join("mod");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let output = root.join("gui_runtime_click_plan.json");
    let after_log = root.join("after.log");
    let after_screenshot = root.join("after.png");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true,\n  \"click_targets\": [\n    {\"name\": \"refresh_button\", \"click_x\": 160, \"click_y\": 100}\n  ]\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_click_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_click_plan.v1\""));
    assert!(report.contains("\"click_plan_ready\": true"));
    assert!(report.contains("\"post_click_evidence_planned\": true"));
    assert!(report.contains("after.log"));
    assert!(report.contains("after.png"));
    assert!(report.contains("\"click_x\": 160"));
    assert!(report.contains("\"click_y\": 100"));
}

#[test]
fn gui_runtime_click_plan_inherits_target_and_evidence_from_session_plan() {
    let root = unique_temp_dir("gui-runtime-click-plan-session");
    let mod_root = root.join("mod");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let session_plan = root.join("gui_runtime_session_plan.json");
    let after_log = root.join("session_after.log");
    let after_screenshot = root.join("session_after.png");
    let output = root.join("gui_runtime_click_plan.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true,\n  \"click_targets\": [\n    {\"name\": \"refresh_button\", \"click_x\": 160, \"click_y\": 100}\n  ]\n}\n",
    )
    .unwrap();
    fs::write(
        &session_plan,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_runtime_session_plan.v1",
            "session_plan_ready": true,
            "click_target": "refresh_button",
            "error_log": after_log.to_string_lossy(),
            "screenshot": after_screenshot.to_string_lossy()
        })),
    )
    .unwrap();

    cmd_gui_runtime_click_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan.to_string_lossy().to_string(),
        "--require-session-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"click_plan_ready\": true"));
    assert!(report.contains("\"session_plan_ready\": true"));
    assert!(report.contains("\"target_widget\": \"refresh_button\""));
    assert!(report.contains("session_after.log"));
    assert!(report.contains("session_after.png"));
}

#[test]
fn gui_runtime_pixel_probe_blocks_blank_region_and_accepts_visible_pixels() {
    let root = unique_temp_dir("gui-runtime-pixel-probe");
    let mod_root = root.join("mod");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let screenshot = root.join("gui.png");
    let blocked_output = root.join("blocked_pixel_probe.json");
    let passed_output = root.join("passed_pixel_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true,\n  \"click_targets\": [\n    {\"name\": \"refresh_button\", \"x\": 2, \"y\": 2, \"width\": 4, \"height\": 4, \"click_x\": 4, \"click_y\": 4}\n  ]\n}\n",
    )
    .unwrap();
    let blank = vec![0u8; 10 * 10 * 4];
    write_test_png_rgba(&screenshot, 10, 10, &blank);

    let err = cmd_gui_runtime_pixel_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-pixel-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\""));
    assert!(blocked.contains("\"pixel_probe_ready\": false"));
    assert!(blocked.contains("pixel_target_color_range_low:refresh_button"));

    let mut visible = vec![0u8; 10 * 10 * 4];
    for y in 2..6 {
        for x in 2..6 {
            let idx = ((y * 10 + x) * 4) as usize;
            visible[idx] = if (x + y) % 2 == 0 { 220 } else { 20 };
            visible[idx + 1] = 80;
            visible[idx + 2] = 30;
            visible[idx + 3] = 255;
        }
    }
    write_test_png_rgba(&screenshot, 10, 10, &visible);
    cmd_gui_runtime_pixel_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"pixel_probe_ready\""));
    assert!(passed.contains("\"pixel_probe_ready\": true"));
    assert!(passed.contains("\"target_widget\": \"refresh_button\""));
    assert!(passed.contains("\"within_screenshot\": true"));
}

#[test]
fn gui_runtime_state_probe_requires_machine_state_delta() {
    let root = unique_temp_dir("gui-runtime-state-probe");
    let mod_root = root.join("mod");
    let before_log = root.join("before.log");
    let after_log = root.join("after.log");
    let before_screenshot = root.join("before.png");
    let after_screenshot = root.join("after.png");
    let blocked_output = root.join("blocked_state_probe.json");
    let passed_output = root.join("passed_state_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(&before_log, "opened test_gui_window\n").unwrap();
    fs::write(&after_log, "opened test_gui_window\n").unwrap();
    let mut before_pixels = vec![0u8; 8 * 8 * 4];
    let mut after_pixels = vec![0u8; 8 * 8 * 4];
    for idx in (0..before_pixels.len()).step_by(4) {
        before_pixels[idx] = 80;
        before_pixels[idx + 1] = 80;
        before_pixels[idx + 2] = 80;
        before_pixels[idx + 3] = 255;
        after_pixels[idx] = 40;
        after_pixels[idx + 1] = 180;
        after_pixels[idx + 2] = 220;
        after_pixels[idx + 3] = 255;
    }
    write_test_png_rgba(&before_screenshot, 8, 8, &before_pixels);
    write_test_png_rgba(&after_screenshot, 8, 8, &before_pixels);

    let err = cmd_gui_runtime_state_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-state-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_state_probe.v1\""));
    assert!(blocked.contains("\"state_probe_ready\": false"));
    assert!(blocked.contains("\"screenshot_pair_ready\": true"));
    assert!(blocked.contains("\"screenshot_changed\": false"));
    assert!(blocked.contains("post_click_state_change_not_observed"));

    fs::write(
        &after_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    write_test_png_rgba(&after_screenshot, 8, 8, &after_pixels);
    cmd_gui_runtime_state_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"state_probe_ready\""));
    assert!(passed.contains("\"state_probe_ready\": true"));
    assert!(passed.contains("\"log_changed\": true"));
    assert!(passed.contains("\"screenshot_pair_ready\": true"));
    assert!(passed.contains("\"screenshot_changed\": true"));
    assert!(passed.contains("\"expected_token_hits\": [\"changed_state_token\"]"));
    assert!(passed.contains("\"machine_change_observed\": true"));
}

#[test]
fn gui_runtime_state_probe_inherits_target_logs_and_tokens_from_session_plan() {
    let root = unique_temp_dir("gui-runtime-state-probe-session");
    let mod_root = root.join("mod");
    let session_plan = root.join("gui_runtime_session_plan.json");
    let before_log = root.join("session_before.log");
    let after_log = root.join("session_after.log");
    let output = root.join("gui_runtime_state_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(&before_log, "opened test_gui_window\n").unwrap();
    fs::write(
        &after_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    fs::write(
        &session_plan,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_runtime_session_plan.v1",
            "session_plan_ready": true,
            "click_target": "refresh_button",
            "baseline": before_log.to_string_lossy(),
            "error_log": after_log.to_string_lossy(),
            "expected_runtime_tokens": ["changed_state_token"]
        })),
    )
    .unwrap();

    cmd_gui_runtime_state_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan.to_string_lossy().to_string(),
        "--require-session-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"state_probe_ready\": true"));
    assert!(report.contains("\"session_plan_ready\": true"));
    assert!(report.contains("\"target_widget\": \"refresh_button\""));
    assert!(report.contains("session_before.log"));
    assert!(report.contains("session_after.log"));
    assert!(report.contains("\"expected_token_hits\": [\"changed_state_token\"]"));
}

#[test]
fn gui_runtime_evidence_bundle_requires_machine_change_and_accepts_state_probe() {
    let root = unique_temp_dir("gui-runtime-evidence-bundle");
    let mod_root = root.join("mod");
    let before_log = root.join("before.log");
    let after_log = root.join("after.log");
    let state_probe = root.join("gui_runtime_state_probe.json");
    let blocked_output = root.join("blocked_bundle.json");
    let passed_output = root.join("passed_bundle.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(&before_log, "opened test_gui_window\n").unwrap();
    fs::write(&after_log, "opened test_gui_window\n").unwrap();

    let err = cmd_gui_runtime_evidence_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-bundle did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\""));
    assert!(blocked.contains("\"bundle_ready\": false"));
    assert!(blocked.contains("post_click_state_change_not_observed"));

    fs::write(
        &after_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    fs::write(
        &state_probe,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_runtime_state_probe.v1",
            "state_probe_ready": true,
            "target_widget": "refresh_button",
            "before_log": before_log.to_string_lossy(),
            "after_log": after_log.to_string_lossy(),
            "machine_change_observed": true,
            "after_log_gui_error_free": true,
            "expected_tokens": ["changed_state_token"]
        })),
    )
    .unwrap();
    cmd_gui_runtime_evidence_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--require-state-probe".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"bundle_ready\": true"));
    assert!(passed.contains("\"state_probe_ready\": true"));
    assert!(passed.contains("\"target_widget\": \"refresh_button\""));
    assert!(passed.contains("\"machine_change_observed\": true"));
    assert!(passed.contains("\"expected_token_hits\": [\"changed_state_token\"]"));
}

#[test]
fn gui_playability_gate_can_require_runtime_evidence_bundle() {
    let root = unique_temp_dir("gui-playability-runtime-bundle");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let bundle = root.join("gui_runtime_evidence_bundle.json");
    let blocked_output = root.join("blocked_playability.json");
    let passed_output = root.join("passed_playability.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &error_report,
        "{\n  \"schema\": \"hoi4skill.gui_error_regression.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_report,
        "{\n  \"schema\": \"hoi4skill.gui_visual_smoke.v1\",\n  \"visual_passed\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &bundle,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\",\n  \"bundle_ready\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--runtime-evidence-bundle".to_string(),
        bundle.to_string_lossy().to_string(),
        "--require-runtime-evidence-bundle".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-playability-gate did not pass");
    assert!(blocked.contains("\"status\": \"blocked_runtime_evidence_bundle\""));
    assert!(blocked.contains("\"runtime_evidence_bundle_required\": true"));
    assert!(blocked.contains("\"runtime_evidence_bundle_ready\": false"));

    fs::write(
        &bundle,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\",\n  \"bundle_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--runtime-evidence-bundle".to_string(),
        bundle.to_string_lossy().to_string(),
        "--require-runtime-evidence-bundle".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"playable_ready\": true"));
    assert!(passed.contains("\"runtime_evidence_bundle_ready\": true"));
}

#[test]
fn gui_runtime_evidence_contract_reports_missing_and_ready_runtime_evidence() {
    let root = unique_temp_dir("gui-runtime-evidence-contract");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let open_plan = root.join("gui_runtime_open_plan.json");
    let runner = root.join("gui_runtime_runner.json");
    let log_probe = root.join("gui_runtime_log_probe.json");
    let screenshot_report = root.join("gui_runtime_screenshot.json");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let click_plan = root.join("gui_runtime_click_plan.json");
    let visual_probe = root.join("gui_runtime_visual_probe.json");
    let pixel_probe = root.join("gui_runtime_pixel_probe.json");
    let click_probe = root.join("gui_runtime_click_probe.json");
    let state_probe = root.join("gui_runtime_state_probe.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let game_smoke = root.join("gui_game_smoke.json");
    let blocked_output = root.join("runtime_contract_blocked.json");
    let blocked_executed_click_output = root.join("runtime_contract_blocked_executed_click.json");
    let blocked_open_plan_output = root.join("runtime_contract_blocked_open_plan.json");
    let blocked_strict_screenshot_output =
        root.join("runtime_contract_blocked_strict_screenshot.json");
    let blocked_screenshot_consistency_output =
        root.join("runtime_contract_blocked_screenshot_consistency.json");
    let passed_output = root.join("runtime_contract_passed.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\""));
    assert!(blocked.contains("\"runtime_evidence_ready\": false"));
    assert!(blocked.contains("gui_runtime_runner.runner_ready=true"));
    assert!(blocked.contains("gui_runtime_log_probe.log_probe_ready=true"));
    assert!(blocked.contains("gui_runtime_screenshot.screenshot_ready=true"));
    assert!(blocked.contains("gui_runtime_layout_probe.layout_probe_ready=true"));
    assert!(blocked.contains("gui_runtime_click_plan.click_plan_ready=true"));
    assert!(blocked.contains("gui_runtime_visual_probe.visual_probe_ready=true"));
    assert!(blocked.contains("gui_runtime_pixel_probe.pixel_probe_ready=true"));
    assert!(blocked.contains("gui_runtime_click_probe.click_probe_ready=true"));
    assert!(blocked.contains("gui_runtime_state_probe.state_probe_ready=true"));
    assert!(blocked.contains("gui_visual_smoke.visual_passed=true"));
    assert!(blocked.contains("raw Clausewitz GUI code"));

    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &log_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"log_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &screenshot_report,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"executed\": false\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\",\n  \"visual_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &pixel_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\",\n  \"pixel_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &click_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_probe.v1\",\n  \"click_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &state_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_state_probe.v1\",\n  \"state_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_report, "{\n  \"ok\": true\n}\n").unwrap();
    fs::write(&visual_report, "{\n  \"visual_passed\": true\n}\n").unwrap();
    fs::write(
        &game_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true,\n  \"launch_plan_passed\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-strict-screenshot".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_strict_screenshot_output
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_strict_screenshot = read_utf8_lossy(&blocked_strict_screenshot_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_strict_screenshot.contains("\"require_strict_screenshot\": true"));
    assert!(blocked_strict_screenshot.contains("\"strict_screenshot_ready\": false"));
    assert!(blocked_strict_screenshot.contains("gui_runtime_screenshot.strict_image_ready=true"));
    fs::write(
        &screenshot_report,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true,\n  \"strict_image_ready\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-executed-click".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_executed_click_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_executed_click = read_utf8_lossy(&blocked_executed_click_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_executed_click.contains("\"require_executed_click\": true"));
    assert!(blocked_executed_click.contains("\"click_plan_executed\": false"));
    assert!(blocked_executed_click.contains("\"executed_click_ready\": false"));
    assert!(blocked_executed_click.contains("gui_runtime_click_plan.executed=true"));
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"executed\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_open_plan_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_open_plan = read_utf8_lossy(&blocked_open_plan_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_open_plan.contains("\"require_open_plan\": true"));
    assert!(blocked_open_plan.contains("\"open_plan_ready\": false"));
    assert!(blocked_open_plan.contains("gui_runtime_open_plan.open_plan_ready=true"));
    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_report,
        "{\n  \"visual_passed\": true,\n  \"screenshot_hash\": \"hash-b\"\n}\n",
    )
    .unwrap();
    fs::write(
        &game_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true,\n  \"launch_plan_passed\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-executed-click".to_string(),
        "--require-screenshot-consistency".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_screenshot_consistency_output
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_screenshot_consistency =
        read_utf8_lossy(&blocked_screenshot_consistency_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_screenshot_consistency.contains("\"require_screenshot_consistency\": true"));
    assert!(blocked_screenshot_consistency.contains("\"screenshot_consistency_ready\": false"));
    assert!(blocked_screenshot_consistency.contains("matching screenshot_hash"));
    fs::write(
        &visual_report,
        "{\n  \"visual_passed\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-executed-click".to_string(),
        "--require-screenshot-consistency".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"runtime_evidence_ready\": true"));
    assert!(passed.contains("\"require_open_plan\": true"));
    assert!(passed.contains("\"require_screenshot_consistency\": true"));
    assert!(passed.contains("\"open_plan_ready\": true"));
    assert!(passed.contains("\"screenshot_consistency_ready\": true"));
    assert!(passed.contains("\"runner_ready\": true"));
    assert!(passed.contains("\"log_probe_ready\": true"));
    assert!(passed.contains("\"screenshot_ready\": true"));
    assert!(passed.contains("\"layout_probe_ready\": true"));
    assert!(passed.contains("\"click_plan_ready\": true"));
    assert!(passed.contains("\"click_plan_executed\": true"));
    assert!(passed.contains("\"executed_click_ready\": true"));
    assert!(passed.contains("\"visual_probe_ready\": true"));
    assert!(passed.contains("\"pixel_probe_ready\": true"));
    assert!(passed.contains("\"click_probe_ready\": true"));
    assert!(passed.contains("\"state_probe_ready\": true"));
    assert!(passed.contains("\"game_smoke_launch_plan_passed\": true"));
    assert!(passed.contains("\"missing_evidence\": []"));
}

#[test]
fn gui_runtime_style_match_blocks_and_accepts_parent_component_templates() {
    let root = unique_temp_dir("gui-runtime-style-match");
    let mod_root = root.join("mod");
    let package_dir = root.join("style_package");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let blocked_output = root.join("blocked_style_match.json");
    let passed_output = root.join("passed_style_match.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\",\n  \"visual_template_examples\": \"visual_template_examples.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"component_templates\": [\"component:list_detail_scroll\"],\n  \"style_token_evidence\": [\"component_template:component:list_detail_scroll:parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [],\n  \"fonts\": [],\n  \"evidence\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"list_detail_scroll\"],\n  \"templates\": [{\"visual_role\": \"list_detail_scroll\", \"visual_roles\": [\"list_detail_scroll\"], \"evidence\": [\"component_template:component:list_detail_scroll:parent.gui\"], \"usable_by_matcher\": true}]\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tbuttonType = { name = \"refresh_button\" }\n\t}\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:list_detail_scroll".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-style-match did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_style_match.v1\""));
    assert!(blocked.contains("\"style_match_ready\": false"));
    assert!(blocked.contains("target_gui_component_not_observed:component:list_detail_scroll"));

    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tinstantTextBoxType = { name = \"detail_text\" text = \"detail\" }\n\t\tlistboxType = { name = \"left_list\" }\n\t\tscrollbarType = { name = \"left_scroll\" }\n\t}\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:list_detail_scroll".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(passed.contains("\"style_match_ready\": true"));
    assert!(passed.contains("\"component_matches\": [\"component:list_detail_scroll\"]"));
}

#[test]
fn gui_runtime_style_match_can_require_visual_font_and_structure_reuse() {
    let root = unique_temp_dir("gui-runtime-style-match-visual-font-structure");
    let mod_root = root.join("mod");
    let package_dir = root.join("style_package");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let blocked_output = root.join("blocked_style_match.json");
    let passed_output = root.join("passed_style_match.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\",\n  \"visual_template_examples\": \"visual_template_examples.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_panel_bg\", \"GFX_parent_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"panel_sprites\": [\"GFX_parent_panel_bg\"],\n  \"structure_signatures\": [\"structure:has_panel_sprite\", \"structure:fonted_button_family\"],\n  \"component_templates\": [\"component:pagination_buttons\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_panel_bg\", \"GFX_parent_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"panel_background\", \"pagination_buttons\"],\n  \"templates\": [{\"visual_role\": \"panel_background\", \"visual_roles\": [\"panel_background\"], \"evidence\": [\"panel_sprite:GFX_parent_panel_bg:parent.gui\"], \"usable_by_matcher\": true}]\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tbuttonType = { name = \"prev_page_button\" spriteType = \"GFX_other_button\" text = \"prev\" }\n\t\tbuttonType = { name = \"next_page_button\" spriteType = \"GFX_other_button\" text = \"next\" }\n\t}\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:pagination_buttons".to_string(),
        "--require-visual-tokens".to_string(),
        "--require-fonts".to_string(),
        "--require-structure".to_string(),
        "--require-visual-template".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-style-match did not pass");
    assert!(blocked.contains("\"component_match_ready\": true"));
    assert!(blocked.contains("\"visual_token_match_ready\": false"));
    assert!(blocked.contains("\"font_match_ready\": false"));
    assert!(blocked.contains("\"structure_match_ready\": false"));
    assert!(blocked.contains("target_gui_parent_visual_sprite_reuse_required"));
    assert!(blocked.contains("target_gui_parent_font_reuse_required"));
    assert!(blocked.contains("target_gui_parent_structure_reuse_required"));

    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\ticonType = { name = \"panel_bg\" spriteType = \"GFX_parent_panel_bg\" }\n\t\tbuttonType = { name = \"prev_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"prev\" }\n\t\tbuttonType = { name = \"next_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"next\" }\n\t}\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:pagination_buttons".to_string(),
        "--require-visual-tokens".to_string(),
        "--require-fonts".to_string(),
        "--require-structure".to_string(),
        "--require-visual-template".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(passed.contains("\"style_match_ready\": true"));
    assert!(passed.contains("\"visual_token_match_ready\": true"));
    assert!(passed.contains("\"font_match_ready\": true"));
    assert!(passed.contains("\"structure_match_ready\": true"));
    assert!(passed.contains("\"visual_template_ready\": true"));
    assert!(passed.contains("\"require_visual_template\": true"));
    assert!(passed.contains("\"parent_visual_template_roles\""));
    assert!(passed.contains("panel_background"));
    assert!(passed.contains("pagination_buttons"));
    assert!(passed
        .contains("\"visual_token_matches\": [\"GFX_parent_button\", \"GFX_parent_panel_bg\"]"));
    assert!(passed.contains("\"font_matches\": [\"hoi_18mbs\"]"));
}

#[test]
fn gui_runtime_style_match_enforces_expected_parent_style_tokens() {
    let root = unique_temp_dir("gui-runtime-style-match-expected-tokens");
    let mod_root = root.join("mod");
    let package_dir = root.join("style_package");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let blocked_output = root.join("blocked_style_match.json");
    let passed_output = root.join("passed_style_match.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\",\n  \"visual_template_examples\": \"visual_template_examples.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"structure_signatures\": [\"structure:fonted_button_family\"],\n  \"component_templates\": [\"component:pagination_buttons\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"panel_background\"],\n  \"templates\": [{\"visual_role\": \"panel_background\", \"evidence\": [\"parent/interface/demo.gui:3\"]}]\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tbuttonType = { name = \"prev_page_button\" spriteType = \"GFX_other_button\" text = \"prev\" }\n\t\tbuttonType = { name = \"next_page_button\" spriteType = \"GFX_other_button\" text = \"next\" }\n\t}\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:pagination_buttons".to_string(),
        "--expected-visual-role".to_string(),
        "close_button".to_string(),
        "--expected-sprite".to_string(),
        "GFX_parent_button".to_string(),
        "--expected-font".to_string(),
        "hoi_18mbs".to_string(),
        "--expected-structure".to_string(),
        "structure:fonted_button_family".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-style-match did not pass");
    assert!(blocked.contains("\"component_match_ready\": true"));
    assert!(blocked.contains("\"visual_role_match_ready\": false"));
    assert!(blocked.contains("\"expected_visual_token_match_ready\": false"));
    assert!(blocked.contains("\"expected_font_match_ready\": false"));
    assert!(blocked.contains("\"expected_structure_match_ready\": false"));
    assert!(blocked.contains("parent_visual_role_missing:close_button"));
    assert!(blocked.contains("target_expected_visual_sprite_missing:GFX_parent_button"));
    assert!(blocked.contains("target_expected_font_missing:hoi_18mbs"));
    assert!(blocked.contains("target_expected_structure_missing:structure:fonted_button_family"));

    fs::write(
        package_dir.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"panel_background\", \"close_button\"],\n  \"templates\": [{\"visual_role\": \"close_button\", \"evidence\": [\"parent/interface/demo.gui:8\"]}]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tbuttonType = { name = \"prev_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"prev\" }\n\t\tbuttonType = { name = \"next_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"next\" }\n\t}\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:pagination_buttons".to_string(),
        "--expected-visual-role".to_string(),
        "close_button".to_string(),
        "--expected-sprite".to_string(),
        "GFX_parent_button".to_string(),
        "--expected-font".to_string(),
        "hoi_18mbs".to_string(),
        "--expected-structure".to_string(),
        "structure:fonted_button_family".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"style_match_ready\": true"));
    assert!(passed.contains("\"visual_role_match_ready\": true"));
    assert!(passed.contains("\"expected_visual_token_match_ready\": true"));
    assert!(passed.contains("\"expected_font_match_ready\": true"));
    assert!(passed.contains("\"expected_structure_match_ready\": true"));
    assert!(passed.contains("\"expected_visual_roles\": [\"close_button\"]"));
    assert!(passed.contains("\"expected_visual_tokens\": [\"GFX_parent_button\"]"));
    assert!(passed.contains("\"expected_fonts\": [\"hoi_18mbs\"]"));
    assert!(passed.contains("\"expected_structures\": [\"structure:fonted_button_family\"]"));
}

#[test]
fn gui_runtime_style_match_blocks_required_visual_template_examples() {
    let root = unique_temp_dir("gui-runtime-style-match-visual-template-required");
    let mod_root = root.join("mod");
    let package_dir = root.join("style_package");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let output = root.join("blocked_style_match.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"component_templates\": [\"component:pagination_buttons\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [],\n  \"fonts\": [],\n  \"evidence\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test.gui"),
        "guiTypes = { containerWindowType = { name = \"test_window\" buttonType = { name = \"prev_page_button\" text = \"prev\" } buttonType = { name = \"next_page_button\" text = \"next\" } } }\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_style_match(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--expected-component".to_string(),
        "component:pagination_buttons".to_string(),
        "--require-visual-template".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-style-match did not pass");
    assert!(report.contains("\"component_match_ready\": true"));
    assert!(report.contains("\"require_visual_template\": true"));
    assert!(report.contains("\"visual_template_ready\": false"));
    assert!(report.contains("style_template_package.visual_template_examples_required"));
}

#[test]
fn gui_runtime_evidence_bundle_can_require_runtime_style_match() {
    let root = unique_temp_dir("gui-runtime-bundle-style-match");
    let mod_root = root.join("mod");
    let click_plan = root.join("gui_runtime_click_plan.json");
    let click_probe = root.join("gui_runtime_click_probe.json");
    let state_probe = root.join("gui_runtime_state_probe.json");
    let style_match = root.join("gui_runtime_style_match.json");
    let before_log = root.join("before.log");
    let after_log = root.join("after.log");
    let blocked_output = root.join("blocked_bundle.json");
    let passed_output = root.join("passed_bundle.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"target_widget\": \"refresh_button\"\n}\n",
    )
    .unwrap();
    fs::write(
        &click_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_probe.v1\",\n  \"click_probe_ready\": true,\n  \"target_widget\": \"refresh_button\",\n  \"after_log_gui_error_free\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &state_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_state_probe.v1\",\n  \"state_probe_ready\": true,\n  \"target_widget\": \"refresh_button\",\n  \"machine_change_observed\": true,\n  \"after_log_gui_error_free\": true\n}\n",
    )
    .unwrap();
    fs::write(&before_log, "before\n").unwrap();
    fs::write(&after_log, "state_changed\n").unwrap();
    fs::write(
        &style_match,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"style_match_ready\": false\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--expect-log-token".to_string(),
        "state_changed".to_string(),
        "--require-click-plan".to_string(),
        "--require-click-probe".to_string(),
        "--require-state-probe".to_string(),
        "--require-style-match".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-bundle did not pass");
    assert!(blocked.contains("\"require_style_match\": true"));
    assert!(blocked.contains("\"style_match_ready\": false"));
    assert!(blocked.contains("gui_runtime_style_match.style_match_ready=true"));

    fs::write(
        &style_match,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"style_match_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_evidence_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--before-log".to_string(),
        before_log.to_string_lossy().to_string(),
        "--after-log".to_string(),
        after_log.to_string_lossy().to_string(),
        "--expect-log-token".to_string(),
        "state_changed".to_string(),
        "--require-click-plan".to_string(),
        "--require-click-probe".to_string(),
        "--require-state-probe".to_string(),
        "--require-style-match".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(passed.contains("\"bundle_ready\": true"));
    assert!(passed.contains("\"style_match_ready\": true"));
}

#[test]
fn gui_runtime_evidence_contract_can_require_runtime_style_match() {
    let root = unique_temp_dir("gui-runtime-contract-style-match");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let runner = root.join("gui_runtime_runner.json");
    let log_probe = root.join("gui_runtime_log_probe.json");
    let screenshot_report = root.join("gui_runtime_screenshot.json");
    let layout_probe = root.join("gui_runtime_layout_probe.json");
    let click_plan = root.join("gui_runtime_click_plan.json");
    let visual_probe = root.join("gui_runtime_visual_probe.json");
    let pixel_probe = root.join("gui_runtime_pixel_probe.json");
    let style_match = root.join("gui_runtime_style_match.json");
    let visual_matrix = root.join("gui_runtime_visual_matrix.json");
    let text_fit_matrix = root.join("gui_runtime_text_fit_matrix.json");
    let smoke_executor = root.join("gui_runtime_smoke_executor.json");
    let click_probe = root.join("gui_runtime_click_probe.json");
    let state_probe = root.join("gui_runtime_state_probe.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let game_smoke = root.join("gui_game_smoke.json");
    let blocked_output = root.join("blocked_contract.json");
    let blocked_visual_matrix_output = root.join("blocked_contract_visual_matrix.json");
    let blocked_text_fit_output = root.join("blocked_contract_text_fit_matrix.json");
    let blocked_smoke_output = root.join("blocked_contract_smoke.json");
    let blocked_smoke_consistency_output = root.join("blocked_contract_smoke_consistency.json");
    let blocked_screenshot_delta_output = root.join("blocked_contract_screenshot_delta.json");
    let passed_output = root.join("passed_contract.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &log_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"log_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &screenshot_report,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &layout_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &click_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &visual_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\",\n  \"visual_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &pixel_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\",\n  \"pixel_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &click_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_probe.v1\",\n  \"click_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &state_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_state_probe.v1\",\n  \"state_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_report, "{\n  \"ok\": true\n}\n").unwrap();
    fs::write(&visual_report, "{\n  \"visual_passed\": true\n}\n").unwrap();
    fs::write(
        &game_smoke,
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true,\n  \"launch_plan_passed\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &style_match,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"style_match_ready\": false\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked.contains("\"require_style_match\": true"));
    assert!(blocked.contains("\"style_match_ready\": false"));
    assert!(blocked.contains("gui_runtime_style_match.style_match_ready=true"));

    fs::write(
        &style_match,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"style_match_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_visual_matrix_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_visual_matrix = read_utf8_lossy(&blocked_visual_matrix_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_visual_matrix.contains("\"require_visual_matrix\": true"));
    assert!(blocked_visual_matrix.contains("\"visual_matrix_ready\": false"));
    assert!(blocked_visual_matrix.contains("gui_runtime_visual_matrix.visual_matrix_ready=true"));
    fs::write(
        &visual_matrix,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_matrix.v1\",\n  \"visual_matrix_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-visual-matrix".to_string(),
        visual_matrix.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_text_fit_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_text_fit = read_utf8_lossy(&blocked_text_fit_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_text_fit.contains("\"require_text_fit_matrix\": true"));
    assert!(blocked_text_fit.contains("\"text_fit_matrix_ready\": false"));
    assert!(blocked_text_fit.contains("gui_runtime_text_fit_matrix.text_fit_matrix_ready=true"));
    fs::write(
        &text_fit_matrix,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_text_fit_matrix.v1\",\n  \"text_fit_matrix_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-visual-matrix".to_string(),
        visual_matrix.to_string_lossy().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_smoke_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_smoke = read_utf8_lossy(&blocked_smoke_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_smoke.contains("\"require_runtime_smoke_executor\": true"));
    assert!(blocked_smoke.contains("\"runtime_smoke_executor_ready\": false"));
    assert!(blocked_smoke.contains("gui_runtime_smoke_executor.executor_ready=true"));
    fs::write(
        &smoke_executor,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\",\n  \"executor_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-visual-matrix".to_string(),
        visual_matrix.to_string_lossy().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix.to_string_lossy().to_string(),
        "--runtime-smoke-executor".to_string(),
        smoke_executor.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-smoke-consistency".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_smoke_consistency_output
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_consistency = read_utf8_lossy(&blocked_smoke_consistency_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_consistency.contains("\"require_smoke_consistency\": true"));
    assert!(blocked_consistency.contains("\"smoke_consistency_ready\": false"));
    assert!(blocked_consistency
        .contains("gui_runtime_smoke_executor evidence/window/target consistency ready"));
    fs::write(
        &smoke_executor,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\",\n  \"executor_ready\": true,\n  \"evidence_consistency_ready\": true,\n  \"window_consistency_ready\": true,\n  \"target_consistency_ready\": true,\n  \"screenshot_delta_ready\": false,\n  \"screenshot_changed\": false\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-visual-matrix".to_string(),
        visual_matrix.to_string_lossy().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix.to_string_lossy().to_string(),
        "--runtime-smoke-executor".to_string(),
        smoke_executor.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-smoke-consistency".to_string(),
        "--require-screenshot-delta".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_screenshot_delta_output
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_delta = read_utf8_lossy(&blocked_screenshot_delta_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-contract did not pass");
    assert!(blocked_delta.contains("\"require_screenshot_delta\": true"));
    assert!(blocked_delta.contains("\"smoke_screenshot_delta_ready\": false"));
    assert!(blocked_delta.contains("gui_runtime_smoke_executor.screenshot_delta_ready=true"));
    fs::write(
        &smoke_executor,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\",\n  \"executor_ready\": true,\n  \"evidence_consistency_ready\": true,\n  \"window_consistency_ready\": true,\n  \"target_consistency_ready\": true,\n  \"screenshot_delta_ready\": true,\n  \"screenshot_changed\": true\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_evidence_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--runtime-screenshot".to_string(),
        screenshot_report.to_string_lossy().to_string(),
        "--runtime-layout-probe".to_string(),
        layout_probe.to_string_lossy().to_string(),
        "--runtime-click-plan".to_string(),
        click_plan.to_string_lossy().to_string(),
        "--runtime-visual-probe".to_string(),
        visual_probe.to_string_lossy().to_string(),
        "--runtime-pixel-probe".to_string(),
        pixel_probe.to_string_lossy().to_string(),
        "--runtime-style-match".to_string(),
        style_match.to_string_lossy().to_string(),
        "--runtime-visual-matrix".to_string(),
        visual_matrix.to_string_lossy().to_string(),
        "--runtime-text-fit-matrix".to_string(),
        text_fit_matrix.to_string_lossy().to_string(),
        "--runtime-smoke-executor".to_string(),
        smoke_executor.to_string_lossy().to_string(),
        "--runtime-click-probe".to_string(),
        click_probe.to_string_lossy().to_string(),
        "--runtime-state-probe".to_string(),
        state_probe.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        game_smoke.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-smoke-consistency".to_string(),
        "--require-screenshot-delta".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(passed.contains("\"runtime_evidence_ready\": true"));
    assert!(passed.contains("\"style_match_ready\": true"));
    assert!(passed.contains("\"visual_matrix_ready\": true"));
    assert!(passed.contains("\"text_fit_matrix_ready\": true"));
    assert!(passed.contains("\"runtime_smoke_executor_ready\": true"));
    assert!(passed.contains("\"smoke_consistency_ready\": true"));
    assert!(passed.contains("\"smoke_screenshot_delta_ready\": true"));
}

#[test]
fn gui_runtime_evidence_timeline_blocks_hash_mismatch_and_accepts_ready_chain() {
    let root = unique_temp_dir("gui-runtime-evidence-timeline");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    let blocked_style_output = root.join("blocked_style_timeline.json");
    let blocked_open_mount_output = root.join("blocked_open_mount_timeline.json");
    let blocked_visual_matrix_output = root.join("blocked_visual_matrix_timeline.json");
    let blocked_smoke_output = root.join("blocked_smoke_timeline.json");
    let blocked_capture_output = root.join("blocked_capture_timeline.json");
    let blocked_output = root.join("blocked_timeline.json");
    let passed_output = root.join("passed_timeline.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        output_dir.join("gui_runtime_launch_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_runner.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"code_passed\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_log_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"log_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_screenshot.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_screenshot.v1\",\n  \"screenshot_ready\": true,\n  \"strict_image_ready\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_layout_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_layout_probe.v1\",\n  \"layout_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_click_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"click_plan_ready\": true,\n  \"executed\": false\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_visual_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_probe.v1\",\n  \"visual_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_pixel_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\",\n  \"pixel_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_click_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_click_probe.v1\",\n  \"click_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_state_probe.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_state_probe.v1\",\n  \"state_probe_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_error_regression.json"),
        "{\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_visual_smoke.json"),
        "{\n  \"visual_passed\": true,\n  \"screenshot_hash\": \"hash-b\"\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_game_smoke.json"),
        "{\n  \"schema\": \"hoi4skill.gui_game_smoke.v1\",\n  \"game_smoke_passed\": true,\n  \"launch_plan_passed\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_evidence_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_playability_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_open_mount_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_open_mount = read_utf8_lossy(&blocked_open_mount_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked_open_mount.contains("\"open_plan_ready\": true"));
    assert!(blocked_open_mount.contains("\"open_plan_mount_index_ready\": false"));
    assert!(blocked_open_mount.contains("\"first_blocker\": \"open_plan_mount_index\""));
    assert!(blocked_open_mount.contains(
        "gui_runtime_open_plan.checks.mount_index_ready=true when open-plan is required"
    ));
    fs::write(
        output_dir.join("gui_runtime_open_plan.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"code_passed\": true, \"mount_index_ready\": true}\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_style_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_style = read_utf8_lossy(&blocked_style_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked_style.contains("\"require_style_match\": true"));
    assert!(blocked_style.contains("\"first_blocker\": \"runtime_style_match\""));
    assert!(blocked_style.contains("gui_runtime_style_match.style_match_ready=true"));

    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-capture-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_capture_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_capture = read_utf8_lossy(&blocked_capture_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked_capture.contains("\"first_blocker\": \"window_capture_plan\""));

    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-strict-screenshot".to_string(),
        "--require-screenshot-consistency".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked.contains("\"first_blocker\": \"screenshot_hash_consistency\""));
    assert!(blocked.contains("\"screenshot_hash_consistent\": false"));

    fs::write(
        output_dir.join("gui_visual_smoke.json"),
        "{\n  \"visual_passed\": true,\n  \"screenshot_hash\": \"hash-a\"\n}\n",
    )
    .unwrap();
    fs::write(
        output_dir.join("gui_runtime_style_match.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_style_match.v1\",\n  \"style_match_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_visual_matrix_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_visual_matrix = read_utf8_lossy(&blocked_visual_matrix_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked_visual_matrix.contains("\"require_visual_matrix\": true"));
    assert!(blocked_visual_matrix.contains("\"first_blocker\": \"runtime_visual_matrix\""));
    assert!(blocked_visual_matrix.contains("gui_runtime_visual_matrix.visual_matrix_ready=true"));
    fs::write(
        output_dir.join("gui_runtime_visual_matrix.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_visual_matrix.v1\",\n  \"visual_matrix_ready\": true\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_smoke_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_smoke = read_utf8_lossy(&blocked_smoke_output).unwrap();
    assert_eq!(err, "gui-runtime-evidence-timeline did not pass");
    assert!(blocked_smoke.contains("\"require_runtime_smoke_executor\": true"));
    assert!(blocked_smoke.contains("\"first_blocker\": \"runtime_smoke_executor\""));
    assert!(blocked_smoke.contains("gui_runtime_smoke_executor.executor_ready=true"));
    fs::write(
        output_dir.join("gui_runtime_smoke_executor.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\",\n  \"executor_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_evidence_timeline(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-style-match".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-open-plan".to_string(),
        "--require-strict-screenshot".to_string(),
        "--require-screenshot-consistency".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"timeline_ready\": true"));
    assert!(passed.contains("\"require_open_plan\": true"));
    assert!(passed.contains("\"open_plan_mount_index_ready\": true"));
    assert!(passed.contains("\"require_style_match\": true"));
    assert!(passed.contains("\"require_visual_matrix\": true"));
    assert!(passed.contains("\"require_runtime_smoke_executor\": true"));
    assert!(passed.contains("\"style_match_ready\": true"));
    assert!(passed.contains("\"visual_matrix_ready\": true"));
    assert!(passed.contains("\"runtime_smoke_executor_ready\": true"));
    assert!(passed.contains("\"id\": \"runtime_style_match\""));
    assert!(passed.contains("\"id\": \"open_plan_mount_index\""));
    assert!(passed.contains("\"id\": \"runtime_visual_matrix\""));
    assert!(passed.contains("\"id\": \"runtime_smoke_executor\""));
    assert!(passed.contains("\"first_blocker\": null"));
    assert!(passed.contains("\"screenshot_hash_consistent\": true"));
}

#[test]
fn gui_runtime_launch_plan_requires_exe_descriptor_and_code_gate() {
    let root = unique_temp_dir("gui-runtime-launch-plan");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let blocked_output = root.join("blocked_launch_plan.json");
    let passed_output = root.join("passed_launch_plan.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_launch_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-launch-plan did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\""));
    assert!(blocked.contains("\"status\": \"needs_hoi4_exe\""));
    assert!(blocked.contains("\"launch_plan_ready\": false"));

    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    cmd_gui_runtime_launch_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"ready_to_launch\""));
    assert!(passed.contains("\"launch_plan_ready\": true"));
    assert!(passed.contains("\"descriptor_exists\": true"));
    assert!(passed.contains("\"window_name\": \"test_gui_window\""));
    assert!(passed.contains("gui-game-smoke-report"));
}

#[test]
fn gui_runtime_open_plan_requires_concrete_country_window_trigger_and_token() {
    let root = unique_temp_dir("gui-runtime-open-plan");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let blocked_output = root.join("blocked_open_plan.json");
    let passed_output = root.join("passed_open_plan.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 420 height = 300 } }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\",\n  \"changed_files\": [\"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--require-country".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_open_plan.v1\""));
    assert!(blocked.contains("\"status\": \"blocked_until_country_context\""));
    assert!(blocked.contains("missing_or_unsafe_country_tag"));
    assert!(blocked.contains("missing_runtime_open_trigger"));
    assert!(blocked.contains("\"runtime_candidate_count\": 0"));
    assert!(blocked.contains("\"candidate_selection_allowed\": false"));
    assert!(blocked.contains("\"runtime_repair_actions\":"));
    assert!(blocked.contains("Ask the user which indexed country tag/save context should be used."));
    assert!(blocked.contains("Ask how the GUI opens in game"));
    assert!(blocked.contains("\"recommended_runtime_code\":"));
    assert!(blocked.contains("--country-tag <TAG>"));
    assert!(blocked.contains("--open-flag <open_flag_or_state_token>"));
    assert!(blocked.contains("Candidate only, do not write without user approval"));

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--open-flag".to_string(),
        "test_gui_opened".to_string(),
        "--expect-log-token".to_string(),
        "test_gui_window".to_string(),
        "--require-country".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"open_plan_ready\""));
    assert!(passed.contains("\"open_plan_ready\": true"));
    assert!(passed.contains("\"country_tag\": \"CHI\""));
    assert!(passed.contains("\"window_name\": \"test_gui_window\""));
    assert!(passed.contains("\"open_flag\": \"test_gui_opened\""));
    assert!(
        passed.contains("\"expected_runtime_tokens\": [\"test_gui_window\", \"test_gui_opened\"]")
    );
}

#[test]
fn gui_runtime_open_plan_strict_code_index_blocks_unindexed_runtime_path() {
    let root = unique_temp_dir("gui-runtime-open-plan-strict-index");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let blocked_output = root.join("blocked_strict_open_plan.json");
    let passed_output = root.join("passed_strict_open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("gui_effects.txt"),
        "open_test_gui_effect = {\n\tset_country_flag = test_gui_opened\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tbuttonType = {\n\t\t\tname = \"open_test_button\"\n\t\t\tposition = { x = 10 y = 10 }\n\t\t\tsize = { width = 120 height = 24 }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\",\n  \"changed_files\": [\"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--country-tag".to_string(),
        "CHX".to_string(),
        "--open-effect".to_string(),
        "missing_gui_effect".to_string(),
        "--click-target".to_string(),
        "missing_button".to_string(),
        "--expect-log-token".to_string(),
        "test_gui_window".to_string(),
        "--require-country".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(blocked.contains("\"strict_code_index\": true"));
    assert!(blocked.contains("\"status\": \"blocked_until_strict_code_index\""));
    assert!(blocked.contains("unindexed_runtime_country_tag:CHX"));
    assert!(blocked.contains("unindexed_runtime_open_effect:missing_gui_effect"));
    assert!(blocked.contains("unindexed_runtime_click_target_widget:missing_button"));
    assert!(blocked.contains("\"candidate_country_tags\": [\"CHI\"]"));
    assert!(blocked.contains("open_test_button @ interface/test_gui.gui"));
    assert!(blocked.contains("\"runtime_candidate_count\":"));
    assert!(blocked.contains("\"candidate_selection_allowed\": true"));
    assert!(blocked.contains("\"runtime_repair_actions\":"));
    assert!(blocked.contains("Choose --country-tag CHI from indexed candidates"));
    assert!(blocked.contains("Choose --click-target open_test_button from indexed candidates"));
    assert!(blocked.contains("\"recommended_runtime_code\":"));
    assert!(blocked.contains("--country-tag CHI"));
    assert!(blocked.contains("--click-target open_test_button"));
    assert!(!blocked.contains("--country-tag CHX"));
    assert!(!blocked.contains("--click-target missing_button"));

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--open-effect".to_string(),
        "open_test_gui_effect".to_string(),
        "--click-target".to_string(),
        "open_test_button".to_string(),
        "--expect-log-token".to_string(),
        "test_gui_window".to_string(),
        "--require-country".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"open_plan_ready\""));
    assert!(passed.contains("\"strict_code_index_ready\": true"));
    assert!(passed.contains("indexed_country_tag:CHI"));
    assert!(passed.contains("indexed_scripted_effect:open_test_gui_effect"));
    assert!(passed.contains("indexed_gui_widget:open_test_button:interface/test_gui.gui"));
}

#[test]
fn gui_runtime_open_plan_infers_unique_route_from_generated_code() {
    let root = unique_temp_dir("gui-runtime-open-plan-infers-route");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n test_gui = {\n  window_name = \"test_gui_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("test_gui_effects.txt"),
        "open_test_gui_effect = {\n set_country_flag = test_gui_opened\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 400 height = 300 }\n  buttonType = { name = \"open_test_button\" position = { x = 20 y = 20 } size = { width = 100 height = 30 } }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/scripted_guis/test_gui.txt\", \"common/scripted_effects/test_gui_effects.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--require-country".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"open_plan_ready\""));
    assert!(report.contains("\"country_tag\": \"CHI\""));
    assert!(report.contains("\"window_name\": \"test_gui_window\""));
    assert!(report.contains("\"open_flag\": \"test_gui_opened\""));
    assert!(report.contains("\"open_effect\": \"open_test_gui_effect\""));
    assert!(report.contains("\"click_target\": \"open_test_button\""));
    assert!(report.contains("inferred_country_tag:CHI"));
    assert!(report.contains("inferred_open_flag:test_gui_opened"));
    assert!(report.contains("inferred_open_effect:open_test_gui_effect"));
    assert!(report.contains("inferred_click_target:open_test_button"));
}

#[test]
fn gui_runtime_open_plan_infers_decision_attached_route_from_generated_code() {
    let root = unique_temp_dir("gui-runtime-open-plan-decision-route");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("common").join("decisions").join("test.txt"),
        "test_decision_category = {\n scripted_gui = test_decision_gui\n visible_when_empty = yes\n test_open_decision = {\n  visible = { always = yes }\n  complete_effect = { set_country_flag = test_decision_gui_opened }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n test_decision_gui = {\n  context_type = decision_category\n  window_name = \"test_decision_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"test_decision_window\" position = { x = 0 y = 0 } size = { width = 420 height = 300 }\n  buttonType = { name = \"test_decision_refresh_button\" position = { x = 20 y = 20 } size = { width = 140 height = 30 } }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/decisions/test.txt\", \"common/scripted_guis/test_gui.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--require-country".to_string(),
        "--require-decision-id".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"open_plan_ready\""));
    assert!(report.contains("\"require_decision_route\": true"));
    assert!(report.contains("\"require_decision_id\": true"));
    assert!(report.contains("\"decision_category\": \"test_decision_category\""));
    assert!(report.contains("\"decision_id\": \"test_open_decision\""));
    assert!(report.contains("\"decision_scripted_gui\": \"test_decision_gui\""));
    assert!(report.contains("\"window_name\": \"test_decision_window\""));
    assert!(report.contains("\"country_tag\": \"CHI\""));
    assert!(report.contains("\"open_flag\": \"test_decision_gui_opened\""));
    assert!(report.contains("\"click_target\": \"test_decision_refresh_button\""));
    assert!(report.contains("inferred_decision_category:test_decision_category"));
    assert!(report.contains("inferred_decision_scripted_gui:test_decision_gui"));
    assert!(report.contains("inferred_decision_window:test_decision_window"));
    assert!(report.contains("inferred_decision_id:test_open_decision"));
}

#[test]
fn gui_runtime_open_plan_blocks_ambiguous_decision_id_route() {
    let root = unique_temp_dir("gui-runtime-open-plan-ambiguous-decision-id");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("common").join("decisions").join("test.txt"),
        "test_decision_category = {\n scripted_gui = test_decision_gui\n visible_when_empty = yes\n first_test_decision = {\n  visible = { always = yes }\n }\n second_test_decision = {\n  visible = { always = yes }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n test_decision_gui = {\n  context_type = decision_category\n  window_name = \"test_decision_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"test_decision_window\" position = { x = 0 y = 0 } size = { width = 420 height = 300 }\n  buttonType = { name = \"test_decision_refresh_button\" position = { x = 20 y = 20 } size = { width = 140 height = 30 } }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/decisions/test.txt\", \"common/scripted_guis/test_gui.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--open-flag".to_string(),
        "explicit_open_flag".to_string(),
        "--require-country".to_string(),
        "--require-decision-id".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(report.contains("\"status\": \"blocked_until_decision_id\""));
    assert!(report.contains("\"decision_category\": \"test_decision_category\""));
    assert!(report.contains("\"decision_id\": null"));
    assert!(report.contains("missing_decision_id_route"));
    assert!(report.contains("first_test_decision @ common/decisions/test.txt"));
    assert!(report.contains("second_test_decision @ common/decisions/test.txt"));
    assert!(report.contains("Which decision id should be clicked or exercised"));
}

#[test]
fn gui_runtime_open_plan_blocks_unknown_explicit_decision_route_with_candidates() {
    let root = unique_temp_dir("gui-runtime-open-plan-unknown-decision-route");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("common").join("decisions").join("test.txt"),
        "known_decision_category = {\n scripted_gui = known_decision_gui\n visible_when_empty = yes\n known_open_decision = {\n  visible = { always = yes }\n  complete_effect = { set_country_flag = known_decision_gui_opened }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n known_decision_gui = {\n  context_type = decision_category\n  window_name = \"known_decision_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"known_decision_window\" position = { x = 0 y = 0 } size = { width = 420 height = 300 }\n  buttonType = { name = \"known_decision_refresh_button\" position = { x = 20 y = 20 } size = { width = 140 height = 30 } }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/decisions/test.txt\", \"common/scripted_guis/test_gui.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--decision-category".to_string(),
        "missing_decision_category".to_string(),
        "--decision-id".to_string(),
        "missing_open_decision".to_string(),
        "--open-flag".to_string(),
        "known_decision_gui_opened".to_string(),
        "--click-target".to_string(),
        "known_decision_refresh_button".to_string(),
        "--expect-log-token".to_string(),
        "known_decision_window".to_string(),
        "--require-country".to_string(),
        "--require-decision-route".to_string(),
        "--require-decision-id".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();

    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(blocked.contains("\"status\": \"blocked_until_decision_route_index\""));
    assert!(blocked.contains("\"decision_category\": \"missing_decision_category\""));
    assert!(blocked.contains("\"decision_id\": \"missing_open_decision\""));
    assert!(blocked.contains("\"decision_category_index_ready\": false"));
    assert!(blocked.contains("\"decision_id_index_ready\": false"));
    assert!(blocked.contains("unknown_runtime_decision_category:missing_decision_category"));
    assert!(blocked.contains("unknown_runtime_decision_id:missing_open_decision"));
    assert!(blocked.contains("known_decision_category @ common/decisions/test.txt"));
    assert!(blocked.contains("known_open_decision @ common/decisions/test.txt"));
    assert!(blocked.contains("Which indexed decision category"));
    assert!(blocked.contains("Which indexed decision id"));

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--decision-category".to_string(),
        "known_decision_category".to_string(),
        "--decision-id".to_string(),
        "known_open_decision".to_string(),
        "--open-flag".to_string(),
        "known_decision_gui_opened".to_string(),
        "--click-target".to_string(),
        "known_decision_refresh_button".to_string(),
        "--expect-log-token".to_string(),
        "known_decision_window".to_string(),
        "--require-country".to_string(),
        "--require-decision-route".to_string(),
        "--require-decision-id".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"open_plan_ready\""));
    assert!(passed.contains("\"decision_category_index_ready\": true"));
    assert!(passed.contains("\"decision_id_index_ready\": true"));
    assert!(passed.contains("\"decision_route_index_ready\": true"));
    assert!(passed.contains("indexed_decision_category:known_decision_category"));
    assert!(passed.contains("indexed_decision_id:known_open_decision:known_decision_category"));
}

#[test]
fn gui_runtime_open_plan_blocks_unknown_window_parent_and_map_mounts() {
    let root = unique_temp_dir("gui-runtime-open-plan-unknown-mount-index");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n known_topbar_gui = {\n  context_type = player_context\n  parent_window_token = top_bar\n  window_name = \"known_topbar_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"known_topbar_window\" position = { x = 0 y = 0 } size = { width = 420 height = 300 }\n  buttonType = { name = \"known_topbar_button\" position = { x = 20 y = 20 } size = { width = 140 height = 30 } }\n }\n containerWindowType = { name = \"known_map_window\" position = { x = 0 y = 0 } size = { width = 640 height = 420 } }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/scripted_guis/test_gui.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--window-name".to_string(),
        "missing_topbar_window".to_string(),
        "--parent-window-token".to_string(),
        "invented_parent_tab".to_string(),
        "--map-window".to_string(),
        "invented_map_window".to_string(),
        "--open-flag".to_string(),
        "open_known_topbar_gui".to_string(),
        "--click-target".to_string(),
        "known_topbar_button".to_string(),
        "--expect-log-token".to_string(),
        "known_topbar_window".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();

    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(blocked.contains("\"status\": \"blocked_until_gui_mount_index\""));
    assert!(blocked.contains("unknown_runtime_window_name:missing_topbar_window"));
    assert!(blocked.contains("unknown_runtime_parent_window_token:invented_parent_tab"));
    assert!(blocked.contains("unknown_runtime_map_window:invented_map_window"));
    assert!(blocked.contains("known_topbar_window @ interface/test_gui.gui"));
    assert!(blocked.contains("top_bar @ common/scripted_guis/test_gui.txt"));
    assert!(blocked.contains("known_map_window @ interface/test_gui.gui"));
    assert!(blocked.contains("Which indexed parent_window_token"));
    assert!(blocked.contains("Which indexed interface map window"));
    assert!(blocked.contains("\"candidate_selection_allowed\": true"));
    assert!(blocked.contains("Choose --window-name known_topbar_window from indexed candidates"));
    assert!(blocked.contains("Choose --parent-window-token top_bar from indexed candidates"));
    assert!(blocked.contains("Choose --map-window known_map_window from indexed candidates"));
    assert!(blocked.contains("--window-name known_topbar_window"));
    assert!(blocked.contains("--parent-window-token top_bar"));
    assert!(blocked.contains("--map-window known_map_window"));
    assert!(!blocked.contains("--window-name missing_topbar_window"));
    assert!(!blocked.contains("--parent-window-token invented_parent_tab"));
    assert!(!blocked.contains("--map-window invented_map_window"));

    cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--country-tag".to_string(),
        "CHI".to_string(),
        "--window-name".to_string(),
        "known_topbar_window".to_string(),
        "--parent-window-token".to_string(),
        "top_bar".to_string(),
        "--map-window".to_string(),
        "known_map_window".to_string(),
        "--open-flag".to_string(),
        "open_known_topbar_gui".to_string(),
        "--click-target".to_string(),
        "known_topbar_button".to_string(),
        "--expect-log-token".to_string(),
        "known_topbar_window".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"open_plan_ready\""));
    assert!(passed.contains("\"window_index_ready\": true"));
    assert!(passed.contains("\"parent_window_index_ready\": true"));
    assert!(passed.contains("\"map_window_index_ready\": true"));
    assert!(passed.contains("\"mount_index_ready\": true"));
    assert!(passed.contains("indexed_gui_window:known_topbar_window"));
    assert!(passed.contains("indexed_parent_window_token:top_bar:known_topbar_gui"));
    assert!(passed.contains("indexed_gui_window:known_map_window"));
}

#[test]
fn gui_runtime_open_plan_blocks_ambiguous_click_target_inference() {
    let root = unique_temp_dir("gui-runtime-open-plan-ambiguous-click");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("open_plan.json");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test GUI Mod\"\n").unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n test_gui = {\n  window_name = \"test_gui_window\"\n  triggers = { tag = CHI }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 400 height = 300 }\n  buttonType = { name = \"open_test_button\" position = { x = 20 y = 20 } size = { width = 100 height = 30 } }\n  buttonType = { name = \"close_test_button\" position = { x = 140 y = 20 } size = { width = 100 height = 30 } }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"changed_files\": [\"common/scripted_guis/test_gui.txt\", \"interface/test_gui.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_open_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--require-country".to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-open-plan did not pass");
    assert!(report.contains("\"status\": \"blocked_until_open_trigger\""));
    assert!(report.contains("\"click_target\": null"));
    assert!(report.contains("open_test_button @ interface/test_gui.gui"));
    assert!(report.contains("close_test_button @ interface/test_gui.gui"));
    assert!(report.contains("How does the tester open this GUI in game"));
}

#[test]
fn gui_runtime_session_plan_blocks_without_open_route_and_questions_ai() {
    let root = unique_temp_dir("gui-runtime-session-plan-blocked");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let output = root.join("gui_runtime_session_plan.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_session_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-country".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-session-plan did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_session_plan.v1\""));
    assert!(report.contains("\"session_plan_ready\": false"));
    assert!(report.contains("gui_runtime_open_plan.open_plan_ready=true"));
    assert!(report.contains("runtime_country_tag_required"));
    assert!(report.contains("runtime_window_name_required"));
    assert!(report.contains("runtime_open_trigger_required"));
    assert!(report.contains("Which generated GUI window should the runtime session open?"));
}

#[test]
fn gui_runtime_session_plan_accepts_ready_launch_open_runner_and_evidence_targets() {
    let root = unique_temp_dir("gui-runtime-session-plan-ready");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let open_plan = root.join("gui_runtime_open_plan.json");
    let runner = root.join("gui_runtime_runner.json");
    let baseline = root.join("baseline.log");
    let screenshot = root.join("gui.png");
    let output = root.join("gui_runtime_session_plan.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(&baseline, "").unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true},\n  \"country_tag\": \"CHI\",\n  \"window_name\": \"test_gui_window\",\n  \"open_flag\": \"test_gui_opened\",\n  \"click_target\": \"refresh_button\",\n  \"expected_runtime_tokens\": [\"test_gui_window\", \"test_gui_opened\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true,\n  \"screenshot_output\": \"gui.png\"\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_session_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--require-open-plan".to_string(),
        "--require-country".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"session_plan_ready\": true"));
    assert!(report.contains("\"country_tag\": \"CHI\""));
    assert!(report.contains("\"window_name\": \"test_gui_window\""));
    assert!(report.contains("\"open_flag\": \"test_gui_opened\""));
    assert!(report.contains("launch_hoi4_with_target_mod"));
    assert!(report.contains("collect_error_log_screenshot_state"));
    assert!(report.contains("gui-runtime-evidence-collect"));
}

#[test]
fn gui_runtime_runner_inherits_targets_from_session_plan() {
    let root = unique_temp_dir("gui-runtime-runner-session-plan");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let session_plan = root.join("gui_runtime_session_plan.json");
    let baseline = root.join("session_baseline.log");
    let screenshot = root.join("session_screenshot.png");
    let output = root.join("gui_runtime_runner.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &session_plan,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gui_runtime_session_plan.v1",
            "session_plan_ready": true,
            "apply_report": apply_report.to_string_lossy(),
            "runtime_launch_plan": launch_plan.to_string_lossy(),
            "baseline": baseline.to_string_lossy(),
            "screenshot": screenshot.to_string_lossy(),
            "window_name": "test_gui_window"
        })),
    )
    .unwrap();

    cmd_gui_runtime_runner(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan.to_string_lossy().to_string(),
        "--require-session-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"runner_ready\": true"));
    assert!(report.contains("\"session_plan_ready\": true"));
    assert!(report.contains("session_baseline.log"));
    assert!(report.contains("session_screenshot.png"));
    assert!(report.contains("\"window_name\": \"test_gui_window\""));
}

#[test]
fn gui_runtime_runner_dry_run_requires_launch_plan_readiness() {
    let root = unique_temp_dir("gui-runtime-runner");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let blocked_output = root.join("blocked_runner.json");
    let passed_output = root.join("passed_runner.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_runner(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-runner did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_runner.v1\""));
    assert!(blocked.contains("\"status\": \"blocked_until_launch_plan_ready\""));
    assert!(blocked.contains("\"runner_ready\": false"));

    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    cmd_gui_runtime_runner(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--screenshot-output".to_string(),
        root.join("gui.png").to_string_lossy().to_string(),
        "--arg".to_string(),
        "-debug_smooth".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"ready_dry_run\""));
    assert!(passed.contains("\"runner_ready\": true"));
    assert!(passed.contains("\"executed\": false"));
    assert!(passed.contains("\"baseline_status\": \"not_copied_dry_run\""));
    assert!(passed.contains("test_gui_window"));
    assert!(passed.contains("-debug_smooth"));
    assert!(passed.contains("gui-game-smoke-report"));
}

#[test]
fn gui_runtime_smoke_executor_blocks_without_required_screenshot() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-blocked");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let error_log = root.join("error.log");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(&error_log, "opened test_gui_window\nchanged_state_token\n").unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--require-screenshot".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\""));
    assert!(report.contains("\"status\": \"blocked_screenshot\""));
    assert!(report.contains("\"executor_ready\": false"));
    assert!(report.contains("gui_runtime_screenshot.screenshot_ready=true"));
}

#[test]
fn gui_runtime_smoke_executor_collects_runner_window_log_and_screenshot() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-ready");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let error_log = root.join("error.log");
    let screenshot = root.join("gui.png");
    let before_screenshot = root.join("before.png");
    let after_screenshot = root.join("after.png");
    let window_list = root.join("windows.json");
    let output_dir = root.join("executor");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"refresh_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    fs::write(
        &window_list,
        "[{\"process_id\": 42, \"process_name\": \"hoi4\", \"window_title\": \"Hearts of Iron IV - test_gui_window\", \"hwnd\": 123456}]",
    )
    .unwrap();
    let mut before_pixels = vec![0u8; 12 * 12 * 4];
    let mut after_pixels = vec![0u8; 12 * 12 * 4];
    for idx in (0..before_pixels.len()).step_by(4) {
        before_pixels[idx] = 220;
        before_pixels[idx + 1] = 80;
        before_pixels[idx + 2] = 40;
        before_pixels[idx + 3] = 255;
        after_pixels[idx] = 40;
        after_pixels[idx + 1] = 180;
        after_pixels[idx + 2] = 220;
        after_pixels[idx + 3] = 255;
    }
    write_test_png_rgba(&screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&before_screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&after_screenshot, 12, 12, &after_pixels);
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-list".to_string(),
        window_list.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--wait-window".to_string(),
        "--wait-timeout-ms".to_string(),
        "1".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-click-chain".to_string(),
        "--require-window".to_string(),
        "--require-log-window".to_string(),
        "--require-screenshot".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let runner = read_utf8_lossy(&output_dir.join("gui_runtime_runner.json")).unwrap();
    let window_probe = read_utf8_lossy(&output_dir.join("gui_runtime_window_probe.json")).unwrap();
    let log_probe = read_utf8_lossy(&output_dir.join("gui_runtime_log_probe.json")).unwrap();
    let screenshot_report =
        read_utf8_lossy(&output_dir.join("gui_runtime_screenshot.json")).unwrap();
    let click_plan = read_utf8_lossy(&output_dir.join("gui_runtime_click_plan.json")).unwrap();
    let state_probe = read_utf8_lossy(&output_dir.join("gui_runtime_state_probe.json")).unwrap();
    let bundle = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_bundle.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"executor_ready\": true"));
    assert!(report.contains("\"wait_window\": true"));
    assert!(report.contains("\"window_attempts\": 1"));
    assert!(report.contains("\"runner_ready\": true"));
    assert!(report.contains("\"window_probe_ready\": true"));
    assert!(report.contains("\"log_probe_ready\": true"));
    assert!(report.contains("\"screenshot_ready\": true"));
    assert!(report.contains("\"click_chain_requested\": true"));
    assert!(report.contains("\"click_chain_ready\": true"));
    assert!(report.contains("\"require_evidence_consistency\": true"));
    assert!(report.contains("\"window_consistency_ready\": true"));
    assert!(report.contains("\"target_consistency_ready\": true"));
    assert!(report.contains("\"evidence_consistency_ready\": true"));
    assert!(report.contains("\"screenshot_pair_ready\": true"));
    assert!(report.contains("\"screenshot_changed\": true"));
    assert!(report.contains("\"before_screenshot_output\""));
    assert!(report.contains("\"after_screenshot_output\""));
    assert!(report.contains("--before-screenshot"));
    assert!(report.contains("--after-screenshot"));
    assert!(report.contains("\"evidence_bundle_ready\": true"));
    assert!(report.contains("\"target_widget\": \"refresh_button\""));
    assert!(report.contains("gui-runtime-evidence-collect"));
    assert!(runner.contains("\"schema\": \"hoi4skill.gui_runtime_runner.v1\""));
    assert!(window_probe.contains("\"window_probe_ready\": true"));
    assert!(log_probe.contains("\"log_probe_ready\": true"));
    assert!(screenshot_report.contains("\"screenshot_ready\": true"));
    assert!(click_plan.contains("\"click_plan_ready\": true"));
    assert!(state_probe.contains("\"state_probe_ready\": true"));
    assert!(state_probe.contains("\"screenshot_pair_ready\": true"));
    assert!(state_probe.contains("\"screenshot_changed\": true"));
    assert!(bundle.contains("\"bundle_ready\": true"));
    assert!(bundle.contains("\"screenshot_pair_ready\": true"));
    assert!(bundle.contains("\"screenshot_changed\": true"));
}

#[test]
fn gui_runtime_smoke_executor_requires_open_plan_consistency() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-open-plan");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let open_plan = root.join("gui_runtime_open_plan.json");
    let error_log = root.join("error.log");
    let screenshot = root.join("gui.png");
    let before_screenshot = root.join("before.png");
    let after_screenshot = root.join("after.png");
    let output_dir = root.join("executor");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"refresh_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    let mut before_pixels = vec![0u8; 12 * 12 * 4];
    let mut after_pixels = vec![0u8; 12 * 12 * 4];
    for idx in (0..before_pixels.len()).step_by(4) {
        before_pixels[idx] = 220;
        before_pixels[idx + 1] = 80;
        before_pixels[idx + 2] = 40;
        before_pixels[idx + 3] = 255;
        after_pixels[idx] = 40;
        after_pixels[idx + 1] = 180;
        after_pixels[idx + 2] = 220;
        after_pixels[idx + 3] = 255;
    }
    write_test_png_rgba(&screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&before_screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&after_screenshot, 12, 12, &after_pixels);
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"window_name\": \"test_gui_window\",\n  \"click_target\": \"wrong_button\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-open-plan".to_string(),
        "--require-click-chain".to_string(),
        "--require-screenshot".to_string(),
        "--require-evidence-consistency".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"status\": \"blocked_open_plan_mount_index\""));
    assert!(report.contains("\"require_open_plan\": true"));
    assert!(report.contains("\"open_plan_ready\": true"));
    assert!(report.contains("\"open_plan_mount_index_ready\": false"));
    assert!(report.contains("gui_runtime_open_plan.mount_index_ready=true"));

    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true},\n  \"window_name\": \"test_gui_window\",\n  \"click_target\": \"wrong_button\"\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-open-plan".to_string(),
        "--require-click-chain".to_string(),
        "--require-screenshot".to_string(),
        "--require-evidence-consistency".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"status\": \"blocked_evidence_consistency\""));
    assert!(report.contains("\"open_plan_window_consistent\": true"));
    assert!(report.contains("\"open_plan_target_consistent\": false"));
    assert!(report.contains("runtime_target_widget_consistency_required"));

    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"checks\": {\"mount_index_ready\": true},\n  \"window_name\": \"test_gui_window\",\n  \"click_target\": \"refresh_button\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-open-plan".to_string(),
        "--require-click-chain".to_string(),
        "--require-screenshot".to_string(),
        "--require-evidence-consistency".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"executor_ready\": true"));
    assert!(passed.contains("\"open_plan_target_consistent\": true"));
    assert!(passed.contains("\"evidence_consistency_ready\": true"));
}
