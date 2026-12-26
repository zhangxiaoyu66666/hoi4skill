#[allow(unused_imports)]
use super::*;

#[test]
fn validation_baseline_command_writes_report_without_failing_on_existing_errors() {
    let root = unique_temp_dir("validation-baseline-command");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Baseline Command Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_bad:0 \"坏文本\"\n",
    )
    .unwrap();

    let output = root.join(".hoi4skill").join("validation_baseline.json");
    let result = cmd_validation_baseline(&[root.to_string_lossy().to_string()]);
    assert!(result.is_ok());
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.validation_report.v1\""));
    assert!(json.contains("\"total_errors\": 1"));
    assert!(json.contains("\"error_groups\""));
}

#[test]
fn validation_report_records_game_and_dependency_roots() {
    let root = unique_temp_dir("validation-report-roots");
    let mod_root = root.join("sub mod");
    let game_root = root.join("Hearts of Iron IV");
    let dep_root = root.join("kx_cn");
    fs::create_dir_all(mod_root.join("localisation/simp_chinese")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&dep_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Validation Roots\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep_root.join("descriptor.mod"),
        "name=\"KX CN\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_bad:0 \"坏文本\"\n",
    )
    .unwrap();
    let output = root.join("validation.json");

    let result = cmd_validate(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        dep_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ]);
    assert!(result.is_err());

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.validation_report.v1\""));
    assert!(json.contains("\"mod_root\""));
    assert!(json.contains("\"game_root\""));
    assert!(json.contains("\"dependency_mods\""));
    assert!(json.contains("\"strict_code_index\": false"));
    assert!(json.contains("sub mod"));
    assert!(json.contains("Hearts of Iron IV"));
    assert!(json.contains("kx_cn"));
}

#[test]
fn validate_changed_only_filters_to_changed_files() {
    let root = unique_temp_dir("validate-changed-only");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Changed Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/one_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_one:0 \"一\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/two_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_two:0 \"二\"\n",
    )
    .unwrap();

    let output = root.join("changed.json");
    let result = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "localisation/simp_chinese/one_l_simp_chinese.yml".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ]);
    assert!(result.is_err());
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"total_errors\": 2"));
    assert!(json.contains("\"effective_errors\": 1"));
    assert!(json.contains("one_l_simp_chinese.yml"));
    assert!(!json.contains("two_l_simp_chinese.yml"));
}

#[test]
fn validate_changed_only_accepts_changed_file_alias() {
    let root = unique_temp_dir("validate-changed-file-alias");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Changed Alias Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/one_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_one:0 \"一\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/two_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_two:0 \"二\"\n",
    )
    .unwrap();

    let output = root.join("changed_file.json");
    let result = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed-file".to_string(),
        "localisation/simp_chinese/two_l_simp_chinese.yml".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ]);
    assert!(result.is_err());
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"effective_errors\": 1"));
    assert!(json.contains("two_l_simp_chinese.yml"));
    assert!(!json.contains("one_l_simp_chinese.yml"));
}

#[test]
fn validate_changed_only_reads_changed_list_file() {
    let root = unique_temp_dir("validate-changed-list");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Changed List Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/one_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_one:0 \"一\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/two_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_two:0 \"二\"\n",
    )
    .unwrap();
    let changed = root.join(".hoi4skill").join("changed.txt");
    fs::create_dir_all(changed.parent().unwrap()).unwrap();
    fs::write(
        &changed,
        "localisation/simp_chinese/two_l_simp_chinese.yml\n",
    )
    .unwrap();

    let output = root.join("changed_list.json");
    let result = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed-list".to_string(),
        changed.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ]);
    assert!(result.is_err());
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"effective_errors\": 1"));
    assert!(
        json.contains("\"changed_files\": [\"localisation/simp_chinese/two_l_simp_chinese.yml\"]")
    );
    assert!(json.contains("two_l_simp_chinese.yml"));
    assert!(!json.contains("one_l_simp_chinese.yml"));
}

#[test]
fn validate_changed_only_reads_author_report_changed_files() {
    let root = unique_temp_dir("validate-author-report-changed-files");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Author Report Changed Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/old_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_old:0 \"旧问题\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/new_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_new:0 \"新问题\"\n",
    )
    .unwrap();
    let author_report = root.join(".hoi4skill").join("author.json");
    fs::create_dir_all(author_report.parent().unwrap()).unwrap();
    fs::write(
        &author_report,
        "{\n  \"schema\": \"test.author.v1\",\n  \"changed_files\": [\"localisation/simp_chinese/new_l_simp_chinese.yml\"]\n}\n",
    )
    .unwrap();

    let output = root.join("author_changed.json");
    let result = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--author-report".to_string(),
        author_report.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ]);
    assert!(result.is_err());
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"total_errors\": 2"));
    assert!(json.contains("\"effective_errors\": 1"));
    assert!(json.contains("new_l_simp_chinese.yml"));
    assert!(!json.contains("old_l_simp_chinese.yml"));
}

#[test]
fn validate_repair_context_preserves_changed_scope_from_author_report() {
    let root = unique_temp_dir("validate-repair-context-author-changed");
    let game = unique_temp_dir("validate-repair-context-author-changed-game");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Changed Scope Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/old_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_old:0 \"旧问题\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/new_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_new:0 \"新问题\"\n",
    )
    .unwrap();
    let author_report = root.join(".hoi4skill").join("author.json");
    fs::create_dir_all(author_report.parent().unwrap()).unwrap();
    fs::write(
        &author_report,
        "{\n  \"schema\": \"test.author.v1\",\n  \"changed_files\": [\"localisation/simp_chinese/new_l_simp_chinese.yml\"]\n}\n",
    )
    .unwrap();
    let output = root.join("repair.json");
    let markdown = root.join("repair.md");

    cmd_validate_repair_context(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--author-report".to_string(),
        author_report.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(
        json.contains("\"changed_files\": [\"localisation/simp_chinese/new_l_simp_chinese.yml\"]")
    );
    assert!(json.contains("\"effective_errors\": 1"));
    assert!(json.contains("--changed-only"));
    assert!(json.contains("--changed"));
    assert!(json.contains("localisation/simp_chinese/new_l_simp_chinese.yml"));
    assert!(md.contains("- changed_files:"));
    assert!(md.contains("localisation/simp_chinese/new_l_simp_chinese.yml"));
    assert!(!json.contains("old_l_simp_chinese.yml"));
}

#[test]
fn loc_audit_reports_missing_orphan_duplicate_and_changed_only() {
    let root = unique_temp_dir("loc-audit");
    fs::create_dir_all(root.join("common/national_focus")).unwrap();
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("common/national_focus/tst.txt"),
        r#"
focus_tree = {
  id = tst_focus
  focus = {
    id = TST_focus_one
    x = 0
    y = 0
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_focus_one:0 \"第一个国策\"\n TST_orphan:0 \"孤儿文本\"\n TST_duplicate:0 \"重复一\"\n TST_duplicate:0 \"重复二\"\n",
    )
    .unwrap();

    let output = root.join("loc_audit.json");
    cmd_loc_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.loc_audit.v1\""));
    assert!(json.contains("\"missing_count\": 1"));
    assert!(json.contains("\"key\": \"TST_focus_one_desc\""));
    assert!(json.contains("\"key\": \"TST_orphan\""));
    assert!(json.contains("\"duplicate_count\": 1"));
    assert!(json.contains("\"token_issue_count\": 0"));
    assert!(json.contains("\"simp_chinese\": 1"));

    let changed_output = root.join("loc_audit_changed.json");
    cmd_loc_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "common/national_focus/tst.txt".to_string(),
        "--output".to_string(),
        changed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let changed_json = read_utf8_lossy(&changed_output).unwrap();
    assert!(changed_json.contains("\"missing_count\": 1"));
    assert!(changed_json.contains("\"key\": \"TST_focus_one_desc\""));
    assert!(changed_json.contains("\"orphan_count\": 0"));
    assert!(changed_json.contains("\"duplicate_count\": 0"));
}

#[test]
fn loc_audit_reports_localisation_token_issues_and_changed_only() {
    let root = unique_temp_dir("loc-audit-token-issues");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("localisation/simp_chinese/bad_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_bad:0 \"§Y没有闭合的颜色\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/good_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_good:0 \"§G正确§!\"\n",
    )
    .unwrap();

    let output = root.join("loc_audit.json");
    cmd_loc_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"token_issue_count\": 1"));
    assert!(json.contains("\"key\": \"TST_bad\""));
    assert!(json.contains("\"kind\": \"unclosed_color\""));

    let changed_output = root.join("loc_audit_changed.json");
    cmd_loc_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "localisation/simp_chinese/good_l_simp_chinese.yml".to_string(),
        "--output".to_string(),
        changed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let changed_json = read_utf8_lossy(&changed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(changed_json.contains("\"token_issue_count\": 0"));
    assert!(!changed_json.contains("\"key\": \"TST_bad\""));
}

#[test]
fn loc_sync_report_compares_two_language_key_sets() {
    let root = unique_temp_dir("loc-sync-report");
    fs::create_dir_all(root.join("localisation/english")).unwrap();
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("localisation/english/tst_l_english.yml"),
        "\u{feff}l_english:\n TST_focus:0 \"Focus\"\n TST_focus_desc:0 \"Desc\"\n TST_duplicate:0 \"One\"\n TST_duplicate:0 \"Two\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_focus:0 \"国策\"\n TST_extra:0 \"额外\"\n",
    )
    .unwrap();

    let output = root.join("loc_sync.json");
    cmd_loc_sync_report(&[
        root.to_string_lossy().to_string(),
        "--from".to_string(),
        "english".to_string(),
        "--to".to_string(),
        "simp_chinese".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.loc_sync_report.v1\""));
    assert!(json.contains("\"from\": \"english\""));
    assert!(json.contains("\"to\": \"simp_chinese\""));
    assert!(json.contains("\"from_keys_total\": 3"));
    assert!(json.contains("\"to_keys_total\": 2"));
    assert!(json.contains("\"common_count\": 1"));
    assert!(json.contains("\"missing_in_to_count\": 2"));
    assert!(json.contains("\"key\": \"TST_focus_desc\""));
    assert!(json.contains("\"key\": \"TST_duplicate\""));
    assert!(json.contains("\"extra_in_to_count\": 1"));
    assert!(json.contains("\"key\": \"TST_extra\""));
    assert!(json.contains("\"duplicate_from_count\": 1"));
    assert!(json.contains("\"token_mismatch_count\": 0"));
    assert!(json
        .contains("translate-localisation --mod-root <mod-root> --from english --to simp_chinese"));

    let same = cmd_loc_sync_report(&[
        root.to_string_lossy().to_string(),
        "--from".to_string(),
        "english".to_string(),
        "--to".to_string(),
        "english".to_string(),
    ]);
    assert!(same.is_err());
    assert!(same
        .unwrap_err()
        .to_string()
        .contains("must be different languages"));
}

#[test]
fn loc_sync_report_flags_common_key_token_mismatches() {
    let root = unique_temp_dir("loc-sync-token-mismatch");
    fs::create_dir_all(root.join("localisation/english")).unwrap();
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("localisation/english/tst_l_english.yml"),
        "\u{feff}l_english:\n TST_desc:0 \"§Y$STATE|Y$§! is held by [ROOT.GetName] £pol_power\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_desc:0 \"§Y该地区§! 属于我们\"\n",
    )
    .unwrap();

    let output = root.join("loc_sync.json");
    cmd_loc_sync_report(&[
        root.to_string_lossy().to_string(),
        "--from".to_string(),
        "english".to_string(),
        "--to".to_string(),
        "simp_chinese".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"token_mismatch_count\": 1"));
    assert!(json.contains("\"key\": \"TST_desc\""));
    assert!(json.contains("\"text\": \"$STATE|Y$\""));
    assert!(json.contains("\"text\": \"[ROOT.GetName]\""));
    assert!(json.contains("\"text\": \"£pol_power\""));
    assert!(json.contains("localisation-token-check --source <mod-root>/localisation/english"));
}

#[test]
fn game_index_collects_country_names_from_localisation() {
    let root = unique_temp_dir("game-index-country-localisation");
    fs::create_dir_all(root.join("common/country_tags")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("common/country_tags/tst.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/countries_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n CHI:0 \"中华民国\"\n CHI_DEF:0 \"中华民国\"\n CHI_ADJ:0 \"中华民国\"\n CPC:0 \"中共\"\n CPC_peoples_republic:0 \"中华人民共和国\"\n CPC_peoples_republic_DEF:0 \"中华人民共和国\"\n CPC_peoples_republic_ADJ:0 \"中国\"\n KMT_icon_sample:0 \"£GFX_kmt_party_icon §Y国民党§!\"\n",
    )
    .unwrap();
    fs::write(
        root.join("interface/icons.gfx"),
        r#"spriteType = { name = "GFX_kmt_party_icon" texturefile = "gfx/interface/kmt.dds" }"#,
    )
    .unwrap();

    let index = build_game_index_with_mod_paths(&root, &[]).unwrap();
    let json = game_index_json(&index);
    fs::remove_dir_all(&root).unwrap();

    let tags = index.country_name_tags.get("中华民国").unwrap();
    assert!(tags.contains("CHI"));
    assert_eq!(tags.len(), 1);
    let cosmetic_tags = index.country_name_tags.get("中华人民共和国").unwrap();
    assert!(cosmetic_tags.contains("CPC"));
    assert_eq!(cosmetic_tags.len(), 1);
    assert!(!index.country_name_tags.contains_key("中国"));
    let icons = index.localisation_icon_names.get("国民党").unwrap();
    assert!(icons.contains("GFX_kmt_party_icon"));
    assert_eq!(icons.len(), 1);
    assert!(json.contains("\"country_name_tags\": {"));
    assert!(json.contains("\"中华民国\": [\"CHI\"]"));
    assert!(json.contains("\"中华人民共和国\": [\"CPC\"]"));
    assert!(json.contains("\"localisation_icon_names\": {\"国民党\": [\"GFX_kmt_party_icon\"]}"));
}

#[test]
fn gfx_audit_reports_missing_textures_refs_orphans_and_unregistered_images() {
    let root = unique_temp_dir("gfx-audit");
    fs::create_dir_all(root.join("common/national_focus")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("gfx/interface/goals")).unwrap();
    fs::write(root.join("gfx/interface/goals/used.dds"), "fake").unwrap();
    fs::write(root.join("gfx/interface/goals/unregistered.dds"), "fake").unwrap();
    fs::write(
        root.join("interface/tst.gfx"),
        r#"
spriteTypes = {
  spriteType = {
    name = "GFX_goal_used"
    texturefile = "gfx/interface/goals/used.dds"
  }
  spriteType = {
    name = "GFX_goal_missing_texture"
    texturefile = "gfx/interface/goals/missing.dds"
  }
  spriteType = {
    name = "GFX_goal_orphan"
    texturefile = "gfx/interface/goals/used.dds"
  }
  corneredTileSpriteType = {
    name = "GFX_goal_cornered"
    textureFile = "gfx/interface/goals/used.dds"
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/national_focus/tst.txt"),
        r#"
focus_tree = {
  id = tst_focus
  focus = {
    id = TST_used
    icon = GFX_goal_used
  }
  focus = {
    id = TST_missing
    icon = GFX_goal_missing_ref
  }
  focus = {
    id = TST_cornered
    icon = GFX_goal_cornered
  }
}
"#,
    )
    .unwrap();

    let output = root.join("gfx_audit.json");
    cmd_gfx_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.gfx_audit.v1\""));
    assert!(json.contains("\"missing_textures_count\": 1"));
    assert!(json.contains("\"id\": \"GFX_goal_missing_texture\""));
    assert!(json.contains("\"missing_sprites_count\": 1"));
    assert!(json.contains("\"id\": \"GFX_goal_missing_ref\""));
    assert!(json.contains("\"classification\": \"confirmed_missing\""));
    assert!(!json.contains("\"id\": \"GFX_goal_cornered\""));
    assert!(json.contains("\"orphan_sprites_count\": 2"));
    assert!(json.contains("\"id\": \"GFX_goal_orphan\""));
    assert!(json.contains("\"unregistered_images_count\": 1"));
    assert!(json.contains("gfx/interface/goals/unregistered.dds"));

    let changed_output = root.join("gfx_changed.json");
    cmd_gfx_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "common/national_focus/tst.txt".to_string(),
        "--output".to_string(),
        changed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let changed_json = read_utf8_lossy(&changed_output).unwrap();
    assert!(changed_json.contains("\"missing_sprites_count\": 1"));
    assert!(changed_json.contains("\"missing_textures_count\": 0"));
    assert!(changed_json.contains("\"orphan_sprites_count\": 0"));

    fs::write(
        root.join("common/national_focus/tst.txt"),
        "focus_tree = { focus = { id = TST_new icon = GFX_goal_new_missing } }\n",
    )
    .unwrap();
    cmd_gfx_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "common/national_focus/tst.txt".to_string(),
        "--output".to_string(),
        changed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let refreshed_json = read_utf8_lossy(&changed_output).unwrap();
    assert!(refreshed_json.contains("GFX_goal_new_missing"));
    assert!(!refreshed_json.contains("GFX_goal_missing_ref"));

    fs::remove_file(root.join("common/national_focus/tst.txt")).unwrap();
    cmd_gfx_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let deleted_json = read_utf8_lossy(&output).unwrap();
    assert!(!deleted_json.contains("GFX_goal_new_missing"));
}

#[test]
fn gui_layout_audit_reports_static_bounds_building_order_and_runtime_clipping() {
    let root = unique_temp_dir("gui-layout-audit");
    fs::create_dir_all(root.join("common/buildings")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("common/buildings/00_buildings.txt"),
        "buildings = { arms_factory = { shares_slots = no } industrial_complex = { shares_slots = yes } }\n",
    )
    .unwrap();
    fs::write(
        root.join("interface/countryconstructionsview.gui"),
        r#"guiTypes = {
  containerWindowType = {
    name = "building_construction_speeds"
    position = { x = 0 y = 0 }
    size = { width = 200 height = 100 }
    instantTextBoxType = { name = "arms_factory_speed" position = { x = 0 y = 0 } maxWidth = 50 maxHeight = 20 text = "speed" }
    instantTextBoxType = { name = "industrial_complex_speed" position = { x = 55 y = 0 } maxWidth = 50 maxHeight = 20 text = "speed" }
    buttonType = { name = "outside" position = { x = 180 y = 90 } size = { width = 40 height = 20 } }
  }
  containerWindowType = { name = "possible_constructions" position = { x = 0 y = 0 } size = { width = 250 height = 916 } }
}
"#,
    )
    .unwrap();
    let runtime_log = root.join("error.log");
    fs::write(
        &runtime_log,
        "[gui.cpp:1]: objects outside \"possible_constructions\" clipped\n",
    )
    .unwrap();
    let output = root.join("layout.json");

    cmd_gui_layout_audit(&[
        root.to_string_lossy().to_string(),
        "--runtime-log".to_string(),
        runtime_log.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.gui_layout_audit.v1\""));
    assert!(json.contains("static_child_out_of_bounds"));
    assert!(json.contains("building_order_fixed_overlay"));
    assert!(json.contains("runtime_object_clipped"));
    assert!(json.contains("\"classification\": \"confirmed_missing\""));
    assert!(json.contains("\"classification\": \"runtime_layout_required\""));
}

#[test]
fn logic_audit_reports_focus_graph_reference_issues() {
    let root = unique_temp_dir("logic-audit");
    fs::create_dir_all(root.join("common/national_focus")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("common/national_focus/tst.txt"),
        r#"
focus_tree = {
  id = tst_focus
  country = { factor = 0 modifier = { add = 10 tag = TST } }
  focus = {
    id = TST_root
    x = 0
    y = 0
  }
  focus = {
    id = TST_child
    prerequisite = { focus = TST_missing }
    relative_position_id = TST_missing_position
    completion_reward = { country_event = { id = tst.missing } }
    x = 0
    y = 1
  }
  focus = {
    id = TST_left
    mutually_exclusive = { focus = TST_right }
    x = -1
    y = 0
  }
  focus = {
    id = TST_right
    x = 1
    y = 0
  }
}

focus_tree = {
  id = other_focus
  country = { factor = 0 modifier = { add = 10 tag = OTH } }
  focus = {
    id = OTH_root
    x = 0
    y = 0
  }
  focus = {
    id = OTH_cross
    prerequisite = { focus = TST_root }
    x = 0
    y = 1
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("events/tst_events.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.1
  title = tst.1.t
  desc = tst.1.d
  is_triggered_only = yes
  option = { name = tst.1.a }
}
news_event = {
  id = tst.2
  title = tst.2.t
  desc = tst.2.d
  is_triggered_only = yes
  option = { name = tst.2.a }
}
"#,
    )
    .unwrap();

    let output = root.join("logic.json");
    cmd_logic_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.logic_audit.v1\""));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"focus_total\": 6"));
    assert!(json.contains("\"focus_trees_total\": 2"));
    assert!(json.contains("\"broken_focus_refs_count\": 2"));
    assert!(json.contains("\"target\": \"TST_missing\""));
    assert!(json.contains("\"target\": \"TST_missing_position\""));
    assert!(json.contains("\"cross_tree_focus_refs_count\": 1"));
    assert!(json.contains("\"id\": \"OTH_cross\""));
    assert!(json.contains("\"asymmetric_mutual_exclusions_count\": 1"));
    assert!(json.contains("\"id\": \"TST_left\""));
    assert!(json.contains("\"unreachable_focuses_count\": 1"));
    assert!(json.contains("\"id\": \"TST_child\""));
    assert!(json.contains("\"event_total\": 2"));
    assert!(json.contains("\"event_refs_total\": 1"));
    assert!(json.contains("\"broken_event_refs_count\": 1"));
    assert!(json.contains("\"target\": \"tst.missing\""));
    assert!(json.contains("\"potential_orphan_events_count\": 2"));
    assert!(json.contains("\"id\": \"tst.1\""));

    let changed_output = root.join("logic_changed.json");
    cmd_logic_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "common/national_focus/tst.txt".to_string(),
        "--output".to_string(),
        changed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let changed_json = read_utf8_lossy(&changed_output).unwrap();
    assert!(changed_json.contains("\"changed_files\": [\"common/national_focus/tst.txt\"]"));
    assert!(changed_json.contains("\"broken_focus_refs_count\": 2"));

    let missing_changed = cmd_logic_audit(&[
        root.to_string_lossy().to_string(),
        "--changed-only".to_string(),
    ]);
    assert!(missing_changed.is_err());
    assert!(missing_changed
        .unwrap_err()
        .to_string()
        .contains("--changed-only requires"));
}

#[test]
fn logic_audit_reports_event_chain_graph_state() {
    let root = unique_temp_dir("logic-audit-event-chain");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("events/tst_events.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.1
  title = tst.1.t
  desc = tst.1.d
  mean_time_to_happen = { days = 1 }
  immediate = {
    set_country_flag = tst_unused_flag
  }
  option = {
    name = tst.1.a
    hidden_effect = { country_event = { id = tst.2 } }
  }
}
country_event = {
  id = tst.2
  title = tst.2.t
  desc = tst.2.d
  is_triggered_only = yes
  trigger = {
    has_country_flag = tst_missing_gate
  }
  option = {
    name = tst.2.a
    news_event = { id = tst.3 days = 2 }
  }
}
news_event = {
  id = tst.3
  title = tst.3.t
  desc = tst.3.d
  is_triggered_only = yes
  option = { name = tst.3.a }
}
country_event = {
  id = tst.4
  title = tst.4.t
  desc = tst.4.d
  is_triggered_only = yes
  option = {
    name = tst.4.a
    add_political_power = 5
  }
}
country_event = {
  id = tst.5
  title = tst.5.t
  desc = tst.5.d
  is_triggered_only = yes
  option = {
    name = tst.5.a
    country_event = { id = tst.6 }
  }
}
country_event = {
  id = tst.6
  title = tst.6.t
  desc = tst.6.d
  is_triggered_only = yes
  option = {
    name = tst.6.a
    country_event = { id = tst.5 }
  }
}
"#,
    )
    .unwrap();

    let output = root.join("logic_event_chain.json");
    cmd_logic_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"event_total\": 6"));
    assert!(json.contains("\"event_chain_edge_count\": 4"));
    assert!(json.contains("\"event_chain_entry_events\": [\"tst.1\", \"tst.4\"]"));
    assert!(json.contains("\"event_chain_terminal_events\": [\"tst.3\", \"tst.4\"]"));
    assert!(json.contains("\"event_chain_isolated_events\": [\"tst.4\"]"));
    assert!(json.contains("\"context\": \"option hidden_effect\""));
    assert!(json.contains("\"source_event_id\": \"tst.1\""));
    assert!(json.contains("\"target_event_id\": \"tst.2\""));
    assert!(json.contains("\"target_event_id\": \"tst.3\""));
    assert!(json.contains("\"event_chain_cycle_count\": 1"));
    assert!(json.contains("\"event_cycle_issues_count\": 1"));
    assert!(json.contains("\"event_flag_sets_without_readers_count\": 1"));
    assert!(json.contains("\"event_flag_reads_without_local_sets_count\": 1"));
    assert!(json.contains("\"kind\": \"event_flag_set_without_reader\""));
    assert!(json.contains("\"target\": \"tst_unused_flag\""));
    assert!(json.contains("\"kind\": \"event_flag_read_without_local_set\""));
    assert!(json.contains("\"target\": \"tst_missing_gate\""));
    assert!(json.contains("tst.5"));
    assert!(json.contains("tst.6"));
    assert!(json.contains("\"potential_orphan_events_count\": 1"));
    assert!(json.contains("\"empty_event_options_count\": 1"));
    assert!(json.contains("\"kind\": \"empty_event_option\""));
    assert!(json.contains("\"target\": \"option_1\""));
    assert!(json.contains("tst.3"));
}

#[test]
fn logic_audit_reports_event_type_mismatches() {
    let root = unique_temp_dir("logic-audit-event-type-mismatch");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("events/tst_events.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.1
  title = tst.1.t
  desc = tst.1.d
  option = {
    name = tst.1.a
    country_event = { id = tst.2 }
  }
}
news_event = {
  id = tst.2
  title = tst.2.t
  desc = tst.2.d
  is_triggered_only = yes
  option = {
    name = tst.2.a
    add_political_power = 5
  }
}
"#,
    )
    .unwrap();

    let output = root.join("logic_type_mismatch.json");
    cmd_logic_audit(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"event_type_mismatches_count\": 1"));
    assert!(json.contains("\"kind\": \"event_type_mismatch\""));
    assert!(json.contains("\"id\": \"tst.1\""));
    assert!(json.contains("\"target\": \"tst.2\""));
    assert!(json.contains("country_event"));
    assert!(json.contains("news_event"));
}

pub(super) fn write_minimal_focus_xlsx(path: &Path) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="FocusTree" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
    <row r="1">
      <c r="A1" t="inlineStr"><is><t>国策树</t></is></c>
      <c r="C1" t="inlineStr"><is><t>重建中央委员会|rebuild_committee</t></is></c>
    </row>
    <row r="2">
      <c r="C2" t="inlineStr"><is><t>│</t></is></c>
    </row>
    <row r="3">
      <c r="B3" t="inlineStr"><is><t xml:space="preserve">工业复兴&#10;ID: industrial_revival&#10;icon: GFX_goal_generic_construct_civ_factory&#10;completion_reward: 1个军工厂</t></is></c>
      <c r="D3" t="inlineStr"><is><t>整顿军队</t></is></c>
    </row>
  </sheetData>
</worksheet>"#,
    );
    zip.finish().unwrap();
}

pub(super) fn write_request_xlsx(path: &Path, rows: &[&str]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Requests" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    );
    let sheet_rows = rows
        .iter()
        .enumerate()
        .map(|(idx, value)| {
            let row = idx + 1;
            format!(
                r#"<row r="{row}"><c r="A{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                xml_escape_text(value)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
{sheet_rows}
  </sheetData>
</worksheet>"#
        ),
    );
    zip.finish().unwrap();
}

pub(super) fn write_request_table_xlsx(path: &Path, rows: &[(&str, &str, &str)]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Requests" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    );
    let sheet_rows = rows
        .iter()
        .enumerate()
        .map(|(idx, (package, lane, text))| {
            let row = idx + 1;
            format!(
                r#"<row r="{row}"><c r="A{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c><c r="B{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c><c r="C{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                xml_escape_text(package),
                xml_escape_text(lane),
                xml_escape_text(text)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
{sheet_rows}
  </sheetData>
</worksheet>"#
        ),
    );
    zip.finish().unwrap();
}

pub(super) fn write_author_table_xlsx(path: &Path, rows: &[&[&str]]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Authoring" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    );
    let sheet_rows = rows
        .iter()
        .enumerate()
        .map(|(row_idx, row_cells)| {
            let row_no = row_idx + 1;
            let cells = row_cells
                .iter()
                .enumerate()
                .map(|(col_idx, value)| {
                    let col = excel_column_name(col_idx);
                    format!(
                        r#"<c r="{col}{row_no}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
                        xml_escape_text(value)
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!(r#"<row r="{row_no}">{cells}</row>"#)
        })
        .collect::<Vec<_>>()
        .join("\n");
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
{sheet_rows}
  </sheetData>
</worksheet>"#
        ),
    );
    zip.finish().unwrap();
}

pub(super) fn excel_column_name(mut col_idx: usize) -> String {
    let mut name = String::new();
    loop {
        let rem = col_idx % 26;
        name.insert(0, (b'A' + rem as u8) as char);
        if col_idx < 26 {
            break;
        }
        col_idx = col_idx / 26 - 1;
    }
    name
}

pub(super) fn write_drawing_title_focus_xlsx(path: &Path) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
  <Override PartName="/xl/drawings/drawing1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>
</Types>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="FocusTree" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheetData>
    <row r="3">
      <c r="B3" t="inlineStr"><is><t>KOR_industry_revival</t></is></c>
    </row>
  </sheetData>
  <drawing r:id="rId1"/>
</worksheet>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/_rels/sheet1.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing1.xml"/>
</Relationships>"#,
    );
    write_zip_xml(
        &mut zip,
        options,
        "xl/drawings/drawing1.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
  <xdr:twoCellAnchor>
    <xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>2</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from>
    <xdr:to><xdr:col>2</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>3</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>
    <xdr:sp>
      <xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>工业复兴</a:t></a:r></a:p></xdr:txBody>
    </xdr:sp>
    <xdr:clientData/>
  </xdr:twoCellAnchor>
</xdr:wsDr>"#,
    );
    zip.finish().unwrap();
}

pub(super) fn write_zip_xml(
    zip: &mut zip::ZipWriter<fs::File>,
    options: zip::write::SimpleFileOptions,
    path: &str,
    xml: &str,
) {
    use std::io::Write;

    zip.start_file(path, options).unwrap();
    zip.write_all(xml.as_bytes()).unwrap();
}

pub(super) fn write_minimal_docx(path: &Path, paragraphs: &[&str]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    let body = paragraphs
        .iter()
        .map(|paragraph| {
            format!(
                r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                xml_escape_text(paragraph)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    write_zip_xml(
        &mut zip,
        options,
        "word/document.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
        ),
    );
    zip.finish().unwrap();
}

pub(super) fn write_minimal_docx_table(path: &Path, rows: &[&[&str]]) {
    let file = fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    let table_rows = rows
        .iter()
        .map(|row| {
            let cells = row
                .iter()
                .map(|cell| {
                    format!(
                        r#"<w:tc><w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p></w:tc>"#,
                        xml_escape_text(cell)
                    )
                })
                .collect::<Vec<_>>()
                .join("");
            format!("<w:tr>{cells}</w:tr>")
        })
        .collect::<Vec<_>>()
        .join("");
    write_zip_xml(
        &mut zip,
        options,
        "word/document.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:tbl>{table_rows}</w:tbl></w:body></w:document>"#
        ),
    );
    zip.finish().unwrap();
}

pub(super) fn xml_escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub(super) fn write_fer_country_source(root: &Path) {
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("common").join("countries")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("common").join("country_tags").join("00_tags.txt"),
        "FER = \"countries/FER.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("countries").join("FER.txt"),
        "graphical_culture = western_european_gfx\n",
    )
    .unwrap();
    let mut loc = vec![0xef, 0xbb, 0xbf];
    loc.extend_from_slice(
        "l_simp_chinese:\n FER:0 \"远东铁路共和国\"\n FER_DEF:0 \"远东铁路共和国\"\n FER_ADJ:0 \"远东\"\n".as_bytes(),
    );
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        loc,
    )
    .unwrap();
}

pub(super) fn write_country_knowledge_source(root: &Path, countries: &[(&str, &str, &str)]) {
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("common").join("countries")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(root.join("hoi4.exe"), "").unwrap();
    let mut tags = String::new();
    let mut loc = vec![0xef, 0xbb, 0xbf];
    loc.extend_from_slice(b"l_simp_chinese:\n");
    for (tag, file_name, name) in countries {
        tags.push_str(&format!("{tag} = \"countries/{file_name}\"\n"));
        fs::write(
            root.join("common").join("countries").join(file_name),
            "graphical_culture = western_european_gfx\n",
        )
        .unwrap();
        loc.extend_from_slice(format!(" {tag}:0 \"{name}\"\n").as_bytes());
    }
    fs::write(
        root.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        tags,
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        loc,
    )
    .unwrap();
}

#[test]
fn split_field_handles_chinese_colon() {
    let (key, value) = split_field("决议：鼓励奈普曼投资").unwrap();
    assert_eq!(key, "决议");
    assert_eq!(value, "鼓励奈普曼投资");
}

#[test]
fn feature_card_parser_accepts_chinese_colons() {
    let json = parse_decision_idea_cards_json(
        "决议：鼓励奈普曼投资\n目标：SOV\n效果：稳定度+2%",
        "SOV",
        "sov_nep",
    );

    assert!(json.contains("\"title\": \"鼓励奈普曼投资\""));
    assert!(json.contains("\"code\": \"add_stability = 0.02\""));
}

#[test]
fn detect_hoi4_path_accepts_explicit_game_root() {
    let root = unique_temp_dir("detect-hoi4-explicit");
    fs::create_dir_all(root.join("common")).unwrap();
    fs::create_dir_all(root.join("localisation")).unwrap();
    fs::write(root.join("hoi4.exe"), "").unwrap();

    let candidates = detect_hoi4_path_candidates(std::slice::from_ref(&root), &[]);
    let json = detect_hoi4_path_json(&candidates);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(candidates.len(), 1);
    assert!(candidates[0].valid);
    assert!(json.contains("\"selected\""));
    assert!(json.contains("\"valid\": true"));
}

#[test]
fn detect_hoi4_path_reads_steam_libraryfolders() {
    let root = unique_temp_dir("detect-hoi4-steam");
    let steam = root.join("Steam");
    let library = root.join("SteamLibrary");
    let game = library
        .join("steamapps")
        .join("common")
        .join("Hearts of Iron IV");
    fs::create_dir_all(steam.join("steamapps")).unwrap();
    fs::create_dir_all(game.join("common")).unwrap();
    fs::create_dir_all(game.join("localisation")).unwrap();
    let escaped_library = library.display().to_string().replace('\\', "\\\\");
    fs::write(
        steam.join("steamapps").join("libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n  \"1\"\n  {{\n    \"path\" \"{}\"\n  }}\n}}\n",
            escaped_library
        ),
    )
    .unwrap();

    let candidates = detect_hoi4_path_candidates(&[], std::slice::from_ref(&steam));
    let json = detect_hoi4_path_json(&candidates);
    fs::remove_dir_all(&root).unwrap();

    assert!(candidates
        .iter()
        .any(|candidate| candidate.path == game && candidate.valid));
    assert!(json.contains("Hearts of Iron IV"));
    assert!(json.contains("\"selected\""));
}

#[test]
fn arg_parser_keeps_repeated_mod_paths() {
    let args = vec![
        "--mod-path".to_string(),
        "A".to_string(),
        "--mod-path".to_string(),
        "B".to_string(),
    ];
    let map = parse_args(&args);

    assert_eq!(repeated_values(&map, "mod-path"), vec!["A", "B"]);
    assert_eq!(value(&map, "mod-path"), Some("B"));
}

#[test]
fn error_log_analyzer_extracts_file_line_and_categories() {
    let root = unique_temp_dir("error-log-analysis");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("bad_focus.txt"),
        "focus_tree = {}\n",
    )
    .unwrap();
    fs::write(root.join("interface").join("bad.gfx"), "").unwrap();
    fs::write(root.join("events").join("bad.txt"), "").unwrap();
    let text = r#"
[23:00:01][persistent.cpp:52]: Error: "Malformed token: =, near line: 12" in file: "common/national_focus/bad_focus.txt" near line: 12
[23:00:02][gfx_dx11.cpp:211]: Could not find spriteType "GFX_missing_icon" in file: "interface/bad.gfx" near line: 5
[23:00:03][eventmanager.cpp:99]: Unknown event namespace in events/bad.txt:42: sov_nep.1
[23:00:04][localisation.cpp:77]: Missing localisation key: sov_nep.1.t
"#;
    let diagnostics = analyze_error_log(text, Some(&root));
    let report = build_error_log_report(diagnostics.clone(), None, Vec::new(), false);
    let json = error_log_report_json(Path::new("M:\\logs\\error.log"), Some(&root), &report);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(diagnostics.len(), 4);
    assert_eq!(diagnostics[0].category, "syntax");
    assert_eq!(
        diagnostics[0].file.as_deref(),
        Some("common/national_focus/bad_focus.txt")
    );
    assert_eq!(diagnostics[0].line, Some(12));
    assert!(diagnostics[0].resolved_file.is_some());
    assert_eq!(diagnostics[1].category, "gfx");
    assert_eq!(diagnostics[1].line, Some(5));
    assert_eq!(diagnostics[2].category, "event_namespace");
    assert_eq!(diagnostics[2].file.as_deref(), Some("events/bad.txt"));
    assert_eq!(diagnostics[2].line, Some(42));
    assert_eq!(diagnostics[3].category, "localisation");
    assert!(json.contains("\"by_category\": {"));
    assert!(json.contains("\"syntax\": 1"));
    assert!(json.contains("\"gfx\": 1"));
    assert!(json.contains("\"event_namespace\": 1"));
    assert!(json.contains("\"localisation\": 1"));
}

#[test]
fn error_log_analyzer_filters_baseline_and_changed_files() {
    let root = unique_temp_dir("error-log-baseline");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(root.join("events").join("new.txt"), "").unwrap();
    fs::write(root.join("interface").join("old.gfx"), "").unwrap();
    let baseline_log = root.join("baseline.log");
    fs::write(
        &baseline_log,
        r#"[23:00:01][gfx_dx11.cpp:211]: Could not find spriteType "GFX_old" in file: "interface/old.gfx" near line: 5
"#,
    )
    .unwrap();
    let current_log = root.join("error.log");
    fs::write(
        &current_log,
        r#"[23:00:01][gfx_dx11.cpp:211]: Could not find spriteType "GFX_old" in file: "interface/old.gfx" near line: 5
[23:00:02][eventmanager.cpp:99]: Unknown event namespace in events/new.txt:42: tst.1
"#,
    )
    .unwrap();
    let output = root.join("report.json");

    cmd_analyze_error_log(&[
        "--input".to_string(),
        current_log.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline_log.to_string_lossy().to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "events/new.txt".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.error_log_report.v1\""));
    assert!(json.contains("\"diagnostics_total\": 2"));
    assert!(json.contains("\"diagnostics_effective\": 1"));
    assert!(json.contains("\"baseline_filtered\": 1"));
    assert!(json.contains("\"changed_files\": [\"events/new.txt\"]"));
    assert!(json.contains("\"category\": \"event_namespace\""));
    assert!(json.contains("events/new.txt"));
    assert!(!json.contains("\"GFX_old\""));

    let changed_without_file = cmd_analyze_error_log(&[
        "--input".to_string(),
        current_log.to_string_lossy().to_string(),
        "--changed-only".to_string(),
    ]);
    assert!(changed_without_file.is_err());
    assert!(changed_without_file
        .unwrap_err()
        .to_string()
        .contains("--changed-only requires"));
}

#[test]
fn game_index_merges_dependency_mod_roots() {
    let root = unique_temp_dir("game-index-dependencies");
    let game = root.join("game");
    let dep = root.join("dep_mod");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::create_dir_all(dep.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(dep.join("interface")).unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "AAA = \"countries/AAA.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("game.gfx"),
        r#"spriteType = { name = "GFX_game_icon" texturefile = "gfx/interface/game.png" }"#,
    )
    .unwrap();
    fs::write(
        dep.join("common")
            .join("country_tags")
            .join("00_dep_tags.txt"),
        "DEP = \"countries/DEP.txt\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("interface").join("dep.gfx"),
        r#"spriteType = { name = "GFX_dep_icon" texturefile = "gfx/interface/dep.png" }"#,
    )
    .unwrap();
    fs::write(
        root.join("dep.mod"),
        format!(
            "path=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    let map = parse_args(&[
        "--mod-path".to_string(),
        root.join("dep.mod").display().to_string(),
    ]);
    let deps = dependency_mod_roots(&map).unwrap();
    let index = build_game_index_with_mod_paths(&game, &deps).unwrap();
    let json = game_index_json(&index);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(deps, vec![dep]);
    assert_eq!(index.indexed_roots.len(), 2);
    assert!(index.country_tags.contains("AAA"));
    assert!(index.country_tags.contains("DEP"));
    assert!(index.sprites.contains("GFX_game_icon"));
    assert!(index.sprites.contains("GFX_dep_icon"));
    assert!(json.contains("\"indexed_roots\""));
    assert!(json.contains("\"GFX_dep_icon\""));
}

#[test]
fn resolve_mod_dependencies_finds_exact_launcher_name_and_auto_mod_paths() {
    let workspace = unique_temp_dir("resolve-mod-dependencies");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&dep).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2906866512.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();

    let resolved = resolve_mod_root(&root).unwrap();
    let report = resolve_mod_dependency_report(&resolved, Some(&workspace)).unwrap();
    assert_eq!(report.dependencies[0].status, "resolved");
    assert_eq!(report.recommended_roots, vec![dep.clone()]);

    let map = parse_args(&[
        root.display().to_string(),
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
        "--auto-mod-paths".to_string(),
    ]);
    let roots = dependency_mod_roots(&map).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert_eq!(roots, vec![dep]);
}

#[test]
fn dependency_mod_roots_for_edited_mod_auto_resolves_without_flag() {
    let workspace = unique_temp_dir("resolve-mod-dependencies-default");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&dep).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2142407679.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();

    let map = parse_args(&[
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
    ]);
    let roots = dependency_mod_roots_for_edited_mod(&map, &root, true).unwrap();
    let disabled = dependency_mod_roots_for_edited_mod(
        &parse_args(&[
            "--launcher-dir".to_string(),
            workspace.display().to_string(),
            "--no-auto-mod-paths".to_string(),
        ]),
        &root,
        true,
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert_eq!(roots, vec![dep]);
    assert!(disabled.is_empty());
}

#[test]
fn steam_vdf_parser_accepts_old_numeric_library_path() {
    let paths = parse_steam_libraryfolders_vdf("\"1\" \"D:\\\\SteamLibrary\"\n");

    assert_eq!(paths, vec![PathBuf::from(r"D:\SteamLibrary")]);
}

#[test]
fn steam_vdf_parser_ignores_numeric_app_entries() {
    let paths = parse_steam_libraryfolders_vdf("\"1030331990\" \"88826926247\"\n");

    assert!(paths.is_empty());
}

#[test]
fn scan_mod_style_collects_core_style_signals() {
    let workspace = unique_temp_dir("scan-mod-style");
    let root = workspace.join("sample_mod");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("common").join("decisions").join("categories")).unwrap();
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(root.join("history").join("countries")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Sample Mod\"\nversion=\"0.1\"\nsupported_version=\"*\"\nremote_file_id=\"123\"\ndependencies={ \"Kaiserredux\" }\ntags={ \"Alternative History\" }\n",
    )
    .unwrap();
    fs::write(
        workspace.join("sample.mod"),
        format!(
            "path=\"{}\"\n",
            root.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("cpc_focus.txt"),
        "focus_tree = { id = cpc_focus country = { factor = 0 modifier = { tag = CPC } } focus = { id = CPC_new_order icon = GFX_goal_test x = 0 y = 0 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("cpc.txt"),
        "add_namespace = cpc\ncountry_event = { id = cpc.17 title = cpc.17.t desc = cpc.17.d is_triggered_only = yes option = { name = cpc.17.a } }\nnews_event = { id = cpc.18 title = cpc.18.t desc = cpc.18.d is_triggered_only = yes option = { name = cpc.18.a } }\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("sample.gfx"),
        "spriteType = { name = \"GFX_goal_test\" texturefile = \"gfx/interface/中文图标.png\" }\n",
    )
    .unwrap();
    fs::write(root.join("gfx").join("interface").join("中文图标.png"), "").unwrap();
    fs::write(
        root.join("common").join("ideas").join("cpc_ideas.txt"),
        "ideas = { country = { CPC_sample_idea = { picture = GFX_idea_sample modifier = { stability_factor = 0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("decisions")
            .join("categories")
            .join("cpc.txt"),
        "cpc_category = { icon = GFX_decision_test }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("country_tags").join("00_tags.txt"),
        "CPC = \"countries/CPC.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("history")
            .join("countries")
            .join("CPC - Sample.txt"),
        "capital = 123\n",
    )
    .unwrap();
    let mut loc = vec![0xef, 0xbb, 0xbf];
    loc.extend_from_slice(
        "l_simp_chinese:\n CPC_new_order:0 \"新秩序\"\n loose_key: \"宽松写法\"\n".as_bytes(),
    );
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        loc,
    )
    .unwrap();

    let resolved = resolve_mod_root(&workspace.join("sample.mod")).unwrap();
    let json = scan_mod_style_json(
        &resolved,
        &ModStyleScanOptions {
            max_sprites: 10,
            max_non_ascii_paths: 10,
        },
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"input_kind\": \"launcher\""));
    assert!(json.contains("\"name\": \"Sample Mod\""));
    assert!(json.contains("\"dependencies\": [\"Kaiserredux\"]"));
    assert!(json.contains("\"tree_id\": \"cpc_focus\""));
    assert!(json.contains("\"country_tag\": \"CPC\""));
    assert!(json.contains("\"key\": \"CPC_\", \"value\": 1"));
    assert!(json.contains("\"namespace\": \"cpc\", \"max_id\": 18"));
    assert!(json.contains("\"l_simp_chinese:\""));
    assert!(json.contains("\"bom\": true"));
    assert!(json.contains("\"key\": \"GFX_goal_test\", \"value\": \"gfx/interface/中文图标.png\""));
    assert!(json.contains("\"cpc_category\""));
    assert!(json.contains("\"country_tags\": [\"CPC\"]"));
    assert!(json.contains("中文图标.png"));
}

#[test]
fn scan_mod_style_serializes_case_colliding_symbol_maps_as_entries() {
    let workspace = unique_temp_dir("scan-mod-style-case-collision");
    let root = workspace.join("sample_mod");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("focus.txt"),
        "focus_tree = { id = tst_focus country = { factor = 0 modifier = { tag = TST } } focus = { id = TST_one icon = Legal_referendum x = 0 y = 0 } focus = { id = TST_two icon = legal_referendum x = 1 y = 0 } }\n",
    )
    .unwrap();

    let resolved = resolve_mod_root(&root).unwrap();
    let json = scan_mod_style_json(
        &resolved,
        &ModStyleScanOptions {
            max_sprites: 10,
            max_non_ascii_paths: 10,
        },
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"focus_icons\": ["));
    assert!(json.contains("\"key\": \"Legal_referendum\", \"value\": 1"));
    assert!(json.contains("\"key\": \"legal_referendum\", \"value\": 1"));
    assert!(!json.contains("\"Legal_referendum\": 1"));
}

#[test]
fn mod_knowledge_classifies_submod_and_summarizes_local_facts() {
    let workspace = unique_temp_dir("mod-knowledge-submod");
    let root = workspace.join("sample_mod");
    let dep = workspace.join("dependency_mod");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(root.join("common").join("countries")).unwrap();
    fs::create_dir_all(root.join("common").join("country_leader")).unwrap();
    fs::create_dir_all(root.join("common").join("characters")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("history").join("countries")).unwrap();
    fs::create_dir_all(root.join("history").join("states")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(root.join("map")).unwrap();
    fs::create_dir_all(dep.join("common").join("country_leader")).unwrap();
    fs::create_dir_all(dep.join("history").join("countries")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Sample Submod\"\nsupported_version=\"1.16.*\"\ndependencies={ \"Kaiserredux\" }\n",
    )
    .unwrap();
    fs::write(
        workspace.join("sample.mod"),
        format!(
            "name=\"Sample Submod\"\npath=\"{}\"\n",
            root.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("cpc_focus.txt"),
        "focus_tree = { id = cpc_focus country = { factor = 0 modifier = { tag = CPC } } focus = { id = CPC_new_order icon = GFX_goal_test x = 0 y = 0 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("cpc.txt"),
        "add_namespace = cpc\ncountry_event = { id = cpc.17 title = cpc.17.t desc = cpc.17.d option = { name = cpc.17.a } }\n",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("sample.gfx"),
        "spriteType = { name = \"GFX_goal_test\" texturefile = \"gfx/interface/test.png\" }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("country_tags").join("00_tags.txt"),
        "CPC = \"countries/CPC.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("countries").join("CPC.txt"),
        "graphical_culture = asian_gfx\ngraphical_culture_2d = asian_2d\ncolor = { 120 20 20 }\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("country_leader")
            .join("cpc_traits.txt"),
        "leader_traits = { CPC_old_guard_trait = { random = no stability_factor = 0.05 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("characters").join("CPC.txt"),
        "characters = { CPC_test_leader = { name = CPC_test_leader country_leader = { ideology = marxism traits = { CPC_old_guard_trait } id = -1 } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("history")
            .join("countries")
            .join("CPC - Sample.txt"),
        "capital = 123\nrecruit_character = CPC_test_leader\ncreate_country_leader = { name = \"Legacy Leader\" picture = \"legacy.dds\" ideology = marxism traits = { CPC_old_guard_trait } }\n",
    )
    .unwrap();
    fs::write(
        root.join("history").join("states").join("64-Test.txt"),
        "state = { id = 64 name = \"STATE_64\" manpower = 1000 state_category = town resources = { steel = 8 aluminium = 2 } history = { owner = CPC controller = CPC add_core_of = CPC victory_points = { 123 5 } buildings = { infrastructure = 3 arms_factory = 1 123 = { naval_base = 1 } } } provinces = { 123 456 } }\n",
    )
    .unwrap();
    fs::write(
        root.join("map").join("definition.csv"),
        "123;1;2;3;land;false;plains;1\n456;4;5;6;sea;false;ocean;0\n789;7;8;9;lake;false;lakes;0\n",
    )
    .unwrap();
    fs::write(
        dep.join("common")
            .join("country_leader")
            .join("dep_traits.txt"),
        "leader_traits = { dep_legacy_trait = { random = no political_power_factor = 0.1 } }\n",
    )
    .unwrap();
    fs::write(
        dep.join("history")
            .join("countries")
            .join("DEP - Dependency.txt"),
        "create_country_leader = { name = \"Dependency Leader\" ideology = conservatism traits = { dep_legacy_trait } }\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("sample_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC_new_order:0 \"新秩序\"\n cpc.17.t:0 \"测试事件\"\n cpc.17.d:0 \"事件描述。\"\n cpc.17.a:0 \"继续\"\n",
    )
    .unwrap();

    let resolved = resolve_mod_root(&workspace.join("sample.mod")).unwrap();
    let json = mod_knowledge_json(&resolved, 10, 10, std::slice::from_ref(&dep)).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.mod_knowledge.v1\""));
    assert!(json.contains("\"kind\": \"submod\""));
    assert!(json.contains("\"dependency_names\": [\"Kaiserredux\"]"));
    assert!(json.contains("\"dependency_mod_roots\""));
    assert!(json.contains("\"tree_id\": \"cpc_focus\""));
    assert!(json.contains("\"country_tags\": [\"CPC\"]"));
    assert!(json.contains("\"namespace\": \"cpc\", \"max_id\": 17"));
    assert!(json.contains("\"GFX_goal_test\""));
    assert!(json.contains("\"title\": \"新秩序\""));
    assert!(json.contains("Determine mod_kind before editing"));
    assert!(json.contains("unknown instead of inventing it"));
    assert!(json.contains("\"country_tag_mappings\""));
    assert!(json.contains("\"country_file\": \"countries/CPC.txt\""));
    assert!(json.contains("\"country_definition_files\": [\"common/countries/CPC.txt\"]"));
    assert!(json.contains("\"country_leader_traits\": [\"CPC_old_guard_trait\"]"));
    assert!(json.contains("\"id\": \"CPC_test_leader\""));
    assert!(json.contains("\"has_country_leader\": true"));
    assert!(json.contains("\"recruited_characters\": [\"CPC_test_leader\"]"));
    assert!(json.contains("\"name\": \"Legacy Leader\""));
    assert!(json.contains("legacy_history_create_country_leader"));
    assert!(json.contains("follow the indexed dependency mod's observed syntax"));
    assert!(json.contains("\"history_state_files\": [\"history/states/64-Test.txt\"]"));
    assert!(json.contains("\"history_states\""));
    assert!(json.contains("\"id\": 64"));
    assert!(json.contains("\"name\": \"STATE_64\""));
    assert!(json.contains("\"owner\": \"CPC\""));
    assert!(json.contains("\"controller\": \"CPC\""));
    assert!(json.contains("\"cores\": [\"CPC\"]"));
    assert!(json.contains("\"province_count\": 2"));
    assert!(json.contains("\"province_sample\": [123, 456]"));
    assert!(json.contains("\"victory_point_provinces\": [123]"));
    assert!(json.contains("\"buildings\": [\"arms_factory\", \"infrastructure\", \"naval_base\"]"));
    assert!(json.contains("\"resources\": [\"aluminium\", \"steel\"]"));
    assert!(json.contains("\"province_definitions\""));
    assert!(json.contains("\"sample_ids\": [123, 456, 789]"));
    assert!(json.contains("\"land_count\": 1"));
    assert!(json.contains("\"sea_count\": 1"));
    assert!(json.contains("\"lake_count\": 1"));
    assert!(json.contains("capital uses province ID"));
    assert!(json.contains("index the dependency/game root before using state or province IDs"));
}

#[test]
fn mod_knowledge_classifies_standalone_when_no_dependencies_exist() {
    let workspace = unique_temp_dir("mod-knowledge-standalone");
    let root = workspace.join("standalone_mod");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Standalone Mod\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("standalone.mod"),
        format!(
            "name=\"Standalone Mod\"\npath=\"{}\"\n",
            root.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();

    let resolved = resolve_mod_root(&workspace.join("standalone.mod")).unwrap();
    let json = mod_knowledge_json(&resolved, 10, 10, &[]).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"kind\": \"standalone_mod\""));
    assert!(json.contains("\"confidence\": \"medium\""));
    assert!(json.contains("\"dependency_names\": []"));
    assert!(json.contains("descriptor.mod exists and no dependencies were declared"));
}

#[test]
fn import_mod_ir_extracts_core_content() {
    let workspace = unique_temp_dir("import-mod-ir");
    let root = workspace.join("sample_mod");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("common").join("decisions").join("categories")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        workspace.join("sample.mod"),
        format!(
            "path=\"{}\"\n",
            root.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("test_focus.txt"),
        "focus_tree = { id = test_tree country = { factor = 0 modifier = { tag = TST } } focus = { id = TST_parent icon = GFX_goal_generic_construct_civ_factory x = 0 y = 0 } focus = { id = TST_child icon = GFX_goal_generic_political_pressure x = 1 y = 1 cost = 10 prerequisite = { focus = TST_parent } mutually_exclusive = { focus = TST_rival } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("test_events.txt"),
        "add_namespace = tst\ncountry_event = { id = tst.1 title = tst.1.t desc = tst.1.d picture = GFX_report_event_generic option = { name = tst.1.a } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("ideas").join("test_ideas.txt"),
        "ideas = { country = { TST_sample_idea = { picture = GFX_idea_test modifier = { stability_factor = 0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("decisions")
            .join("categories")
            .join("test_categories.txt"),
        "TST_category = { icon = GFX_decision_generic_political_reform }\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("decisions")
            .join("test_decisions.txt"),
        "TST_category = { TST_decision = { icon = generic_political_discourse cost = 25 complete_effect = { add_political_power = 10 } } }\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("test_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_parent:0 \"父国策\"\n TST_child:0 \"子国策\"\n TST_child_desc:0 \"沿着父国策继续推进。\"\n tst.1.t:0 \"测试事件\"\n tst.1.d:0 \"事件描述。\"\n tst.1.a:0 \"很好\"\n TST_sample_idea:0 \"测试民族精神\"\n TST_sample_idea_desc:0 \"民族精神描述。\"\n TST_category:0 \"测试决议组\"\n TST_decision:0 \"测试决议\"\n TST_decision_desc:0 \"决议描述。\"\n",
    )
    .unwrap();

    let resolved = resolve_mod_root(&workspace.join("sample.mod")).unwrap();
    let json = import_mod_ir_json(&resolved, 50).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.imported_mod_ir.v1\""));
    assert!(json.contains("\"type\": \"focus\""));
    assert!(json.contains("\"tree_id\": \"test_tree\""));
    assert!(json.contains("\"country_tag\": \"TST\""));
    assert!(json.contains("\"id\": \"TST_child\""));
    assert!(json.contains("\"title\": \"子国策\""));
    assert!(json.contains("\"desc\": \"沿着父国策继续推进。\""));
    assert!(json.contains("\"prerequisites\": [\"TST_parent\"]"));
    assert!(json.contains("\"mutually_exclusive\": [\"TST_rival\"]"));
    assert!(json.contains("\"type\": \"event\""));
    assert!(json.contains("\"namespace\": \"tst\""));
    assert!(json.contains("\"title\": \"测试事件\""));
    assert!(json.contains("\"name\": \"很好\""));
    assert!(json.contains("\"type\": \"idea\""));
    assert!(json.contains("\"id\": \"TST_sample_idea\""));
    assert!(json.contains("\"type\": \"decision_category\""));
    assert!(json.contains("\"id\": \"TST_category\""));
    assert!(json.contains("\"type\": \"decision\""));
    assert!(json.contains("\"id\": \"TST_decision\""));
    assert!(json.contains("\"cost\": 25"));
    assert!(json.contains("\"focuses_total\": 2"));
    assert!(json.contains("\"events_total\": 1"));
    assert!(json.contains("\"ideas_total\": 1"));
    assert!(json.contains("\"decision_categories_total\": 1"));
    assert!(json.contains("\"decisions_total\": 1"));
}

#[test]
fn workflow_dry_run_detects_mixed_copy() {
    let text = "国策树：\n斯大林宪法\n第一个五年计划   互斥   继续新经济政策\n\n决议：鼓励奈普曼投资\n目标：SOV\n效果：政治点+25\n\n民族精神：新经济政策复兴\n效果：稳定度+5%\n\n事件：新经济政策的未来\n类型：国家事件\n命名空间：sov_nep\n标题：新经济政策的未来\n描述：党内围绕新经济政策展开了激烈争论。\n选项A：继续试验\n效果A：政治点+50\n";
    let json = run_workflow_json(text, None, "SOV", "sov_nep", None, true, None).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.copy_to_code_workflow.v1\""));
    assert!(json.contains("\"dry_run\": true"));
    assert!(json.contains("\"focus_layout\": true"));
    assert!(json.contains("\"feature_cards\": 2"));
    assert!(json.contains("\"event_cards\": 1"));
    assert!(json.contains("\"tree_id\": \"sov_nep_SOV_focus_tree\""));
    assert!(json.contains("\"type\": \"decision\""));
    assert!(json.contains("\"type\": \"idea\""));
    assert!(json.contains("\"type\": \"event\""));
    assert!(json.contains("--mod-root"));
}

#[test]
fn workflow_dry_run_reports_blocked_plan_safety() {
    let text = "国策树：\n整训舰队\n# completion_reward: 获得民族精神 舰队整训\n\n决议：未知动员\n目标：SOV\n效果：外星能量+50\n\n事件：未知局势\n命名空间：sov_ai\n触发：神秘局势\n选项A：继续\n效果A：政治点+50\n";
    let json = run_workflow_json(text, None, "SOV", "sov_ai", None, true, None).unwrap();

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("focus_layout: focus `整训舰队` completion_reward"));
    assert!(json.contains("feature_cards: raw_effect `外星能量+50` must be mapped"));
    assert!(json.contains("event_cards: raw_trigger `神秘局势` must be mapped"));
    assert!(json.contains("先解决 safety.blockers"));
}

#[test]
fn focus_layout_extraction_ignores_ai_markdown_preface_and_fences() {
    let text = "国策树：\n下面是按你的要求输出的国策树代码：\n```txt\n陈独秀回到中国共产党 | chen_duxiu_returns_to_the_ccp\n重读新青年 | reread_new_youth    党内复议 | party_reconsideration\n# completion_reward: 政治点+50\n```\n说明：以上只是布局，不要把说明写进游戏。\n";
    let json = run_workflow_json(text, None, "PRC", "prc_chen_duxiu", None, true, None).unwrap();

    assert!(json.contains("\"id\": \"PRC_chen_duxiu_returns_to_the_ccp\""));
    assert!(json.contains("\"id\": \"PRC_reread_new_youth\""));
    assert!(json.contains("\"id\": \"PRC_party_reconsideration\""));
    assert!(json.contains("\"completion_reward\": [\"add_political_power = 50\"]"));
    assert!(!json.contains("PRC_ai"));
    assert!(!json.contains("PRC_txt"));
    assert!(!json.contains("PRC_note"));
    assert!(!json.contains("PRC_above"));
}

#[test]
fn render_focus_code_uses_fixed_tree_and_focus_templates() {
    let root = unique_temp_dir("render-focus-code");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("layout.txt");
    fs::write(
        &input,
        "朝鲜民族起义 | people_uprising\n联络游击队 | contact_guerrillas   动员市民 | mobilize_citizens\n",
    )
    .unwrap();
    let args = vec![
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "KOR".to_string(),
        "--prefix".to_string(),
        "kor_spring".to_string(),
    ];

    let map = parse_args(&args);
    let text =
        read_utf8_lossy(&normalize_path(&require_value(&map, "input").unwrap()).unwrap()).unwrap();
    let layout = parse_focus_layout_with_rewards(&text, "KOR", "kor_spring");
    let code = render_focus_tree(&layout, "KOR");
    fs::remove_dir_all(&root).unwrap();

    assert!(code.contains("country = {\n\t\tfactor = 0"));
    assert!(code.contains("modifier = {\n\t\t\tadd = 10\n\t\t\ttag = KOR"));
    assert!(!code.contains("default_focus"));
    assert!(!code.contains("country = KOR"));
    assert!(code.contains("id = KOR_people_uprising"));
    assert!(code.contains("cancel_if_invalid = yes"));
    assert!(code.contains("completion_reward = {"));
}

#[test]
fn requirement_scope_keeps_korean_revolution_prompt_narrow() {
    let text = "依据钢铁雄心4技能去按照韩国之春.xlsx生成一个韩国革命的mod，事件不少于4个，民族精神不少于5个（不准用python），游戏时间是1936，是反抗日本的起义以后的国策";
    let scope = requirement_scope_contract(text, true, "KOR", "kor_spring");
    let json = requirement_scope_contract_json(&scope);

    assert_eq!(scope.minimum_events, Some(4));
    assert_eq!(scope.minimum_ideas, Some(5));
    assert!(scope
        .authorized_systems
        .contains(&"national_focus".to_string()));
    assert!(scope.authorized_systems.contains(&"events".to_string()));
    assert!(scope
        .authorized_systems
        .contains(&"national_spirits".to_string()));
    assert!(scope
        .planned_files
        .contains(&"common/national_focus/kor_spring_focus.txt".to_string()));
    assert!(scope
        .planned_files
        .contains(&"common/ideas/kor_spring_ideas.txt".to_string()));
    assert!(scope
        .planned_files
        .contains(&"events/kor_spring_events.txt".to_string()));
    assert!(scope
        .forbidden_without_explicit_request
        .iter()
        .any(|path| path.contains("common/country_tags")));
    assert!(scope
        .forbidden_without_explicit_request
        .contains(&"history/countries".to_string()));
    assert!(scope
        .forbidden_without_explicit_request
        .contains(&"history/units".to_string()));
    assert!(scope
        .forbidden_without_explicit_request
        .contains(&"common/characters".to_string()));
    assert!(scope
        .forbidden_without_explicit_request
        .contains(&"localisation/english".to_string()));
    assert!(json.contains("\"events\": 4"));
    assert!(json.contains("\"national_spirits\": 5"));
    assert!(scope
        .rules
        .iter()
        .any(|rule| rule.contains("must submit structured focus, decision, event")));
    assert!(scope.rules.iter().any(|rule| {
        rule.contains("General requests such as create a mod")
            && rule.contains("explicit request to handwrite")
    }));
}

#[test]
fn explicit_request_is_combined_with_structured_workbook_input() {
    let layout = parse_focus_layout(
        "朝鲜民族起义\n联络游击队   动员市民   工人起义\n",
        "KOR",
        "kor_spring",
    );
    let mut input = WorkflowInput {
        text: "# Worksheet: Sheet1\n".to_string(),
        focus_layout: Some(layout),
    };
    append_explicit_request(
        &mut input,
        Some("事件不少于4个，民族精神不少于5个，是反抗日本的起义以后的国策"),
    );

    let json = run_workflow_json_with_focus_layout(
        &input.text,
        input.focus_layout.as_ref(),
        None,
        "KOR",
        "kor_spring",
        None,
        true,
        None,
    )
    .unwrap();

    assert!(input.text.contains("# Explicit User Requirement Contract"));
    assert!(json.contains("\"focus_layout\": true"));
    assert!(json.contains("\"events\": 4"));
    assert!(json.contains("\"national_spirits\": 5"));
    assert!(json.contains("history/countries"));
    assert!(json.contains("localisation/english"));
}

#[test]
fn explicit_request_does_not_become_focus_layout_content() {
    let mut input = WorkflowInput {
        text: "陈独秀回到中国共产党 | chen_duxiu_returns_to_the_ccp\n重读新青年 | reread_new_youth    党内复议 | party_reconsideration\n".to_string(),
        focus_layout: None,
    };
    append_explicit_request(&mut input, Some("陈独秀回到中国共产党国策树"));

    let json = run_workflow_json_with_focus_layout(
        &input.text,
        input.focus_layout.as_ref(),
        None,
        "PRC",
        "prc_chen_duxiu",
        None,
        true,
        None,
    )
    .unwrap();

    assert!(json.contains("\"id\": \"PRC_chen_duxiu_returns_to_the_ccp\""));
    assert!(!json.contains("PRC_country_party_country"));
}

#[test]
fn prepare_edit_context_packages_model_preflight_context() {
    let root = unique_temp_dir("edit-context");
    let library = unique_temp_dir("edit-context-library");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("sov_focus.txt"),
        "focus_tree = {\n\tid = sov_focus\n\tcountry = { factor = 0 modifier = { add = 10 tag = SOV } }\n\tfocus = {\n\t\tid = SOV_existing\n\t\ticon = GFX_goal_unknown\n\t\tx = 0\n\t\ty = 0\n\t\tcost = 10\n\t\tai_will_do = { factor = 100 }\n\t\tavailable = { }\n\t\tbypass = { }\n\t\tcancel_if_invalid = yes\n\t\tcontinue_if_invalid = no\n\t\tavailable_if_capitulated = no\n\t\tcompletion_reward = { }\n\t}\n}\n",
    )
    .unwrap();
    let mut loc = vec![0xef, 0xbb, 0xbf];
    loc.extend_from_slice(
        "l_simp_chinese:\n SOV_existing:0 \"既有国策\"\n SOV_existing_desc:0 \"既有描述。\"\n"
            .as_bytes(),
    );
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("SOV_l_simp_chinese.yml"),
        loc,
    )
    .unwrap();
    let input = root.join("copy.txt");
    fs::write(
        &input,
        "国策树：\n工业复兴\n\n州效果：整顿首都工业\n州ID：64\n效果：1个军工厂\n图标：工业图标\n科技：新式步兵\n",
    )
    .unwrap();
    build_clausewitz_library(std::slice::from_ref(&root), &library).unwrap();

    let context = prepare_edit_context_markdown(
        &input,
        &root,
        "SOV",
        "sov_ctx",
        None,
        None,
        None,
        &[],
        None,
        None,
        20,
        20,
        10,
        Some(std::slice::from_ref(&library)),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&library).unwrap();

    assert!(context.contains("# HOI4 Edit Context Pack"));
    assert!(context.contains("## Write Gate"));
    assert!(context.contains("- status: `VERIFY_FIRST`"));
    assert!(context.contains("## AI Context Contract"));
    assert!(context.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(context.contains("\"write_gate_status\": \"VERIFY_FIRST\""));
    assert!(context.contains("\"final_code_allowed_by_context\": false"));
    assert!(
        context.contains("\"required_next_action\": \"verify_missing_evidence_before_writing\"")
    );
    assert!(context.contains("### Verified Evidence"));
    assert!(context.contains("request parsed as focus_layout=true, feature_cards=2, event_cards=0"));
    assert!(context.contains("### Allowed Edit Surface"));
    assert!(context.contains("common/national_focus and localisation/simp_chinese"));
    assert!(context.contains("common/technologies and localisation"));
    assert!(context.contains("common/scripted_effects state-scope helpers only"));
    assert!(context.contains("### Missing Evidence To Resolve"));
    assert!(context.contains("### Verification Steps"));
    assert!(context.contains("plan-history-edit"));
    assert!(context.contains("### Stop Conditions"));
    assert!(context.contains("## Knowledge Summary"));
    assert!(context.contains("## Retrieved Clausewitz Code Library"));
    assert!(context.contains("clausewitz_code_layers"));
    assert!(context.contains("vanilla_base"));
    assert!(context.contains("focus `SOV_existing`"));
    assert!(context.contains("## Dry Run Plan"));
    assert!(context.contains("## Unknown Facts"));
    assert!(context.contains("## Blocked Until Verified"));
    assert!(context.contains("history/state/province/capital facts require"));
    assert!(context.contains("Do not edit `history/states`"));
    assert!(context.contains("game/dependency icon index was not built"));
    assert!(context.contains("technology, category, equipment"));
    assert!(context.contains("common/national_focus/sov_focus.txt"));
    assert!(context.contains("\"focus_layout\": true"));
}

#[test]
fn prepare_edit_context_embeds_strict_authoring_contract_and_safety_blockers() {
    let root = unique_temp_dir("edit-context-strict-ai-contract");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let input = root.join("copy.txt");
    fs::write(&input, "决议：政治动员\n目标：SOV\n效果：政治点+50\n").unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.effects.insert("add_stability".to_string());
    index
        .effects
        .insert("add_scaled_political_power".to_string());

    let context = prepare_edit_context_markdown(
        &input,
        &root,
        "SOV",
        "sov_ctx",
        None,
        None,
        None,
        &[],
        None,
        Some(&index),
        20,
        20,
        10,
        None,
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("- dry_run_validation: `strict-code-index`"));
    assert!(context.contains("## AI Authoring Contract"));
    assert!(context.contains("compile-intent --kind auto"));
    assert!(context.contains("- status: `BLOCKED`"));
    assert!(context.contains("## AI Context Contract"));
    assert!(context.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(context.contains("\"write_gate_status\": \"BLOCKED\""));
    assert!(context.contains("\"strict_code_index\": true"));
    assert!(context.contains("\"final_code_allowed_by_context\": false"));
    assert!(context.contains("\"required_next_action\": \"ask_or_repair_before_writing\""));
    assert!(context.contains("\"allowed_edit_surface\""));
    assert!(context.contains("\"blocked_until_verified\""));
    assert!(context.contains("## AI Repair Insurance"));
    assert!(context.contains("\"schema\": \"hoi4skill.edit_context_repair_insurance.v1\""));
    assert!(context.contains("\"status\": \"repair_items_ready\""));
    assert!(context.contains("\"source\": \"dry_run_safety_blocker\""));
    assert!(context.contains("dry-run safety status is blocked"));
    assert!(context.contains("dry-run safety blocks final code"));
    assert!(context.contains("Do not write final Clausewitz"));
    assert!(context.contains("\"final_code_allowed\": false"));
    assert!(context.contains("unindexed effect `add_political_power`"));
    assert!(context.contains("related indexed code: effects/effect `add_scaled_political_power`"));
    assert!(context.contains("\"related_indexed_code\""));
    assert!(context.contains("\"symbol\": \"add_political_power\""));
    assert!(context.contains("If related_indexed_code is empty or ambiguous"));
    assert!(context.contains("validate-repair-context"));
}

#[test]
fn prepare_edit_context_does_not_block_narrow_write_on_existing_mod_errors() {
    let root = unique_temp_dir("edit-context-existing-errors");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Existing Error Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common").join("national_focus").join("bad.txt"),
        "focus_tree = { id = bad_tree focus = { id = BAD_old_broken_focus } }\n",
    )
    .unwrap();
    let input = root.join("copy.txt");
    fs::write(&input, "决议：政治动员\n目标：SOV\n效果：政治点+50\n").unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.effects.insert("add_political_power".to_string());
    index
        .decision_icons
        .insert("generic_political_discourse".to_string());
    index
        .decision_category_pictures
        .insert("GFX_decision_category_generic_political_reform".to_string());

    let context = prepare_edit_context_markdown(
        &input,
        &root,
        "SOV",
        "sov_ctx",
        None,
        None,
        None,
        &[],
        None,
        Some(&index),
        20,
        20,
        10,
        None,
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("\"write_gate_status\": \"READY_FOR_NARROW_WRITE\""));
    assert!(context.contains("\"final_code_allowed_by_context\": true"));
    assert!(context.contains("target mod has pre-existing validation issues"));
    assert!(context.contains("changed-only strict validation"));
    assert!(!context.contains("\"source\": \"dry_run_validation_error\""));
    assert!(context.contains("\"suppressed_existing_target_errors\": true"));
    assert!(context.contains("pre-existing target-mod validation errors omitted"));
}

#[test]
fn prepare_edit_context_writes_ai_context_contract_sidecar() {
    let root = unique_temp_dir("edit-context-sidecar");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Context Sidecar Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let input = root.join("copy.txt");
    let output = root.join("edit_context.md");
    fs::write(&input, "决议：政治动员\n目标：SOV\n效果：政治点+50\n").unwrap();

    cmd_prepare_edit_context(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_ctx".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context = read_utf8_lossy(&output).unwrap();
    let sidecar = read_utf8_lossy(&root.join(".hoi4skill/ai_context_contract.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(sidecar.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(sidecar.contains("\"mod_root\""));
    assert!(sidecar.contains("\"tag\": \"SOV\""));
    assert!(sidecar.contains("\"prefix\": \"sov_ctx\""));
    assert!(sidecar.contains("\"final_code_allowed_by_context\": false"));
    assert!(sidecar.contains("\"blocked_until_verified\""));
    assert!(!sidecar.contains("## AI Context Contract"));
}

#[test]
fn prepare_edit_context_accepts_inline_text_request() {
    let root = unique_temp_dir("edit-context-inline-text");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Inline Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let output = root.join("edit_context.md");

    cmd_prepare_edit_context(&[
        "--text".to_string(),
        "决议：政治动员\n目标：SOV\n效果：政治点+50\n".to_string(),
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_ctx".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context = read_utf8_lossy(&output).unwrap();
    let sidecar = read_utf8_lossy(&root.join(".hoi4skill/ai_context_contract.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("- input: `<inline --text>`"));
    assert!(context.contains("决议：政治动员"));
    assert!(context.contains("common/decisions"));
    assert!(context.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(sidecar.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(sidecar.contains("\"tag\": \"SOV\""));
    assert!(sidecar.contains("\"prefix\": \"sov_ctx\""));
}

#[test]
fn prepare_edit_context_normalizes_tabular_inline_text_before_workflow_parse() {
    let root = unique_temp_dir("edit-context-inline-table-text");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Inline Table Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let output = root.join("edit_context.md");
    let text = "包名;类型;名称;说明;事件ID;选项一;效果一;动态修正;本地化ID;本地化文本\n\
country_chi;事件;开局党政会议;各派抵达首都讨论路线;opening_congress;继续会议;政治点+25;;\n\
country_chi;动态修正;中国制造;建造速度+10%;;;;中国制造;;\n\
country_chi;本地化;;;;;;;chi_table_tt;【红色：中华民国】召开会议\n";

    cmd_prepare_edit_context(&[
        "--text".to_string(),
        text.to_string(),
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_ctx".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(context.contains("事件：开局党政会议"));
    assert!(context.contains("事件键：opening_congress"));
    assert!(context.contains("选项A：继续会议"));
    assert!(context.contains("效果A：政治点+25"));
    assert!(context.contains("本地化：chi_table_tt = 【红色：中华民国】召开会议"));
    assert!(!context.contains("\"动态修正\": \"中国制造"));
    assert!(!context.contains("\"本地化\": \"chi_table_tt"));
    assert!(
        context.contains("request parsed as focus_layout=false, feature_cards=0, event_cards=1")
    );
    assert!(context.contains(
        "request auxiliary inputs parsed as dynamic_modifier_intents=1, localisation_entries=1, localisation_token_issues=0"
    ));
    assert!(context.contains("\"dynamic_modifier_intents\": 1"));
    assert!(context.contains("\"localisation_entries\": 1"));
    assert!(context.contains("\"localisation_token_issues\": 0"));
    assert!(context.contains("\"中国制造 建造速度+10%\""));
    assert!(context.contains("plan-dynamic-modifier-change"));
    assert!(!context.contains("plan-history-edit"));
}

#[test]
fn edit_context_history_unknown_facts_do_not_block_event_prose_capital_word() {
    let index = GameIndex::default();
    let prose = "事件：开局党政会议\n描述：各派代表抵达首都讨论路线。\n选项A：继续\n";
    let facts = edit_context_unknown_facts(prose, "{}", &[], Some(&index));
    assert!(!facts
        .iter()
        .any(|fact| fact.contains("history/state/province/capital")));

    let history_request = "州效果：整顿首都工业\n州ID：64\n建筑：1个军工厂\n";
    let facts = edit_context_unknown_facts(history_request, "{}", &[], Some(&index));
    assert!(facts
        .iter()
        .any(|fact| fact.contains("history/state/province/capital")));
}

#[test]
fn workflow_dynamic_modifier_intents_collect_protocol_continuations() {
    let text = "动态修正：中国制造 建造速度+10%\n\
custom_effect_tooltip = CHI_made_in_china_tt\n\
set_temp_variable = { temp_CHI_made_in_china = 0.10 }\n\
change_CHI_made_in_china4 = yes\n\
事件：开局党政会议\n";

    let intents = workflow_dynamic_modifier_intents(text);

    assert_eq!(intents.len(), 1);
    assert!(intents[0].contains("中国制造 建造速度+10%"));
    assert!(intents[0].contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(intents[0].contains("set_temp_variable = { temp_CHI_made_in_china = 0.10 }"));
    assert!(intents[0].contains("change_CHI_made_in_china4 = yes"));
    assert!(!intents[0].contains("事件：开局党政会议"));
}

#[test]
fn workflow_localisation_token_preflight_accepts_author_colour_wrapper() {
    let json = run_workflow_json(
        "本地化：chi_color_tt = 【红色：建国大会】宣布召开\n",
        None,
        "CHI",
        "chi_ctx",
        None,
        true,
        None,
    )
    .unwrap();

    assert!(json.contains("\"localisation_entries\": 1"));
    assert!(json.contains("\"localisation_token_issues\": 0"));
    assert!(json.contains("\"final_code_allowed\": true"));
    assert!(json.contains("\"localisation_token_issues\": []"));
}

#[test]
fn workflow_localisation_token_preflight_blocks_bad_colour_syntax() {
    let json = run_workflow_json(
        "本地化：chi_bad_tt = §R没有闭合的颜色\n",
        None,
        "CHI",
        "chi_ctx",
        None,
        true,
        None,
    )
    .unwrap();

    assert!(json.contains("\"localisation_token_issues\": 1"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("localisation token preflight: chi_bad_tt: unclosed_color"));
    assert!(json.contains("colour code is missing"));
}

#[test]
fn workflow_localisation_token_preflight_blocks_unresolved_author_placeholder() {
    let json = run_workflow_json(
        "本地化：chi_icon_tt = 【国民党图标】训政开始\n",
        None,
        "CHI",
        "chi_ctx",
        None,
        true,
        None,
    )
    .unwrap();

    assert!(json.contains("\"localisation_token_issues\": 1"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("unresolved_author_placeholder"));
    assert!(json.contains("【国民党图标】"));
}

#[test]
fn prepare_edit_context_repair_insurance_keeps_dependency_commands() {
    let workspace = unique_temp_dir("edit-context-repair-insurance-deps");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = workspace.join("game");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&dep).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("descriptor.mod"),
        "name=\"Kaiserredux汉化\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let input = workspace.join("copy.txt");
    fs::write(&input, "决议：政治动员\n目标：SOV\n效果：政治点+50\n").unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.effects.insert("add_stability".to_string());

    let context = prepare_edit_context_markdown(
        &input,
        &root,
        "SOV",
        "sov_ctx",
        None,
        None,
        None,
        std::slice::from_ref(&dep),
        Some(&game),
        Some(&index),
        20,
        20,
        10,
        None,
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    let dep_display = dep.display().to_string().replace('\\', "\\\\");
    assert!(context.contains("hoi4skill.edit_context_repair_insurance.v1"));
    assert!(context.contains("--mod-path"));
    assert!(context.contains(&dep_display));
    assert!(!context.contains("validate-repair-context <mod-root>"));
}

#[test]
fn prepare_edit_context_auto_indexes_descriptor_dependencies_for_strict_validation() {
    let workspace = unique_temp_dir("edit-context-auto-dependency-index");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = workspace.join("game");
    fs::create_dir_all(root.join("common/decisions/categories")).unwrap();
    fs::create_dir_all(root.join("common/decisions")).unwrap();
    fs::create_dir_all(dep.join("common/scripted_effects")).unwrap();
    fs::create_dir_all(dep.join("common/scripted_triggers")).unwrap();
    fs::create_dir_all(dep.join("interface")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2142407679.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        dep.join("descriptor.mod"),
        "name=\"Kaiserredux汉化\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("common/scripted_effects/dep_effects.txt"),
        "dep_effect = { add_stability = 0.01 }\n",
    )
    .unwrap();
    fs::write(
        dep.join("common/scripted_triggers/dep_triggers.txt"),
        "dep_trigger = { always = yes }\n",
    )
    .unwrap();
    fs::write(
        dep.join("interface/dep_sprites.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/dep.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/categories/test_categories.txt"),
        "TST_category = { icon = GFX_decision_generic_political_reform }\n",
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/test_decisions.txt"),
        "TST_category = { TST_decision = { visible = { dep_trigger = yes } complete_effect = { dep_effect = yes } } }\n",
    )
    .unwrap();
    let output = workspace.join("context.md");
    let code_library = workspace.join("test_clausewitz_library");

    cmd_prepare_edit_context(&[
        "--text".to_string(),
        "事件：依赖检查会议\n命名空间：tst\n选项A：继续\n".to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "TST".to_string(),
        "--prefix".to_string(),
        "tst_ctx".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
        "--code-library".to_string(),
        code_library.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let context = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(context.contains("- dependency_mod_roots:"));
    assert!(context.contains("kx_cn"));
    assert!(!context.contains("unknown effect `dep_effect`"));
    assert!(!context.contains("unknown trigger `dep_trigger`"));
    assert!(context.contains("target is a submod and 1 dependency root(s) were supplied"));
}

#[test]
fn validate_auto_indexes_descriptor_dependencies_for_strict_code_index() {
    let workspace = unique_temp_dir("validate-auto-dependency-index");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = workspace.join("game");
    fs::create_dir_all(root.join("common/decisions/categories")).unwrap();
    fs::create_dir_all(root.join("common/decisions")).unwrap();
    fs::create_dir_all(dep.join("common/scripted_effects")).unwrap();
    fs::create_dir_all(dep.join("common/scripted_triggers")).unwrap();
    fs::create_dir_all(dep.join("interface")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2142407679.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        dep.join("descriptor.mod"),
        "name=\"Kaiserredux汉化\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("common/scripted_effects/dep_effects.txt"),
        "dep_effect = { add_stability = 0.01 }\n",
    )
    .unwrap();
    fs::write(
        dep.join("common/scripted_triggers/dep_triggers.txt"),
        "dep_trigger = { always = yes }\n",
    )
    .unwrap();
    fs::write(
        dep.join("interface/dep_sprites.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/dep.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/categories/test_categories.txt"),
        "TST_category = { icon = GFX_decision_generic_political_reform }\n",
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/test_decisions.txt"),
        "TST_category = { TST_decision = { visible = { dep_trigger = yes } complete_effect = { dep_effect = yes } } }\n",
    )
    .unwrap();
    let output = workspace.join("validation.json");

    cmd_validate(&[
        root.display().to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("\"dependency_mods\":"));
    assert!(json.contains("kx_cn"));
    assert!(!json.contains("unknown effect `dep_effect`"));
    assert!(!json.contains("unknown trigger `dep_trigger`"));
}

#[test]
fn validate_accepts_localisation_refs_from_indexed_dependencies() {
    let workspace = unique_temp_dir("validate-dependency-localisation-refs");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = workspace.join("game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(dep.join("localisation/simp_chinese")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2142407679.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        dep.join("descriptor.mod"),
        "name=\"Kaiserredux汉化\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("localisation/simp_chinese/dep_l_simp_chinese.yml"),
        "l_simp_chinese:\n annex.18.t:0 \"失地重归！\"\n annex.157.d:0 \"法国问题。\"\n annex.157.a:0 \"建立法国傀儡政府\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events/annexations.txt"),
        "add_namespace = annex\ncountry_event = { id = annex.157 title = annex.18.t desc = annex.157.d is_triggered_only = yes option = { name = annex.157.a } }\n",
    )
    .unwrap();
    let output = workspace.join("validation.json");

    cmd_validate(&[
        root.display().to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(json.contains("kx_cn"));
    assert!(!json.contains("annex.157.a is referenced but not defined"));
    assert!(!json.contains("annex.18.t is referenced but not defined"));
}

#[test]
fn validate_errors_for_localisation_refs_missing_from_indexed_dependencies() {
    let workspace = unique_temp_dir("validate-missing-dependency-localisation-refs");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = workspace.join("game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(dep.join("localisation/simp_chinese")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2142407679.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(
        dep.join("descriptor.mod"),
        "name=\"Kaiserredux汉化\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dep.join("localisation/simp_chinese/dep_l_simp_chinese.yml"),
        "l_simp_chinese:\n annex.18.t:0 \"失地重归！\"\n annex.157.d:0 \"法国问题。\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events/annexations.txt"),
        "add_namespace = annex\ncountry_event = { id = annex.157 title = annex.18.t desc = annex.157.d is_triggered_only = yes option = { name = annex.157.a } }\n",
    )
    .unwrap();
    let output = workspace.join("validation.json");

    let result = cmd_validate(&[
        root.display().to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--launcher-dir".to_string(),
        workspace.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ]);

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert_eq!(result.unwrap_err().to_string(), "validation failed");
    assert!(json.contains(
        "localisation key annex.157.a is referenced but not defined in this mod or indexed roots"
    ));
}

#[test]
fn edit_context_repair_insurance_extracts_workflow_errors_and_warnings() {
    let workflow_json = r#"{
      "safety": {"blockers": ["raw effect `政治点+50` must be compiled"]},
      "validation": {"errors": ["events/tst.txt: unknown effect `add_politicalpower`; related indexed code: effects/effect `add_political_power`"], "warnings": ["events/tst.txt: warning sample"]}
    }"#;
    let messages = edit_context_repair_insurance_messages(workflow_json, 10);
    let sources = messages
        .iter()
        .map(|message| message.source.as_str())
        .collect::<Vec<_>>();

    assert_eq!(messages.len(), 3);
    assert!(sources.contains(&"dry_run_safety_blocker"));
    assert!(sources.contains(&"dry_run_validation_error"));
    assert!(sources.contains(&"dry_run_validation_warning"));
    assert!(messages
        .iter()
        .any(|message| message.message.contains("add_politicalpower")));
}

#[test]
fn ai_repair_prompt_composes_context_repair_and_failed_patch() {
    let root = unique_temp_dir("ai-repair-prompt");
    fs::create_dir_all(&root).unwrap();
    let edit_context = root.join("edit_context.md");
    let repair_context = root.join("ai_repair_context.json");
    let failed_patch = root.join("failed.patch");
    let output = root.join("repair_prompt.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    fs::write(
        &repair_context,
        "{\"schema\":\"hoi4skill.validation_repair_context.v1\",\"repair_items\":[{\"symbol\":\"add_politicalpower\"}]}",
    )
    .unwrap();
    fs::write(
        &failed_patch,
        "events/tst.txt\n- add_politicalpower = 50\n+ add_political_power = 50\n",
    )
    .unwrap();

    cmd_ai_repair_prompt(&[
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--repair-context".to_string(),
        repair_context.to_string_lossy().to_string(),
        "--failed-patch".to_string(),
        failed_patch.to_string_lossy().to_string(),
        "--request".to_string(),
        "修复政治动员决议".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let prompt = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(prompt.contains("# HOI4 AI Repair Prompt"));
    assert!(prompt.contains("schema: `hoi4skill.ai_repair_prompt.v1`"));
    assert!(prompt.contains("修复政治动员决议"));
    assert!(prompt.contains("## Mandatory Repair Loop"));
    assert!(prompt.contains("do not handwrite fallback Clausewitz"));
    assert!(prompt.contains("must stay within that list"));
    assert!(prompt.contains("## Failed Patch Or Output"));
    assert!(prompt.contains("add_politicalpower"));
    assert!(prompt.contains("## Validation Repair Context"));
    assert!(prompt.contains("hoi4skill.validation_repair_context.v1"));
    assert!(prompt.contains("## Edit Context Pack"));
    assert!(prompt.contains("hoi4skill.edit_context_repair_insurance.v1"));
    assert!(prompt.contains("validation_commands"));
}

#[test]
fn repair_failed_output_packages_validation_report_for_ai_retry() {
    let root = unique_temp_dir("repair-failed-output-validation");
    let mod_root = root.join("sub mod");
    let game_root = root.join("Hearts of Iron IV");
    let dep_root = root.join("kx_cn");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&dep_root).unwrap();
    let input = root.join("validation.json");
    let output = root.join("failed_output.md");
    fs::write(
        &input,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.validation_report.v1",
            "mod_root": mod_root.to_string_lossy(),
            "game_root": game_root.to_string_lossy(),
            "dependency_mods": [dep_root.to_string_lossy()],
            "changed_files": ["events/bad.txt"],
            "errors": [
                "M:\\mod\\events\\bad.txt: unknown effect `add_politicalpower`; related indexed code: effects/effect `add_political_power`"
            ],
            "warnings": [
                "M:\\mod\\localisation\\bad.yml: missing localisation key `tst.1.d`"
            ]
        })),
    )
    .unwrap();

    cmd_repair_failed_output(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pack = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(pack.contains("schema: `hoi4skill.failed_output_pack.v1`"));
    assert!(pack.contains("- source_kind: `validation_report`"));
    assert!(pack.contains("### 1. validation_error"));
    assert!(pack.contains("add_politicalpower"));
    assert!(pack.contains("validate-repair-context"));
    assert!(pack.contains("--strict-code-index"));
    assert!(pack.contains("--mod-path"));
    assert!(pack.contains("sub mod"));
    assert!(pack.contains("Hearts of Iron IV"));
    assert!(pack.contains("kx_cn"));
    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("events/bad.txt"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
    assert!(pack.contains("--changed-only --changed \"events/bad.txt\""));
    assert!(pack.contains("### 2. validation_warning"));
    assert!(pack.contains("missing localisation key"));
    assert!(pack.contains("ai-repair-prompt --edit-context"));
}

#[test]
fn repair_failed_output_recovers_validation_report_roots_before_auto_mod_paths() {
    let root = unique_temp_dir("repair-failed-output-embedded-roots-auto");
    let mod_root = root.join("sub mod");
    let game_root = root.join("Hearts of Iron IV");
    let dep_root = root.join("kx_cn");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&dep_root).unwrap();
    let input = root.join("validation.json");
    let output = root.join("failed_output.md");
    fs::write(
        &input,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.validation_report.v1",
            "mod_root": mod_root.to_string_lossy(),
            "game_root": game_root.to_string_lossy(),
            "dependency_mods": [dep_root.to_string_lossy()],
            "errors": [
                "M:\\mod\\events\\bad.txt: unknown effect `add_politicalpower`"
            ],
            "warnings": []
        })),
    )
    .unwrap();

    cmd_repair_failed_output(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--auto-mod-paths".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pack = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(pack.contains("validate-repair-context"));
    assert!(pack.contains("--mod-path"));
    assert!(pack.contains("sub mod"));
    assert!(pack.contains("Hearts of Iron IV"));
    assert!(pack.contains("kx_cn"));
}

#[test]
fn repair_failed_output_packages_raw_error_log() {
    let text = "[12:00:00][effectimplementation.cpp:123]: events/bad.txt:42: Unknown effect-type: add_politicalpower\n";
    let pack = render_repair_failed_output_pack(
        Path::new("error.log"),
        text,
        "error-log",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- source_kind: `error_log`"));
    assert!(pack.contains("### 1. error_log_error"));
    assert!(pack.contains("script_command"));
    assert!(pack.contains("add_politicalpower"));
    assert!(pack.contains("Verify whether the command belongs in an effect or trigger context"));
}

#[test]
fn repair_failed_output_preserves_cli_changed_files() {
    let root = unique_temp_dir("repair-failed-output-cli-changed-files");
    let input = root.join("error.log");
    let output = root.join("failed_output.md");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "[12:00:00][effectimplementation.cpp:123]: events/bad.txt:42: Unknown effect-type: add_politicalpower\n",
    )
    .unwrap();

    cmd_repair_failed_output(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--changed".to_string(),
        "events/bad.txt".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pack = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("events/bad.txt"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
}

#[test]
fn repair_failed_output_recovers_error_log_report_mod_root() {
    let root = unique_temp_dir("repair-failed-output-error-report-root");
    let mod_root = root.join("sub mod");
    fs::create_dir_all(&mod_root).unwrap();
    let input = root.join("error_log_report.json");
    let output = root.join("failed_output.md");
    fs::write(
        &input,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.error_log_report.v1",
            "mod_root": mod_root.to_string_lossy(),
            "changed_files": ["events/bad.txt"],
            "diagnostics": [
                {
                    "severity": "error",
                    "category": "script_command",
                    "resolved_file": "events/bad.txt",
                    "line": 42,
                    "suggestion": "Check effect spelling.",
                    "raw": "Unknown effect-type: add_bad"
                }
            ]
        })),
    )
    .unwrap();

    cmd_repair_failed_output(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pack = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(pack.contains("- source_kind: `error_log_report`"));
    assert!(pack.contains("- mod_root: `"));
    assert!(pack.contains("sub mod"));
    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("events/bad.txt"));
    assert!(pack.contains("- line: `42`"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
    assert!(pack.contains("add_bad"));
}

#[test]
fn repair_failed_output_uses_error_log_report_file_fallback() {
    let report = "{\n  \"schema\": \"hoi4skill.error_log_report.v1\",\n  \"diagnostics\": [{\"severity\": \"error\", \"category\": \"syntax\", \"file\": \"common/national_focus/bad_focus.txt\", \"resolved_file\": null, \"line\": 12, \"suggestion\": \"Check braces.\", \"raw\": \"Malformed token\"}]\n}\n";
    let pack = render_repair_failed_output_pack(
        Path::new("error_log_report.json"),
        report,
        "auto",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- file: `common/national_focus/bad_focus.txt`"));
    assert!(pack.contains("- line: `12`"));
    assert!(pack.contains("Malformed token"));
}

#[test]
fn repair_failed_output_packages_logic_audit_report() {
    let report = "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"mod_root\": \"M:\\\\mod\",\n  \"changed_files\": [\"events/tst_events.txt\"],\n  \"issue_count\": 1,\n  \"empty_event_options\": [{\"kind\": \"empty_event_option\", \"id\": \"tst.1\", \"target\": \"option_1\", \"files\": [\"events/tst_events.txt\"], \"detail\": \"country_event tst.1 option 1 has no gameplay effect\"}]\n}\n";
    let pack = render_repair_failed_output_pack(
        Path::new("logic_audit.json"),
        report,
        "auto",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- source_kind: `logic_audit_report`"));
    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("events/tst_events.txt"));
    assert!(pack.contains("### 1. empty_event_option"));
    assert!(pack.contains("country_event tst.1 option 1 has no gameplay effect"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
}

#[test]
fn repair_failed_output_packages_loc_audit_report() {
    let report = "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"mod_root\": \"M:\\\\mod\",\n  \"missing_count\": 1,\n  \"orphan_count\": 0,\n  \"duplicate_count\": 0,\n  \"token_issue_count\": 1,\n  \"changed_files\": [\"localisation/simp_chinese/tst_l_simp_chinese.yml\"],\n  \"missing\": [{\"key\": \"tst.1.d\", \"files\": [\"events/tst_events.txt\"]}],\n  \"orphan\": [],\n  \"duplicate\": [],\n  \"token_issues\": [{\"key\": \"TST_bad\", \"file\": \"localisation/simp_chinese/tst_l_simp_chinese.yml\", \"line\": 3, \"issues\": [{\"kind\": \"unclosed_color\", \"message\": \"colour code is missing reset\"}]}]\n}\n";
    let pack = render_repair_failed_output_pack(
        Path::new("loc_audit.json"),
        report,
        "auto",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- source_kind: `loc_audit_report`"));
    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("localisation/simp_chinese/tst_l_simp_chinese.yml"));
    assert!(pack.contains("### 1. missing_localisation"));
    assert!(pack.contains("tst.1.d"));
    assert!(pack.contains("### 2. localisation_token_issue"));
    assert!(pack.contains("unclosed_color"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
}

#[test]
fn repair_failed_output_packages_gfx_audit_report() {
    let report = "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"mod_root\": \"M:\\\\mod\",\n  \"missing_textures_count\": 1,\n  \"missing_sprites_count\": 1,\n  \"orphan_sprites_count\": 0,\n  \"unregistered_images_count\": 0,\n  \"changed_files\": [\"common/national_focus/tst.txt\"],\n  \"missing_textures\": [{\"id\": \"GFX_goal_bad_texture\", \"files\": [\"interface/tst.gfx\"], \"detail\": \"gfx/interface/goals/missing.dds\"}],\n  \"missing_sprites\": [{\"id\": \"GFX_goal_missing_ref\", \"files\": [\"common/national_focus/tst.txt\"], \"detail\": \"referenced sprite has no local spriteType\"}],\n  \"orphan_sprites\": [],\n  \"unregistered_images\": []\n}\n";
    let pack = render_repair_failed_output_pack(
        Path::new("gfx_audit.json"),
        report,
        "auto",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- source_kind: `gfx_audit_report`"));
    assert!(pack.contains("- changed_files:"));
    assert!(pack.contains("common/national_focus/tst.txt"));
    assert!(pack.contains("### 1. missing_gfx_texture"));
    assert!(pack.contains("GFX_goal_bad_texture"));
    assert!(pack.contains("### 2. missing_gfx_sprite"));
    assert!(pack.contains("GFX_goal_missing_ref"));
    assert!(pack.contains("Repair only the listed `changed_files`"));
}

#[test]
fn repair_failed_output_packages_boundary_report() {
    let report = "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": false,\n  \"violation_count\": 1,\n  \"violations\": [{\"path\": \"history/states/64-Test.txt\", \"reason\": \"prefix_not_allowed\"}],\n  \"stop_condition\": \"Do not continue package generation\"\n}\n";
    let pack = render_repair_failed_output_pack(
        Path::new("boundary.json"),
        report,
        "auto",
        &FailedOutputContext::default(),
        10,
    )
    .unwrap();

    assert!(pack.contains("- source_kind: `boundary_report`"));
    assert!(pack.contains("### 1. work_package_boundary_violation"));
    assert!(pack.contains("history/states/64-Test.txt"));
    assert!(pack.contains("Move or revert files outside the package boundary"));
}

#[test]
fn ai_repair_bundle_runs_validate_and_builds_prompt_artifacts() {
    let root = unique_temp_dir("ai-repair-bundle");
    let game = unique_temp_dir("ai-repair-bundle-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("events")).unwrap();
    fs::create_dir_all(game.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle Test\"\nsupported_version=\"*\"\n",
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
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_test");
    let manifest = root.join("repair_bundle.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let validation_json = read_utf8_lossy(&output_dir.join("validation.json")).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("ai_repair_context.json")).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"schema\": \"hoi4skill.ai_repair_bundle.v1\""));
    assert!(manifest_json.contains("\"status\": \"repair_prompt_ready\""));
    assert!(manifest_json.contains("\"validation_ok\": false"));
    assert!(manifest_json.contains("\"name\": \"ai_repair_prompt\""));
    assert!(validation_json.contains("\"schema\": \"hoi4skill.validation_report.v1\""));
    assert!(validation_json.contains("add_politicalpower"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.validation_repair_context.v1\""));
    assert!(repair_context.contains("\"symbol\": \"add_politicalpower\""));
    assert!(failed_output.contains("schema: `hoi4skill.failed_output_pack.v1`"));
    assert!(failed_output.contains("add_politicalpower"));
    assert!(repair_prompt.contains("schema: `hoi4skill.ai_repair_prompt.v1`"));
    assert!(repair_prompt.contains("hoi4skill.failed_output_pack.v1"));
    assert!(repair_prompt.contains("hoi4skill.edit_context_repair_insurance.v1"));
}

#[test]
fn ai_repair_bundle_forwards_auto_mod_paths_to_repair_context() {
    let workspace = unique_temp_dir("ai-repair-bundle-auto-mod-paths");
    let root = workspace.join("submod");
    let dep = workspace.join("kx_cn");
    let game = unique_temp_dir("ai-repair-bundle-auto-mod-paths-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&dep).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"KXC\"\ndependencies={ \"Kaiserredux汉化\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        workspace.join("ugc_2906866512.mod"),
        format!(
            "name=\"Kaiserredux汉化\"\npath=\"{}\"\n",
            dep.display().to_string().replace('\\', "/")
        ),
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
    let edit_context = workspace.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = workspace.join("repair_bundle_auto_mod_paths");
    let manifest = workspace.join("repair_bundle_auto_mod_paths.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--auto-mod-paths".to_string(),
        "--launcher-dir".to_string(),
        workspace.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let repair_context = read_utf8_lossy(&output_dir.join("ai_repair_context.json")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&workspace).unwrap();
    fs::remove_dir_all(&game).unwrap();

    let dep_display = dep.display().to_string().replace('\\', "\\\\");
    assert!(repair_context.contains("\"dependency_mods\""));
    assert!(repair_context.contains(&dep_display));
    assert!(repair_context.contains("--mod-path"));
    assert!(repair_context.contains("\"suggested_commands\""));
    assert!(repair_context.contains("check-code-symbol --game-root"));
    assert!(repair_prompt.contains(&dep_display));
    assert!(manifest_json.contains("--mod-path"));
    assert!(manifest_json.contains(&dep_display));
}

#[test]
fn ai_repair_bundle_can_generate_edit_context_from_input() {
    let root = unique_temp_dir("ai-repair-bundle-auto-context");
    let game = unique_temp_dir("ai-repair-bundle-auto-context-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle Auto Context\"\nsupported_version=\"*\"\n",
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
    let input = root.join("request.txt");
    fs::write(&input, "事件：政治动员\n选项A：确认\n效果A：政治点+50\n").unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_auto");
    let code_library = root.join(".hoi4skill").join("test_clausewitz_library");
    let manifest = root.join("repair_bundle_auto.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--code-library".to_string(),
        code_library.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_auto".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let generated_context = read_utf8_lossy(&output_dir.join("edit_context.md")).unwrap();
    let context_sidecar =
        read_utf8_lossy(&root.join(".hoi4skill/ai_context_contract.json")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("edit_context.md"));
    assert!(generated_context.contains("# HOI4 Edit Context Pack"));
    assert!(generated_context.contains("## AI Repair Insurance"));
    assert!(context_sidecar.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(context_sidecar.contains("\"final_code_allowed_by_context\": false"));
    assert!(repair_prompt.contains("schema: `hoi4skill.ai_repair_prompt.v1`"));
    assert!(repair_prompt.contains("## Edit Context Pack"));
}

#[test]
fn ai_repair_bundle_merges_error_log_into_failed_output() {
    let root = unique_temp_dir("ai-repair-bundle-error-log");
    let game = unique_temp_dir("ai-repair-bundle-error-log-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle Error Log\"\nsupported_version=\"*\"\n",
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
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let error_log = root.join("error.log");
    fs::write(
        &error_log,
        "[12:00:00][effectimplementation.cpp:123]: events/bad_events.txt:42: Unknown effect-type: add_bad_from_log\n",
    )
    .unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_error_log");
    let manifest = root.join("repair_bundle_error_log.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    let error_report = read_utf8_lossy(&output_dir.join("error_log_report.json")).unwrap();
    let error_failed = read_utf8_lossy(&output_dir.join("error_log_failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"name\": \"error_log_report\""));
    assert!(manifest_json.contains("\"name\": \"error_log_failed_output_pack\""));
    assert!(error_report.contains("\"schema\": \"hoi4skill.error_log_report.v1\""));
    assert!(error_failed.contains("add_bad_from_log"));
    assert!(failed_output.contains("schema: `hoi4skill.combined_failed_output_pack.v1`"));
    assert!(failed_output.contains("add_politicalpower"));
    assert!(failed_output.contains("add_bad_from_log"));
    assert!(repair_prompt.contains("hoi4skill.combined_failed_output_pack.v1"));
}

#[test]
fn ai_repair_bundle_merges_boundary_violations_into_failed_output() {
    let root = unique_temp_dir("ai-repair-bundle-boundary");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game = unique_temp_dir("ai-repair-bundle-boundary-game");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_stability\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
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
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = root.join("repair_bundle_boundary");
    let manifest = root.join("repair_bundle_boundary.json");

    cmd_ai_repair_bundle(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--changed".to_string(),
        "history/states/64-Test.txt".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let boundary_json = read_utf8_lossy(&output_dir.join("boundary.json")).unwrap();
    let boundary_failed = read_utf8_lossy(&output_dir.join("boundary_failed_output.md")).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"name\": \"boundary_report\""));
    assert!(manifest_json.contains("\"name\": \"boundary_failed_output_pack\""));
    assert!(boundary_json.contains("\"schema\": \"hoi4skill.work_package_boundary.v1\""));
    assert!(boundary_json.contains("\"violation_count\": 1"));
    assert!(boundary_failed.contains("work_package_boundary_violation"));
    assert!(failed_output.contains("hoi4skill.combined_failed_output_pack.v1"));
    assert!(failed_output.contains("history/states/64-Test.txt"));
}

#[test]
fn ai_repair_bundle_merges_logic_audit_findings_into_failed_output() {
    let root = unique_temp_dir("ai-repair-bundle-logic-audit");
    let game = unique_temp_dir("ai-repair-bundle-logic-audit-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle Logic Audit\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("tst_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = { name = tst.1.a }\n}\n",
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
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_logic");
    let manifest = root.join("repair_bundle_logic.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--logic-audit".to_string(),
        "--changed-only".to_string(),
        "--changed".to_string(),
        "events/tst_events.txt".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let logic_json = read_utf8_lossy(&output_dir.join("logic_audit.json")).unwrap();
    let logic_failed = read_utf8_lossy(&output_dir.join("logic_audit_failed_output.md")).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"name\": \"logic_audit_report\""));
    assert!(manifest_json.contains("\"name\": \"logic_audit_failed_output_pack\""));
    assert!(manifest_json.contains("\"status\": \"repair_prompt_ready\""));
    assert!(manifest_json.contains("hoi4skill logic-audit"));
    assert!(manifest_json.contains("--changed-only"));
    assert!(manifest_json.contains("events/tst_events.txt"));
    assert!(logic_json.contains("\"schema\": \"hoi4skill.logic_audit.v1\""));
    assert!(logic_json.contains("\"empty_event_options_count\": 1"));
    assert!(logic_failed.contains("- source_kind: `logic_audit_report`"));
    assert!(logic_failed.contains("empty_event_option"));
    assert!(logic_failed.contains("events/tst_events.txt"));
    assert!(failed_output.contains("hoi4skill.combined_failed_output_pack.v1"));
    assert!(failed_output.contains("empty_event_option"));
    assert!(repair_prompt.contains("empty_event_option"));
}

#[test]
fn ai_repair_bundle_merges_loc_audit_findings_into_failed_output() {
    let root = unique_temp_dir("ai-repair-bundle-loc-audit");
    let game = unique_temp_dir("ai-repair-bundle-loc-audit-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle Loc Audit\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events").join("tst_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n option = { name = tst.1.a add_political_power = 5 }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n tst.1.t:0 \"测试事件\"\n tst.1.d:0 \"测试描述\"\n tst.1.a:0 \"确认\"\n TST_orphan:0 \"孤儿文本\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_loc");
    let manifest = root.join("repair_bundle_loc.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--loc-audit".to_string(),
        "--changed-only".to_string(),
        "--changed-file".to_string(),
        "localisation/simp_chinese/tst_l_simp_chinese.yml".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let loc_json = read_utf8_lossy(&output_dir.join("loc_audit.json")).unwrap();
    let loc_failed = read_utf8_lossy(&output_dir.join("loc_audit_failed_output.md")).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"name\": \"loc_audit_report\""));
    assert!(manifest_json.contains("\"name\": \"loc_audit_failed_output_pack\""));
    assert!(manifest_json.contains("\"status\": \"repair_prompt_ready\""));
    assert!(manifest_json.contains("hoi4skill loc-audit"));
    assert!(manifest_json.contains("--changed-only"));
    assert!(manifest_json.contains("localisation/simp_chinese/tst_l_simp_chinese.yml"));
    assert!(loc_json.contains("\"schema\": \"hoi4skill.loc_audit.v1\""));
    assert!(loc_json.contains("\"orphan_count\": 1"));
    assert!(loc_failed.contains("- source_kind: `loc_audit_report`"));
    assert!(loc_failed.contains("orphan_localisation"));
    assert!(loc_failed.contains("TST_orphan"));
    assert!(failed_output.contains("hoi4skill.combined_failed_output_pack.v1"));
    assert!(failed_output.contains("orphan_localisation"));
    assert!(repair_prompt.contains("orphan_localisation"));
}

#[test]
fn ai_repair_bundle_merges_gfx_audit_findings_into_failed_output() {
    let root = unique_temp_dir("ai-repair-bundle-gfx-audit");
    let game = unique_temp_dir("ai-repair-bundle-gfx-audit-game");
    fs::create_dir_all(root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Repair Bundle GFX Audit\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("common")
            .join("national_focus")
            .join("tst_focus.txt"),
        "focus_tree = {\n id = tst_focus\n focus = {\n  id = TST_missing_icon\n  icon = GFX_goal_missing_ref\n  cost = 10\n  x = 0\n  y = 0\n }\n}\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_missing_icon:0 \"缺图国策\"\n TST_missing_icon_desc:0 \"这个国策引用了缺失图标。\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    let edit_context = root.join("edit_context.md");
    fs::write(
        &edit_context,
        "# HOI4 Edit Context Pack\n\n## Write Gate\n\n- status: `BLOCKED`\n\n## AI Repair Insurance\n\n````json\n{\"schema\":\"hoi4skill.edit_context_repair_insurance.v1\",\"dry_run_issue_count\":1}\n````\n",
    )
    .unwrap();
    let output_dir = root.join(".hoi4skill").join("repair_bundle_gfx");
    let manifest = root.join("repair_bundle_gfx.json");

    cmd_ai_repair_bundle(&[
        root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--edit-context".to_string(),
        edit_context.to_string_lossy().to_string(),
        "--gfx-audit".to_string(),
        "--changed-only".to_string(),
        "--changed-file".to_string(),
        "common/national_focus/tst_focus.txt".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_json = read_utf8_lossy(&manifest).unwrap();
    let gfx_json = read_utf8_lossy(&output_dir.join("gfx_audit.json")).unwrap();
    let gfx_failed = read_utf8_lossy(&output_dir.join("gfx_audit_failed_output.md")).unwrap();
    let failed_output = read_utf8_lossy(&output_dir.join("failed_output.md")).unwrap();
    let repair_prompt = read_utf8_lossy(&output_dir.join("repair_prompt.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(manifest_json.contains("\"name\": \"gfx_audit_report\""));
    assert!(manifest_json.contains("\"name\": \"gfx_audit_failed_output_pack\""));
    assert!(manifest_json.contains("\"status\": \"repair_prompt_ready\""));
    assert!(manifest_json.contains("hoi4skill gfx-audit"));
    assert!(manifest_json.contains("--changed-only"));
    assert!(manifest_json.contains("common/national_focus/tst_focus.txt"));
    assert!(gfx_json.contains("\"schema\": \"hoi4skill.gfx_audit.v1\""));
    assert!(gfx_json.contains("\"missing_sprites_count\": 1"));
    assert!(gfx_failed.contains("- source_kind: `gfx_audit_report`"));
    assert!(gfx_failed.contains("missing_gfx_sprite"));
    assert!(gfx_failed.contains("GFX_goal_missing_ref"));
    assert!(failed_output.contains("hoi4skill.combined_failed_output_pack.v1"));
    assert!(failed_output.contains("missing_gfx_sprite"));
    assert!(repair_prompt.contains("missing_gfx_sprite"));
}

#[test]
fn prepare_edit_context_requires_game_root_for_dependency_mod_paths() {
    let root = unique_temp_dir("edit-context-dependency-needs-game-root");
    let target_mod = root.join("target");
    let dependency_mod = root.join("dependency");
    fs::create_dir_all(&target_mod).unwrap();
    fs::create_dir_all(&dependency_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"Target Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dependency_mod.join("descriptor.mod"),
        "name=\"Dependency Context Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let input = root.join("request.txt");
    let output = root.join("context.md");
    fs::write(&input, "给 SOV 加一个国策。").unwrap();

    let err = cmd_prepare_edit_context(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_ctx".to_string(),
        "--mod-path".to_string(),
        dependency_mod.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("--mod-path requires --game-root during edit-context preparation"));
    assert!(!output_exists);
}

#[test]
fn indexed_resource_summary_lists_verified_leader_portraits() {
    let mut index = GameIndex::default();
    index.country_tags.insert("CHI".to_string());
    index.ideologies.insert("democratic".to_string());
    index
        .focus_goal_sprites
        .insert("GFX_focus_CHI_democratic_reform".to_string());
    index
        .idea_pictures
        .insert("democratic_planned_economy".to_string());
    index
        .leader_portraits
        .insert("GFX_portrait_CHI_chairman_mao".to_string());

    let summary = render_indexed_resource_summary(&index, 10);

    assert!(summary.contains("leader_portraits: 1 total"));
    assert!(summary.contains("GFX_portrait_CHI_chairman_mao"));
    assert!(summary.contains("focus_goal_sprites: 1 total"));
    assert!(summary.contains("idea_pictures: 1 total"));
}

#[test]
fn workflow_applies_files_and_embeds_validation() {
    let root = unique_temp_dir("workflow-apply");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Workflow Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let text = "国策树：\n斯大林宪法\n继续新经济政策\n\n决议：鼓励奈普曼投资\n目标：SOV\n效果：政治点+25\n\n事件：新经济政策的未来\n类型：国家事件\n命名空间：sov_nep\n标题：新经济政策的未来\n描述：党内围绕新经济政策展开了激烈争论。\n选项A：继续试验\n效果A：政治点+50\n";

    let json = run_workflow_json(text, Some(&root), "SOV", "sov_nep", None, false, None).unwrap();
    let focus = fs::read_to_string(
        root.join("common")
            .join("national_focus")
            .join("sov_nep_SOV_focus.txt"),
    )
    .unwrap();
    let decisions = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("sov_nep_decisions.txt"),
    )
    .unwrap();
    let events = fs::read_to_string(root.join("events").join("sov_nep_events.txt")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "SOV")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"dry_run\": false"));
    assert!(json.contains("\"validation\": {\"ran\": true, \"ok\": true"));
    assert!(json.contains("sov_nep_SOV_focus.txt"));
    assert!(json.contains("sov_nep_decisions.txt"));
    assert!(json.contains("sov_nep_events.txt"));
    assert!(focus.contains("focus_tree = {"));
    assert!(focus.contains("SOV_"));
    assert!(decisions.contains("complete_effect = {"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(events.contains("add_namespace = sov_nep"));
    assert!(events.contains("country_event = {"));
    assert!(loc.contains("l_simp_chinese:"));
    assert!(loc.contains("新经济政策的未来"));
}

#[test]
fn strict_workflow_blocks_unresolved_cards_before_write() {
    let root = unique_temp_dir("strict-workflow-prewrite");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Workflow Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.effects.insert("add_political_power".to_string());
    let text = "决议：未知动员\n目标：SOV\n效果：外星能量+50\n";

    let err = run_workflow_json_with_focus_layout_options(
        text,
        None,
        Some(&root),
        "SOV",
        "sov_ai",
        None,
        false,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap_err()
    .to_string();
    let common_exists = root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict feature-card generation blocked unresolved AI mappings"));
    assert!(err.contains("外星能量+50"));
    assert!(!common_exists);
}

#[test]
fn strict_workflow_dry_run_reports_prewrite_code_index_blockers() {
    let root = unique_temp_dir("strict-workflow-dry-run-blockers");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Strict Dry Run\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.country_tags.insert("SOV".to_string());
    index.effects.insert("add_stability".to_string());
    index
        .effects
        .insert("add_scaled_political_power".to_string());
    let text = "决议：政治动员\n目标：SOV\n效果：政治点+50\n";

    let json = run_workflow_json_with_focus_layout_options(
        text,
        None,
        Some(&root),
        "SOV",
        "sov_ai",
        None,
        true,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("feature_cards strict gate"));
    assert!(json.contains("unindexed effect `add_political_power`"));
    assert!(json.contains("related indexed code: effects/effect `add_scaled_political_power`"));
}

#[test]
fn one_sentence_workflow_synthesizes_focus_event_and_effects() {
    let text = "给德国加一个国策，完成后获得3个军工厂，并触发一个新闻事件。";
    let synthesized = synthesize_one_sentence_workflow(text, "GER", "ger_demo");

    assert!(synthesized.contains("国策树："));
    assert!(synthesized.contains("扩建军工体系"));
    assert!(synthesized.contains("# completion_reward: 3个军工厂"));
    assert!(synthesized.contains("事件：扩建军工体系的消息"));
    assert!(synthesized.contains("类型：新闻事件"));
    assert!(synthesized.contains("命名空间：ger_demo"));
    assert!(synthesized.contains("效果A：3个军工厂"));
}

#[test]
fn one_sentence_workflow_synthesizes_event_chain() {
    let text = "给CPC写一个整风事件链，最后获得政治点+25。";
    let synthesized = synthesize_one_sentence_workflow(text, "CPC", "cpc_chain");

    assert_eq!(synthesized.matches("事件：").count(), 3);
    assert!(synthesized.contains("事件键："));
    assert!(synthesized.contains("后续事件A：cpc_chain_reaction"));
    assert!(synthesized.contains("后续事件A：cpc_chain_resolution"));
    assert!(synthesized.contains("延迟A：3"));
    assert!(synthesized.contains("延迟A：7"));
    assert!(synthesized.contains("效果A：最后获得政治点+25"));
    let json = parse_event_cards_json(&synthesized, "CPC", "cpc_chain");
    assert!(json.contains("\"event_chain_resolved_edge_count\": 2"));
    assert!(json.contains("\"event_chain_review_count\": 0"));
}

#[test]
fn one_sentence_workflow_routes_long_term_focus_effects_through_idea() {
    let text = "给德国加一个国策，长期提高建造速度5%并降低消费品工厂3%。";
    let synthesized = synthesize_one_sentence_workflow(text, "GER", "ger_long_term");

    assert!(synthesized.contains("国策树："));
    assert!(synthesized.contains("# completion_reward: 添加民族精神"));
    assert!(synthesized.contains("民族精神："));
    assert!(synthesized.contains("建造速度"));
    assert!(synthesized.contains("消费品"));
    assert!(!synthesized.contains("# completion_reward: 建造速度"));
}

#[test]
fn one_sentence_workflow_synthesizes_technology_and_gui_without_default_decision() {
    let text = "给德国加一个独有科技和特殊GUI，显示铁路运力。";
    let synthesized = synthesize_one_sentence_workflow(text, "GER", "ger_tech_gui");

    assert!(!synthesized.contains("决议："));
    assert!(!synthesized.contains("国策树："));
    assert!(synthesized.contains("独有科技：重整铁路网络"));
    assert!(synthesized.contains("特殊GUI：重整铁路网络"));
    assert!(synthesized.contains("目标：GER"));
}

#[test]
fn country_inference_reads_localisation_and_verifies_country_file() {
    let root = unique_temp_dir("country-inference-source");
    write_fer_country_source(&root);

    let guess = infer_country_from_sources(
        "给远东铁路共和国加一个国策，完成后获得3个军工厂。",
        std::slice::from_ref(&root),
    )
    .unwrap()
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(guess.tag, "FER");
    assert_eq!(guess.name, "远东铁路共和国");
    assert!(guess.source.contains("localisation/simp_chinese"));
    assert!(guess.source.contains("common/country_tags/00_tags.txt"));
    assert!(guess.source.contains("common/countries/FER.txt"));
}

#[test]
fn country_knowledge_resolves_target_instead_of_background_enemy() {
    let root = unique_temp_dir("country-target-context");
    write_country_knowledge_source(
        &root,
        &[("KOR", "Korea.txt", "韩国"), ("JAP", "Japan.txt", "日本")],
    );
    let guess = infer_country_from_sources(
        "依据韩国之春.xlsx生成一个韩国革命的mod，游戏时间是1936，是反抗日本的起义以后的国策",
        std::slice::from_ref(&root),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(guess.unwrap().tag, "KOR");
}

#[test]
fn country_knowledge_uses_ideology_and_cosmetic_localisation_aliases() {
    let root = unique_temp_dir("country-target-alias");
    write_country_knowledge_source(&root, &[("KOR", "Korea.txt", "朝鲜")]);
    let loc_path = root
        .join("localisation")
        .join("simp_chinese")
        .join("countries_l_simp_chinese.yml");
    let mut loc = fs::read(&loc_path).unwrap();
    loc.extend_from_slice(b" KOR_democratic:0 \"\xe9\x9f\xa9\xe5\x9b\xbd\"\n");
    fs::write(&loc_path, loc).unwrap();

    let guess = infer_country_from_sources("为韩国制作国策", std::slice::from_ref(&root))
        .unwrap()
        .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(guess.tag, "KOR");
    assert_eq!(guess.name, "韩国");
}

#[test]
fn country_knowledge_prefers_prc_for_chinese_communist_party_alias() {
    let root = unique_temp_dir("country-target-prc-alias");
    write_country_knowledge_source(
        &root,
        &[
            ("CHI", "China.txt", "中国"),
            ("PRC", "PRC.txt", "共产党中国"),
        ],
    );

    let guess =
        infer_country_from_sources("陈独秀回到中国共产党国策树", std::slice::from_ref(&root))
            .unwrap()
            .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(guess.tag, "PRC");
    assert_eq!(guess.name, "中国共产党");
}

#[test]
fn country_knowledge_resolves_countries_absent_from_builtin_fallback() {
    let root = unique_temp_dir("country-target-vietnam");
    write_country_knowledge_source(
        &root,
        &[
            ("VIN", "Vietnam.txt", "越南"),
            ("FRA", "France.txt", "法国"),
        ],
    );
    let guess = infer_country_from_sources(
        "为越南制作摆脱法国统治后的国策、事件与民族精神",
        std::slice::from_ref(&root),
    )
    .unwrap()
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(guess.tag, "VIN");
    assert_eq!(guess.name, "越南");
}

#[test]
fn tag_resolution_rejects_invented_revolutionary_committee_tag() {
    let request =
        "依据韩国之春.xlsx生成一个韩国革命的mod，游戏时间是1936，是反抗日本的起义以后的国策";
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    let inferred = CountryGuess {
        tag: "KOR".to_string(),
        name: "韩国".to_string(),
        source: "local country knowledge base".to_string(),
    };

    let error = resolve_country_tag(request, Some("KRC"), Some(inferred), Some(&index), false)
        .err()
        .unwrap()
        .to_string();

    assert!(error.contains("request resolves to existing KOR"));
    assert!(error.contains("--tag KRC"));
    assert!(error.contains("not authorization to create a country TAG"));
}

#[test]
fn tag_resolution_reuses_indexed_kor_and_forbids_country_files() {
    let request = "给韩国制作国策、事件和民族精神";
    let mut index = GameIndex::default();
    index.country_tags.insert("KOR".to_string());
    let inferred = CountryGuess {
        tag: "KOR".to_string(),
        name: "韩国".to_string(),
        source: "local country knowledge base".to_string(),
    };
    let resolution =
        resolve_country_tag(request, Some("KOR"), Some(inferred), Some(&index), false).unwrap();
    let json = country_tag_resolution_json(request, &resolution);

    assert_eq!(resolution.decision, "reuse_existing_tag");
    assert_eq!(resolution.exists_in_index, Some(true));
    assert!(json.contains("\"resolved_tag\": \"KOR\""));
    assert!(json.contains("\"common/country_tags/*\""));
    assert!(!request_explicitly_creates_country_tag(request));
}

#[test]
fn new_tag_requires_literal_request_and_allow_flag() {
    let request = "创建新国家并创建新TAG KRC";
    let index = GameIndex::default();

    let blocked = resolve_country_tag(request, Some("KRC"), None, Some(&index), false)
        .err()
        .unwrap()
        .to_string();
    assert!(blocked.contains("not present in the indexed"));

    let allowed = resolve_country_tag(request, Some("KRC"), None, Some(&index), true).unwrap();
    assert_eq!(allowed.tag, "KRC");
    assert_eq!(allowed.decision, "create_new_tag");
    assert!(allowed.new_tag_authorized);
}

#[test]
fn bare_tag_without_local_evidence_is_rejected() {
    let error = resolve_country_tag("制作这个国家的国策", Some("XYZ"), None, None, false)
        .err()
        .unwrap()
        .to_string();

    assert!(error.contains("without local game/dependency/source-mod evidence"));
    assert!(error.contains("bare --tag is not proof"));
}

#[test]
fn generate_mod_infers_country_from_source_root() {
    let workspace = unique_temp_dir("generate-mod-source-inference");
    let source = workspace.join("source_mod");
    let output = workspace.join("generated_mod");
    let report = workspace.join("report.json");
    write_fer_country_source(&source);

    cmd_generate_mod(&[
        "--text".to_string(),
        "给远东铁路共和国加一个国策，完成后获得3个军工厂。".to_string(),
        "--source-root".to_string(),
        source.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
        "--report".to_string(),
        report.display().to_string(),
    ])
    .unwrap();

    let report_text = fs::read_to_string(&report).unwrap();
    let focus = fs::read_to_string(
        output
            .join("common")
            .join("national_focus")
            .join("fer_build_army_industry_FER_focus.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&workspace).unwrap();

    assert!(report_text.contains("\"tag\": \"FER\""));
    assert!(report_text.contains("\"country_source\": \"localisation/simp_chinese"));
    assert!(focus.contains("id = FER_"));
    assert!(focus.contains("tag = FER"));
    assert!(focus.contains("type = arms_factory level = 3"));
}

#[test]
fn one_sentence_focus_tree_uses_default_stage_template() {
    let synthesized =
        synthesize_one_sentence_workflow("给德国做一套工业国策树。", "GER", "ger_industry");
    let layout_text = extract_focus_layout_text(&synthesized);
    let layout = parse_focus_layout(&layout_text, "GER", "ger_industry");

    assert_eq!(layout.rows.len(), 5);
    assert_eq!(
        layout
            .rows
            .iter()
            .map(|row| row.focus_ids.len())
            .collect::<Vec<_>>(),
        vec![1, 3, 1, 3, 1]
    );
    assert_eq!(
        layout
            .focuses
            .iter()
            .map(|focus| (focus.y, focus.x))
            .collect::<Vec<_>>(),
        vec![
            (0, 0),
            (1, -2),
            (1, 0),
            (1, 2),
            (2, 0),
            (3, -2),
            (3, 0),
            (3, 2),
            (4, 0),
        ]
    );
}

#[test]
fn apply_focus_layout_uses_indexed_goal_icons() {
    let root = unique_temp_dir("apply-focus-layout-indexed-icons");
    let game = unique_temp_dir("apply-focus-layout-game-icons");
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        root.join("interface").join("local_goals.gfx"),
        r#"spriteType = { name = "GFX_goal_local_political_reform" texturefile = "gfx/interface/goals/local.dds" }"#,
    )
    .unwrap();
    fs::write(
        root.join("interface").join("local_random.gfx"),
        r#"spriteType = { name = "GFX_goal_aaa_factory" texturefile = "gfx/interface/goals/decoy.dds" }"#,
    )
    .unwrap();
    fs::write(
        game.join("interface").join("game_goals.gfx"),
        r#"spriteType = { name = "GFX_goal_game_factory" texturefile = "gfx/interface/goals/factory.dds" }
spriteType = { name = "GFX_focus_generic_workers" texturefile = "gfx/interface/goals/workers.dds" }
spriteType = { name = "GFX_focus_SOV_socialism_in_one_country" texturefile = "gfx/interface/goals/socialism.dds" }"#,
    )
    .unwrap();
    fs::write(
        game.join("interface").join("game_goals_shine.gfx"),
        r#"spriteType = { name = "GFX_goal_game_factory_shine" texturefile = "gfx/interface/goals/factory.dds" }"#,
    )
    .unwrap();
    fs::write(
        game.join("interface").join("game_random.gfx"),
        r#"spriteType = { name = "GFX_goal_aaa_factory" texturefile = "gfx/interface/goals/decoy.dds" }"#,
    )
    .unwrap();
    let index = build_game_index(&game).unwrap();
    let layout = parse_focus_layout(
        "工业复兴\n政治改革\n工人起义   社会主义建设\n",
        "SOV",
        "sov_alt",
    );

    apply_focus_layout_to_mod_with_index(&root, &layout, "SOV", "sov_alt", Some(&index)).unwrap();

    let focus_file = fs::read_to_string(
        root.join("common")
            .join("national_focus")
            .join("sov_alt_SOV_focus.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(index.focus_goal_sprites.contains("GFX_goal_game_factory"));
    assert!(index
        .focus_goal_sprites
        .contains("GFX_focus_generic_workers"));
    assert!(index
        .focus_goal_sprites
        .contains("GFX_focus_SOV_socialism_in_one_country"));
    assert!(!index.focus_goal_sprites.contains("GFX_goal_aaa_factory"));
    assert!(focus_file.contains("id = SOV_industry_revival"));
    assert!(focus_file.contains("icon = GFX_goal_game_factory"));
    assert!(!focus_file.contains("icon = GFX_goal_aaa_factory"));
    assert!(focus_file.contains("id = SOV_political_reform"));
    assert!(focus_file.contains("icon = GFX_goal_local_political_reform"));
    assert!(focus_file.contains("id = SOV_industry"));
    assert!(focus_file.contains("icon = GFX_focus_generic_workers"));
    assert!(focus_file.contains("id = SOV_society_build"));
    assert!(focus_file.contains("icon = GFX_focus_SOV_socialism_in_one_country"));
}

#[test]
fn workflow_dry_run_embeds_semantic_indexed_focus_icons() {
    let game = unique_temp_dir("workflow-dry-run-icons-game");
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_focus_generic_workers" texturefile = "gfx/interface/goals/workers.dds" }
spriteType = { name = "GFX_focus_SOV_socialism_in_one_country" texturefile = "gfx/interface/goals/socialism.dds" }"#,
    )
    .unwrap();
    let index = build_game_index(&game).unwrap();

    let json = run_workflow_json(
        "国策树：\n工人起义   社会主义建设\n",
        None,
        "SOV",
        "sov_alt",
        None,
        true,
        Some(&index),
    )
    .unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(json.contains("\"title\": \"工人起义\""));
    assert!(json.contains("\"icon\": \"GFX_focus_generic_workers\""));
    assert!(json.contains("\"title\": \"社会主义建设\""));
    assert!(json.contains("\"icon\": \"GFX_focus_SOV_socialism_in_one_country\""));
}

#[test]
fn semantic_icon_keywords_cover_major_ideologies_and_leaders_without_country_defaults() {
    let democratic = focus_icon_keywords("美国民主选举与宪政改革");
    assert!(!democratic.contains(&"usa"));
    assert!(democratic.contains(&"democratic"));
    assert!(democratic.contains(&"election"));

    let fascist = focus_icon_keywords("德国法西斯黑衫运动");
    assert!(!fascist.contains(&"ger"));
    assert!(fascist.contains(&"fascist"));
    assert!(fascist.contains(&"blackshirt"));

    let monarchist = focus_icon_keywords("日本皇帝与君主制复辟");
    assert!(!monarchist.contains(&"jap"));
    assert!(monarchist.contains(&"monarchist"));
    assert!(monarchist.contains(&"emperor"));

    let anarchist = focus_icon_keywords("西班牙无政府工团公社");
    assert!(!anarchist.contains(&"spr"));
    assert!(anarchist.contains(&"anarchist"));
    assert!(anarchist.contains(&"syndicalist"));

    let leader = focus_icon_keywords("中国主席与革命领袖");
    assert!(!leader.contains(&"chi"));
    assert!(leader.contains(&"chairman"));
    assert!(leader.contains(&"leader"));
}

#[test]
fn semantic_icon_matching_prefers_generic_ideologies_and_leader_terms_without_country_defaults() {
    let catalog = BTreeSet::from([
        "GFX_focus_generic_anarchist_commune".to_string(),
        "GFX_focus_generic_befriend_republican_spain_focus".to_string(),
        "GFX_focus_generic_democratic_reform".to_string(),
        "GFX_focus_generic_fascist_movement".to_string(),
        "GFX_focus_GER_revive_the_kaiserreich".to_string(),
        "GFX_focus_JAP_draft_the_showa_constitution".to_string(),
        "GFX_focus_JAP_democratic_reform".to_string(),
        "GFX_focus_JAP_promote_japanese_settlement".to_string(),
        "GFX_focus_SWI_closer_ties_with_germany".to_string(),
        "GFX_focus_spr_anarchism_knows_no_borders".to_string(),
        "GFX_focus_SOV_workers_council".to_string(),
    ]);

    assert_eq!(
        choose_focus_icon_from_catalog("民主选举", &catalog).as_deref(),
        Some("GFX_focus_generic_democratic_reform")
    );
    assert_eq!(
        choose_focus_icon_from_catalog("法西斯运动", &catalog).as_deref(),
        Some("GFX_focus_generic_fascist_movement")
    );
    assert_eq!(
        choose_focus_icon_from_catalog("德国君主制复辟", &catalog).as_deref(),
        Some("GFX_focus_GER_revive_the_kaiserreich")
    );
    assert_eq!(
        choose_focus_icon_from_catalog("西班牙无政府公社", &catalog).as_deref(),
        Some("GFX_focus_generic_anarchist_commune")
    );
    assert_eq!(
        choose_focus_icon_from_catalog("日本民主改革", &catalog).as_deref(),
        Some("GFX_focus_generic_democratic_reform")
    );
    assert_ne!(
        choose_focus_icon_from_catalog("德国君主制复辟", &catalog).as_deref(),
        Some("GFX_focus_SWI_closer_ties_with_germany")
    );

    let portraits = BTreeSet::from([
        "GFX_portrait_GER_wilhelm_ii".to_string(),
        "GFX_portrait_CHI_chairman_mao".to_string(),
        "GFX_portrait_USA_democratic_president".to_string(),
    ]);
    assert_eq!(
        choose_semantic_reference_from_catalog("中国主席", &portraits).as_deref(),
        Some("GFX_portrait_CHI_chairman_mao")
    );
    assert_eq!(
        choose_semantic_reference_from_catalog("美国总统民主派", &portraits).as_deref(),
        Some("GFX_portrait_USA_democratic_president")
    );
}

#[test]
fn apply_feature_cards_uses_registered_idea_picture_without_gfx_prefix() {
    let root = unique_temp_dir("apply-feature-cards-idea-picture");
    let game = unique_temp_dir("game-index-idea-picture");
    fs::create_dir_all(root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        root.join("interface").join("local_ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_local_naval_reform" texturefile = "gfx/interface/ideas/naval.dds" }"#,
    )
    .unwrap();
    fs::write(
        game.join("interface").join("ideas.gfx"),
        r#"spriteType = { name = "GFX_idea_democratic_planned_economy" texturefile = "gfx//interface//ideas//democratic_planned_economy.dds" }"#,
    )
    .unwrap();
    fs::write(
        game.join("interface").join("decisions.gfx"),
        r#"spriteType = { name = "GFX_decision_SOV_the_workers_dictatorship" texturefile = "gfx/interface/decisions/workers.dds" }
spriteType = { name = "GFX_decision_category_generic_communism" texturefile = "gfx/interface/decisions/category_communism.dds" }"#,
    )
    .unwrap();
    let index = build_game_index(&game).unwrap();
    let cards = parse_cards(
        "民族精神：民主计划经济\n目标：SOV\n效果：稳定度+5%\n\n决议：工人委员会动员\n目标：SOV\n分类：共产主义动员\n效果：政治点+25",
        FEATURE_CARD_HEADERS,
    );

    apply_feature_cards_to_mod_with_index(&root, &cards, "SOV", "sov_reform", Some(&index))
        .unwrap();

    let ideas = fs::read_to_string(
        root.join("common")
            .join("ideas")
            .join("sov_reform_ideas.txt"),
    )
    .unwrap();
    let decisions = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("sov_reform_decisions.txt"),
    )
    .unwrap();
    let categories = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("categories")
            .join("sov_reform_categories.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(index.idea_pictures.contains("democratic_planned_economy"));
    assert!(index
        .decision_icons
        .contains("SOV_the_workers_dictatorship"));
    assert!(index
        .decision_category_pictures
        .contains("GFX_decision_category_generic_communism"));
    assert!(ideas.contains("picture = democratic_planned_economy"));
    assert!(!ideas.contains("picture = GFX_idea_democratic_planned_economy"));
    assert!(decisions.contains("icon = SOV_the_workers_dictatorship"));
    assert!(categories.contains("icon = GFX_decision_SOV_the_workers_dictatorship"));
    assert!(categories.contains("picture = GFX_decision_category_generic_communism"));
}

#[test]
fn explicit_idea_gfx_sprite_is_normalized_to_picture_name() {
    let cards = parse_cards(
        "民族精神：民主计划经济\n图标：GFX_idea_democratic_planned_economy\n效果：稳定度+5%",
        FEATURE_CARD_HEADERS,
    );
    let rendered = render_idea_block(&cards[0], "sov_planned_economy_idea");

    assert!(rendered.contains("picture = democratic_planned_economy"));
    assert!(!rendered.contains("picture = GFX_idea_democratic_planned_economy"));
}

#[test]
fn scaffold_writes_mod_names_only_to_descriptors() {
    let root = unique_temp_dir("scaffold-no-mod-name-loc");
    let created = scaffold_mod(
        &root,
        "共和国一九七九：委员会民主",
        "0.1.0",
        "1.16.*",
        "Alternative History",
        true,
    )
    .unwrap();
    let mod_id = slugify(
        root.file_name().and_then(OsStr::to_str).unwrap_or("mod"),
        "hoi4_mod",
    );
    let launcher_path = root
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!("{mod_id}.mod"));
    let descriptor = fs::read_to_string(root.join("descriptor.mod")).unwrap();
    let launcher = fs::read_to_string(&launcher_path).unwrap();
    fs::remove_file(&launcher_path).unwrap();

    assert!(descriptor.contains("name=\"共和国一九七九：委员会民主\""));
    assert!(launcher.contains("name=\"共和国一九七九：委员会民主\""));
    assert!(launcher.contains("path="));
    assert_eq!(
        collect_files(&root)
            .unwrap()
            .iter()
            .filter(|path| path.is_file())
            .count(),
        1
    );
    assert!(!root.join("common").exists());
    assert!(!root.join("history").exists());
    assert!(!root.join("interface").exists());
    assert!(!created.iter().any(|path| path
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|name| name.ends_with("_l_simp_chinese.yml"))));
    assert!(!root.join("localisation").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn generate_mod_from_one_sentence_creates_playable_mod_files() {
    let root = unique_temp_dir("one-sentence-mod");
    let request = GenerateModRequest {
        text: "给德国加一个国策，完成后获得3个军工厂，并触发一个新闻事件。",
        mod_root: &root,
        name: "德国：扩建军工体系",
        tag: "GER",
        prefix: "ger_demo",
        tags: "Alternative History",
        version: "0.1.0",
        supported_version: "*",
        launcher_file: false,
        dry_run: false,
        country_source: None,
        game_index: None,
        validation_options: ValidationOptions::default(),
    };
    let json = generate_mod_json(&request).unwrap();

    let descriptor = fs::read_to_string(root.join("descriptor.mod")).unwrap();
    let focus = fs::read_to_string(
        root.join("common")
            .join("national_focus")
            .join("ger_demo_GER_focus.txt"),
    )
    .unwrap();
    let events = fs::read_to_string(root.join("events").join("ger_demo_events.txt")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "GER")).unwrap())
        .to_string();
    let localisation_files = collect_files(&root.join("localisation")).unwrap();
    let localisation_contains_mod_name = localisation_files.iter().any(|path| {
        read_utf8_lossy(path)
            .map(|text| text.contains("_mod_name"))
            .unwrap_or(false)
    });
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.one_sentence_mod.v1\""));
    assert!(json.contains("\"schema\": \"hoi4skill.copy_to_code_workflow.v1\""));
    assert!(descriptor.contains("德国：扩建军工体系"));
    assert!(!json.contains("_mod_name"));
    assert!(focus.contains("id = GER_"));
    assert!(focus.contains("random_owned_controlled_state = {"));
    assert!(focus.contains("type = arms_factory level = 3"));
    assert!(events.contains("add_namespace = ger_demo"));
    assert!(events.contains("news_event = {"));
    assert!(events.contains("type = arms_factory level = 3"));
    assert!(loc.contains("扩建军工体系的消息"));
    assert!(!localisation_contains_mod_name);
}

#[test]
fn strict_generate_mod_blocks_missing_effect_index_before_content_write() {
    let root = unique_temp_dir("strict-one-sentence-mod");
    let game = root.join("game");
    let output = root.join("mod");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "GER = \"countries/Germany.txt\"\n",
    )
    .unwrap();

    let err = cmd_generate_mod(&[
        "--text".to_string(),
        "给德国加一个国策，完成后获得3个军工厂。".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "GER".to_string(),
        "--prefix".to_string(),
        "ger_demo".to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let focus_exists = output
        .join("common")
        .join("national_focus")
        .join("ger_demo_GER_focus.txt")
        .exists();
    let events_exists = output.join("events").join("ger_demo_events.txt").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("strict code index has no indexed effects"));
    assert!(!focus_exists);
    assert!(!events_exists);
}

#[test]
fn focus_layout_generates_ascii_english_ids_from_chinese_titles() {
    let layout = parse_focus_layout(
        "远东铁路委员会\n重启西伯利亚干线   互斥   开放太平洋贸易\n整编护路军   工业移民计划   港口自由区",
        "FER",
        "fer_rail",
    );

    let ids = layout
        .focuses
        .iter()
        .map(|focus| focus.id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(layout.tree_id, "fer_rail_FER_focus_tree");
    assert!(ids.contains(&"FER_far_east_railway_committee"));
    assert!(ids.contains(&"FER_reopen_siberian_mainline"));
    assert!(ids.contains(&"FER_open_pacific_trade"));
    assert!(ids.contains(&"FER_reorganize_railway_guard"));
    assert!(ids.contains(&"FER_industrial_migration_plan"));
    assert!(ids.contains(&"FER_port_free_zone"));
    for id in ids {
        assert!(id.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_'));
    }
}

#[test]
fn focus_layout_accepts_explicit_ai_id_hints() {
    let layout = parse_focus_layout(
        "远东铁路委员会 | far_east_railway_committee\n重启西伯利亚干线 [reopen_siberian_line]\n开放太平洋贸易 (id: pacific_trade)",
        "FER",
        "远东铁路",
    );

    assert_eq!(layout.tree_id, "focus_FER_focus_tree");
    assert_eq!(layout.focuses[0].title, "远东铁路委员会");
    assert_eq!(layout.focuses[0].id, "FER_far_east_railway_committee");
    assert_eq!(layout.focuses[1].id, "FER_reopen_siberian_line");
    assert_eq!(layout.focuses[2].id, "FER_pacific_trade");
}

#[test]
fn feature_cards_cover_documented_effect_shorthands() {
    let json = parse_decision_idea_cards_json(
        "民族精神：新经济政策复兴\n目标：SOV\n效果：稳定度+5%，建造速度+5%，消费品工厂-3%，战争正当化 = -10%\n移除：不可手动移除\n\n决议：整训舰队\n目标：ITA\n可用：战争中\n效果：海军经验+25，陆军经验+5，空军经验+5，获得民族精神 舰队整训，触发新闻 海军改革，军工+3",
        "SOV",
        "sov_nep",
    );

    assert!(json.contains("\"code\": \"production_speed_buildings_factor = 0.05\""));
    assert!(json.contains("\"code\": \"consumer_goods_factor = -0.03\""));
    assert!(json.contains("\"code\": \"justify_war_goal_time = -0.1\""));
    assert!(json.contains("\"code\": \"has_war = yes\""));
    assert!(json.contains("\"code\": \"navy_experience = 25\""));
    assert!(json.contains("\"code\": \"army_experience = 5\""));
    assert!(json.contains("\"code\": \"air_experience = 5\""));
    assert!(json.contains("\"code\": \"add_ideas = <idea id for 舰队整训>\""));
    assert!(json.contains("\"code\": \"news_event = { id = <event id for 海军改革> }\""));
    assert!(json.contains("\"schema\": \"hoi4skill.feature_cards.v1\""));
    assert!(json.contains("\"feature_blocking_safety_count\":"));
    assert!(json.contains(
        "\"code\": \"add_building_construction = { type = arms_factory level = <number> instant_build = yes }\""
    ));
}

#[test]
fn parse_feature_cards_json_marks_unresolved_suggestions_as_blocked() {
    let json = parse_decision_idea_cards_json(
        "决议：神秘工业动员\n目标：KOR\n效果：外星工厂+5",
        "KOR",
        "kor_ai",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"schema\": \"hoi4skill.feature_cards.v1\""));
    assert!(json.contains("\"feature_blocking_safety_count\": 2"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("\"requires_mapping\": true"));
    assert!(json.contains("raw_effect `外星工厂+5` must be mapped"));
}

#[test]
fn parse_cards_ignores_ai_markdown_noise_inside_cards() {
    let cards = parse_cards(
        "民族精神：工人自治委员会\n下面是按你的要求写的民族精神：\n```txt\n目标：CPC\n效果：稳定度＋5％\n```\n说明：以上不是本地化文案。\n描述：工人委员会正在重建基层组织。\n",
        &["决议", "民族精神"],
    );

    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].title, "工人自治委员会");
    assert_eq!(cards[0].fields.get("目标").map(String::as_str), Some("CPC"));
    assert_eq!(
        cards[0].fields.get("效果").map(String::as_str),
        Some("稳定度＋5％")
    );
    assert_eq!(
        cards[0].fields.get("描述").map(String::as_str),
        Some("工人委员会正在重建基层组织。")
    );
    assert!(!cards[0].fields.contains_key("说明"));
}

#[test]
fn feature_card_idea_ids_end_with_idea_suffix() {
    let cards = parse_cards(
        "民族精神：铁路主权破碎\n目标：FER\n效果：稳定度-5%\n\n决议：重整铁路局\n目标：FER\n效果：政治点+25",
        &["决议", "民族精神"],
    );
    let idea_id = feature_card_id(&cards[0], "fer_rail", "idea", 0);
    let decision_id = feature_card_id(&cards[1], "fer_rail", "decision", 1);
    let json = parse_decision_idea_cards_json(
        "民族精神：铁路主权破碎\n目标：FER\n效果：稳定度-5%",
        "FER",
        "fer_rail",
    );

    assert_eq!(idea_id, "fer_rail_spirit_0_idea");
    assert_eq!(decision_id, "fer_rail_decision_1");
    assert!(json.contains("\"id\": \"fer_rail_spirit_0_idea\""));
}

#[test]
fn country_localisation_template_groups_country_sections() {
    let map = parse_args(&[
        "--tag".to_string(),
        "FER".to_string(),
        "--name".to_string(),
        "远东铁路共和国".to_string(),
        "--prefix".to_string(),
        "fer_rail".to_string(),
        "--cosmetic-name".to_string(),
        "远东铁路委员会".to_string(),
        "--focus".to_string(),
        "FER_reopen_siberian_mainline=重启西伯利亚干线".to_string(),
        "--idea".to_string(),
        "FER_fragmented_railway_authority=分裂的铁路主权".to_string(),
        "--decision".to_string(),
        "fer_rail_reorganize_bureau=重整铁路局".to_string(),
        "--event".to_string(),
        "fer_rail.1=铁路委员会会议".to_string(),
        "--tech".to_string(),
        "FER_railway_logistics=铁路后勤学".to_string(),
        "--gui".to_string(),
        "FER_RAILWAY_STATUS=铁路状态".to_string(),
    ]);
    let template = country_localisation_template(&map, "FER", "远东铁路共和国", "fer_rail");

    assert!(template.starts_with('\u{feff}'));
    assert!(template.contains("# ===== 国家 tag / 国家名 ====="));
    assert!(template.contains("FER:0 \"远东铁路共和国\""));
    assert!(template.contains("# ===== 国家 cosmetic 名 ====="));
    assert!(template.contains("FER_fer_rail_cosmetic:0 \"远东铁路委员会\""));
    assert!(template.contains("# ===== 国策树 ====="));
    assert!(template.contains("FER_reopen_siberian_mainline:0 \"重启西伯利亚干线\""));
    assert!(template.contains("# ===== 民族精神 ====="));
    assert!(template.contains("FER_fragmented_railway_authority_idea:0 \"分裂的铁路主权\""));
    assert!(template.contains("# ===== 决议 ====="));
    assert!(template.contains("# ===== 事件 ====="));
    assert!(template.contains("fer_rail.1.t:0 \"铁路委员会会议\""));
    assert!(template.contains("# ===== 独有特殊科技 ====="));
    assert!(template.contains("FER_railway_logistics:0 \"铁路后勤学\""));
    assert!(template.contains("# ===== 特殊 GUI ====="));
    assert!(template.contains("FER_RAILWAY_STATUS:0 \"铁路状态\""));
}

#[test]
fn single_line_sprite_type_keeps_texturefile() {
    let text = r#"spriteType = { name = "GFX_single_line_icon" texturefile = "gfx/interface/test_icon.png" }"#;
    let blocks = blocks_named(text, "spriteType");

    assert_eq!(blocks.len(), 1);
    assert_eq!(
        block_assignment(&blocks[0], "name").as_deref(),
        Some("GFX_single_line_icon")
    );
    assert_eq!(
        block_assignment(&blocks[0], "texturefile").as_deref(),
        Some("gfx/interface/test_icon.png")
    );
}

#[test]
fn blocks_named_ignores_quoted_and_commented_block_syntax() {
    let text = r#"
        completion_reward = {
            create_unit = {
                division = "start_experience_factor = 0.8 {"
            }
            hidden_effect = { real_effect = yes }
        }
        text = "completion_reward = { fake_effect = yes }"
        # completion_reward = { commented_effect = yes }
    "#;
    let blocks = blocks_named(text, "completion_reward");

    assert_eq!(blocks.len(), 1);
    assert!(blocks[0].contains("real_effect = yes"));
    assert!(!blocks[0].contains("fake_effect = yes"));
    assert!(!blocks[0].contains("commented_effect = yes"));
}

#[test]
fn direct_child_blocks_keeps_variable_array_scope_as_one_key() {
    let blocks = direct_child_blocks(
        "var:global.TNO_Espionage_Countries^RegionID = { add_stability = 0.1 }",
    );

    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].0, "var:global.TNO_Espionage_Countries^RegionID");
}

#[test]
fn direct_assignment_keys_skips_embedded_assignments_in_quoted_values() {
    let keys = direct_assignment_keys(
        r#"division = "division_template = \"Volkssturm\" start_experience_factor = 0.8" owner = ROOT"#,
    );

    assert_eq!(keys, vec!["division", "owner"]);
}

#[test]
fn register_gfx_icons_writes_all_ui_sprite_categories() {
    let root = unique_temp_dir("register-gfx-all");
    let image_root = root.join("gfx").join("interface");
    fs::create_dir_all(image_root.join("goals")).unwrap();
    fs::write(image_root.join("goals").join("sov_factory.png"), b"").unwrap();
    fs::write(image_root.join("goals").join("重建东南.dds"), b"").unwrap();

    let categories = parse_gfx_registration_categories(Some("all")).unwrap();
    let report = register_gfx_icons(&root, "sov_nep", &categories).unwrap();
    let dynamic = root.join("interface").join("sov_nep_dynamic_icons.gfx");
    let goals = root.join("interface").join("sov_nep_goals.gfx");
    let goals_shine = root.join("interface").join("sov_nep_goals_shine.gfx");
    let focus_idea = root.join("interface").join("sov_nep_focus_idea_icons.gfx");
    let event = root.join("interface").join("sov_nep_event_pictures.gfx");
    let decision = root.join("interface").join("sov_nep_decision_pictures.gfx");

    assert_eq!(report.assets_scanned, 2);
    assert_eq!(report.entries.len(), 14);
    assert_eq!(report.changed_files.len(), 7);
    assert!(read_utf8_lossy(&dynamic)
        .unwrap()
        .contains(r#"name = "GFX_sov_nep_goals_sov_factory""#));
    assert!(read_utf8_lossy(&dynamic)
        .unwrap()
        .contains(r#"name = "GFX_sov_nep_goals_rebuild_southeast""#));
    assert!(read_utf8_lossy(&goals).unwrap().contains("SpriteType = {"));
    assert!(read_utf8_lossy(&goals)
        .unwrap()
        .contains(r#"name = "GFX_goal_sov_nep_goals_sov_factory""#));
    assert!(read_utf8_lossy(&goals_shine)
        .unwrap()
        .contains(r#"name = "GFX_goal_sov_nep_goals_sov_factory_shine""#));
    assert!(read_utf8_lossy(&goals_shine)
        .unwrap()
        .contains(r#"effectFile = "gfx/FX/buttonstate.lua""#));
    assert!(read_utf8_lossy(&goals_shine)
        .unwrap()
        .contains("legacy_lazy_load = no"));
    assert!(read_utf8_lossy(&goals_shine)
        .unwrap()
        .contains("animationrotation = -90.0"));
    assert!(read_utf8_lossy(&goals_shine)
        .unwrap()
        .contains("animationrotation = 90.0"));
    assert!(read_utf8_lossy(&focus_idea)
        .unwrap()
        .contains(r#"name = "GFX_idea_sov_nep_goals_sov_factory""#));
    assert!(read_utf8_lossy(&focus_idea)
        .unwrap()
        .contains("spriteType = {"));
    assert!(read_utf8_lossy(&event)
        .unwrap()
        .contains(r#"name = "GFX_report_event_sov_nep_goals_sov_factory""#));
    let decision_text = read_utf8_lossy(&decision).unwrap();
    assert!(decision_text.contains(r#"name = "GFX_decision_sov_nep_goals_sov_factory""#));
    assert!(decision_text.contains(r#"name = "GFX_decision_category_sov_nep_goals_sov_factory""#));

    let renamed = image_root.join("goals").join("rebuild_southeast.dds");
    assert!(renamed.exists());
    assert!(!image_root.join("goals").join("重建东南.dds").exists());
    let renamed_entry = report
        .entries
        .iter()
        .find(|entry| entry.texturefile == "gfx/interface/goals/rebuild_southeast.dds")
        .unwrap();
    assert_eq!(
        renamed_entry.original_texturefile.as_deref(),
        Some("gfx/interface/goals/重建东南.dds")
    );
    assert_eq!(renamed_entry.english_file_name, "rebuild_southeast.dds");
    assert!(renamed_entry.remark.contains("自动翻译中文文件名"));
    let english_entry = report
        .entries
        .iter()
        .find(|entry| entry.texturefile == "gfx/interface/goals/sov_factory.png")
        .unwrap();
    assert!(english_entry.original_texturefile.is_none());
    assert_eq!(english_entry.english_file_name, "sov_factory.png");

    let rerun = register_gfx_icons(&root, "sov_nep", &categories).unwrap();
    assert!(rerun.changed_files.is_empty());
    assert!(rerun.entries.iter().all(|entry| entry.status == "existing"));

    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn register_gui_asset_blocks_without_user_approval_or_texture_file() {
    let root = unique_temp_dir("register-gui-asset-blocked");
    let output = root.join("gui_asset_registration.json");
    fs::create_dir_all(root.join("interface")).unwrap();

    let err = cmd_register_gui_asset(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_test_gui_button".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/gui/test_button.dds".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!root
        .join("interface")
        .join("generated_gui_assets.gfx")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "register-gui-asset did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_asset_registration.v1\""));
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("gui_asset_registration_requires_user_approval"));
    assert!(report.contains("gui_texturefile_missing:gfx/interface/gui/test_button.dds"));
    assert!(report.contains("\"written_to_mod\": false"));
}

#[test]
fn register_gui_asset_blocks_unreadable_or_nontransparent_texture() {
    let root = unique_temp_dir("register-gui-asset-bad-image");
    let texture = root
        .join("gfx")
        .join("interface")
        .join("gui")
        .join("bad_button.dds");
    let output = root.join("gui_asset_registration.json");
    fs::create_dir_all(texture.parent().unwrap()).unwrap();
    fs::write(&texture, b"dds placeholder").unwrap();

    let err = cmd_register_gui_asset(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_bad_gui_button".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/gui/bad_button.dds".to_string(),
        "--approve-new-asset".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!root
        .join("interface")
        .join("generated_gui_assets.gfx")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "register-gui-asset did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("gui_texture_probe_failed:gfx/interface/gui/bad_button.dds"));
    assert!(report.contains("\"image_probe\": null"));
    assert!(report.contains("\"written_to_mod\": false"));
}

#[test]
fn register_gui_asset_blocks_dimension_mismatch() {
    let root = unique_temp_dir("register-gui-asset-dimension-mismatch");
    let texture = root
        .join("gfx")
        .join("interface")
        .join("gui")
        .join("wrong_size_button.png");
    let output = root.join("gui_asset_registration.json");
    fs::create_dir_all(texture.parent().unwrap()).unwrap();
    fs::write(&texture, minimal_png_header_rgba(80, 30)).unwrap();

    let err = cmd_register_gui_asset(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_wrong_size_button".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/gui/wrong_size_button.png".to_string(),
        "--dimensions".to_string(),
        "123x34".to_string(),
        "--approve-new-asset".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!root
        .join("interface")
        .join("generated_gui_assets.gfx")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "register-gui-asset did not pass");
    assert!(report.contains("gui_texture_dimension_mismatch:gfx/interface/gui/wrong_size_button.png:expected_123x34:actual_80x30"));
    assert!(report.contains("\"expected_dimensions\": {\"width\": 123, \"height\": 34}"));
    assert!(report.contains("\"dimension_check\": \"failed_expected_dimensions\""));
    assert!(report.contains("\"written_to_mod\": false"));
}

#[test]
fn register_gui_asset_writes_authorized_existing_texture_registration() {
    let root = unique_temp_dir("register-gui-asset-success");
    let texture = root
        .join("gfx")
        .join("interface")
        .join("gui")
        .join("test_button.png");
    let output = root.join("gui_asset_registration.json");
    fs::create_dir_all(texture.parent().unwrap()).unwrap();
    fs::write(&texture, minimal_png_header_rgba(123, 34)).unwrap();

    cmd_register_gui_asset(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_test_gui_button".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/gui/test_button.png".to_string(),
        "--dimensions".to_string(),
        "123x34".to_string(),
        "--approve-new-asset".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let gfx_path = root.join("interface").join("generated_gui_assets.gfx");
    let gfx = read_utf8_lossy(&gfx_path).unwrap();

    cmd_register_gui_asset(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_test_gui_button".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/gui/test_button.png".to_string(),
        "--approve-new-asset".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    let rerun_gfx = read_utf8_lossy(&gfx_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"registered\""));
    assert!(report.contains("\"written_to_mod\": true"));
    assert!(report.contains("\"transparent_background_required\": true"));
    assert!(report.contains("\"image_probe\": {\"format\": \"png\", \"width\": 123, \"height\": 34, \"alpha_capable\": true}"));
    assert!(report.contains("\"expected_dimensions\": {\"width\": 123, \"height\": 34}"));
    assert!(report.contains("\"dimension_check\": \"passed_expected_dimensions\""));
    assert!(gfx.contains("spriteTypes = {"));
    assert!(gfx.contains("name = \"GFX_test_gui_button\""));
    assert!(gfx.contains("texturefile = \"gfx/interface/gui/test_button.png\""));
    assert_eq!(gfx.matches("name = \"GFX_test_gui_button\"").count(), 1);
    assert_eq!(gfx, rerun_gfx);
}

pub(super) fn minimal_png_header_rgba(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.push(8);
    bytes.push(6);
    bytes.push(0);
    bytes.push(0);
    bytes.push(0);
    bytes.extend_from_slice(&0u32.to_be_bytes());
    bytes
}

pub(super) fn write_test_png_rgba(path: &Path, width: u32, height: u32, rgba: &[u8]) {
    let file = fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
}

pub(super) fn write_test_rgb_image_format(path: &Path, format: image::ImageFormat) {
    let image = image::RgbImage::from_fn(5, 3, |x, y| {
        if (x + y) % 2 == 0 {
            image::Rgb([220, 30, 40])
        } else {
            image::Rgb([20, 30, 40])
        }
    });
    image.save_with_format(path, format).unwrap();
}

#[test]
fn register_gfx_icons_skips_untranslated_chinese_filename() {
    let root = unique_temp_dir("register-gfx-untranslated");
    let image_root = root.join("gfx").join("interface").join("goals");
    fs::create_dir_all(&image_root).unwrap();
    let unknown = image_root.join("龘.dds");
    fs::write(&unknown, b"").unwrap();

    let categories = parse_gfx_registration_categories(Some("focus")).unwrap();
    let report = register_gfx_icons(&root, "sov_nep", &categories).unwrap();
    let json = gfx_registration_report_json(&report);

    assert_eq!(report.assets_scanned, 1);
    assert!(report.entries.is_empty());
    assert_eq!(report.skipped_assets.len(), 1);
    assert_eq!(
        report.skipped_assets[0].texturefile,
        "gfx/interface/goals/龘.dds"
    );
    assert!(report.skipped_assets[0]
        .reason
        .contains("cannot translate image filename"));
    assert!(report.skipped_assets[0]
        .required_action
        .contains("未注册 sprite"));
    assert!(json.contains("\"schema\": \"hoi4skill.gfx_registration.v1\""));
    assert!(json.contains("\"assets_skipped\": 1"));
    assert!(json.contains("\"skipped_assets\""));
    assert!(unknown.exists());
    assert!(!root.join("interface").join("sov_nep_goals.gfx").exists());

    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn register_gfx_icons_reverse_lookups_and_renames_name_conflicts() {
    let root = unique_temp_dir("register-gfx-conflict");
    fs::create_dir_all(root.join("gfx").join("interface").join("goals")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("gfx")
            .join("interface")
            .join("goals")
            .join("factory.png"),
        b"",
    )
    .unwrap();
    fs::write(
        root.join("interface").join("legacy.gfx"),
        r#"spriteTypes = {
	spriteType = { name = "GFX_legacy_factory" texturefile = "gfx/interface/goals/factory.png" }
	spriteType = { name = "GFX_goal_sov_nep_goals_factory" texturefile = "gfx/interface/goals/other.png" }
}
"#,
    )
    .unwrap();

    let categories = parse_gfx_registration_categories(Some("focus")).unwrap();
    let report = register_gfx_icons(&root, "sov_nep", &categories).unwrap();
    let entry = report
        .entries
        .iter()
        .find(|entry| entry.category == "focus")
        .unwrap();

    assert_eq!(entry.status, "renamed");
    assert_eq!(entry.sprite_name, "GFX_goal_sov_nep_goals_factory_2");
    assert!(entry
        .existing_names
        .contains(&"GFX_legacy_factory".to_string()));
    assert!(entry
        .conflict
        .as_deref()
        .unwrap_or("")
        .contains("other.png"));
    assert!(
        read_utf8_lossy(&root.join("interface").join("sov_nep_goals.gfx"))
            .unwrap()
            .contains(r#"name = "GFX_goal_sov_nep_goals_factory_2""#)
    );

    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn block_scanner_ignores_plain_words_before_real_blocks() {
    let text = "# Generated national focus tree by hoi4skill\nfocus_tree = {\n\tid = tree_id\n\tfocus = { id = real_focus }\n}\n";
    let blocks = blocks_named(text, "focus");

    assert_eq!(blocks.len(), 1);
    assert_eq!(
        block_assignment(&blocks[0], "id").as_deref(),
        Some("real_focus")
    );
}

#[test]
fn block_scanner_handles_multibyte_text_before_closing_brace() {
    let text = "focus = {\n\tid = CPC_real\n\t# 解放两广\n\tdesc = \"群众路线\"\n}\nfocus = { id = CPC_next }\n";
    let blocks = blocks_named(text, "focus");

    assert_eq!(blocks.len(), 2);
    assert_eq!(
        block_assignment(&blocks[0], "id").as_deref(),
        Some("CPC_real")
    );
    assert_eq!(
        block_assignment(&blocks[1], "id").as_deref(),
        Some("CPC_next")
    );
}

#[test]
fn named_gfx_type_blocks_cover_all_named_resource_types() {
    let text = "spriteTypes = {\n spriteType = { name = \"GFX_lower\" texturefile = \"gfx/interface/lower.png\" }\n SpriteType = { name = \"GFX_upper\" texturefile = \"gfx/interface/upper.png\" }\n corneredTileSpriteType = { name = \"GFX_corner\" textureFile = \"gfx/interface/corner.dds\" }\n frameAnimatedSpriteType = { name = \"GFX_frame\" texturefile = \"gfx/interface/frame.dds\" }\n progressBarType = { name = \"GFX_progress\" }\n progressbartype = { name = \"GFX_legacy_progress\" textureFile1 = \"gfx/interface/progress.dds\" }\n circularProgressBarType = { name = \"GFX_circular\" }\n maskedShieldType = { name = \"GFX_shield\" }\n textSpriteType = { name = \"GFX_text\" texturefile = \"gfx/interface/text.dds\" }\n}\n";
    let blocks = named_gfx_type_blocks(text);
    let mut names = blocks
        .iter()
        .filter_map(|block| block_assignment(block, "name"))
        .collect::<Vec<_>>();
    names.sort();

    assert_eq!(
        names,
        vec![
            "GFX_circular".to_string(),
            "GFX_corner".to_string(),
            "GFX_frame".to_string(),
            "GFX_legacy_progress".to_string(),
            "GFX_lower".to_string(),
            "GFX_progress".to_string(),
            "GFX_shield".to_string(),
            "GFX_text".to_string(),
            "GFX_upper".to_string(),
        ]
    );
    let textured = textured_gfx_type_blocks(text);
    assert_eq!(textured.len(), 5);
    assert!(textured
        .iter()
        .any(|block| gfx_texturefile_assignment(block).as_deref()
            == Some("gfx/interface/corner.dds")));
}

#[test]
fn set_technology_popup_metadata_is_not_indexed_as_a_technology() {
    let path = Path::new("M:\\mod\\events\\test.txt");
    let mut refs = GameDataRefs::default();
    collect_game_data_refs(
        path,
        "set_technology = { infantry_weapons = 1 popup = no mystery_tech = 1 }",
        &mut refs,
    );

    assert!(refs.technologies.contains_key("infantry_weapons"));
    assert!(refs.technologies.contains_key("mystery_tech"));
    assert!(!refs.technologies.contains_key("popup"));
}

#[test]
fn validator_ignores_set_technology_popup_but_keeps_unknown_technology_errors() {
    let root = unique_temp_dir("validate-set-technology-popup");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Test\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("events/test.txt"),
        "add_namespace = tst\ncountry_event = { id = tst.1 is_triggered_only = yes immediate = { set_technology = { infantry_weapons = 1 popup = no mystery_tech = 1 } } }\n",
    )
    .unwrap();
    let mut index = GameIndex::default();
    index.technologies.insert("infantry_weapons".to_string());

    let reporter = validate_mod_with_options(
        &root,
        Some(&index),
        ValidationOptions {
            strict_code_index: true,
        },
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(!reporter
        .errors
        .iter()
        .any(|error| error.contains("technology popup")));
    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("technology mystery_tech")));
}

#[test]
fn render_sprite_type_block_uses_dynamic_gui_meter_template() {
    let block = render_sprite_type_block(
        "GFX_CPC_KMT_paranoia_meter",
        "gfx/interface/paranoia/CPC_KMT_paranoia_meter.dds",
        "paranoia meter",
        GfxSpriteRenderKind::DynamicGui,
    );

    assert!(block.contains("spriteType = {"));
    assert!(block.contains("legacy_lazy_load = no"));
    assert!(block.contains("noOfFrames = 21"));
    assert!(block.contains(r#"name = "GFX_CPC_KMT_paranoia_meter""#));
}

#[test]
fn apply_feature_cards_writes_decisions_ideas_and_localisation() {
    let root = unique_temp_dir("apply-feature-cards");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "决议：整训舰队\n目标：ITA\n分类：海军改革\n花费：50政治点\n冷却：30天\n可用：战争中\n效果：海军经验+25，军工+3\n描述：集中资源整训舰队。\n\n民族精神：舰队整训\n目标：ITA\n效果：稳定度+5%，战争支持+2%，政治点获取+5%\nllm：战争正当化 = -10%\n移除：不可手动移除\n描述：舰队整训正在提升国家动员能力。",
        &["决议", "民族精神"],
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "ITA", "ita_reform").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "ITA", "ita_reform").unwrap();

    let decisions = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("ita_reform_decisions.txt"),
    )
    .unwrap();
    let categories = fs::read_to_string(
        root.join("common")
            .join("decisions")
            .join("categories")
            .join("ita_reform_categories.txt"),
    )
    .unwrap();
    let ideas = fs::read_to_string(
        root.join("common")
            .join("ideas")
            .join("ita_reform_ideas.txt"),
    )
    .unwrap();
    let loc_path = target_localisation_path(&root, "ITA");
    let loc_bytes = fs::read(&loc_path).unwrap();
    let loc = String::from_utf8_lossy(&loc_bytes);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 4);
    assert!(changed_again.is_empty());
    assert!(categories.contains("ita_reform_category_0"));
    assert!(decisions.contains("ita_reform_decision_0"));
    assert!(decisions.contains("cost = 50"));
    assert!(decisions.contains("days_remove = 30"));
    assert!(decisions.contains("has_war = yes"));
    assert!(decisions.contains("navy_experience = 25"));
    assert!(decisions.contains("type = arms_factory level = 3"));
    assert!(ideas.contains("ita_reform_spirit_1_idea"));
    assert!(ideas.contains("stability_factor = 0.05"));
    assert!(ideas.contains("war_support_factor = 0.02"));
    assert!(ideas.contains("political_power_factor = 0.05"));
    assert!(ideas.contains("justify_war_goal_time = -0.1"));
    assert!(ideas.contains("removal_cost = -1"));
    assert!(loc_bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert!(loc.contains("ita_reform_decision_0:0 \"整训舰队\""));
    assert!(loc.contains("ita_reform_spirit_1_idea:0 \"舰队整训\""));
}

#[test]
fn apply_feature_cards_reuses_existing_decision_category() {
    let root = unique_temp_dir("apply-feature-cards-existing-category");
    let category_dir = root.join("common").join("decisions").join("categories");
    let decision_dir = root.join("common").join("decisions");
    let loc_dir = root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&category_dir).unwrap();
    fs::create_dir_all(&decision_dir).unwrap();
    fs::create_dir_all(&loc_dir).unwrap();
    fs::write(
        category_dir.join("ita_categories.txt"),
        "ita_navy_category = {\n\tallowed = { original_tag = ITA }\n\tvisible = { tag = ITA }\n\tvisible_when_empty = yes\n}\n",
    )
    .unwrap();
    let existing_decisions_path = decision_dir.join("ita_existing_decisions.txt");
    fs::write(
        &existing_decisions_path,
        "ita_navy_category = {\n\tITA_old_decision = {\n\t\ticon = generic_political_discourse\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        loc_dir.join("ita_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n  ita_navy_category:0 \"海军改革\"\n",
    )
    .unwrap();
    let cards = parse_cards(
        "决议：整训舰队\n目标：ITA\n分类：海军改革\n花费：50政治点\n效果：海军经验+25",
        &["决议"],
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "ITA", "ita_reform").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "ITA", "ita_reform").unwrap();

    let existing_decisions = fs::read_to_string(&existing_decisions_path).unwrap();
    let generated_categories = category_dir.join("ita_reform_categories.txt").exists();
    let generated_decisions = decision_dir.join("ita_reform_decisions.txt").exists();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "ITA")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&existing_decisions_path));
    assert!(changed_again.is_empty());
    assert!(!generated_categories);
    assert!(!generated_decisions);
    assert_eq!(
        existing_decisions.matches("ita_navy_category = {").count(),
        1
    );
    assert!(existing_decisions.contains("ITA_old_decision"));
    assert!(existing_decisions.contains("ita_reform_decision_0"));
    assert!(existing_decisions.contains("navy_experience = 25"));
    assert!(loc.contains("ita_reform_decision_0:0 \"整训舰队\""));
}

#[test]
fn apply_feature_cards_reuses_explicit_decision_category_id() {
    let root = unique_temp_dir("apply-feature-cards-explicit-category-id");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "决议：召开支部整风会\n目标：CPC\n分类：CPC_war\n条件：tag = CPC\n效果：政治点+25\n描述：统一干部组织纪律。",
        &["决议"],
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "CPC", "cpc_rectification").unwrap();
    let changed_again =
        apply_feature_cards_to_mod(&root, &cards, "CPC", "cpc_rectification").unwrap();

    let decisions_path = root
        .join("common")
        .join("decisions")
        .join("cpc_rectification_decisions.txt");
    let decisions = fs::read_to_string(&decisions_path).unwrap();
    let generated_categories = root
        .join("common")
        .join("decisions")
        .join("categories")
        .join("cpc_rectification_categories.txt")
        .exists();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&decisions_path));
    assert!(changed_again.is_empty());
    assert!(!generated_categories);
    assert!(decisions.contains("CPC_war = {"));
    assert!(!decisions.contains("cpc_rectification_cpc_war"));
    assert!(decisions.contains("tag = CPC"));
    assert!(decisions.contains("add_political_power = 25"));
    assert!(loc.contains("cpc_rectification_decision_0:0 \"召开支部整风会\""));
    assert!(!loc.contains("cpc_rectification_cpc_war"));
}

#[test]
fn strict_feature_card_gate_rejects_unindexed_decision_category_id() {
    let cards = parse_cards(
        "决议：召开支部整风会\n目标：CPC\n分类：CPC_wae\n条件：tag = CPC\n效果：政治点+25",
        &["决议"],
    );
    let mut index = GameIndex::default();
    index.country_tags.insert("CPC".to_string());
    index.effects.insert("add_political_power".to_string());
    index.triggers.insert("tag".to_string());
    index.decision_categories.insert("CPC_war".to_string());

    let err = enforce_strict_feature_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        "CPC",
        "cpc_rectification",
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("unindexed decision category"));
    assert!(err.contains("CPC_wae"));
    assert!(err.contains("CPC_war"));
}

#[test]
fn apply_feature_cards_reuses_target_idea_file() {
    let root = unique_temp_dir("apply-feature-cards-existing-idea-file");
    let ideas_dir = root.join("common").join("ideas");
    fs::create_dir_all(&ideas_dir).unwrap();
    let cpc_ideas = ideas_dir.join("cpc.txt");
    fs::write(
        &cpc_ideas,
        "ideas = {\n\tcountry = {\n\t\tCPC_old_spirit = {\n\t\t\tpicture = GFX_idea_old\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        ideas_dir.join("_Ministers_ideas.txt"),
        "ideas = { country = { CPC_minister_idea = { picture = GFX_idea_bad } } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "民族精神：工人自治委员会\n目标：CPC\n效果：稳定度+5%\n移除：不可手动移除",
        &["决议", "民族精神"],
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "CPC", "cpc_reform").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "CPC", "cpc_reform").unwrap();

    let cpc_text = fs::read_to_string(&cpc_ideas).unwrap();
    let ministers_text = fs::read_to_string(ideas_dir.join("_Ministers_ideas.txt")).unwrap();
    let generated_ideas = ideas_dir.join("cpc_reform_ideas.txt").exists();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&cpc_ideas));
    assert!(changed_again.is_empty());
    assert!(!generated_ideas);
    assert!(cpc_text.contains("CPC_old_spirit"));
    assert!(cpc_text.contains("cpc_reform_spirit_0_idea"));
    assert!(cpc_text.contains("stability_factor = 0.05"));
    assert!(cpc_text.contains("removal_cost = -1"));
    assert!(!ministers_text.contains("cpc_reform_spirit_0_idea"));
    assert!(loc.contains("cpc_reform_spirit_0_idea:0 \"工人自治委员会\""));
}

#[test]
fn feature_cards_parse_technology_and_gui_cards() {
    let json = parse_decision_idea_cards_json(
        "独有科技：铁路调度算法\n目标：FER\n分类：engineering\n描述：铁路调度进入新的自动化阶段。\n\n特殊GUI：铁路运力面板\n目标：FER\n用途：显示铁路运力、军列占用和瓶颈州。",
        "FER",
        "fer_rail",
    );

    assert!(json.contains("\"type\": \"technology\""));
    assert!(json.contains("\"id\": \"fer_rail_technology_0_tech\""));
    assert!(json.contains("common/technologies/fer_rail_technologies.txt"));
    assert!(json.contains("\"type\": \"gui\""));
    assert!(json.contains("\"id\": \"fer_rail_gui_1_gui\""));
    assert!(json.contains("common/scripted_guis/fer_rail_scripted_guis.txt"));
    assert!(json.contains("interface/fer_rail.gui"));
}

#[test]
fn apply_feature_cards_writes_technology_and_gui_skeletons() {
    let root = unique_temp_dir("apply-feature-cards-tech-gui");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Tech GUI Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let cards = parse_cards(
        "独有科技：铁路调度算法\n目标：FER\n分类：engineering\n年份：1938\n研究花费：2\n效果：补给效率+5%\n描述：铁路调度进入新的自动化阶段。\n\n特殊GUI：铁路运力面板\n目标：FER\n用途：显示铁路运力、军列占用和瓶颈州。",
        FEATURE_CARD_HEADERS,
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();
    let validation = validate_mod(&root, None).unwrap();

    let tech = fs::read_to_string(
        root.join("common")
            .join("technologies")
            .join("fer_rail_technologies.txt"),
    )
    .unwrap();
    let scripted_gui = fs::read_to_string(
        root.join("common")
            .join("scripted_guis")
            .join("fer_rail_scripted_guis.txt"),
    )
    .unwrap();
    let gui = fs::read_to_string(root.join("interface").join("fer_rail.gui")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "FER")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 4);
    assert!(changed_again.is_empty());
    assert!(validation.errors.is_empty());
    assert!(tech.contains("technologies = {"));
    assert!(tech.contains("fer_rail_technology_0_tech = {"));
    assert!(tech.contains("research_cost = 2"));
    assert!(tech.contains("start_year = 1938"));
    assert!(tech.contains("engineering"));
    assert!(scripted_gui.contains("scripted_gui = {"));
    assert!(scripted_gui.contains("fer_rail_gui_1_gui = {"));
    assert!(scripted_gui.contains("window_name = \"fer_rail_gui_1_gui_window\""));
    assert!(scripted_gui.contains("tag = FER"));
    assert!(gui.contains("guiTypes = {"));
    assert!(gui.contains("containerWindowType = {"));
    assert!(gui.contains("name = \"fer_rail_gui_1_gui_window\""));
    assert!(loc.contains("fer_rail_technology_0_tech:0 \"铁路调度算法\""));
    assert!(loc.contains("fer_rail_gui_1_gui:0 \"铁路运力面板\""));
}

#[test]
fn feature_cards_parse_scripted_effect_and_trigger_cards() {
    let json = parse_decision_idea_cards_json(
        "脚本效果：铁路瓶颈修复\n范围：州\n效果：军工+2\n\n脚本触发：战时铁路管制可用\n条件：战争中",
        "FER",
        "fer_rail",
    );

    assert!(json.contains("\"type\": \"scripted_effect\""));
    assert!(json.contains("\"id\": \"fer_rail_scripted_effect_0_effect\""));
    assert!(json.contains("common/scripted_effects/fer_rail_scripted_effects.txt"));
    assert!(json.contains("\"kind\": \"scripted_effect\""));
    assert!(json.contains(
        "add_building_construction = { type = arms_factory level = 2 instant_build = yes }"
    ));
    assert!(json.contains("\"type\": \"scripted_trigger\""));
    assert!(json.contains("\"id\": \"fer_rail_scripted_trigger_1_trigger\""));
    assert!(json.contains("common/scripted_triggers/fer_rail_scripted_triggers.txt"));
    assert!(json.contains("\"kind\": \"scripted_trigger\""));
    assert!(json.contains("has_war = yes"));
}

#[test]
fn apply_feature_cards_writes_scripted_helpers() {
    let root = unique_temp_dir("apply-feature-cards-scripted-helpers");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "脚本效果：铁路瓶颈修复\n范围：州\n效果：军工+2\n\n脚本触发：战时铁路管制可用\n条件：战争中",
        FEATURE_CARD_HEADERS,
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();

    let scripted_effects = fs::read_to_string(
        root.join("common")
            .join("scripted_effects")
            .join("fer_rail_scripted_effects.txt"),
    )
    .unwrap();
    let scripted_triggers = fs::read_to_string(
        root.join("common")
            .join("scripted_triggers")
            .join("fer_rail_scripted_triggers.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed_again.is_empty());
    assert!(scripted_effects.contains("fer_rail_scripted_effect_0_effect = {"));
    assert!(scripted_effects.contains("# scope = state"));
    assert!(scripted_effects.contains("type = arms_factory level = 2"));
    assert!(!scripted_effects.contains("random_owned_controlled_state"));
    assert!(scripted_triggers.contains("fer_rail_scripted_trigger_1_trigger = {"));
    assert!(scripted_triggers.contains("has_war = yes"));
}

#[test]
fn feature_cards_parse_state_effect_cards() {
    let json = parse_decision_idea_cards_json(
        "州效果：莫斯科工业修复\n州ID：64\n目标：FER\n建筑：军工+2，基础设施+1\n资源：钢+8，铝+2\n核心：FER",
        "FER",
        "fer_rail",
    );

    assert!(json.contains("\"type\": \"state_effect\""));
    assert!(json.contains("\"id\": \"fer_rail_state_effect_0_state_effect\""));
    assert!(json.contains("common/scripted_effects/fer_rail_state_effects.txt"));
    assert!(json.contains("64 = {"));
    assert!(json.contains("type = arms_factory level = 2"));
    assert!(json.contains("type = infrastructure level = 1"));
    assert!(json.contains("add_resource = { type = steel amount = 8 }"));
    assert!(json.contains("add_resource = { type = aluminium amount = 2 }"));
    assert!(json.contains("add_core_of = FER"));
}

#[test]
fn apply_feature_cards_writes_state_effect_helpers() {
    let root = unique_temp_dir("apply-feature-cards-state-effects");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"State Effect Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let cards = parse_cards(
        "州效果：莫斯科工业修复\n州ID：64\n目标：FER\n建筑：军工+2，基础设施+1\n资源：钢+8，铝+2\n核心：FER",
        FEATURE_CARD_HEADERS,
    );

    let changed = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();
    let changed_again = apply_feature_cards_to_mod(&root, &cards, "FER", "fer_rail").unwrap();
    let validation = validate_mod(&root, None).unwrap();
    let state_effects = fs::read_to_string(
        root.join("common")
            .join("scripted_effects")
            .join("fer_rail_state_effects.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 1);
    assert!(changed_again.is_empty());
    assert!(validation.errors.is_empty());
    assert!(state_effects.contains("fer_rail_state_effect_0_state_effect = {"));
    assert!(state_effects.contains("# state_id = 64"));
    assert!(state_effects.contains("\t64 = {"));
    assert!(state_effects.contains("type = arms_factory level = 2"));
    assert!(state_effects.contains("type = infrastructure level = 1"));
    assert!(state_effects.contains("add_resource = { type = steel amount = 8 }"));
    assert!(state_effects.contains("add_resource = { type = aluminium amount = 2 }"));
    assert!(state_effects.contains("add_core_of = FER"));
}

#[test]
fn event_cards_include_hidden_effects_and_ai_chance() {
    let json = parse_event_cards_json(
        "事件：新经济政策的未来\n类型：新闻事件\n选项A：继续试验\n效果A：政治点+50\n隐藏效果A：设置旗标 nep_hidden\nAI权重A：75",
        "SOV",
        "sov_nep",
    );

    assert!(json.contains("\"hidden_effects\": \"设置旗标 nep_hidden\""));
    assert!(json.contains("\"ai_chance\": \"75\""));
    assert!(json.contains("\"kind\": \"event_script\""));
    assert!(json.contains("add_namespace = sov_nep\\n\\nnews_event ="));
}

#[test]
fn event_cards_include_option_trigger_conditions_in_json_safety() {
    let json = parse_event_cards_json(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续\n选项A条件：战争中\n效果A：政治点+25",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"trigger\": \"战争中\""));
    assert!(json.contains("has_war = yes"));
    assert!(json.contains("\"final_code_allowed\": true"));
    assert!(json.contains("\"status\": \"verified_shape\""));
    assert!(!json.contains("a_tiao_jian"));
}

#[test]
fn event_cards_include_option_tooltips_in_json_and_localisation_keys() {
    let json = parse_event_cards_json(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续\n提示A：该选项会推动战时委员会扩大权力。\n效果A：政治点+25",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"tooltip\": \"该选项会推动战时委员会扩大权力。\""));
    assert!(json.contains("sov_ai.1.a.tt"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_include_option_effect_tooltip_in_json_safety() {
    let json = parse_event_cards_json(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：展示但不执行\n效果预览A：政治点+25\n效果A：稳定度+1%",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"effect_tooltip_effects\": \"政治点+25\""));
    assert!(json.contains("add_political_power = 25"));
    assert!(json.contains("add_stability = 0.01"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_include_timeout_days_in_json_suggestions() {
    let json = parse_event_cards_json(
        "事件：最后通牒\n目标：SOV\n命名空间：sov_ai\n限时：6天\n选项A：接受\n效果A：政治点+25",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"限时\": \"6天\""));
    assert!(json.contains("\"kind\": \"event_timeout\""));
    assert!(json.contains("timeout_days = 6"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_include_after_effects_in_json_safety() {
    let json = parse_event_cards_json(
        "事件：战后清理\n目标：SOV\n命名空间：sov_ai\n收尾效果：政治点+25\n收尾隐藏效果：稳定度+1%\n选项A：继续",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"收尾效果\": \"政治点+25\""));
    assert!(json.contains("\"收尾隐藏效果\": \"稳定度+1%\""));
    assert!(json.contains("add_political_power = 25"));
    assert!(json.contains("add_stability = 0.01"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn parse_event_cards_json_marks_unresolved_suggestions_as_blocked() {
    let json = parse_event_cards_json(
        "事件：未知动员\n目标：SOV\n命名空间：sov_ai\n触发：神秘局势\n选项A：继续\n效果A：外星能量+50",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("\"requires_mapping\": true"));
    assert!(json.contains("raw_trigger `神秘局势` must be mapped"));
    assert!(json.contains("raw_effect `外星能量+50` must be mapped"));
}

#[test]
fn parse_event_cards_blocks_event_like_text_without_event_header() {
    let json = parse_event_cards_json(
        "标题：陈独秀归来\n目标：CPC\n命名空间：cpc_chain\n选项A：召开扩大会议\n后续事件A：cpc_chain.17",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"features\": [\n\n  ]"));
    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_option_c_text_without_event_header() {
    let json = parse_event_cards_json(
        "标题：陈独秀归来\n目标：CPC\n命名空间：cpc_chain\n选项C：推迟讨论\n后续事件C：组织路线复议",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_mean_time_text_without_event_header() {
    let json = parse_event_cards_json("平均发生时间：30天\n选项A：继续", "CPC", "cpc_chain");

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_option_trigger_text_without_event_header() {
    let json = parse_event_cards_json("选项A条件：战争中\n效果A：政治点+25", "CPC", "cpc_chain");

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_option_tooltip_text_without_event_header() {
    let json = parse_event_cards_json(
        "提示A：这个选择会触发后续争论。\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_after_text_without_event_header() {
    let json = parse_event_cards_json("收尾隐藏效果：政治点+25\n选项A：继续", "CPC", "cpc_chain");

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn parse_event_cards_blocks_timeout_text_without_event_header() {
    let json = parse_event_cards_json("限时：6天\n选项A：接受", "CPC", "cpc_chain");

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("no event cards were parsed"));
    assert!(json.contains("事件：&lt;标题&gt;") || json.contains("事件：<标题>"));
}

#[test]
fn strict_parse_event_cards_rejects_event_like_text_without_event_header() {
    let root = unique_temp_dir("strict-parse-event-like-without-header");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.txt");
    let output = root.join("events.json");
    fs::write(
        &input,
        "标题：陈独秀归来\n目标：CPC\n命名空间：cpc_chain\n选项A：召开扩大会议\n后续事件A：cpc_chain.17",
    )
    .unwrap();

    let err = cmd_parse_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("blocked malformed event cards"));
    assert!(err.contains("no event cards were parsed"));
    assert!(err.contains("事件：<标题>"));
    assert!(!output_exists);
}

#[test]
fn event_cards_number_ids_inside_each_namespace() {
    let json = parse_event_cards_json(
        "事件：铁路会议\n命名空间：fer_rail\n选项A：通过\n\n事件：边境新闻\n类型：新闻事件\n命名空间：fer_news\n选项A：知道了\n\n事件：铁路复会\n命名空间：fer_rail\n选项A：继续",
        "FER",
        "fer_rail",
    );

    assert!(json.contains("\"event_id\": \"fer_rail.1\""));
    assert!(json.contains("\"event_id\": \"fer_news.1\""));
    assert!(json.contains("\"event_id\": \"fer_rail.2\""));
    assert!(!json.contains("\"event_id\": \"fer_news.2\""));
}

#[test]
fn event_cards_resolve_batch_event_chain_targets_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：3天后触发事件 批评与自我批评\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_id\": \"cpc_chain.1\""));
    assert!(json.contains("\"event_id\": \"cpc_chain.2\""));
    assert!(json.contains("\"event_chain\": ["));
    assert!(json.contains("\"event_chain_cycle_count\": 0"));
    assert!(json.contains("\"source_event\": \"整风会议召开\""));
    assert!(json.contains("\"source_event_id\": \"cpc_chain.1\""));
    assert!(json.contains("\"option\": \"a\""));
    assert!(json.contains("\"field\": \"hidden_effects\""));
    assert!(json.contains("\"target\": \"批评与自我批评\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("\"days\": 3"));
    assert!(json.contains("\"status\": \"resolved\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 3 }"));
    assert!(!json.contains("<event id for 批评与自我批评>"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_explicit_batch_event_id_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：3天后触发事件 cpc_chain.2\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("country_event = { id = cpc_chain.2 days = 3 }"));
    assert!(json.contains("\"target\": \"cpc_chain.2\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("\"status\": \"resolved\""));
    assert!(!json.contains("<event id for cpc_chain.2>"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_structured_next_event_fields_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：批评与自我批评\n延迟A：3\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"next_event\": \"批评与自我批评\""));
    assert!(json.contains("\"next_event_days\": \"3\""));
    assert!(json.contains("\"field\": \"next_event\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("\"days\": 3"));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 3 }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_structured_next_event_by_event_key() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"source_label\": \"self_criticism\""));
    assert!(json.contains("\"source_key\": \"evsrc_"));
    assert!(json.contains("\"target\": \"self_criticism\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_block_duplicate_event_keys_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续\n\n事件：整风会议的新阶段\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("duplicate event key `rectification_opening`"));
    assert!(json.contains("each `事件键` must be unique"));
}

#[test]
fn event_cards_resolve_structured_next_event_hours_and_random_hours() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：稍后通知\n后续事件A：批评与自我批评\n延迟小时A：6\n随机延迟小时A：3\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"next_event_hours\": \"6\""));
    assert!(json.contains("\"next_event_random_hours\": \"3\""));
    assert!(json.contains("\"hours\": 6"));
    assert!(json.contains("\"random_hours\": 3"));
    assert!(json.contains("country_event = { id = cpc_chain.2 hours = 6 random_hours = 3 }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_structured_next_event_scope_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM\n延迟A：2\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"next_event_scope\": \"FROM\""));
    assert!(json.contains("\"scope\": \"FROM\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("FROM = { country_event = { id = cpc_chain.2 days = 2 } }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_nested_structured_next_event_scope_in_json() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知来源国的来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM.FROM\n延迟A：2\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"next_event_scope\": \"FROM.FROM\""));
    assert!(json.contains("\"scope\": \"FROM.FROM\""));
    assert!(json.contains("FROM = { FROM = { country_event = { id = cpc_chain.2 days = 2 } } }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_multiple_structured_next_events_for_one_option() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：同时通知\n后续事件A：批评与自我批评\n延迟A：2\n后续事件A2：整风会议公报\n后续类型A2：新闻事件\n后续作用域A2：ROOT\n延迟小时A2：6\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n类型：新闻事件\n命名空间：cpc_chain\n选项A：知道了",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"key\": \"a\""));
    assert!(!json.contains("\"key\": \"a2\""));
    assert!(json.contains("\"next_events\": ["));
    assert!(json.contains("\"field\": \"next_event2\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 2 }"));
    assert!(json.contains("ROOT = { news_event = { id = cpc_chain.3 hours = 6 } }"));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.3\""));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_random_structured_next_events_for_one_option() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：交由形势发展\n随机后续事件A：批评与自我批评\n随机后续权重A：70\n随机后续事件A2：整风会议公报\n随机后续类型A2：新闻事件\n随机后续作用域A2：ROOT\n随机后续权重A2：30\n随机后续延迟小时A2：6\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n类型：新闻事件\n命名空间：cpc_chain\n选项A：知道了",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"key\": \"a\""));
    assert!(!json.contains("\"key\": \"a2\""));
    assert!(json.contains("\"random_next_events\": ["));
    assert!(json.contains("\"field\": \"random_next_event\""));
    assert!(json.contains("\"field\": \"random_next_event2\""));
    assert!(json.contains("\"weight\": \"70\""));
    assert!(json.contains("\"weight\": \"30\""));
    assert!(json.contains("random_list = {"));
    assert!(json.contains("70 = {"));
    assert!(json.contains("country_event = { id = cpc_chain.2 }"));
    assert!(json.contains("30 = {"));
    assert!(json.contains("ROOT = { news_event = { id = cpc_chain.3 hours = 6 } }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_conditional_structured_next_event() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：视战况通知\n后续事件A：批评与自我批评\n后续条件A：战争中\n延迟A：2\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"condition\": \"战争中\""));
    assert!(json.contains("\"field\": \"next_event\""));
    assert!(json.contains("if = {"));
    assert!(json.contains("limit = {"));
    assert!(json.contains("has_war = yes"));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 2 }"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_resolve_conditional_random_next_event() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：交由战况发展\n随机后续事件A：批评与自我批评\n随机后续权重A：70\n随机后续条件A：战争中\n随机后续事件A2：整风会议公报\n随机后续权重A2：30\n随机后续条件A2：不在战争中\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n命名空间：cpc_chain\n选项A：知道了",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"random_next_events\": ["));
    assert!(json.contains("\"condition\": \"战争中\""));
    assert!(json.contains("\"condition\": \"不在战争中\""));
    assert!(json.contains("random_list = {"));
    assert!(json.contains("70 = {"));
    assert!(json.contains("has_war = yes"));
    assert!(json.contains("30 = {"));
    assert!(json.contains("has_war = no"));
}

#[test]
fn event_cards_parse_raw_next_event_scope_assignment() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知来源国\n隐藏效果A：触发事件 批评与自我批评 scope = FROM\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"scope\": \"FROM\""));
    assert!(json.contains("\"target\": \"批评与自我批评\""));
    assert!(json.contains("FROM = { country_event = { id = cpc_chain.2 } }"));
}

#[test]
fn event_cards_resolve_structured_next_event_fields_for_option_c() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n选项C：推迟讨论\n后续事件C：组织路线复议\n延迟C：5\n\n事件：组织路线复议\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"key\": \"c\""));
    assert!(json.contains("\"next_event\": \"组织路线复议\""));
    assert!(json.contains("\"next_event_days\": \"5\""));
    assert!(json.contains("\"option\": \"c\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.2\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 5 }"));
    assert!(json.contains("\"status\": \"resolved\""));
}

#[test]
fn event_cards_create_default_option_for_effect_without_option_text() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"key\": \"a\""));
    assert!(json.contains("\"text\": \"好的。\""));
    assert!(json.contains("\"effects\": \"政治点+25\""));
    assert!(json.contains("add_political_power = 25"));
}

#[test]
fn event_cards_create_default_option_for_next_event_without_option_text() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n后续事件C：组织路线复议\n延迟C：5\n\n事件：组织路线复议\n命名空间：cpc_chain\n选项A：通过决议",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"key\": \"c\""));
    assert!(json.contains("\"text\": \"好的。\""));
    assert!(json.contains("\"next_event\": \"组织路线复议\""));
    assert!(json.contains("\"option\": \"c\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 5 }"));
    assert!(json.contains("\"status\": \"resolved\""));
}

#[test]
fn event_cards_accept_trigger_condition_alias_in_json() {
    let json = parse_event_cards_json(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发条件：战争中\n选项A：继续\n效果A：政治点+50",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"触发条件\": \"战争中\""));
    assert!(json.contains("\"kind\": \"trigger\""));
    assert!(json.contains("has_war = yes"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_include_immediate_effects_in_json_safety() {
    let json = parse_event_cards_json(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n立即效果：政治点+25\n选项A：继续",
        "SOV",
        "sov_ai",
    );

    assert!(json.contains("\"立即效果\": \"政治点+25\""));
    assert!(json.contains("add_political_power = 25"));
    assert!(json.contains("\"final_code_allowed\": true"));
}

#[test]
fn event_cards_infer_structured_next_event_type_from_target_card() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：发布消息\n后续事件A：整风会议公报\n延迟A：2\n\n事件：整风会议公报\n类型：新闻事件\n命名空间：cpc_chain\n选项A：知道了",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"target\": \"整风会议公报\""));
    assert!(json.contains("\"event_type\": \"news_event\""));
    assert!(json.contains("news_event = { id = cpc_chain.2 days = 2 }"));
    assert!(!json.contains("country_event = { id = cpc_chain.2 days = 2 }"));
}

#[test]
fn event_cards_respect_explicit_structured_next_event_type() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：发布消息\n后续事件A：cpc_chain.2\n后续类型A：新闻事件\n延迟A：2\n\n事件：整风会议公报\n类型：新闻事件\n命名空间：cpc_chain\n选项A：知道了",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"next_event_type\": \"新闻事件\""));
    assert!(json.contains("\"event_type\": \"news_event\""));
    assert!(json.contains("news_event = { id = cpc_chain.2 days = 2 }"));
}

#[test]
fn event_cards_support_structured_next_state_event_trigger_for() {
    let json = parse_event_cards_json(
        "事件：民兵集结\n命名空间：usa_cw\n选项A：动员各州\n后续事件A：州民兵抵达\n后续类型A：州事件\n后续触发对象A：owner\n延迟A：2\n\n事件：州民兵抵达\n类型：州事件\n命名空间：usa_cw\n选项A：部署",
        "USA",
        "usa_cw",
    );

    assert!(json.contains("\"next_event_type\": \"州事件\""));
    assert!(json.contains("\"next_event_trigger_for\": \"owner\""));
    assert!(json.contains("\"event_type\": \"state_event\""));
    assert!(json.contains("state_event = { id = usa_cw.2 days = 2 trigger_for = owner }"));
}

#[test]
fn event_cards_default_structured_next_state_event_trigger_for_controller() {
    let json = parse_event_cards_json(
        "事件：民兵集结\n命名空间：usa_cw\n选项A：动员各州\n后续事件A：州民兵抵达\n后续类型A：地区事件\n\n事件：州民兵抵达\n类型：地区事件\n命名空间：usa_cw\n选项A：部署",
        "USA",
        "usa_cw",
    );

    assert!(json.contains("\"event_type\": \"state_event\""));
    assert!(json.contains("state_event = { id = usa_cw.2 trigger_for = controller }"));
}

#[test]
fn read_text_document_reads_docx_paragraphs() {
    let root = unique_temp_dir("docx-text-document");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.docx");
    write_minimal_docx(
        &input,
        &[
            "事件：整风会议召开",
            "选项A：发布消息",
            "后续事件A：整风会议公报",
        ],
    );

    let text = read_text_document(&input).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(text.contains("事件：整风会议召开\n选项A：发布消息\n后续事件A：整风会议公报"));
}

#[test]
fn parse_event_cards_accepts_docx_input_event_chain() {
    let root = unique_temp_dir("parse-event-cards-docx-chain");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.docx");
    let output = root.join("events.json");
    write_minimal_docx(
        &input,
        &[
            "事件：整风会议召开",
            "目标：CPC",
            "命名空间：cpc_chain",
            "选项A：发布消息",
            "后续事件A：整风会议公报",
            "延迟A：2",
            "",
            "事件：整风会议公报",
            "目标：CPC",
            "命名空间：cpc_chain",
            "选项A：知道了",
        ],
    );

    cmd_parse_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"event_chain_resolved_edge_count\": 1"));
    assert!(json.contains("\"target\": \"整风会议公报\""));
    assert!(json.contains("country_event = { id = cpc_chain.2 days = 2 }"));
}

#[test]
fn event_trigger_report_reads_docx_and_lists_conditions() {
    let root = unique_temp_dir("event-trigger-report-docx");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.docx");
    let output = root.join("triggers.json");
    write_minimal_docx(
        &input,
        &[
            "事件：整风会议召开",
            "目标：CPC",
            "命名空间：cpc_chain",
            "触发条件：稳定度高于50%",
            "选项A：发布消息",
            "选项条件A：拥有政治点大于25",
            "后续事件A：整风会议公报",
            "后续条件A：拥有国家旗标 rectification_started",
            "",
            "事件：整风会议公报",
            "目标：CPC",
            "命名空间：cpc_chain",
            "选项A：知道了",
        ],
    );

    cmd_event_trigger_report(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.event_trigger_report.v1\""));
    assert!(json.contains("\"trigger\": \"稳定度高于50%\""));
    assert!(json.contains("\"trigger\": \"拥有政治点大于25\""));
    assert!(json.contains("\"condition\": \"拥有国家旗标 rectification_started\""));
}

#[test]
fn parse_event_cards_command_uses_mod_root_existing_event_chain_ids() {
    let root = unique_temp_dir("parse-event-cards-mod-root-chain");
    let game = unique_temp_dir("parse-event-cards-mod-root-chain-game");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        root.join("events").join("cpc_existing_events.txt"),
        "add_namespace = cpc_chain\n\nnews_event = { id = cpc_chain.17 title = cpc_chain.17.t desc = cpc_chain.17.d option = { name = cpc_chain.17.a } }\n",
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
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## news_event\n",
    )
    .unwrap();
    let input = root.join("events.txt");
    let output = root.join("events.json");
    fs::write(
        &input,
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：发布旧案\n后续事件A：cpc_chain.17",
    )
    .unwrap();

    cmd_parse_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap();

    let json = fs::read_to_string(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(json.contains("\"event_id\": \"cpc_chain.18\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.17\""));
    assert!(json.contains("\"event_type\": \"news_event\""));
    assert!(json.contains("news_event = { id = cpc_chain.17 }"));
    assert!(json.contains("\"status\": \"resolved\""));
    assert!(!json.contains("<event id for cpc_chain.17>"));
}

#[test]
fn event_cards_json_reports_unresolved_and_ambiguous_chain_edges() {
    let unresolved = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 不存在的后续事件",
        "CPC",
        "cpc_chain",
    );
    let ambiguous = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 重复标题\n\n事件：重复标题\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+5\n\n事件：重复标题\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+5",
        "CPC",
        "cpc_chain",
    );

    assert!(unresolved.contains("\"event_chain\": ["));
    assert!(unresolved.contains("\"target\": \"不存在的后续事件\""));
    assert!(unresolved.contains("\"target_event_id\": null"));
    assert!(unresolved.contains("\"status\": \"unresolved\""));
    assert!(unresolved.contains("\"event_chain_edge_count\": 1"));
    assert!(unresolved.contains("\"event_chain_resolved_edge_count\": 0"));
    assert!(unresolved.contains("\"event_chain_unresolved_edge_count\": 1"));
    assert!(unresolved.contains("\"event_chain_ambiguous_edge_count\": 0"));
    assert!(unresolved.contains("\"event_chain_review_count\":"));
    assert!(unresolved.contains("\"event_chain_blocking_review_count\": 1"));
    assert!(unresolved.contains("\"kind\": \"unresolved_chain_target\""));
    assert!(unresolved.contains("\"severity\": \"error\""));
    assert!(unresolved.contains("\"target\": \"不存在的后续事件\""));
    assert!(unresolved.contains("add the missing event card"));
    assert!(unresolved.contains("event title was not found in this batch"));
    assert!(ambiguous.contains("\"target\": \"重复标题\""));
    assert!(ambiguous.contains("\"duplicate_chain_titles\": [\"重复标题\"]"));
    assert!(ambiguous.contains("\"status\": \"ambiguous\""));
    assert!(ambiguous.contains("\"event_chain_edge_count\": 1"));
    assert!(ambiguous.contains("\"event_chain_resolved_edge_count\": 0"));
    assert!(ambiguous.contains("\"event_chain_unresolved_edge_count\": 0"));
    assert!(ambiguous.contains("\"event_chain_ambiguous_edge_count\": 1"));
    assert!(ambiguous.contains("\"event_chain_review_count\":"));
    assert!(ambiguous.contains("\"event_chain_blocking_review_count\": 1"));
    assert!(ambiguous.contains("\"kind\": \"ambiguous_chain_target\""));
    assert!(ambiguous.contains("Add unique `事件键` values"));
    assert!(ambiguous.contains("add unique event keys"));
}

#[test]
fn event_cards_resolve_duplicate_titles_when_target_uses_event_key() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 criticism_late\n\n事件：重复标题\n事件键：criticism_early\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+5\n\n事件：重复标题\n事件键：criticism_late\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+10",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"duplicate_chain_titles\": [\"重复标题\"]"));
    assert!(json.contains("\"target\": \"criticism_late\""));
    assert!(json.contains("\"target_event_id\": \"cpc_chain.3\""));
    assert!(json.contains("country_event = { id = cpc_chain.3 }"));
    assert!(json.contains("\"status\": \"resolved\""));
}

#[test]
fn event_cards_reports_direct_event_chain_cycle() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：rectification_opening",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_cycle_count\": 1"));
    assert!(json.contains("\"event_chain_cycles\": [\"cpc_chain.1 -> cpc_chain.1\"]"));
}

#[test]
fn event_cards_reports_indirect_event_chain_cycle() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：继续\n后续事件A：rectification_opening",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_cycle_count\": 1"));
    assert!(json.contains("cpc_chain.1 -> cpc_chain.2 -> cpc_chain.1"));
}

#[test]
fn event_cards_reports_event_chain_entry_terminal_and_isolated_nodes() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：debate\n\n事件：路线辩论\n事件键：debate\n命名空间：cpc_chain\n选项A：提交表决\n后续事件A：resolution\n\n事件：最终决议\n事件键：resolution\n命名空间：cpc_chain\n选项A：通过\n效果A：政治点+25\n\n事件：地方来信\n事件键：local_letter\n命名空间：cpc_chain\n选项A：存档",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_entry_count\": 2"));
    assert!(json.contains("\"event_chain_entry_events\": [\"cpc_chain.1\", \"cpc_chain.4\"]"));
    assert!(json.contains("\"event_chain_terminal_count\": 2"));
    assert!(json.contains("\"event_chain_terminal_events\": [\"cpc_chain.3\", \"cpc_chain.4\"]"));
    assert!(json.contains("\"event_chain_isolated_count\": 1"));
    assert!(json.contains("\"event_chain_isolated_events\": [\"cpc_chain.4\"]"));
    assert!(json.contains("\"event_chain_layer_count\": 3"));
    assert!(json.contains(
        "\"event_chain_layers\": [[\"cpc_chain.1\", \"cpc_chain.4\"], [\"cpc_chain.2\"], [\"cpc_chain.3\"]]"
    ));
    assert!(json.contains("\"event_chain_unlayered_count\": 0"));
    assert!(json.contains("\"event_chain_unlayered_events\": []"));
    assert!(json.contains("\"event_chain_review_count\": 1"));
    assert!(json.contains("\"kind\": \"isolated_event\""));
    assert!(json.contains("\"source_event_id\": \"cpc_chain.4\""));
    assert!(json.contains("intentionally standalone"));
}

#[test]
fn event_cards_reports_event_chain_branching_and_merging_nodes() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：opening\n命名空间：cpc_chain\n选项A：组织路线\n后续事件A：org_line\n后续事件A2：mass_line\n\n事件：组织路线\n事件键：org_line\n命名空间：cpc_chain\n选项A：提交决议\n后续事件A：resolution\n\n事件：群众路线\n事件键：mass_line\n命名空间：cpc_chain\n选项A：提交决议\n后续事件A：resolution\n\n事件：最终决议\n事件键：resolution\n命名空间：cpc_chain\n选项A：通过\n效果A：政治点+25",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_edge_count\": 4"));
    assert!(json.contains("\"event_chain_resolved_edge_count\": 4"));
    assert!(json.contains("\"event_chain_unresolved_edge_count\": 0"));
    assert!(json.contains("\"event_chain_ambiguous_edge_count\": 0"));
    assert!(json.contains("\"event_chain_entry_events\": [\"cpc_chain.1\"]"));
    assert!(json.contains("\"event_chain_terminal_events\": [\"cpc_chain.4\"]"));
    assert!(json.contains("\"event_chain_layer_count\": 3"));
    assert!(json.contains(
        "\"event_chain_layers\": [[\"cpc_chain.1\"], [\"cpc_chain.2\", \"cpc_chain.3\"], [\"cpc_chain.4\"]]"
    ));
    assert!(json.contains("\"event_chain_unlayered_count\": 0"));
    assert!(json.contains("\"event_chain_branching_count\": 1"));
    assert!(json.contains("\"event_chain_branching_events\": [\"cpc_chain.1\"]"));
    assert!(json.contains("\"event_chain_merging_count\": 1"));
    assert!(json.contains("\"event_chain_merging_events\": [\"cpc_chain.4\"]"));
}

#[test]
fn event_cards_reports_unsafe_event_chain_cycle() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：继续\n后续事件A：rectification_opening",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_cycle_count\": 1"));
    assert!(json.contains("\"event_chain_unsafe_cycle_count\": 1"));
    assert!(json.contains("\"event_chain_layer_count\": 0"));
    assert!(json.contains("\"event_chain_layers\": []"));
    assert!(json.contains("\"event_chain_unlayered_count\": 2"));
    assert!(json.contains("\"event_chain_unlayered_events\": [\"cpc_chain.1\", \"cpc_chain.2\"]"));
    assert!(json.contains("\"kind\": \"unsafe_immediate_cycle\""));
    assert!(json.contains("\"severity\": \"error\""));
    assert!(json.contains("Add `延迟A`"));
    assert!(json.contains(
        "\"event_chain_unsafe_cycles\": [\"cpc_chain.1 -> cpc_chain.2 -> cpc_chain.1\"]"
    ));
}

#[test]
fn event_cards_keeps_reachable_cycle_nodes_out_of_layers() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：opening\n命名空间：cpc_chain\n选项A：进入争论\n后续事件A：debate\n\n事件：路线辩论\n事件键：debate\n命名空间：cpc_chain\n选项A：继续争论\n后续事件A：self_criticism\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：回到辩论\n后续事件A：debate",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_entry_events\": [\"cpc_chain.1\"]"));
    assert!(json.contains("\"event_chain_layer_count\": 1"));
    assert!(json.contains("\"event_chain_layers\": [[\"cpc_chain.1\"]]"));
    assert!(json.contains("\"event_chain_unlayered_count\": 2"));
    assert!(json.contains("\"event_chain_unlayered_events\": [\"cpc_chain.2\", \"cpc_chain.3\"]"));
    assert!(json.contains("cpc_chain.2 -> cpc_chain.3 -> cpc_chain.2"));
}

#[test]
fn event_cards_does_not_mark_delayed_cycle_as_unsafe() {
    let json = parse_event_cards_json(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n延迟A：2\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：继续\n后续事件A：rectification_opening",
        "CPC",
        "cpc_chain",
    );

    assert!(json.contains("\"event_chain_cycle_count\": 1"));
    assert!(json.contains("\"event_chain_unsafe_cycle_count\": 0"));
    assert!(json.contains("\"event_chain_unsafe_cycles\": []"));
}

#[test]
fn strict_event_card_gate_blocks_unknown_structured_next_event() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：不存在的后续事件",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("next option a"));
    assert!(err.contains("不存在的后续事件"));
    assert!(err.contains("<event id for 不存在的后续事件>"));
}

#[test]
fn strict_event_card_gate_blocks_unsafe_immediate_event_chain_cycle() {
    let cards = parse_cards(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：继续\n后续事件A：rectification_opening",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("unsafe immediate unconditional cycle"));
    assert!(err.contains("cpc_chain.1 -> cpc_chain.2 -> cpc_chain.1"));
    assert!(err.contains("后续条件A"));
}

#[test]
fn strict_event_card_gate_allows_delayed_event_chain_cycle() {
    let cards = parse_cards(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续整顿\n后续事件A：self_criticism\n延迟A：2\n\n事件：批评与自我批评\n事件键：self_criticism\n命名空间：cpc_chain\n选项A：继续\n后续事件A：rectification_opening",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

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
fn strict_event_card_gate_accepts_resolved_batch_event_chain() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 批评与自我批评\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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
fn strict_event_card_gate_accepts_scoped_resolved_event_chain() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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
fn strict_event_card_gate_rejects_unindexed_scoped_event_chain_inner_effect() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议",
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

    assert!(err.contains("unindexed effect `country_event`"));
    assert!(!err.contains("unindexed effect `FROM`"));
}

#[test]
fn strict_event_card_gate_rejects_invalid_event_chain_scope() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：坏作用域\n后续事件A：批评与自我批评\n后续作用域A：FROM = { add_political_power = 999 }\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("invalid event-chain scope"));
    assert!(err.contains("FROM = { add_political_power = 999 }"));
}

#[test]
fn strict_event_card_gate_rejects_unindexed_country_tag_event_scope() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：通知未知国家\n后续事件A：批评与自我批评\n后续作用域A：ZZZ\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
    index.effects.insert("add_political_power".to_string());
    index.country_tags.insert("GER".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("unindexed event-chain country tag scope `ZZZ`"));
    assert!(err.contains("resolve-country-tag"));
}

#[test]
fn strict_event_card_gate_blocks_unknown_numbered_next_event() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：同时通知\n后续事件A：批评与自我批评\n后续事件A2：不存在的公报\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("next option a"));
    assert!(err.contains("不存在的公报"));
    assert!(err.contains("<event id for 不存在的公报>"));
}

#[test]
fn strict_event_card_gate_rejects_invalid_random_next_event_weight() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：交由形势发展\n随机后续事件A：批评与自我批评\n随机后续权重A：零\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("invalid random next-event weight"));
    assert!(err.contains("positive integer"));
}

#[test]
fn strict_event_card_gate_rejects_unindexed_random_next_event_inner_effect() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：交由形势发展\n随机后续事件A：批评与自我批评\n随机后续事件A2：整风会议公报\n随机后续类型A2：新闻事件\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n类型：新闻事件\n命名空间：cpc_chain\n选项A：知道了",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("unindexed effect `news_event`"));
    assert!(!err.contains("unindexed effect `random_list`"));
}

#[test]
fn strict_event_card_gate_rejects_unmapped_next_event_condition() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：视情况通知\n后续事件A：批评与自我批评\n后续条件A：完全不存在的条件\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
    index.effects.insert("add_political_power".to_string());
    index.triggers.insert("has_war".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("next_event condition"));
    assert!(err.contains("完全不存在的条件"));
    assert!(err.contains("unresolved raw_trigger"));
}

#[test]
fn strict_event_card_gate_rejects_missing_trigger_index_for_next_event_condition() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：视战况通知\n后续事件A：批评与自我批评\n后续条件A：战争中\n\n事件：批评与自我批评\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("next_event condition"));
    assert!(err.contains("strict code index has no indexed triggers"));
}

#[test]
fn strict_event_card_gate_accepts_resolved_state_event_chain() {
    let cards = parse_cards(
        "事件：民兵集结\n命名空间：usa_cw\n选项A：动员各州\n后续事件A：州民兵抵达\n后续类型A：州事件\n后续触发对象A：controller\n\n事件：州民兵抵达\n类型：州事件\n命名空间：usa_cw\n选项A：部署",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("state_event".to_string());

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
fn strict_event_card_gate_blocks_unknown_explicit_event_id() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 cpc_chain.99",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("cpc_chain.99"));
    assert!(err.contains("<event id for cpc_chain.99>"));
}

#[test]
fn strict_event_card_gate_blocks_unknown_event_chain_target() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 不存在的后续事件",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

    let err = enforce_strict_event_card_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("不存在的后续事件"));
    assert!(err.contains("<event id for 不存在的后续事件>"));
}

#[test]
fn strict_event_card_gate_blocks_ambiguous_event_chain_target() {
    let cards = parse_cards(
        "事件：整风会议召开\n命名空间：cpc_chain\n选项A：继续整顿\n隐藏效果A：触发事件 重复标题\n\n事件：重复标题\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+5\n\n事件：重复标题\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+5",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());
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

    assert!(err.contains("重复标题"));
    assert!(err.contains("<event id for 重复标题>"));
    assert!(err.contains("add unique `事件键` values"));
}

#[test]
fn apply_event_cards_writes_events_and_localisation() {
    let root = unique_temp_dir("apply-event-cards");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：新经济政策的未来\n类型：新闻事件\n目标：SOV\n命名空间：sov_nep\n标题：新经济政策的未来\n描述：党内围绕新经济政策展开了激烈争论。\n图片：GFX_report_event_generic\n触发：战争中\n选项A：继续试验\n效果A：政治点+50，稳定度+2%\n隐藏效果A：设置旗标 nep_hidden\nAI权重A：75\n选项B：回到计划经济\n效果B：稳定度-5%，设置旗标 end_nep",
        &["事件"],
    );

    let changed = apply_event_cards_to_mod(&root, &cards, "SOV", "sov_nep").unwrap();
    let changed_again = apply_event_cards_to_mod(&root, &cards, "SOV", "sov_nep").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_nep_events.txt")).unwrap();
    let loc_path = target_localisation_path(&root, "SOV");
    let loc_bytes = fs::read(&loc_path).unwrap();
    let loc = String::from_utf8_lossy(&loc_bytes);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed_again.is_empty());
    assert!(events.contains("add_namespace = sov_nep"));
    assert!(events.contains("news_event = {"));
    assert!(events.contains("id = sov_nep.1"));
    assert!(events.contains("title = sov_nep.1.t"));
    assert!(events.contains("desc = sov_nep.1.d"));
    assert!(events.contains("is_triggered_only = yes"));
    assert!(events.contains("trigger = {"));
    assert!(events.contains("has_war = yes"));
    assert!(events.contains("name = sov_nep.1.a"));
    assert!(events.contains("add_political_power = 50"));
    assert!(events.contains("add_stability = 0.02"));
    assert!(events.contains("hidden_effect = {"));
    assert!(events.contains("set_country_flag = nep_hidden"));
    assert!(events.contains("ai_chance = {"));
    assert!(events.contains("factor = 75"));
    assert!(events.contains("name = sov_nep.1.b"));
    assert!(events.contains("set_country_flag = end_nep"));
    assert!(loc_bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert!(loc.contains("sov_nep.1.t:0 \"新经济政策的未来\""));
    assert!(loc.contains("sov_nep.1.d:0 \"党内围绕新经济政策展开了激烈争论。\""));
    assert!(loc.contains("sov_nep.1.a:0 \"继续试验\""));
    assert!(loc.contains("sov_nep.1.b:0 \"回到计划经济\""));
}

#[test]
fn apply_event_cards_compiles_author_placeholders_with_country_localisation() {
    let root = unique_temp_dir("apply-event-cards-author-placeholders");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .country_name_tags
        .entry("中华民国".to_string())
        .or_default()
        .insert("CHI".to_string());
    let cards = parse_cards(
        "事件：反革命指控\n目标：CPC\n命名空间：cpc_claim\n事件文案：【我党领导人】已经宣布【中华民国领导人】是反革命。\n选项A：发布声明",
        &["事件"],
    );

    apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index)).unwrap();

    let loc_path = target_localisation_path(&root, "CPC");
    let loc = String::from_utf8_lossy(&fs::read(&loc_path).unwrap()).to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(loc.contains("cpc_claim.1.d:0 \"[ROOT.GetLeader]已经宣布[CHI.GetLeader]是反革命。\""));
}

#[test]
fn apply_event_cards_compiles_flag_and_icon_author_placeholders() {
    let root = unique_temp_dir("apply-event-cards-flag-icon-placeholders");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .country_name_tags
        .entry("中华民国".to_string())
        .or_default()
        .insert("CHI".to_string());
    index
        .localisation_icon_names
        .entry("国民党".to_string())
        .or_default()
        .insert("GFX_kmt_party_icon".to_string());
    index.sprites.insert("GFX_kmt_party_icon".to_string());
    let cards = parse_cards(
        "事件：训政宣言\n目标：CPC\n命名空间：cpc_claim\n事件文案：【国民党图标】【中华民国国旗】中华民国国民政府由【国民党图标】中国国民党一党训政，待【中华民国国旗】中国人民素质提高以后，【国民党图标】中国国民党就会实行民主主义。\n选项A：发布声明",
        &["事件"],
    );

    apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index)).unwrap();

    let loc_path = target_localisation_path(&root, "CPC");
    let loc = String::from_utf8_lossy(&fs::read(&loc_path).unwrap()).to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(loc.contains("cpc_claim.1.d:0 \"£GFX_kmt_party_icon[CHI.GetFlag]中华民国国民政府由£GFX_kmt_party_icon中国国民党一党训政，待[CHI.GetFlag]中国人民素质提高以后，£GFX_kmt_party_icon中国国民党就会实行民主主义。\""));
}

#[test]
fn apply_event_cards_compiles_nested_color_author_placeholders() {
    let root = unique_temp_dir("apply-event-cards-color-placeholders");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    for name in ["中共", "中华人民共和国"] {
        index
            .country_name_tags
            .entry(name.to_string())
            .or_default()
            .insert("CPC".to_string());
    }
    let cards = parse_cards(
        "事件：共和国成立\n目标：CPC\n命名空间：cpc_claim\n事件文案：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布【中共旗子】中华人民共和国今天成立了\n选项A：万岁",
        &["事件"],
    );

    apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index)).unwrap();

    let loc_path = target_localisation_path(&root, "CPC");
    let loc = String::from_utf8_lossy(&fs::read(&loc_path).unwrap()).to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(loc.contains("cpc_claim.1.d:0 \"§R[CPC.GetFlag][CPC.GetName]领导人[CPC.GetLeader]§!宣布[CPC.GetFlag]中华人民共和国今天成立了\""));
}

#[test]
fn apply_event_cards_resolves_cosmetic_country_alias_placeholders() {
    let root = unique_temp_dir("apply-event-cards-cosmetic-country-alias");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .country_name_tags
        .entry("中共".to_string())
        .or_default()
        .insert("CPC".to_string());
    index
        .country_name_tags
        .entry("中华人民共和国".to_string())
        .or_default()
        .insert("CPC".to_string());
    let cards = parse_cards(
        "事件：共和国成立\n目标：CPC\n命名空间：cpc_claim\n事件文案：【中华人民共和国领导人】宣布【中华人民共和国国旗】中华人民共和国今天成立了\n选项A：万岁",
        &["事件"],
    );

    apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index)).unwrap();

    let loc_path = target_localisation_path(&root, "CPC");
    let loc = String::from_utf8_lossy(&fs::read(&loc_path).unwrap()).to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(loc
        .contains("cpc_claim.1.d:0 \"[CPC.GetLeader]宣布[CPC.GetFlag]中华人民共和国今天成立了\""));
}

#[test]
fn apply_event_cards_blocks_unknown_author_icon_placeholders() {
    let root = unique_temp_dir("apply-event-cards-unknown-icon-placeholder");
    fs::create_dir_all(&root).unwrap();
    let index = GameIndex::default();
    let cards = parse_cards(
        "事件：训政宣言\n目标：CPC\n命名空间：cpc_claim\n事件文案：【国民党图标】中国国民党宣布训政。\n选项A：知道了",
        &["事件"],
    );

    let err = apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index))
        .unwrap_err()
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("asks for icon `国民党`"));
    assert!(err.contains("Ask the user whether this concept has an existing icon"));
    assert!(err.contains("【GFX_xxx图标】"));
}

#[test]
fn apply_event_cards_blocks_ambiguous_country_author_placeholders() {
    let root = unique_temp_dir("apply-event-cards-ambiguous-author-placeholder");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .country_name_tags
        .entry("中华民国".to_string())
        .or_default()
        .extend(["CHI".to_string(), "RCH".to_string()]);
    let cards = parse_cards(
        "事件：反革命指控\n目标：CPC\n命名空间：cpc_claim\n事件文案：【中华民国领导人】已经发表声明。\n选项A：知道了",
        &["事件"],
    );

    let err = apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_claim", Some(&index))
        .unwrap_err()
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("matches multiple country tags"));
    assert!(err.contains("CHI"));
    assert!(err.contains("RCH"));
}

#[test]
fn author_placeholder_plan_resolves_icons_flags_leaders_and_colors() {
    let root = unique_temp_dir("author-placeholder-plan-ok");
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("interface").join("icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_kmt_party_icon\" texturefile = \"gfx/interface/kmt.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tags_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI:0 \"中华民国\"\n CPC:0 \"中华人民共和国\"\n GFX_kmt_party_icon:0 \"国民党\"\n",
    )
    .unwrap();
    let output = root.join("placeholder_plan.json");

    cmd_author_placeholder_plan(&[
        "--text".to_string(),
        "【红色：【国民党党徽】【中华人民共和国】领导人【中华人民共和国领导人】】宣布【中华民国旗帜】训政开始。".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.author_placeholder_plan.v1\""));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"compiled_text\": \"§R£GFX_kmt_party_icon[CPC.GetName]领导人[CPC.GetLeader]§!宣布[CHI.GetFlag]训政开始。\""));
    assert!(json.contains("\"placeholder\": \"【国民党党徽】"));
    assert!(json.contains("\"replacement\": \"£GFX_kmt_party_icon\""));
    assert!(json.contains("\"replacement\": \"[CPC.GetLeader]\""));
    assert!(json.contains("\"replacement\": \"[CHI.GetFlag]\""));
    assert!(json.contains("\"kind\": \"color_span\""));
    assert!(json.contains("\"kind\": \"country_or_cosmetic_leader_alias\""));
    assert!(json.contains("\"kind\": \"country_or_cosmetic_flag_alias\""));
    assert!(json.contains("\"cosmetic_alias_graph\""));
    assert!(json.contains("\"alias\": \"中华人民共和国\""));
    assert!(json.contains("\"tag_candidates\": [\"CPC\"]"));
    assert!(json.contains("\"input_token_inventory\""));
    assert!(json.contains("\"compiled_token_inventory\""));
    assert!(json.contains("\"token_preservation_rules\""));
    assert!(json.contains("[ROOT.GetNameDef]"));
    assert!(json.contains("\"question_count\": 0"));
    assert!(json.contains("\"asset_question_count\": 0"));
    assert!(json.contains("\"country_question_count\": 0"));
}

#[test]
fn author_placeholder_plan_questions_unknown_icon_without_guessing() {
    let root = unique_temp_dir("author-placeholder-plan-unknown-icon");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tags_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI:0 \"中华民国\"\n",
    )
    .unwrap();
    let output = root.join("placeholder_plan.json");

    let err = cmd_author_placeholder_plan(&[
        "--text".to_string(),
        "【国民党党徽】【中华民国旗帜】中华民国国民政府宣布训政。".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("author placeholder plan blocked"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"status\": \"questions_required\""));
    assert!(json.contains("\"placeholder\": \"【国民党党徽】"));
    assert!(json.contains("\"asset_question_count\": 1"));
    assert!(json.contains("\"country_question_count\": 0"));
    assert!(json.contains("\"asset_questions\""));
    assert!(json.contains("这个概念是否已有图标"));
    assert!(json.contains("请提供 GFX sprite 名"));
    assert!(json.contains("\"replacement\": \"[CHI.GetFlag]\""));
    assert!(json.contains("\"compiled_text\": null"));
    assert!(!json.contains("£GFX_kmt_party_icon"));
}

#[test]
fn author_placeholder_plan_resolves_party_flag_without_guessing_party_emblem() {
    let root = unique_temp_dir("author-placeholder-plan-party-flag");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tags_l_simp_chinese.yml"),
        "l_simp_chinese:\n CPC:0 \"中共\"\n CPC_prc:0 \"中华人民共和国\"\n",
    )
    .unwrap();
    let output = root.join("placeholder_plan.json");

    let err = cmd_author_placeholder_plan(&[
        "--text".to_string(),
        "【中共党旗】已经升起，【中共党徽】是否已有图标？".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("author placeholder plan blocked"));
    assert!(json.contains("\"placeholder\": \"【中共党旗】"));
    assert!(json.contains("\"replacement\": \"[CPC.GetFlag]\""));
    assert!(json.contains("\"placeholder\": \"【中共党徽】"));
    assert!(json.contains("这个概念是否已有图标"));
    assert!(json.contains("\"asset_question_count\": 1"));
    assert!(json.contains("\"country_question_count\": 0"));
    assert!(json.contains("\"compiled_text\": null"));
}

#[test]
fn author_placeholder_plan_classifies_country_alias_questions() {
    let root = unique_temp_dir("author-placeholder-plan-country-question");
    fs::create_dir_all(root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        root.join("localisation")
            .join("simp_chinese")
            .join("tags_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI:0 \"中华民国\"\n RCH:0 \"中华民国\"\n",
    )
    .unwrap();
    let output = root.join("placeholder_plan.json");

    let err = cmd_author_placeholder_plan(&[
        "--text".to_string(),
        "【中华民国领导人】已经宣布训政。".to_string(),
        "--game-root".to_string(),
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("author placeholder plan blocked"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"status\": \"questions_required\""));
    assert!(json.contains("\"asset_question_count\": 0"));
    assert!(json.contains("\"country_question_count\": 1"));
    assert!(json.contains("\"country_questions\""));
    assert!(json.contains("匹配多个国家/cosmetic tag"));
    assert!(json.contains("CHI"));
    assert!(json.contains("RCH"));
}

#[test]
fn apply_event_cards_writes_trigger_condition_alias() {
    let root = unique_temp_dir("apply-event-cards-trigger-condition-alias");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发条件：战争中\n选项A：继续\n效果A：政治点+50",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("trigger = {"));
    assert!(events.contains("has_war = yes"));
    assert!(!events.contains("TODO: map event trigger"));
}

#[test]
fn apply_event_cards_writes_raw_event_trigger_assignment() {
    let root = unique_temp_dir("apply-event-cards-raw-event-trigger");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n触发：tag = SOV\n选项A：继续\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("trigger = {"));
    assert!(events.contains("tag = SOV"));
    assert!(!events.contains("raw_trigger"));
}

#[test]
fn apply_event_cards_writes_option_trigger_condition() {
    let root = unique_temp_dir("apply-event-cards-option-trigger");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续战争\n选项A条件：战争中\n效果A：政治点+25\n选项B：暂缓\n效果B：稳定度+2%",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("name = sov_ai.1.a"));
    assert!(events.contains("trigger = {"));
    assert!(events.contains("has_war = yes"));
    assert!(events.contains("add_political_power = 25"));
    assert!(events.contains("name = sov_ai.1.b"));
    assert!(!events.contains("a_tiao_jian"));
}

#[test]
fn apply_event_cards_writes_option_tooltip_localisation() {
    let root = unique_temp_dir("apply-event-cards-option-tooltip");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：继续战争\n选项A提示：该选项会推动战时委员会扩大权力。\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "SOV")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("custom_effect_tooltip = sov_ai.1.a.tt"));
    assert!(loc.contains("sov_ai.1.a.tt:0 \"该选项会推动战时委员会扩大权力。\""));
    assert!(!events.contains("a_ti_shi"));
}

#[test]
fn apply_event_cards_writes_option_effect_tooltip_block() {
    let root = unique_temp_dir("apply-event-cards-option-effect-tooltip");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：展示但不执行\n效果预览A：政治点+25\n效果A：稳定度+1%",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("effect_tooltip = {"));
    assert!(events.contains("add_political_power = 25"));
    assert!(events.contains("add_stability = 0.01"));
}

#[test]
fn apply_event_cards_writes_raw_option_trigger_assignment() {
    let root = unique_temp_dir("apply-event-cards-raw-option-trigger");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：苏联路线\n选项A条件：tag = SOV\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("name = sov_ai.1.a"));
    assert!(events.contains("trigger = {"));
    assert!(events.contains("tag = SOV"));
    assert!(!events.contains("raw_trigger"));
}

#[test]
fn apply_event_cards_writes_scoped_raw_option_trigger_assignment() {
    let root = unique_temp_dir("apply-event-cards-scoped-raw-option-trigger");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n选项A：苏联参战\n选项A条件：SOV = { has_war = yes }\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("trigger = {"));
    assert!(events.contains("SOV = { has_war = yes }"));
    assert!(!events.contains("raw_trigger"));
}

#[test]
fn apply_event_cards_writes_immediate_effects_and_event_flags() {
    let root = unique_temp_dir("apply-event-cards-immediate-and-flags");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战时会议\n目标：SOV\n命名空间：sov_ai\n立即效果：政治点+25\n只触发一次：是\n主要事件：是\n显示主要：否\n隐藏：否\n选项A：继续",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("fire_only_once = yes"));
    assert!(events.contains("major = yes"));
    assert!(events.contains("show_major = no"));
    assert!(events.contains("hidden = no"));
    assert!(events.contains("immediate = {"));
    assert!(events.contains("add_political_power = 25"));
}

#[test]
fn apply_event_cards_writes_mean_time_to_happen_instead_of_triggered_only() {
    let root = unique_temp_dir("apply-event-cards-mean-time");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：地下联络恢复\n目标：CPC\n命名空间：cpc_chain\n平均发生时间：30天\n选项A：继续联络",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("mean_time_to_happen = {"));
    assert!(events.contains("days = 30"));
    assert!(!events.contains("is_triggered_only = yes"));
}

#[test]
fn apply_event_cards_writes_timeout_days() {
    let root = unique_temp_dir("apply-event-cards-timeout-days");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：最后通牒\n目标：SOV\n命名空间：sov_ai\n限时：6天\n选项A：接受\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("timeout_days = 6"));
    assert!(events.contains("is_triggered_only = yes"));
    assert!(events.contains("add_political_power = 25"));
}

#[test]
fn apply_event_cards_writes_after_and_after_hidden_effects() {
    let root = unique_temp_dir("apply-event-cards-after-effects");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：战后清理\n目标：SOV\n命名空间：sov_ai\n收尾效果：政治点+25\n收尾隐藏效果：稳定度+1%\n选项A：继续",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "SOV", "sov_ai").unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_ai_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("after = {"));
    assert!(events.contains("add_political_power = 25"));
    assert!(events.contains("hidden_effect = {"));
    assert!(events.contains("add_stability = 0.01"));
}

#[test]
fn apply_event_cards_writes_resolved_event_chain_calls() {
    let root = unique_temp_dir("apply-event-cards-chain");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会场里的争论开始转向组织纪律。\n选项A：继续整顿\n隐藏效果A：3天后触发事件 批评与自我批评\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n标题：批评与自我批评\n描述：代表们逐一发言，要求把争论变成制度。\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    let changed = apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(events.contains("id = cpc_chain.1"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
    assert!(events.contains("hidden_effect = {"));
    assert!(events.contains("country_event = { id = cpc_chain.2 days = 3 }"));
    assert!(!events.contains("<event id for"));
    assert!(loc.contains("cpc_chain.2.t:0 \"批评与自我批评\""));
}

#[test]
fn apply_event_cards_writes_structured_next_event_as_hidden_effect() {
    let root = unique_temp_dir("apply-event-cards-structured-next-event");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会场里的争论开始转向组织纪律。\n选项A：继续整顿\n后续事件A：批评与自我批评\n延迟A：3\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n标题：批评与自我批评\n描述：代表们逐一发言，要求把争论变成制度。\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("hidden_effect = {"));
    assert!(events.contains("country_event = { id = cpc_chain.2 days = 3 }"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
    assert!(!events.contains("# TODO: add option effects"));
}

#[test]
fn apply_event_cards_writes_structured_next_news_event() {
    let root = unique_temp_dir("apply-event-cards-structured-next-news");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：发布消息\n后续事件A：整风会议公报\n延迟A：2\n\n事件：整风会议公报\n类型：新闻事件\n目标：CPC\n命名空间：cpc_chain\n选项A：知道了",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("country_event = {"));
    assert!(events.contains("news_event = {"));
    assert!(events.contains("news_event = { id = cpc_chain.2 days = 2 }"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
    assert!(!events.contains("country_event = { id = cpc_chain.2 days = 2 }"));
}

#[test]
fn apply_event_cards_writes_structured_next_event_hours_and_random_hours() {
    let root = unique_temp_dir("apply-event-cards-structured-next-hours");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：稍后通知\n后续事件A：批评与自我批评\n延迟小时A：6\n随机延迟小时A：3\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("country_event = { id = cpc_chain.2 hours = 6 random_hours = 3 }"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
}

#[test]
fn apply_event_cards_writes_structured_next_event_scope() {
    let root = unique_temp_dir("apply-event-cards-structured-next-scope");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：通知来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM\n延迟小时A：6\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("FROM = { country_event = { id = cpc_chain.2 hours = 6 } }"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
}

#[test]
fn apply_event_cards_writes_nested_structured_next_event_scope() {
    let root = unique_temp_dir("apply-event-cards-structured-next-nested-scope");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：通知来源国的来源国\n后续事件A：批评与自我批评\n后续作用域A：FROM.FROM\n延迟小时A：6\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("FROM = { FROM = { country_event = { id = cpc_chain.2 hours = 6 } } }"));
    assert!(events.contains("\tid = cpc_chain.2\n"));
}

#[test]
fn apply_event_cards_writes_multiple_structured_next_events_for_one_option() {
    let root = unique_temp_dir("apply-event-cards-multiple-structured-next");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：同时通知\n后续事件A：批评与自我批评\n延迟A：2\n后续事件A2：整风会议公报\n后续类型A2：新闻事件\n后续作用域A2：ROOT\n延迟小时A2：6\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n类型：新闻事件\n目标：CPC\n命名空间：cpc_chain\n选项A：知道了",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("country_event = { id = cpc_chain.2 days = 2 }"));
    assert!(events.contains("ROOT = { news_event = { id = cpc_chain.3 hours = 6 } }"));
    assert!(events.contains("name = cpc_chain.1.a"));
    assert!(!events.contains("name = cpc_chain.1.a2"));
    assert!(events.contains("\tid = cpc_chain.3\n"));
}

#[test]
fn apply_event_cards_writes_random_structured_next_events_for_one_option() {
    let root = unique_temp_dir("apply-event-cards-random-structured-next");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：交由形势发展\n随机后续事件A：批评与自我批评\n随机后续权重A：70\n随机后续事件A2：整风会议公报\n随机后续类型A2：新闻事件\n随机后续作用域A2：ROOT\n随机后续权重A2：30\n随机后续延迟小时A2：6\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25\n\n事件：整风会议公报\n类型：新闻事件\n目标：CPC\n命名空间：cpc_chain\n选项A：知道了",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("random_list = {"));
    assert!(events.contains("70 = {"));
    assert!(events.contains("country_event = { id = cpc_chain.2 }"));
    assert!(events.contains("30 = {"));
    assert!(events.contains("ROOT = { news_event = { id = cpc_chain.3 hours = 6 } }"));
    assert!(events.contains("name = cpc_chain.1.a"));
    assert!(!events.contains("name = cpc_chain.1.a2"));
}

#[test]
fn apply_event_cards_writes_conditional_structured_next_event() {
    let root = unique_temp_dir("apply-event-cards-conditional-structured-next");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：视战况通知\n后续事件A：批评与自我批评\n后续条件A：战争中\n延迟A：2\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("if = {"));
    assert!(events.contains("limit = {"));
    assert!(events.contains("has_war = yes"));
    assert!(events.contains("country_event = { id = cpc_chain.2 days = 2 }"));
}

#[test]
fn apply_event_cards_writes_structured_next_state_event_with_trigger_for() {
    let root = unique_temp_dir("apply-event-cards-structured-next-state");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：民兵集结\n目标：USA\n命名空间：usa_cw\n选项A：动员各州\n后续事件A：州民兵抵达\n后续类型A：州事件\n后续触发对象A：owner\n延迟A：2\n\n事件：州民兵抵达\n类型：州事件\n目标：USA\n命名空间：usa_cw\n选项A：部署",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "USA", "usa_cw").unwrap();

    let events = fs::read_to_string(root.join("events").join("usa_cw_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("state_event = { id = usa_cw.2 days = 2 trigger_for = owner }"));
    assert!(events.contains("state_event = {"));
    assert!(events.contains("\tid = usa_cw.2\n"));
}

#[test]
fn apply_event_cards_uses_indexed_semantic_event_picture() {
    let root = unique_temp_dir("apply-event-cards-indexed-picture");
    let game = unique_temp_dir("apply-event-cards-game-picture");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("interface").join("eventpictures.gfx"),
        r#"spriteType = { name = "GFX_report_event_generic" texturefile = "gfx/event_pictures/generic.dds" }
spriteType = { name = "GFX_report_event_soviet_workers_revolution" texturefile = "gfx/event_pictures/workers.dds" }"#,
    )
    .unwrap();
    let index = build_game_index(&game).unwrap();
    let cards = parse_cards(
        "事件：工人革命胜利\n类型：新闻事件\n命名空间：sov_news\n选项A：万岁",
        &["事件"],
    );

    apply_event_cards_to_mod_with_index(&root, &cards, "SOV", "sov_news", Some(&index)).unwrap();

    let events = fs::read_to_string(root.join("events").join("sov_news_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(index
        .event_pictures
        .contains("GFX_report_event_soviet_workers_revolution"));
    assert!(events.contains("picture = GFX_report_event_soviet_workers_revolution"));
}

#[test]
fn apply_event_cards_continues_existing_namespace_numbers() {
    let root = unique_temp_dir("apply-event-cards-existing-namespace");
    let events_dir = root.join("events");
    fs::create_dir_all(&events_dir).unwrap();
    let existing_path = events_dir.join("sov_existing_events.txt");
    fs::write(
        &existing_path,
        "add_namespace = sov_nep\n\ncountry_event = { id = sov_nep.17 title = sov_nep.17.t desc = sov_nep.17.d option = { name = sov_nep.17.a } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "事件：新经济政策的未来\n类型：国家事件\n命名空间：sov_nep\n标题：新经济政策的未来\n描述：党内围绕新经济政策展开了争论。\n选项A：继续试验\n效果A：政治点+50",
        &["事件"],
    );

    let changed = apply_event_cards_to_mod(&root, &cards, "SOV", "sov_nep").unwrap();
    let changed_again = apply_event_cards_to_mod(&root, &cards, "SOV", "sov_nep").unwrap();

    let events = fs::read_to_string(&existing_path).unwrap();
    let new_file = root.join("events").join("sov_nep_events.txt");
    let new_file_exists = new_file.exists();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "SOV")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&existing_path));
    assert!(changed_again.is_empty());
    assert!(!new_file_exists);
    assert_eq!(events.matches("add_namespace = sov_nep").count(), 1);
    assert!(events.contains("id = sov_nep.17"));
    assert!(events.contains("id = sov_nep.18"));
    assert!(events.contains("# hoi4skill_card = ev_"));
    assert!(loc.contains("sov_nep.18.t:0 \"新经济政策的未来\""));
    assert!(loc.contains("sov_nep.18.a:0 \"继续试验\""));
}

#[test]
fn apply_event_cards_updates_existing_generated_source_block() {
    let root = unique_temp_dir("apply-event-cards-update-generated-source");
    fs::create_dir_all(&root).unwrap();
    let first = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：先形成初步意见\n效果A：政治点+10",
        &["事件"],
    );
    let second = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：先形成修订意见\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &first, "CPC", "cpc_chain").unwrap();
    let changed = apply_event_cards_to_mod(&root, &second, "CPC", "cpc_chain").unwrap();
    let changed_again = apply_event_cards_to_mod(&root, &second, "CPC", "cpc_chain").unwrap();

    let events_path = root.join("events").join("cpc_chain_events.txt");
    let events = fs::read_to_string(&events_path).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(changed.contains(&events_path));
    assert!(changed_again.is_empty());
    assert!(events.contains("# hoi4skill_source = evsrc_"));
    assert!(events.contains("id = cpc_chain.1"));
    assert_eq!(events.matches("id = cpc_chain.1").count(), 1);
    assert!(events.contains("add_political_power = 25"));
    assert!(!events.contains("add_political_power = 10"));
    assert!(!events.contains("id = cpc_chain.2"));
    assert!(loc.contains("cpc_chain.1.a:0 \"先形成修订意见\""));
    assert!(!loc.contains("cpc_chain.1.a:0 \"先形成初步意见\""));
}

#[test]
fn apply_event_cards_updates_renamed_event_with_stable_event_key() {
    let root = unique_temp_dir("apply-event-cards-update-renamed-event-key");
    fs::create_dir_all(&root).unwrap();
    let first = parse_cards(
        "事件：整风会议召开\n事件键：rectification_opening\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n选项A：先形成意见\n效果A：政治点+10",
        &["事件"],
    );
    let second = parse_cards(
        "事件：整风会议的新阶段\n事件键：rectification_opening\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议的新阶段\n选项A：先形成修订意见\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &first, "CPC", "cpc_chain").unwrap();
    let changed = apply_event_cards_to_mod(&root, &second, "CPC", "cpc_chain").unwrap();
    let changed_again = apply_event_cards_to_mod(&root, &second, "CPC", "cpc_chain").unwrap();

    let events_path = root.join("events").join("cpc_chain_events.txt");
    let events = fs::read_to_string(&events_path).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(changed.contains(&events_path));
    assert!(changed_again.is_empty());
    assert!(events.contains("# hoi4skill_source = evsrc_"));
    assert_eq!(events.matches("id = cpc_chain.1").count(), 1);
    assert!(!events.contains("id = cpc_chain.2"));
    assert!(events.contains("add_political_power = 25"));
    assert!(!events.contains("add_political_power = 10"));
    assert!(loc.contains("cpc_chain.1.t:0 \"整风会议的新阶段\""));
    assert!(loc.contains("cpc_chain.1.a:0 \"先形成修订意见\""));
    assert!(!loc.contains("cpc_chain.1.t:0 \"整风会议召开\""));
}

#[test]
fn apply_event_cards_rejects_duplicate_event_keys_before_write() {
    let root = unique_temp_dir("apply-event-cards-duplicate-event-key");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续\n\n事件：整风会议的新阶段\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续",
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
    assert!(err.contains("duplicate event key `rectification_opening`"));
    assert!(!events_exists);
}

#[test]
fn apply_event_cards_low_level_rejects_duplicate_event_keys() {
    let root = unique_temp_dir("apply-event-cards-low-level-duplicate-event-key");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续\n\n事件：整风会议的新阶段\n事件键：rectification_opening\n命名空间：cpc_chain\n选项A：继续",
        &["事件"],
    );

    let err = apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain")
        .unwrap_err()
        .to_string();
    let events_exists = root.join("events").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("blocked malformed event cards"));
    assert!(err.contains("duplicate event key `rectification_opening`"));
    assert!(!events_exists);
}

#[test]
fn apply_event_cards_does_not_replace_handwritten_same_namespace_event() {
    let root = unique_temp_dir("apply-event-cards-preserve-handwritten-event");
    let events_dir = root.join("events");
    fs::create_dir_all(&events_dir).unwrap();
    let events_path = events_dir.join("cpc_chain_events.txt");
    fs::write(
        &events_path,
        "add_namespace = cpc_chain\n\ncountry_event = { id = cpc_chain.1 title = cpc_chain.1.t desc = cpc_chain.1.d option = { name = cpc_chain.1.a add_political_power = 5 } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：先形成意见\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(&events_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("id = cpc_chain.1 title = cpc_chain.1.t"));
    assert!(events.contains("add_political_power = 5"));
    assert!(events.contains("id = cpc_chain.2"));
    assert!(events.contains("add_political_power = 25"));
}

#[test]
fn apply_event_cards_chain_uses_existing_namespace_next_ids() {
    let root = unique_temp_dir("apply-event-cards-chain-existing-namespace");
    let events_dir = root.join("events");
    fs::create_dir_all(&events_dir).unwrap();
    let existing_path = events_dir.join("cpc_existing_events.txt");
    fs::write(
        &existing_path,
        "add_namespace = cpc_chain\n\ncountry_event = { id = cpc_chain.17 title = cpc_chain.17.t desc = cpc_chain.17.d option = { name = cpc_chain.17.a } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会场里的争论开始转向组织纪律。\n选项A：继续整顿\n隐藏效果A：触发事件 批评与自我批评\n\n事件：批评与自我批评\n目标：CPC\n命名空间：cpc_chain\n标题：批评与自我批评\n描述：代表们逐一发言，要求把争论变成制度。\n选项A：通过决议\n效果A：政治点+25",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(&existing_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("id = cpc_chain.18"));
    assert!(events.contains("id = cpc_chain.19"));
    assert!(events.contains("country_event = { id = cpc_chain.19 }"));
    assert!(!events.contains("country_event = { id = cpc_chain.2 }"));
}

#[test]
fn apply_event_cards_accepts_explicit_existing_event_id_in_chain() {
    let root = unique_temp_dir("apply-event-cards-explicit-existing-event-id");
    let events_dir = root.join("events");
    fs::create_dir_all(&events_dir).unwrap();
    fs::write(
        events_dir.join("cpc_existing_events.txt"),
        "add_namespace = cpc_chain\n\ncountry_event = { id = cpc_chain.17 title = cpc_chain.17.t desc = cpc_chain.17.d option = { name = cpc_chain.17.a } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会场里的争论开始转向组织纪律。\n选项A：回顾旧案\n隐藏效果A：触发事件 cpc_chain.17",
        &["事件"],
    );
    let mut index = GameIndex::default();
    index.effects.insert("country_event".to_string());

    let (chain_index, planned_ids) =
        build_event_chain_index_for_mod_with_ids(&root, &cards, "cpc_chain").unwrap();
    enforce_strict_event_card_gate_with_options_and_chain(
        ValidationOptions {
            strict_code_index: true,
        },
        &cards,
        Some(&index),
        Some(&chain_index),
        Some(&planned_ids),
    )
    .unwrap();
    apply_event_cards_to_mod_with_index(&root, &cards, "CPC", "cpc_chain", Some(&index)).unwrap();

    let events = fs::read_to_string(events_dir.join("cpc_existing_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("id = cpc_chain.17"));
    assert!(events.contains("id = cpc_chain.18"));
    assert!(events.contains("country_event = { id = cpc_chain.17 }"));
    assert!(!events.contains("<event id for"));
}

#[test]
fn apply_event_cards_infers_existing_news_event_type_for_next_id() {
    let root = unique_temp_dir("apply-event-cards-existing-news-event-type");
    let events_dir = root.join("events");
    fs::create_dir_all(&events_dir).unwrap();
    let existing_path = events_dir.join("cpc_existing_events.txt");
    fs::write(
        &existing_path,
        "add_namespace = cpc_chain\n\nnews_event = { id = cpc_chain.17 title = cpc_chain.17.t desc = cpc_chain.17.d option = { name = cpc_chain.17.a } }\n",
    )
    .unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会场里的争论开始转向组织纪律。\n选项A：发布旧案\n后续事件A：cpc_chain.17",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(&existing_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("id = cpc_chain.18"));
    assert!(events.contains("news_event = { id = cpc_chain.17 }"));
    assert!(!events.contains("country_event = { id = cpc_chain.17 }"));
    assert!(!events.contains("<event id for"));
}

#[test]
fn apply_event_cards_without_final_check_skips_post_apply_validation() {
    let root = unique_temp_dir("apply-event-cards-no-final-check");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("events.txt");
    fs::write(
        &input,
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会议出现第三种方案。\n选项A：继续整顿\n选项C：推迟讨论\n后续事件C：组织路线复议\n延迟C：5\n\n事件：组织路线复议\n目标：CPC\n命名空间：cpc_chain\n标题：组织路线复议\n描述：代表们重新审议组织路线。\n选项A：通过决议\n效果A：政治点+25",
    )
    .unwrap();

    cmd_apply_event_cards(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
    ])
    .unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("name = cpc_chain.1.c"));
    assert!(events.contains("country_event = { id = cpc_chain.2 days = 5 }"));
}

#[test]
fn apply_event_cards_writes_default_option_for_next_event_without_option_text() {
    let root = unique_temp_dir("apply-event-cards-default-option-next-event");
    fs::create_dir_all(&root).unwrap();
    let cards = parse_cards(
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n标题：整风会议召开\n描述：会议没有给第三选项写文案。\n后续事件C：组织路线复议\n延迟C：5\n\n事件：组织路线复议\n目标：CPC\n命名空间：cpc_chain\n标题：组织路线复议\n描述：代表们重新审议组织路线。\n选项A：通过决议",
        &["事件"],
    );

    apply_event_cards_to_mod(&root, &cards, "CPC", "cpc_chain").unwrap();

    let events = fs::read_to_string(root.join("events").join("cpc_chain_events.txt")).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "CPC")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(events.contains("name = cpc_chain.1.c"));
    assert!(events.contains("country_event = { id = cpc_chain.2 days = 5 }"));
    assert!(loc.contains("cpc_chain.1.c:0 \"好的。\""));
}

#[test]
fn apply_focus_layout_writes_focus_tree_and_localisation() {
    let root = unique_temp_dir("apply-focus-layout");
    fs::create_dir_all(&root).unwrap();
    let layout = parse_focus_layout(
        "斯大林宪法\n第一个五年计划   互斥       继续新经济政策\n快速工业化  强化国家       发财吧农民   奈普曼入党\n",
        "SOV",
        "sov_alt",
    );

    let changed = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();
    let changed_again = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();

    let focus_file = fs::read_to_string(
        root.join("common")
            .join("national_focus")
            .join("sov_alt_SOV_focus.txt"),
    )
    .unwrap();
    let loc_path = target_localisation_path(&root, "SOV");
    let loc_bytes = fs::read(&loc_path).unwrap();
    let loc = String::from_utf8_lossy(&loc_bytes);
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed_again.is_empty());
    assert!(focus_file.contains("focus_tree = {"));
    assert!(focus_file.contains("id = sov_alt_SOV_focus_tree"));
    assert!(focus_file.contains("tag = SOV"));
    assert!(focus_file.contains("focus = {"));
    assert!(focus_file.contains("id = SOV_first_five_year_plan"));
    assert!(focus_file.contains("prerequisite = { focus = SOV_stalin_constitution }"));
    assert!(focus_file.contains("cost = 10"));
    assert!(focus_file.contains("ai_will_do = {\n\t\t\tfactor = 100\n\t\t}"));
    assert!(focus_file.contains("available = {\n\t\t}"));
    assert!(focus_file.contains("bypass = {\n\t\t}"));
    assert!(focus_file.contains("cancel_if_invalid = yes"));
    assert!(focus_file.contains("continue_if_invalid = no"));
    assert!(focus_file.contains("available_if_capitulated = no"));
    assert!(
        focus_file.contains("mutually_exclusive = { focus = SOV_continue_new_economic_policy }")
    );
    assert!(focus_file.contains("completion_reward = {"));
    assert!(loc_bytes.starts_with(&[0xef, 0xbb, 0xbf]));
    assert!(loc.contains("SOV_first_five_year_plan:0 \"第一个五年计划\""));
    assert!(loc.contains(
        "SOV_first_five_year_plan_desc:0 \"分散的工厂、铁路与计划机关无法独自承担时代的重压。"
    ));
    assert!(!loc.contains("具体效果待补充"));
}

#[test]
fn apply_writer_commands_write_output_reports() {
    let root = unique_temp_dir("apply-writer-output-reports");
    fs::create_dir_all(&root).unwrap();
    let focus_input = root.join("focus_layout.txt");
    let event_input = root.join("event_cards.txt");
    let feature_input = root.join("feature_cards.txt");
    let focus_output = root.join("apply_focus_country_cpc.json");
    let event_output = root.join("apply_events_country_cpc.json");
    let feature_output = root.join("apply_features_country_cpc.json");
    fs::write(&focus_input, "整顿中央机构\n地方组织改造\n").unwrap();
    fs::write(
        &event_input,
        "事件：整风会议召开\n目标：CPC\n命名空间：cpc_chain\n选项A：继续\n效果A：政治点+25",
    )
    .unwrap();
    fs::write(
        &feature_input,
        "决议：没收资本家\n目标：CPC\n效果：政治点+25\n\n民族精神：资本家的反抗\n目标：CPC\n效果：稳定度-10%",
    )
    .unwrap();

    cmd_apply_focus_layout(&[
        "--input".to_string(),
        focus_input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_demo".to_string(),
        "--output".to_string(),
        focus_output.display().to_string(),
    ])
    .unwrap();
    cmd_apply_event_cards(&[
        "--input".to_string(),
        event_input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_chain".to_string(),
        "--output".to_string(),
        event_output.display().to_string(),
    ])
    .unwrap();
    cmd_apply_feature_cards(&[
        "--input".to_string(),
        feature_input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "CPC".to_string(),
        "--prefix".to_string(),
        "cpc_demo".to_string(),
        "--output".to_string(),
        feature_output.display().to_string(),
    ])
    .unwrap();

    let focus_report = read_utf8_lossy(&focus_output).unwrap();
    let event_report = read_utf8_lossy(&event_output).unwrap();
    let feature_report = read_utf8_lossy(&feature_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(focus_report.contains("\"schema\": \"hoi4skill.focus_layout_apply.v1\""));
    assert!(focus_report.contains("\"focus_count\": 2"));
    assert!(focus_report.contains("\"changed_file_count\":"));
    assert!(event_report.contains("\"schema\": \"hoi4skill.event_cards_apply.v1\""));
    assert!(event_report.contains("\"event_count\": 1"));
    assert!(feature_report.contains("\"schema\": \"hoi4skill.feature_cards_apply.v1\""));
    assert!(feature_report.contains("\"feature_count\": 2"));
}

#[test]
fn strict_focus_layout_requires_game_root_before_write() {
    let root = unique_temp_dir("strict-focus-layout-requires-game-root");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("layout.txt");
    fs::write(&input, "工业复兴\n").unwrap();

    let err = cmd_apply_focus_layout(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_test".to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation requires --game-root"));
    assert!(!common_exists);
}

#[test]
fn strict_focus_layout_gate_blocks_unresolved_reward_before_write() {
    let root = unique_temp_dir("strict-focus-layout-prewrite");
    let game = unique_temp_dir("strict-focus-layout-game");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_industrial_revival" texturefile = "gfx/interface/goals/industry.dds" }"#,
    )
    .unwrap();
    let input = root.join("layout.txt");
    fs::write(&input, "工业复兴\n# completion_reward: 外星能量+50\n").unwrap();

    let err = cmd_apply_focus_layout(&[
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        root.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_test".to_string(),
        "--game-root".to_string(),
        game.display().to_string(),
        "--final-check".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let common_exists = root.join("common").exists();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&game).unwrap();

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("外星能量+50"));
    assert!(!common_exists);
}

#[test]
fn strict_focus_layout_gate_blocks_unindexed_reward_effect_before_write() {
    let root = unique_temp_dir("strict-focus-layout-unindexed-reward");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .focus_goal_sprites
        .insert("GFX_goal_industry".to_string());
    index.effects.insert("add_stability".to_string());
    index
        .effects
        .insert("add_scaled_political_power".to_string());
    let layout = FocusLayout {
        tree_id: "kor_ai_focus_tree".to_string(),
        rows: Vec::new(),
        mutuals: Vec::new(),
        focuses: vec![FocusNode {
            title: "工业复兴".to_string(),
            description: None,
            id: "KOR_industrial_revival".to_string(),
            icon: Some("GFX_goal_industry".to_string()),
            x: 0,
            y: 0,
            cost: None,
            relative_position_id: None,
            relative_x: None,
            relative_y: None,
            row: 0,
            column: 0,
            prerequisite: Vec::new(),
            prerequisite_groups: Vec::new(),
            mutually_exclusive: Vec::new(),
            available: Vec::new(),
            bypass: Vec::new(),
            allow_branch: Vec::new(),
            cancel_if_invalid: None,
            continue_if_invalid: None,
            available_if_capitulated: None,
            select_effect: Vec::new(),
            completion_reward: vec!["add_political_power = 50".to_string()],
        }],
    };

    let err = enforce_strict_focus_layout_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &root,
        &layout,
        "KOR",
        Some(&index),
    )
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(err.contains("check-code-symbol --kind effect"));
    assert!(err.contains("related indexed code: effects/effect `add_scaled_political_power`"));
}

#[test]
fn strict_focus_layout_gate_blocks_missing_effect_index_category_before_write() {
    let root = unique_temp_dir("strict-focus-layout-missing-effect-category");
    fs::create_dir_all(&root).unwrap();
    let mut index = GameIndex::default();
    index
        .focus_goal_sprites
        .insert("GFX_goal_industry".to_string());
    let layout = FocusLayout {
        tree_id: "kor_ai_focus_tree".to_string(),
        rows: Vec::new(),
        mutuals: Vec::new(),
        focuses: vec![FocusNode {
            title: "工业复兴".to_string(),
            description: None,
            id: "KOR_industrial_revival".to_string(),
            icon: Some("GFX_goal_industry".to_string()),
            x: 0,
            y: 0,
            cost: None,
            relative_position_id: None,
            relative_x: None,
            relative_y: None,
            row: 0,
            column: 0,
            prerequisite: Vec::new(),
            prerequisite_groups: Vec::new(),
            mutually_exclusive: Vec::new(),
            available: Vec::new(),
            bypass: Vec::new(),
            allow_branch: Vec::new(),
            cancel_if_invalid: None,
            continue_if_invalid: None,
            available_if_capitulated: None,
            select_effect: Vec::new(),
            completion_reward: vec!["add_political_power = 50".to_string()],
        }],
    };

    let err = enforce_strict_focus_layout_gate_with_options(
        ValidationOptions {
            strict_code_index: true,
        },
        &root,
        &layout,
        "KOR",
        Some(&index),
    )
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("strict code index has no indexed effects"));
    assert!(err.contains("documentation/effects_documentation.md"));
}

#[test]
fn strict_parse_focus_layout_requires_game_root_before_output() {
    let root = unique_temp_dir("strict-parse-focus-requires-game-root");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("layout.txt");
    let output = root.join("layout.json");
    fs::write(&input, "工业复兴\n").unwrap();

    let err = cmd_parse_focus_layout(&[
        "--input".to_string(),
        input.display().to_string(),
        "--tag".to_string(),
        "KOR".to_string(),
        "--prefix".to_string(),
        "kor_ai".to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation requires --game-root"));
    assert!(!output_exists);
}

#[test]
fn strict_render_focus_code_blocks_unindexed_reward_effect_before_output() {
    let root = unique_temp_dir("strict-render-focus-code");
    let game = root.join("game");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "KOR = \"countries/Korea.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_industrial_revival" texturefile = "gfx/interface/goals/industry.dds" }"#,
    )
    .unwrap();
    let input = root.join("layout.txt");
    let output = root.join("focus.txt");
    fs::write(&input, "工业复兴\n# completion_reward: 政治点+50\n").unwrap();

    let err = cmd_render_focus_code(&[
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

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed effect `add_political_power`"));
    assert!(!output_exists);
}

#[test]
fn focus_excel_reads_drawn_tree_and_renders_standard_skeleton() {
    let root = unique_temp_dir("focus-excel");
    fs::create_dir_all(&root).unwrap();
    let xlsx = root.join("tree.xlsx");
    write_minimal_focus_xlsx(&xlsx);

    let layout = read_focus_excel_layout(&xlsx, Some("FocusTree"), "SOV", "sov_excel").unwrap();
    let tree = render_focus_tree(&layout, "SOV");
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(layout.focuses.len(), 3);
    assert!(layout
        .focuses
        .iter()
        .any(|focus| focus.id == "SOV_rebuild_committee" && focus.x == 2));
    let industry = layout
        .focuses
        .iter()
        .find(|focus| focus.title == "工业复兴")
        .unwrap();
    assert_eq!(industry.id, "SOV_industrial_revival");
    assert_eq!(industry.x, 0);
    assert_eq!(industry.relative_x, Some(-2));
    assert_eq!(industry.relative_y, Some(2));
    assert_eq!(
        industry.relative_position_id.as_deref(),
        Some("SOV_rebuild_committee")
    );
    let army = layout
        .focuses
        .iter()
        .find(|focus| focus.title == "整顿军队")
        .unwrap();
    assert_eq!(army.x, 4);
    assert_eq!(army.relative_x, Some(2));

    assert!(tree.contains("id = SOV_industrial_revival"));
    assert!(tree.contains("icon = GFX_goal_generic_construct_civ_factory"));
    assert!(tree.contains("x = -2"));
    assert!(tree.contains("relative_position_id = SOV_rebuild_committee"));
    assert!(tree.contains("cost = 10"));
    assert!(tree.contains("factor = 100"));
    assert!(tree.contains("available = {\n\t\t}"));
    assert!(tree.contains("bypass = {\n\t\t}"));
    assert!(tree.contains("cancel_if_invalid = yes"));
    assert!(tree.contains("continue_if_invalid = no"));
    assert!(tree.contains("available_if_capitulated = no"));
    assert!(tree.contains("arms_factory"));
}

#[test]
fn strict_parse_focus_excel_requires_game_root_before_output() {
    let root = unique_temp_dir("strict-parse-focus-excel-root");
    fs::create_dir_all(&root).unwrap();
    let xlsx = root.join("tree.xlsx");
    let output = root.join("focus_review.md");
    write_minimal_focus_xlsx(&xlsx);

    let err = cmd_parse_focus_excel(&[
        "--input".to_string(),
        xlsx.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_excel".to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        output.display().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let output_exists = output.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("strict focus layout generation requires --game-root"));
    assert!(!output_exists);
}

#[test]
fn strict_parse_focus_excel_blocks_unindexed_reward_effect_before_output() {
    let root = unique_temp_dir("strict-parse-focus-excel-reward");
    let game = root.join("game");
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "SOV = \"countries/Soviet.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## Effects\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("goals.gfx"),
        r#"spriteType = { name = "GFX_goal_generic_construct_civ_factory" texturefile = "gfx/interface/goals/factory.dds" }
spriteType = { name = "GFX_goal_army_effort" texturefile = "gfx/interface/goals/army.dds" }
spriteType = { name = "GFX_goal_generic_political_pressure" texturefile = "gfx/interface/goals/politics.dds" }"#,
    )
    .unwrap();
    let xlsx = root.join("tree.xlsx");
    let output = root.join("focus_tree.txt");
    write_minimal_focus_xlsx(&xlsx);

    let err = cmd_parse_focus_excel(&[
        "--input".to_string(),
        xlsx.display().to_string(),
        "--tag".to_string(),
        "SOV".to_string(),
        "--prefix".to_string(),
        "sov_excel".to_string(),
        "--format".to_string(),
        "focus-tree".to_string(),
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

    assert!(err.contains("strict focus layout generation blocked unresolved AI mappings"));
    assert!(err.contains("unindexed effect"));
    assert!(!output_exists);
}

#[test]
fn focus_excel_merges_drawing_chinese_title_with_cell_english_id() {
    let root = unique_temp_dir("focus-excel-drawing-title");
    fs::create_dir_all(&root).unwrap();
    let xlsx = root.join("tree.xlsx");
    write_drawing_title_focus_xlsx(&xlsx);

    let layout = read_focus_excel_layout(&xlsx, Some("FocusTree"), "KOR", "kor_spring").unwrap();
    let json = focus_excel_layout_json(&layout, &xlsx, Some("FocusTree"), "KOR", "kor_spring");
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(layout.focuses.len(), 1);
    assert_eq!(layout.focuses[0].title, "工业复兴");
    assert_eq!(layout.focuses[0].id, "KOR_industry_revival");
    assert!(json.contains("\"title\": \"工业复兴\""));
    assert!(json.contains("\"id\": \"KOR_industry_revival\""));
}

#[test]
fn parse_focus_excel_can_render_markdown_table() {
    let root = unique_temp_dir("focus-excel-markdown");
    fs::create_dir_all(&root).unwrap();
    let xlsx = root.join("tree.xlsx");
    write_minimal_focus_xlsx(&xlsx);

    let markdown =
        render_focus_excel_markdown(&xlsx, Some("FocusTree"), "SOV", "sov_excel").unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(markdown.contains("# Worksheet: FocusTree"));
    assert!(markdown.contains("## Immutable Import Contract"));
    assert!(markdown.contains("- focus_count: 3"));
    assert!(markdown
        .contains("A generated or generic ID never means the worksheet title/content is missing"));
    assert!(markdown.contains("## Original Worksheet Grid"));
    assert!(markdown.contains("## Simulated HOI4 x/y Grid"));
    assert!(markdown.contains("| Row | A | B | C | D |"));
    assert!(markdown.contains("| 1 | 国策树 |  | 重建中央委员会\\|rebuild_committee |  |"));
    assert!(markdown.contains(
        "工业复兴<br>ID: industrial_revival<br>icon: GFX_goal_generic_construct_civ_factory"
    ));
    assert!(markdown.contains("| y\\\\x | 0 | 2 | 4 |"));
    assert!(markdown.contains("重建中央委员会<br><sub>id: SOV_rebuild_committee</sub>"));
}

#[test]
fn parse_focus_excel_default_format_is_model_readable_markdown() {
    assert_eq!(DEFAULT_FOCUS_EXCEL_FORMAT, "markdown");
    assert_eq!(normalise_focus_excel_format("table"), "markdown");
}

#[test]
fn validator_requires_game_index_for_history_files() {
    let root = unique_temp_dir("validate-history-needs-index");
    fs::create_dir_all(root.join("history/states")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"History Index Gate\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("history/states/1-Test.txt"),
        "state = { id = 1 history = { owner = GER } provinces = { 1 } }\n",
    )
    .unwrap();

    let reporter = validate_mod(&root, None).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter.errors.iter().any(|error| {
        error.contains("history files require indexed validation with --game-root")
    }));
}

#[test]
fn new_mod_request_scope_rejects_unrequested_country_and_state_files() {
    let root = unique_temp_dir("validate-new-mod-request-scope");
    fs::create_dir_all(root.join("common/countries")).unwrap();
    fs::create_dir_all(root.join("history/states")).unwrap();
    fs::write(
        root.join("common/countries/KOR.txt"),
        "graphical_culture = asian_gfx\n",
    )
    .unwrap();
    fs::write(
        root.join("history/states/525.txt"),
        "state = { id = 525 history = { owner = KOR } provinces = { 7125 } }\n",
    )
    .unwrap();
    let request = "按照表格生成一个韩国革命mod，事件不少于4个，民族精神不少于5个";
    let mut reporter = Reporter::default();

    check_request_scope_for_new_mod(&root, request, &mut reporter);
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter.errors.iter().any(|error| {
        error.contains("common/countries") && error.contains("country_definition")
    }));
    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("history/states") && error.contains("state_history")));
}

#[test]
fn request_scope_audit_is_generic_for_any_existing_country() {
    let root = unique_temp_dir("validate-generic-country-request-scope");
    fs::create_dir_all(root.join("history/countries")).unwrap();
    fs::write(
        root.join("history/countries/GER - Germany.txt"),
        "capital = 6521\n",
    )
    .unwrap();
    let request = "create a Germany mod with focuses and events";
    let mut reporter = Reporter::default();

    check_request_scope_for_new_mod(&root, request, &mut reporter);
    fs::remove_dir_all(&root).unwrap();

    assert!(reporter
        .errors
        .iter()
        .any(|error| error.contains("history/countries") && error.contains("country_history")));
}

#[test]
fn skill_install_doctor_finds_nested_duplicate_copies() {
    let root = unique_temp_dir("skill-install-doctor-scan");
    let keep = root.join(".opencode/skills/hoi4-mod-maker");
    let backup = root.join(".agents/skills/hoi4-mod-maker.backup-v0.2.0");
    let unrelated = root.join(".codex/skills/unrelated");
    write_test_skill(&keep, "hoi4-mod-maker");
    write_test_skill(&backup, "hoi4-mod-maker");
    write_test_skill(&unrelated, "other-skill");

    let found = find_installed_skill_copies(&[
        root.join(".opencode/skills"),
        root.join(".agents/skills"),
        root.join(".codex/skills"),
    ])
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(found.len(), 2);
    assert!(found.iter().any(|path| path.ends_with("hoi4-mod-maker")));
    assert!(found
        .iter()
        .any(|path| path.ends_with("hoi4-mod-maker.backup-v0.2.0")));
}

#[test]
fn skill_install_doctor_fix_keeps_current_and_removes_old_copies() {
    let root = unique_temp_dir("skill-install-doctor-fix");
    let keep = root.join(".opencode/skills/hoi4-mod-maker");
    let old = root.join(".opencode/skills/hoi4skill-old/hoi4-mod-maker");
    write_test_skill(&keep, "hoi4-mod-maker");
    write_test_skill(&old, "hoi4-mod-maker");
    let found =
        find_installed_skill_copies(&[root.join(".opencode/skills"), root.join(".agents/skills")])
            .unwrap();

    let report = repair_installed_skill_copies(&found, Some(&keep), true).unwrap();

    assert_eq!(report.removed.len(), 1);
    assert!(keep.exists());
    assert!(!old.exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn skill_install_doctor_refuses_ambiguous_automatic_deletion() {
    let root = unique_temp_dir("skill-install-doctor-ambiguous");
    let first = root.join(".opencode/skills/hoi4-mod-maker");
    let second = root.join(".agents/skills/hoi4-mod-maker");
    write_test_skill(&first, "hoi4-mod-maker");
    write_test_skill(&second, "hoi4-mod-maker");
    let found =
        find_installed_skill_copies(&[root.join(".opencode/skills"), root.join(".agents/skills")])
            .unwrap();

    let error = repair_installed_skill_copies(&found, None, true)
        .unwrap_err()
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(error.contains("current skill directory could not be inferred"));
}

#[test]
fn clausewitz_library_builds_and_retrieves_real_block_shapes() {
    let root = unique_temp_dir("clausewitz-library-source");
    let library = unique_temp_dir("clausewitz-library-output");
    fs::create_dir_all(root.join("common/national_focus")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("common/ideas")).unwrap();
    fs::write(
        root.join("common/national_focus/test.txt"),
        r#"focus_tree = {
	id = test_tree
	country = { factor = 0 modifier = { add = 10 tag = TST } }
	focus = {
		id = TST_workers_revolution
		icon = GFX_goal_generic_communism
		x = 0
		y = 0
		cost = 10
		completion_reward = { add_stability = 0.05 }
	}
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("events/test.txt"),
        r#"add_namespace = test
country_event = {
	id = test.1
	title = test.1.t
	desc = test.1.d
	is_triggered_only = yes
	option = { name = test.1.a add_stability = 0.05 }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/ideas/test.txt"),
        r#"ideas = {
	country = {
		TST_planned_economy = {
			picture = planned_economy
			modifier = { production_speed_industrial_complex_factor = 0.05 }
		}
	}
}
"#,
    )
    .unwrap();

    let count = build_clausewitz_library(std::slice::from_ref(&root), &library).unwrap();
    let focuses =
        query_clausewitz_library(&library, "工人 共产主义 革命", Some("focus"), 3).unwrap();
    let events =
        query_clausewitz_library(&library, "revolution country event", Some("event"), 3).unwrap();
    let ideas =
        query_clausewitz_library(&library, "planned economy national spirit", Some("idea"), 3)
            .unwrap();
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&library).unwrap();

    assert!(count >= 4);
    assert!(focuses
        .iter()
        .any(|example| example.code.contains("id = TST_workers_revolution")));
    assert!(events
        .iter()
        .any(|example| example.code.starts_with("country_event = {")));
    assert!(ideas
        .iter()
        .any(|example| example.code.contains("picture = planned_economy")));
}

#[test]
fn clausewitz_library_refuses_to_replace_unrelated_directory() {
    let root = unique_temp_dir("clausewitz-library-safe-source");
    let output = unique_temp_dir("clausewitz-library-unsafe-output");
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("user-file.txt"), "keep me").unwrap();

    let error = build_clausewitz_library(std::slice::from_ref(&root), &output)
        .unwrap_err()
        .to_string();
    assert!(output.join("user-file.txt").is_file());
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&output).unwrap();

    assert!(error.contains("refusing to replace non-library directory"));
}

#[test]
fn mod_code_layer_requires_literal_user_authorization() {
    let roots = vec![PathBuf::from("M:\\mods\\example")];
    let denied = enforce_mod_code_request("给德国制作国策", &roots)
        .unwrap_err()
        .to_string();

    assert!(denied.contains("mod code loading is forbidden"));
    assert!(enforce_mod_code_request("加载 example 模组代码作为参考", &roots).is_ok());
    assert!(enforce_mod_code_request("reference mod code from example", &roots).is_ok());
}

#[test]
fn dependency_mod_path_does_not_authorize_code_library_loading() {
    let args = vec!["--mod-path".to_string(), "M:\\mods\\dependency".to_string()];
    let map = parse_args(&args);

    assert!(code_mod_roots(&map).unwrap().is_empty());
}

#[test]
fn mod_code_layer_is_separate_and_precedes_vanilla_results() {
    let vanilla_root = unique_temp_dir("clausewitz-vanilla-source");
    let mod_root = unique_temp_dir("clausewitz-mod-source");
    let vanilla_library = unique_temp_dir("clausewitz-vanilla-library");
    let mod_library = unique_temp_dir("clausewitz-mod-library");
    fs::create_dir_all(vanilla_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::write(
        vanilla_root.join("events/base.txt"),
        "country_event = {\n id = base.1\n is_triggered_only = yes\n option = { name = base.1.a }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("events/mod.txt"),
        "country_event = {\n id = custom_mod.1\n is_triggered_only = yes\n option = { name = custom_mod.1.a }\n}\n",
    )
    .unwrap();
    build_clausewitz_library(std::slice::from_ref(&vanilla_root), &vanilla_library).unwrap();
    build_clausewitz_library(std::slice::from_ref(&mod_root), &mod_library).unwrap();

    let results = query_clausewitz_libraries(
        &[mod_library.clone(), vanilla_library.clone()],
        "country event",
        Some("event"),
        2,
    )
    .unwrap();
    fs::remove_dir_all(&vanilla_root).unwrap();
    fs::remove_dir_all(&mod_root).unwrap();
    fs::remove_dir_all(&vanilla_library).unwrap();
    fs::remove_dir_all(&mod_library).unwrap();

    assert_eq!(results[0].symbol, "custom_mod.1");
    assert_eq!(results[1].symbol, "base.1");
}

#[test]
fn workflow_input_from_xlsx_preserves_structured_layout_without_text_round_trip() {
    let root = unique_temp_dir("workflow-xlsx-input");
    fs::create_dir_all(&root).unwrap();
    let xlsx = root.join("tree.xlsx");
    write_minimal_focus_xlsx(&xlsx);

    let input = workflow_input_from_path(&xlsx, Some("FocusTree"), "SOV", "sov_excel").unwrap();
    let layout = input.focus_layout.as_ref().unwrap();
    let workflow = run_workflow_json_with_focus_layout(
        &input.text,
        Some(layout),
        None,
        "SOV",
        "sov_excel",
        None,
        true,
        None,
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(input.text.contains("# Worksheet: FocusTree"));
    assert!(input.text.contains("## Simulated HOI4 x/y Grid"));
    assert!(input.text.contains("## Immutable Excel Import Contract"));
    assert!(!input.text.contains("\n国策树："));
    assert_eq!(layout.focuses.len(), 3);
    assert_eq!(layout.focuses[0].title, "重建中央委员会");
    assert_eq!(layout.focuses[1].title, "工业复兴");
    assert_eq!(layout.focuses[2].title, "整顿军队");
    assert_eq!(
        layout.focuses[1].relative_position_id.as_deref(),
        Some("SOV_rebuild_committee")
    );
    assert_eq!(layout.focuses[1].relative_x, Some(-2));
    assert_eq!(layout.focuses[2].relative_x, Some(2));
    assert!(workflow.contains("\"focus_layout\": true"));
    assert!(workflow.contains("SOV_industrial_revival"));
    assert!(workflow.contains(
        "\"id\": \"SOV_industrial_revival\", \"icon\": \"GFX_goal_generic_construct_civ_factory\", \"x\": -2, \"y\": 2, \"worksheet_x\": 0, \"worksheet_y\": 2, \"relative_position_id\": \"SOV_rebuild_committee\""
    ));
}

#[test]
fn parse_focus_layout_anchors_positions_to_start_focus() {
    let layout = parse_focus_layout("开端\n左线   中线   右线\n", "CPC", "cpc_demo");
    let root = layout.focuses.iter().find(|focus| focus.row == 0).unwrap();
    let middle = layout
        .focuses
        .iter()
        .find(|focus| focus.title == "中线")
        .unwrap();

    assert_eq!(root.relative_position_id, None);
    assert_eq!(
        middle.relative_position_id.as_deref(),
        Some(root.id.as_str())
    );
    assert_eq!(middle.relative_x, Some(0));
    assert_eq!(middle.relative_y, Some(1));
}

#[test]
fn parse_focus_layout_replaces_position_fallback_ids() {
    let layout = parse_focus_layout(
        "???\n奇怪|focus_3_0\n怪名|abc_focus_3_0\n",
        "SOV",
        "sov_demo",
    );
    let ids = layout
        .focuses
        .iter()
        .map(|focus| focus.id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        ids,
        vec![
            "SOV_generated_focus_1",
            "SOV_generated_focus_2",
            "SOV_generated_focus_3"
        ]
    );
    assert!(!ids.iter().any(|id| is_position_fallback_focus_id(id)));
}

#[test]
fn focus_excel_replaces_position_fallback_ids() {
    let imported = ExcelFocusImport {
        cells: vec![
            ExcelFocusCell {
                row: 3,
                column: 0,
                title: "???".to_string(),
                id_hint: None,
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 3,
                column: 2,
                title: "奇怪".to_string(),
                id_hint: Some("focus_3_0".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
        ],
        mutual_markers: Vec::new(),
    };

    let layout = focus_layout_from_excel_cells(imported, "SOV", "sov_demo").unwrap();
    let ids = layout
        .focuses
        .iter()
        .map(|focus| focus.id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(ids, vec!["SOV_generated_focus_1", "SOV_generated_focus_2"]);
    assert!(!ids.iter().any(|id| is_position_fallback_focus_id(id)));
}

#[test]
fn focus_excel_preserves_only_explicit_mutual_exclusion_pair() {
    let imported = ExcelFocusImport {
        cells: vec![
            ExcelFocusCell {
                row: 0,
                column: 0,
                title: "邀请盟军调停".to_string(),
                id_hint: Some("invite_allied_mediation".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 0,
                column: 2,
                title: "接触中苏".to_string(),
                id_hint: Some("contact_ccp_soviet_union".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 1,
                column: 0,
                title: "临时政府归来".to_string(),
                id_hint: Some("provisional_government_returns".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 1,
                column: 2,
                title: "苏维埃政权".to_string(),
                id_hint: Some("soviet_power".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 2,
                column: 0,
                title: "夺取平壤".to_string(),
                id_hint: Some("capture_pyongyang".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
            ExcelFocusCell {
                row: 2,
                column: 2,
                title: "夺取汉城".to_string(),
                id_hint: Some("capture_seoul".to_string()),
                icon: None,
                completion_reward: Vec::new(),
            },
        ],
        mutual_markers: vec![(2, 1)],
    };

    let layout = focus_layout_from_excel_cells(imported, "KOR", "kor_spring").unwrap();
    let json = focus_excel_layout_json(
        &layout,
        Path::new("tree.xlsx"),
        Some("FocusTree"),
        "KOR",
        "kor_spring",
    );

    assert_eq!(
        layout.mutuals,
        vec![(
            "KOR_capture_pyongyang".to_string(),
            "KOR_capture_seoul".to_string(),
            2
        )]
    );
    assert!(json.contains("\"left\": \"KOR_capture_pyongyang\", \"right\": \"KOR_capture_seoul\""));
    assert!(!json.contains(
        "\"left\": \"KOR_invite_allied_mediation\", \"right\": \"KOR_contact_ccp_soviet_union\""
    ));
    assert!(!json.contains(
        "\"left\": \"KOR_provisional_government_returns\", \"right\": \"KOR_soviet_power\""
    ));
}

#[test]
fn excel_mutual_marker_accepts_descriptive_text() {
    assert!(is_excel_mutual_marker(
        "互斥（大韩民国和朝鲜苏维埃政权互斥）"
    ));
    assert!(is_excel_mutual_marker("相互排斥：左线和右线"));
    assert!(!is_excel_mutual_marker(
        "路线说明：大韩民国和朝鲜苏维埃政权互斥"
    ));
}

#[test]
fn focus_excel_json_marks_unresolved_rewards_as_blocked() {
    let layout = FocusLayout {
        tree_id: "sov_excel_SOV_focus_tree".to_string(),
        rows: Vec::new(),
        mutuals: Vec::new(),
        focuses: vec![FocusNode {
            title: "整训舰队".to_string(),
            description: None,
            id: "SOV_fleet_drill".to_string(),
            icon: None,
            x: 0,
            y: 0,
            cost: None,
            relative_position_id: None,
            relative_x: None,
            relative_y: None,
            row: 0,
            column: 0,
            prerequisite: Vec::new(),
            prerequisite_groups: Vec::new(),
            mutually_exclusive: Vec::new(),
            available: Vec::new(),
            bypass: Vec::new(),
            allow_branch: Vec::new(),
            cancel_if_invalid: None,
            continue_if_invalid: None,
            available_if_capitulated: None,
            select_effect: Vec::new(),
            completion_reward: vec![
                "# 获得民族精神 舰队整训 -> add_ideas = <idea id for 舰队整训> ()".to_string(),
            ],
        }],
    };
    let json = focus_excel_layout_json(
        &layout,
        Path::new("tree.xlsx"),
        Some("FocusTree"),
        "SOV",
        "sov_excel",
    );

    assert!(json.contains("\"safety\": {\"status\": \"blocked\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("<idea id for 舰队整训>"));
}

#[test]
fn apply_focus_layout_extends_existing_country_focus_tree() {
    let root = unique_temp_dir("apply-focus-layout-existing-tree");
    let focus_dir = root.join("common").join("national_focus");
    fs::create_dir_all(&focus_dir).unwrap();
    let existing_path = focus_dir.join("sov_existing.txt");
    fs::write(
        &existing_path,
        "focus_tree = {\n\tid = sov_existing_focus\n\tcountry = { factor = 0 modifier = { add = 10 tag = SOV } }\n\tfocus = {\n\t\tid = SOV_old_industry\n\t\tx = 0\n\t\ty = 3\n\t}\n}\n",
    )
    .unwrap();
    let layout = parse_focus_layout_with_rewards(
        "重启西伯利亚干线\n# completion_reward: 3个军工厂\n",
        "SOV",
        "sov_alt",
    );

    let changed = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();
    let changed_again = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();

    let existing = fs::read_to_string(&existing_path).unwrap();
    let new_file = root
        .join("common")
        .join("national_focus")
        .join("sov_alt_SOV_focus.txt");
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "SOV")).unwrap())
        .to_string();
    let new_file_exists = new_file.exists();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&existing_path));
    assert!(changed_again.is_empty());
    assert!(!new_file_exists);
    assert_eq!(existing.matches("focus_tree = {").count(), 1);
    assert!(existing.contains("id = SOV_old_industry"));
    assert!(existing.contains("id = SOV_reopen_siberian_mainline"));
    assert!(existing.contains("\t\ty = 4"));
    assert!(existing.contains("type = arms_factory level = 3"));
    assert!(loc.contains("SOV_reopen_siberian_mainline:0 \"重启西伯利亚干线\""));
}

#[test]
fn apply_focus_layout_avoids_existing_focus_id_collision() {
    let root = unique_temp_dir("apply-focus-layout-id-collision");
    let focus_dir = root.join("common").join("national_focus");
    fs::create_dir_all(&focus_dir).unwrap();
    let target_path = focus_dir.join("sov_existing.txt");
    fs::write(
        &target_path,
        "focus_tree = {\n\tid = sov_existing_focus\n\tcountry = { factor = 0 modifier = { add = 10 tag = SOV } }\n\tfocus = {\n\t\tid = SOV_old_industry\n\t\tx = 0\n\t\ty = 3\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        focus_dir.join("sov_other.txt"),
        "focus_tree = {\n\tid = sov_other_focus\n\tcountry = { factor = 0 modifier = { add = 10 tag = GER } }\n\tfocus = {\n\t\tid = SOV_reopen_siberian_mainline\n\t\tx = 0\n\t\ty = 0\n\t}\n}\n",
    )
    .unwrap();
    let layout = parse_focus_layout("重启西伯利亚干线\n", "SOV", "sov_alt");

    let changed = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();
    let changed_again = apply_focus_layout_to_mod(&root, &layout, "SOV", "sov_alt").unwrap();

    let target = fs::read_to_string(&target_path).unwrap();
    let loc = String::from_utf8_lossy(&fs::read(target_localisation_path(&root, "SOV")).unwrap())
        .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed.len(), 2);
    assert!(changed.contains(&target_path));
    assert!(changed_again.is_empty());
    assert!(!target.contains("\t\tid = SOV_reopen_siberian_mainline\n\t\tx = 0\n\t\ty = 4"));
    assert!(target.contains("id = SOV_reopen_siberian_mainline_2"));
    assert!(!target.contains("id = SOV_reopen_siberian_mainline_3"));
    assert!(loc.contains("SOV_reopen_siberian_mainline_2:0 \"重启西伯利亚干线\""));
    assert!(!loc.contains("SOV_reopen_siberian_mainline_3"));
}

#[test]
fn validator_collects_event_localisation_refs_and_option_warnings() {
    let path = Path::new("M:\\mod\\events\\sov_nep_events.txt");
    let text = r#"
add_namespace = sov_nep
news_event = { id = sov_nep.1 title = sov_nep.1.t desc = sov_nep.1.d
  option = { name = sov_nep.1.a add_political_power = 50 }
  option = { add_stability = 0.02 }
}
"#;
    let mut refs = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_localisation_refs(path, text, &mut refs, &mut reporter);

    assert!(refs.contains_key("sov_nep.1.t"));
    assert!(refs.contains_key("sov_nep.1.d"));
    assert!(refs.contains_key("sov_nep.1.a"));
    assert!(reporter.warnings.iter().any(|warning| warning
        .contains("event block should include is_triggered_only = yes or mean_time_to_happen")));
    assert!(reporter
        .warnings
        .iter()
        .any(|warning| warning.contains("event option block should include name")));
}

#[test]
fn validator_warns_when_event_id_uses_undeclared_namespace() {
    let path = Path::new("M:\\mod\\events\\bad_events.txt");
    let text = r#"
add_namespace = sov_nep
country_event = {
	id = other_ns.1
	title = other_ns.1.t
	desc = other_ns.1.d
	is_triggered_only = yes
	option = { name = other_ns.1.a }
}
"#;
    let mut ids = BTreeMap::new();
    let mut namespaces = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_ids_and_namespaces(path, text, &mut ids, &mut namespaces, &mut reporter);

    assert!(ids.contains_key("other_ns.1"));
    assert!(namespaces.contains_key("sov_nep"));
    assert!(reporter.warnings.iter().any(|warning| warning
        .contains("event id other_ns.1 uses namespace other_ns, but this file declares sov_nep")));
}

#[test]
fn validator_accepts_multiple_top_level_event_namespaces_and_max_id() {
    let path = Path::new("M:\\mod\\events\\multi_events.txt");
    let text = r#"
add_namespace = sov_nep
add_namespace = fer_news

country_event = {
	id = sov_nep.200000
	title = sov_nep.200000.t
	desc = sov_nep.200000.d
	is_triggered_only = yes
	option = { name = sov_nep.200000.a }
}

news_event = {
	id = fer_news.1
	title = fer_news.1.t
	desc = fer_news.1.d
	is_triggered_only = yes
	option = { name = fer_news.1.a }
}
"#;
    let mut ids = BTreeMap::new();
    let mut namespaces = BTreeMap::new();
    let mut reporter = Reporter::default();

    collect_ids_and_namespaces(path, text, &mut ids, &mut namespaces, &mut reporter);

    assert!(namespaces.contains_key("sov_nep"));
    assert!(namespaces.contains_key("fer_news"));
    assert!(ids.contains_key("sov_nep.200000"));
    assert!(ids.contains_key("fer_news.1"));
    assert!(reporter.warnings.is_empty());
}
