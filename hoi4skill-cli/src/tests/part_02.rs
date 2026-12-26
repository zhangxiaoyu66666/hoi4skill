#[allow(unused_imports)]
use super::*;

#[test]
fn p24_unit_taxonomy_builds_dynamic_parent_mod_aliases_and_classes() {
    let root = unique_temp_dir("p24-unit-taxonomy");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    let parent_mod = root.join("parent_mod");
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(parent_mod.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { sprite = infantry } field_hospital = { group = support } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  field_hospital:0 \"野战医院\"\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("common")
            .join("units")
            .join("owb_units.txt"),
        "sub_units = { owb_axe_girl = { sprite = infantry } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("localisation")
            .join("simp_chinese")
            .join("owb_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  owb_axe_girl:0 \"刀斧少女\"\n",
    )
    .unwrap();

    let taxonomy = root.join("unit_taxonomy.json");
    cmd_unit_taxonomy_build(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_mod.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        taxonomy.to_string_lossy().to_string(),
    ])
    .unwrap();
    let intent = root.join("unit_intent.json");
    cmd_unit_intent_classify(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建刀斧少女师，五刀斧少女，支援连：野战医院".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        intent.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_unit_taxonomy_audit(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let taxonomy_json = read_utf8_lossy(&taxonomy).unwrap();
    let intent_json = read_utf8_lossy(&intent).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(taxonomy_json.contains("\"schema\": \"hoi4skill.unit_taxonomy.v1\""));
    assert!(taxonomy_json.contains("\"id\": \"owb_axe_girl\""));
    assert!(
        taxonomy_json.contains("\"aliases\": [\"owb_axe_girl\", \"owb axe girl\", \"刀斧少女\"]")
    );
    assert!(taxonomy_json.contains("\"id\": \"field_hospital\", \"class\": \"support_company\""));
    assert!(intent_json.contains("\"schema\": \"hoi4skill.unit_intent_classify.v1\""));
    assert!(intent_json.contains("\"id\": \"owb_axe_girl\""));
    assert!(intent_json.contains("\"id\": \"field_hospital\""));
}

#[test]
fn p93_oob_template_resolve_uses_parent_mod_aliases_without_hardcoding() {
    let root = unique_temp_dir("p93-oob-template-resolve");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    let parent_mod = root.join("parent_mod");
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { sprite = infantry } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("common")
            .join("units")
            .join("custom_units.txt"),
        "sub_units = { owb_axe_girl = { sprite = infantry } owb_ghoul = { sprite = infantry } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("localisation")
            .join("simp_chinese")
            .join("custom_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  owb_axe_girl:0 \"刀斧少女\"\n  owb_ghoul:0 \"尸鬼\"\n",
    )
    .unwrap();

    let taxonomy = root.join("unit_taxonomy.json");
    let resolved = root.join("oob_template_resolve.json");
    let phase = root.join("p93.json");
    cmd_unit_taxonomy_build(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_mod.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        taxonomy.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_oob_template_resolve(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建废土突击师，五刀斧少女三尸鬼".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        resolved.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P93".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&resolved).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.oob_template_resolve.v1\""));
    assert!(json.contains("\"status\": \"oob_template_resolved\""));
    assert!(json.contains("\"kind\": \"land\""));
    assert!(json.contains("\"id\": \"owb_axe_girl\""));
    assert!(json.contains("\"id\": \"owb_ghoul\""));
    assert!(json.contains("\"sub_unit\": \"owb_axe_girl\", \"count\": 5"));
    assert!(json.contains("\"sub_unit\": \"owb_ghoul\", \"count\": 3"));
    assert!(json.contains("unit aliases are read from indexed game/parent/target common/units"));
    assert!(phase_json.contains("\"phase_filter\": \"P93\""));
    assert!(phase_json.contains("\"command\": \"oob-template-resolve\""));
    assert!(phase_json.contains("unit-taxonomy-build + oob-kind-classify + division-template-plan + air-oob-plan + naval-oob-plan"));
}

#[test]
fn p24_unit_taxonomy_blocks_unknown_parent_mod_units_before_oob_writing() {
    let root = unique_temp_dir("p24-unit-taxonomy-unknown");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    let parent_mod = root.join("parent_mod");
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { sprite = infantry } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("common")
            .join("units")
            .join("owb_units.txt"),
        "sub_units = { owb_ghoul = { } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("localisation")
            .join("simp_chinese")
            .join("owb_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  owb_ghoul:0 \"尸鬼\"\n",
    )
    .unwrap();

    let taxonomy = root.join("unit_taxonomy.json");
    cmd_unit_taxonomy_build(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_mod.to_string_lossy().to_string(),
        "--output".to_string(),
        taxonomy.to_string_lossy().to_string(),
    ])
    .unwrap();
    let err = cmd_unit_intent_classify(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建尸鬼师，三尸鬼".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let audit_err = cmd_unit_taxonomy_audit(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let taxonomy_json = read_utf8_lossy(&taxonomy).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(taxonomy_json.contains("\"id\": \"owb_ghoul\", \"class\": \"special_or_unknown\""));
    assert!(taxonomy_json.contains("\"aliases\": [\"owb_ghoul\", \"owb ghoul\", \"尸鬼\"]"));
    assert!(err.contains("matched units require user classification"));
    assert!(audit_err.contains("special_or_unknown"));
}

#[test]
fn p25_division_template_routes_regiments_and_support_then_applies_to_oob() {
    let root = unique_temp_dir("p25-division-template");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { sprite = infantry } artillery_brigade = { sprite = artillery } engineer = { group = support } recon = { group = support } logistics_company = { group = support } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  infantry:0 \"步兵\"\n  artillery_brigade:0 \"炮兵\"\n  engineer:0 \"工兵\"\n  recon:0 \"侦察\"\n  logistics_company:0 \"后勤\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "# existing OOB\n",
    )
    .unwrap();

    let taxonomy = root.join("unit_taxonomy.json");
    cmd_unit_taxonomy_build(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        taxonomy.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan = root.join("division_template_plan.json");
    cmd_division_template_plan(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--text".to_string(),
        "红军突击师，九步兵三炮兵，支援连：工兵、侦察、后勤".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_division_template_audit(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    let apply = root.join("division_template_apply.json");
    cmd_division_template_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let oob =
        read_utf8_lossy(&mod_root.join("history").join("units").join("PRC_1936.txt")).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"schema\": \"hoi4skill.division_template_plan.v1\""));
    assert!(plan_json.contains("\"sub_unit\": \"infantry\", \"count\": 9"));
    assert!(plan_json.contains("\"sub_unit\": \"artillery_brigade\", \"count\": 3"));
    assert!(plan_json.contains("\"support\": [{\"sub_unit\": \"engineer\", \"count\": 1"));
    assert!(plan_json.contains("\"sub_unit\": \"recon\", \"count\": 1"));
    assert!(plan_json.contains("\"sub_unit\": \"logistics_company\", \"count\": 1"));
    assert!(apply_json.contains("\"status\": \"division_template_applied\""));
    assert!(oob.contains("division_template = {\n\tname = \"红军突击师\""));
    assert!(oob.contains("\tregiments = {"));
    assert!(oob.contains("infantry = {"));
    assert!(oob.contains("artillery_brigade = {"));
    assert!(oob.contains("\tsupport = {"));
    assert!(oob.contains("engineer = {"));
    assert!(oob.contains("recon = {"));
    assert!(oob.contains("logistics_company = {"));
}

#[test]
fn p25_division_template_blocks_unknown_unit_classes() {
    let root = unique_temp_dir("p25-division-template-unknown");
    let taxonomy = root.join("unit_taxonomy.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &taxonomy,
        "{\n  \"schema\": \"hoi4skill.unit_taxonomy.v1\",\n  \"ok\": false,\n  \"units\": [{\"id\": \"owb_ghoul\", \"class\": \"special_or_unknown\", \"aliases\": [\"owb_ghoul\", \"尸鬼\"], \"source_file\": \"common/units/owb.txt\", \"source_kind\": \"dependency\", \"evidence\": [\"no_known_class_fields\"]}],\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    let err = cmd_division_template_plan(&[
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--text".to_string(),
        "尸鬼师，三尸鬼".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("cannot write unknown unit classes"));
}

#[test]
fn p26_oob_kind_routes_air_and_naval_away_from_land_writers() {
    let root = unique_temp_dir("p26-typed-oob");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units").join("equipment")).unwrap();
    fs::create_dir_all(game_root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = { fighter_equipment_0 = { } destroyer_1 = { } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("buildings")
            .join("00_buildings.txt"),
        "air_base = { max_level = 10 }\nnaval_base = { max_level = 10 }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Test.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 200 } }\n",
    )
    .unwrap();

    let kind = root.join("oob_kind.json");
    cmd_oob_kind_classify(&[
        "--text".to_string(),
        "两个战斗机联队部署南昌".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        kind.to_string_lossy().to_string(),
    ])
    .unwrap();
    let air = root.join("air_oob_plan.json");
    cmd_air_oob_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--equipment".to_string(),
        "fighter_equipment_0".to_string(),
        "--province".to_string(),
        "100".to_string(),
        "--amount".to_string(),
        "100".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        air.to_string_lossy().to_string(),
    ])
    .unwrap();
    let naval = root.join("naval_oob_plan.json");
    cmd_naval_oob_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--equipment".to_string(),
        "destroyer_1".to_string(),
        "--province".to_string(),
        "200".to_string(),
        "--amount".to_string(),
        "4".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        naval.to_string_lossy().to_string(),
    ])
    .unwrap();
    let apply = root.join("oob_kind_apply.json");
    let output_dir = root.join("apply_pack");
    cmd_oob_kind_apply(&[
        "--input".to_string(),
        air.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();

    let kind_json = read_utf8_lossy(&kind).unwrap();
    let air_json = read_utf8_lossy(&air).unwrap();
    let naval_json = read_utf8_lossy(&naval).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let readme_exists = output_dir.join("README.md").exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(kind_json.contains("\"kind\": \"air\""));
    assert!(air_json.contains("\"kind\": \"air\""));
    assert!(air_json.contains("\"required_building\": \"air_base\""));
    assert!(naval_json.contains("\"kind\": \"naval\""));
    assert!(naval_json.contains("\"required_building\": \"naval_base\""));
    assert!(apply_json.contains("\"status\": \"oob_kind_apply_pack_written\""));
    assert!(readme_exists);
}

#[test]
fn p26_air_oob_plan_blocks_missing_base_evidence() {
    let root = unique_temp_dir("p26-air-oob-missing-base");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units").join("equipment")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = { fighter_equipment_0 = { } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Test.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 } }\n",
    )
    .unwrap();

    let err = cmd_air_oob_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--equipment".to_string(),
        "fighter_equipment_0".to_string(),
        "--province".to_string(),
        "100".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("air_base"));
}

#[test]
fn p13_mio_tech_equipment_and_modifier_family_scope_gates_work() {
    let root = unique_temp_dir("p13-scope");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units").join("equipment")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## political_power_gain\n## state_resource_oil\n## mio_cost_reduction\n## equipment_bonus_factor\n## research_speed_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## set_technology\n## add_ideas\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("technologies")
            .join("00_tech.txt"),
        "technologies = { infantry_weapons = { categories = { infantry } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = { infantry_equipment = { type = infantry } }\n",
    )
    .unwrap();

    let mio = root.join("mio.json");
    let tech = root.join("tech_scope.json");
    let equipment = root.join("equipment_scope.json");
    let catalog = root.join("family.json");
    cmd_mio_intent_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建坦克设计商MIO".to_string(),
        "--modifier".to_string(),
        "mio_cost_reduction".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        mio.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_tech_scope_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--technology".to_string(),
        "infantry_weapons".to_string(),
        "--effect".to_string(),
        "set_technology".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        tech.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_equipment_scope_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--equipment".to_string(),
        "infantry_equipment".to_string(),
        "--container".to_string(),
        "equipment".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        equipment.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_modifier_family_catalog(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--family".to_string(),
        "mio".to_string(),
        "--output".to_string(),
        catalog.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_mio = cmd_mio_intent_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建MIO".to_string(),
        "--modifier".to_string(),
        "state_resource_oil".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_equipment_scope = cmd_equipment_scope_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--equipment".to_string(),
        "infantry_equipment".to_string(),
        "--container".to_string(),
        "national_spirit".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_tech_effect = cmd_tech_scope_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--technology".to_string(),
        "infantry_weapons".to_string(),
        "--effect".to_string(),
        "add_ideas".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let mio_json = read_utf8_lossy(&mio).unwrap();
    let tech_json = read_utf8_lossy(&tech).unwrap();
    let equipment_json = read_utf8_lossy(&equipment).unwrap();
    let catalog_json = read_utf8_lossy(&catalog).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(mio_json.contains("\"schema\": \"hoi4skill.mio_intent_plan.v1\""));
    assert!(tech_json.contains("\"schema\": \"hoi4skill.tech_scope_audit.v1\""));
    assert!(equipment_json.contains("\"schema\": \"hoi4skill.equipment_scope_audit.v1\""));
    assert!(catalog_json.contains("\"schema\": \"hoi4skill.modifier_family_catalog.v1\""));
    assert!(catalog_json.contains("mio_cost_reduction"));
    assert!(bad_mio.contains("not `mio`"));
    assert!(bad_equipment_scope.contains("national_spirit"));
    assert!(bad_tech_effect.contains("not classified as safe"));
}

#[test]
fn p14_parent_mod_override_and_freshness_audits_work() {
    let root = unique_temp_dir("p14-parent");
    let target = root.join("submod");
    let parent = root.join("parent");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(target.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(parent.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(&game).unwrap();
    fs::write(
        parent.join("common").join("national_focus").join("RUS.txt"),
        "focus_tree = { id = rus_tree focus = { id = RUS_old } }\n",
    )
    .unwrap();
    fs::write(
        target.join("common").join("national_focus").join("RUS.txt"),
        "focus_tree = { id = rus_tree focus = { id = RUS_new } }\n",
    )
    .unwrap();
    fs::write(game.join("descriptor.mod"), "name=\"HOI4\"\n").unwrap();

    let diff = root.join("parent_diff.json");
    let risk = root.join("override_risk.json");
    let freshness = root.join("freshness.json");
    let stale = root.join("stale.json");
    let knowledge = root.join("knowledge.json");
    fs::write(
        &knowledge,
        "{ \"files\": [ { \"path\": \"common/national_focus/RUS.txt\", \"change\": \"changed\" } ] }\n",
    )
    .unwrap();
    cmd_parent_mod_diff_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/national_focus/RUS.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        diff.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_override_risk_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--output".to_string(),
        risk.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_dependency_freshness_check(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--output".to_string(),
        freshness.to_string_lossy().to_string(),
    ])
    .unwrap();
    let stale_err = cmd_stale_template_audit(&[
        "--knowledge".to_string(),
        knowledge.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        stale.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let diff_json = read_utf8_lossy(&diff).unwrap();
    let risk_json = read_utf8_lossy(&risk).unwrap();
    let freshness_json = read_utf8_lossy(&freshness).unwrap();
    let stale_json = read_utf8_lossy(&stale).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(diff_json.contains("\"schema\": \"hoi4skill.parent_mod_diff_plan.v1\""));
    assert!(diff_json.contains("\"relation\": \"overrides_parent\""));
    assert!(risk_json.contains("\"schema\": \"hoi4skill.override_risk_audit.v1\""));
    assert!(risk_json.contains("\"overlap_count\": 1"));
    assert!(freshness_json.contains("\"schema\": \"hoi4skill.dependency_freshness_check.v1\""));
    assert!(freshness_json.contains("\"fingerprint\""));
    assert!(stale_json.contains("\"schema\": \"hoi4skill.stale_template_audit.v1\""));
    assert!(stale_json.contains("\"stale_detected\": true"));
    assert!(stale_err.contains("stale templates detected"));
}

#[test]
fn p15_runtime_error_regression_and_playable_gate_work() {
    let root = unique_temp_dir("p15-runtime");
    let mod_root = root.join("mod");
    fs::create_dir_all(mod_root.join("events")).unwrap();
    let before = root.join("before_error.log");
    let after = root.join("after_error.log");
    let bracket_log = root.join("bracket_error.log");
    fs::write(
        &before,
        "[00:00:01][effect.cpp:1]: Error: unknown effect in file: \"events/OLD.txt\" line: 1\n",
    )
    .unwrap();
    fs::write(
        &after,
        "[00:00:01][effect.cpp:1]: Error: unknown effect in file: \"events/OLD.txt\" line: 1\n[00:00:02][effect.cpp:2]: Error: unknown effect in file: \"events/CHI.txt\" line: 9\n",
    )
    .unwrap();
    fs::write(
        &bracket_log,
        "[19:45:46][no_game_date][dlc.cpp:218]: Invalid supported_version in file: mod/test.mod line: 6\n",
    )
    .unwrap();
    let baseline = root.join("baseline.json");
    let bracket_baseline = root.join("bracket_baseline.json");
    let bracket_regression = root.join("bracket_regression.json");
    let regression = root.join("regression.json");
    let smoke = root.join("smoke.json");
    let gate = root.join("gate.json");
    let validation = root.join("validation.json");
    let route = root.join("route.json");
    fs::write(&validation, "{\"ok\": true}\n").unwrap();
    fs::write(&route, "{\"ok\": true, \"status\": \"route_ready\"}\n").unwrap();

    cmd_runtime_error_baseline(&[
        "--error-log".to_string(),
        before.to_string_lossy().to_string(),
        "--output".to_string(),
        baseline.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_runtime_error_baseline(&[
        "--error-log".to_string(),
        bracket_log.to_string_lossy().to_string(),
        "--output".to_string(),
        bracket_baseline.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_runtime_error_regression(&[
        "--error-log".to_string(),
        bracket_log.to_string_lossy().to_string(),
        "--baseline".to_string(),
        bracket_baseline.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        bracket_regression.to_string_lossy().to_string(),
    ])
    .unwrap();
    let regression_err = cmd_runtime_error_regression(&[
        "--error-log".to_string(),
        after.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--changed".to_string(),
        "events/CHI.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        regression.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_playable_smoke_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        root.join("Hearts of Iron IV").to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--output".to_string(),
        smoke.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        &regression,
        "{\"ok\": true, \"status\": \"no_runtime_regression\"}\n",
    )
    .unwrap();
    cmd_playable_acceptance_gate(&[
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--route-guide".to_string(),
        route.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();

    let baseline_json = read_utf8_lossy(&baseline).unwrap();
    let bracket_regression_json = read_utf8_lossy(&bracket_regression).unwrap();
    let smoke_json = read_utf8_lossy(&smoke).unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(baseline_json.contains("\"schema\": \"hoi4skill.runtime_error_baseline.v1\""));
    assert!(bracket_regression_json.contains("\"new_diagnostic_count\": 0"));
    assert!(regression_err.contains("1 new runtime diagnostics"));
    assert!(smoke_json.contains("\"schema\": \"hoi4skill.playable_smoke_plan.v1\""));
    assert!(smoke_json.contains("runtime-error-regression"));
    assert!(gate_json.contains("\"schema\": \"hoi4skill.playable_acceptance_gate.v1\""));
    assert!(gate_json.contains("\"status\": \"playable_acceptance_passed\""));
}

#[test]
fn ideology_plans_parse_subideology_and_all_tag_copy_requests() {
    let root = unique_temp_dir("ideology-plans");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(game.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        game.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { liberalism = {} } }\n  communism = { types = { marxism = {} } }\n  neutrality = { types = { despotism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\nGER = \"countries/Germany.txt\"\n",
    )
    .unwrap();
    let sub = root.join("sub_ideology.json");
    let batch = root.join("batch_ideology.json");

    cmd_ideology_intent_plan(&[
        "--text".to_string(),
        "我要创建中立主义的子意识形态，中国特色社会主义".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        sub.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ideology_batch_copy_plan(&[
        "--text".to_string(),
        "我要创建社会主义并把所有tag的def参考游戏原版的共产主义加一遍显示名称和国旗参考原版的民主主义进行批量复制粘贴".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        batch.to_string_lossy().to_string(),
    ])
    .unwrap();

    let sub_json = read_utf8_lossy(&sub).unwrap();
    let batch_json = read_utf8_lossy(&batch).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(sub_json.contains("\"schema\": \"hoi4skill.ideology_intent_plan.v1\""));
    assert!(sub_json.contains("\"parent_ideology\": \"neutrality\""));
    assert!(sub_json.contains("中国特色社会主义"));
    assert!(batch_json.contains("\"schema\": \"hoi4skill.ideology_batch_copy_plan.v1\""));
    assert!(batch_json.contains("\"new_ideology\": \"socialism\""));
    assert!(batch_json.contains("\"source_def_ideology\": \"communism\""));
    assert!(batch_json.contains("\"source_name_ideology\": \"democratic\""));
    assert!(batch_json.contains("\"source_flag_ideology\": \"democratic\""));
    assert!(batch_json.contains("\"tag_count\": 2"));
    assert!(batch_json.contains("CHI_socialism_DEF"));
}

#[test]
fn ideology_plans_can_use_parent_mod_as_evidence_source() {
    let root = unique_temp_dir("ideology-parent-mod");
    let game = root.join("Hearts of Iron IV");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(parent.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(parent.join("common").join("country_tags")).unwrap();
    fs::write(parent.join("descriptor.mod"), "name=\"Parent\"\n").unwrap();
    fs::write(
        game.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { liberalism = {} } }\n  communism = { types = { marxism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        parent
            .join("common")
            .join("ideologies")
            .join("kx_ideologies.txt"),
        "ideologies = {\n  totalism = { types = { vanguard_socialism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        parent
            .join("common")
            .join("country_tags")
            .join("kx_tags.txt"),
        "KXS = \"countries/KXS.txt\"\n",
    )
    .unwrap();

    let sub = root.join("parent_sub_ideology.json");
    let batch = root.join("parent_batch_ideology.json");
    cmd_ideology_intent_plan(&[
        "--text".to_string(),
        "我要创建totalism的子意识形态，民族社会主义".to_string(),
        "--parent".to_string(),
        "totalism".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        sub.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ideology_batch_copy_plan(&[
        "--text".to_string(),
        "我要创建社会主义并参考父mod的totalism复制def，显示名称和国旗参考原版的民主主义"
            .to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--new-ideology".to_string(),
        "socialism".to_string(),
        "--source-def".to_string(),
        "totalism".to_string(),
        "--source-name".to_string(),
        "democratic".to_string(),
        "--source-flag".to_string(),
        "democratic".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        batch.to_string_lossy().to_string(),
    ])
    .unwrap();

    let sub_json = read_utf8_lossy(&sub).unwrap();
    let batch_json = read_utf8_lossy(&batch).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(sub_json.contains("\"parent_ideology\": \"totalism\""));
    assert!(sub_json.contains("parent_mod"));
    assert!(batch_json.contains("\"source_def_ideology\": \"totalism\""));
    assert!(batch_json.contains("CHI_socialism_DEF"));
    assert!(batch_json.contains("KXS_socialism_DEF"));
}

#[test]
fn p7_politics_party_and_cosmetic_batch_plans_validate_indexed_evidence() {
    let root = unique_temp_dir("p7-politics");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(game.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::write(
        game.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { liberalism = {} } }\n  communism = { types = { marxism = {} } }\n  neutrality = { types = { despotism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\nGER = \"countries/Germany.txt\"\n",
    )
    .unwrap();

    let politics = root.join("politics_plan.json");
    let party = root.join("party_plan.json");
    let cosmetic = root.join("cosmetic_plan.json");
    cmd_politics_intent_plan(&[
        "--text".to_string(),
        "让 CHI 由共产党执政并取消选举".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        politics.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_party_popularity_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--ruling-party".to_string(),
        "communism".to_string(),
        "--popularity".to_string(),
        "communism=65".to_string(),
        "--popularity".to_string(),
        "democratic=20".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        party.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_cosmetic_tag_batch_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--new-ideology".to_string(),
        "socialism".to_string(),
        "--source-name".to_string(),
        "democratic".to_string(),
        "--source-def".to_string(),
        "communism".to_string(),
        "--source-flag".to_string(),
        "democratic".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        cosmetic.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_party = cmd_party_popularity_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--ruling-party".to_string(),
        "missing_ideology".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let politics_json = read_utf8_lossy(&politics).unwrap();
    let party_json = read_utf8_lossy(&party).unwrap();
    let cosmetic_json = read_utf8_lossy(&cosmetic).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(politics_json.contains("\"schema\": \"hoi4skill.politics_intent_plan.v1\""));
    assert!(politics_json.contains("\"ruling_party\": \"communism\""));
    assert!(politics_json.contains("\"elections_allowed\": false"));
    assert!(party_json.contains("\"schema\": \"hoi4skill.party_popularity_plan.v1\""));
    assert!(party_json.contains("\"popularity_total\": 85"));
    assert!(cosmetic_json.contains("\"schema\": \"hoi4skill.cosmetic_tag_batch_plan.v1\""));
    assert!(cosmetic_json.contains("CHI_socialism_DEF"));
    assert!(bad_party.contains("missing_ideology"));
}

#[test]
fn p8_character_portrait_and_scope_plans_validate_indexed_evidence() {
    let root = unique_temp_dir("p8-character");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(game.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("common").join("country_leader")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::write(
        game.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { liberalism = {} } }\n  communism = { types = { marxism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("country_leader")
            .join("00_traits.txt"),
        "leader_traits = { old_guard = {} }\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("leader_portraits.gfx"),
        "spriteType = { name = \"GFX_portrait_CHI_chen_duxiu\" texturefile = \"gfx/leaders/CHI/chen_duxiu.dds\" }\n",
    )
    .unwrap();

    let character = root.join("character_plan.json");
    let template = root.join("character_template.json");
    let portrait = root.join("portrait_plan.json");
    let scope = root.join("character_scope.json");
    let portrait_file = root.join("chen_duxiu.dds");
    fs::write(&portrait_file, "").unwrap();

    cmd_character_intent_plan(&[
        "--text".to_string(),
        "给 CHI 创建共产主义领导人 陈独秀".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--role".to_string(),
        "leader".to_string(),
        "--name".to_string(),
        "陈独秀".to_string(),
        "--ideology".to_string(),
        "communism".to_string(),
        "--trait".to_string(),
        "old_guard".to_string(),
        "--portrait".to_string(),
        "GFX_portrait_CHI_chen_duxiu".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        character.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_character_template_recommend(&[
        "--role".to_string(),
        "leader".to_string(),
        "--output".to_string(),
        template.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_portrait_register_plan(&[
        "--file".to_string(),
        portrait_file.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_portrait_CHI_chen_duxiu".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        portrait.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_character_scope_audit(&[
        "--character".to_string(),
        "CHI_chen_duxiu".to_string(),
        "--role".to_string(),
        "leader".to_string(),
        "--usage".to_string(),
        "create_country_leader".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        scope.to_string_lossy().to_string(),
    ])
    .unwrap();

    let bad_trait = cmd_character_intent_plan(&[
        "--text".to_string(),
        "给 CHI 创建共产主义领导人 陈独秀".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--ideology".to_string(),
        "communism".to_string(),
        "--trait".to_string(),
        "invented_trait".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_scope = cmd_character_scope_audit(&[
        "--character".to_string(),
        "CHI_advisor".to_string(),
        "--role".to_string(),
        "advisor".to_string(),
        "--usage".to_string(),
        "create_country_leader".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let character_json = read_utf8_lossy(&character).unwrap();
    let template_json = read_utf8_lossy(&template).unwrap();
    let portrait_json = read_utf8_lossy(&portrait).unwrap();
    let scope_json = read_utf8_lossy(&scope).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(character_json.contains("\"schema\": \"hoi4skill.character_intent_plan.v1\""));
    assert!(character_json.contains("\"role\": \"leader\""));
    assert!(character_json.contains("\"ideology\": \"communism\""));
    assert!(template_json.contains("country_leader_character"));
    assert!(portrait_json.contains("\"schema\": \"hoi4skill.portrait_register_plan.v1\""));
    assert!(portrait_json.contains("GFX_portrait_CHI_chen_duxiu"));
    assert!(scope_json.contains("\"status\": \"character_scope_ok\""));
    assert!(bad_trait.contains("invented_trait"));
    assert!(bad_scope.contains("not compatible"));
}

#[test]
fn p9_cosmetic_flag_name_and_formation_plans_validate_evidence() {
    let root = unique_temp_dir("p9-cosmetic");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(game.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(game.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game.join("gfx").join("flags").join("medium")).unwrap();
    fs::create_dir_all(game.join("gfx").join("flags").join("small")).unwrap();
    fs::write(
        game.join("common").join("ideologies").join("00_ideologies.txt"),
        "ideologies = {\n  democratic = { types = { liberalism = {} } }\n  communism = { types = { marxism = {} } }\n}\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("effects_documentation.md"),
        "## set_cosmetic_tag\n## set_politics\n## recruit_character\n",
    )
    .unwrap();
    fs::write(
        game.join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n PRC:0 \"中华人民共和国\"\n PRC_DEF:0 \"中华人民共和国\"\n PRC_ADJ:0 \"中国\"\n",
    )
    .unwrap();
    for path in [
        game.join("gfx").join("flags").join("CHI_democratic.tga"),
        game.join("gfx")
            .join("flags")
            .join("medium")
            .join("CHI_democratic.tga"),
        game.join("gfx")
            .join("flags")
            .join("small")
            .join("CHI_democratic.tga"),
    ] {
        fs::write(path, "").unwrap();
    }

    let transition = root.join("transition.json");
    let flag = root.join("flag.json");
    let name = root.join("name.json");
    let formation = root.join("formation.json");
    cmd_cosmetic_transition_plan(&[
        "--text".to_string(),
        "中共成立中华人民共和国，领导人改毛泽东".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--cosmetic".to_string(),
        "PRC".to_string(),
        "--ruling-party".to_string(),
        "communism".to_string(),
        "--leader-character".to_string(),
        "CHI_mao".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        transition.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_flag_copy_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--from-ideology".to_string(),
        "democratic".to_string(),
        "--to-cosmetic".to_string(),
        "PRC".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        flag.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_country_name_batch_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--cosmetic".to_string(),
        "PRC".to_string(),
        "--name".to_string(),
        "中华人民共和国".to_string(),
        "--def".to_string(),
        "中华人民共和国".to_string(),
        "--adj".to_string(),
        "中国".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        name.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_formation_chain_plan(&[
        "--text".to_string(),
        "成立中华人民共和国，改国旗并让共产党执政".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--ruling-party".to_string(),
        "communism".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        formation.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_flag = cmd_flag_copy_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--from-ideology".to_string(),
        "communism".to_string(),
        "--to-cosmetic".to_string(),
        "PRC".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let transition_json = read_utf8_lossy(&transition).unwrap();
    let flag_json = read_utf8_lossy(&flag).unwrap();
    let name_json = read_utf8_lossy(&name).unwrap();
    let formation_json = read_utf8_lossy(&formation).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(transition_json.contains("\"schema\": \"hoi4skill.cosmetic_transition_plan.v1\""));
    assert!(transition_json.contains("\"cosmetic_exists\": true"));
    assert!(transition_json.contains("set_cosmetic_tag = PRC"));
    assert!(flag_json.contains("\"schema\": \"hoi4skill.flag_copy_plan.v1\""));
    assert!(flag_json.contains("\"source_flag_id\": \"CHI_democratic\""));
    assert!(name_json.contains("\"schema\": \"hoi4skill.country_name_batch_plan.v1\""));
    assert!(name_json.contains("\"PRC_DEF\": \"中华人民共和国\""));
    assert!(formation_json.contains("\"schema\": \"hoi4skill.formation_chain_plan.v1\""));
    assert!(formation_json.contains("\"cosmetic_tag\": \"PRC\""));
    assert!(bad_flag.contains("source flag asset"));
}

#[test]
fn p9_flag_image_import_writes_complete_tga_triplet() {
    let root = unique_temp_dir("p9-flag-image-import");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();
    let source = root.join("prc.png");
    let output = root.join("flag_import.json");
    let pixels = (0..(4 * 2))
        .flat_map(|idx| {
            let red = if idx % 2 == 0 { 220 } else { 20 };
            [red, 30, 40, 255]
        })
        .collect::<Vec<u8>>();
    write_test_png_rgba(&source, 4, 2, &pixels);

    cmd_flag_image_import(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        source.to_string_lossy().to_string(),
        "--flag-id".to_string(),
        "PRC".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let normal = mod_root.join("gfx").join("flags").join("PRC.tga");
    let medium = mod_root
        .join("gfx")
        .join("flags")
        .join("medium")
        .join("PRC.tga");
    let small = mod_root
        .join("gfx")
        .join("flags")
        .join("small")
        .join("PRC.tga");
    let normal_probe = probe_gui_image_asset(&normal).unwrap();
    let medium_probe = probe_gui_image_asset(&medium).unwrap();
    let small_probe = probe_gui_image_asset(&small).unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let rerun = cmd_flag_image_import(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        source.to_string_lossy().to_string(),
        "--flag-id".to_string(),
        "PRC".to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!((normal_probe.width, normal_probe.height), (82, 52));
    assert_eq!((medium_probe.width, medium_probe.height), (41, 26));
    assert_eq!((small_probe.width, small_probe.height), (10, 7));
    assert!(normal_probe.alpha_capable);
    assert!(report.contains("\"schema\": \"hoi4skill.flag_image_import.v1\""));
    assert!(report.contains("\"status\": \"flag_triplet_written\""));
    assert!(report.contains("\"flag_id\": \"PRC\""));
    assert!(report.contains("\"source_width\": 4"));
    assert!(rerun.contains("already exists"));
}

#[test]
fn p9_flag_image_import_accepts_jpg_jpeg_and_webp_sources() {
    let root = unique_temp_dir("p9-flag-image-import-common-formats");
    let cases = [
        ("jpg", image::ImageFormat::Jpeg, "JPG_FLAG"),
        ("jpeg", image::ImageFormat::Jpeg, "JPEG_FLAG"),
        ("webp", image::ImageFormat::WebP, "WEBP_FLAG"),
    ];

    for (extension, format, flag_id) in cases {
        let mod_root = root.join(format!("mod_{extension}"));
        fs::create_dir_all(&mod_root).unwrap();
        let source = root.join(format!("source.{extension}"));
        let output = root.join(format!("report_{extension}.json"));
        write_test_rgb_image_format(&source, format);

        cmd_flag_image_import(&[
            "--mod-root".to_string(),
            mod_root.to_string_lossy().to_string(),
            "--input".to_string(),
            source.to_string_lossy().to_string(),
            "--flag-id".to_string(),
            flag_id.to_string(),
            "--execute".to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            output.to_string_lossy().to_string(),
        ])
        .unwrap();

        let normal = mod_root
            .join("gfx")
            .join("flags")
            .join(format!("{flag_id}.tga"));
        let normal_probe = probe_gui_image_asset(&normal).unwrap();
        let report = read_utf8_lossy(&output).unwrap();

        assert_eq!((normal_probe.width, normal_probe.height), (82, 52));
        assert!(report.contains("\"status\": \"flag_triplet_written\""));
        assert!(report.contains("\"source_width\": 5"));
    }

    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn large_mod_country_dry_run_writes_complete_six_lane_sample() {
    let root = unique_temp_dir("large-mod-country-dry-run");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let style_mod = root.join("style_mod");
    let output = root.join("country_dry_run.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(style_mod.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(style_mod.join("common").join("ideas")).unwrap();
    fs::create_dir_all(style_mod.join("events")).unwrap();
    fs::create_dir_all(style_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        style_mod
            .join("common")
            .join("national_focus")
            .join("style.txt"),
        "focus_tree = { id = style_tree focus = { id = STY_focus } }\n",
    )
    .unwrap();
    fs::write(
        style_mod.join("common").join("ideas").join("style.txt"),
        "ideas = { country = { STY_idea = { picture = generic_political_reform modifier = { stability_factor = 0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        style_mod.join("events").join("style.txt"),
        "add_namespace = sty\ncountry_event = { id = sty.1 title = sty.1.t desc = sty.1.d is_triggered_only = yes option = { name = sty.1.a } }\n",
    )
    .unwrap();
    fs::write(
        style_mod
            .join("localisation")
            .join("simp_chinese")
            .join("style_l_simp_chinese.yml"),
        "l_simp_chinese:\n STY_focus:0 \"整顿旧秩序\"\n STY_focus_desc:0 \"旧制度留下的裂缝迫使国家重新选择路线。\"\n STY_idea:0 \"组织纪律\"\n STY_idea_desc:0 \"干部系统暂时恢复了执行力。\"\n sty.1.t:0 \"会议召开\"\n sty.1.d:0 \"代表们在会场里讨论路线。\"\n sty.1.a:0 \"继续\"\n",
    )
    .unwrap();

    cmd_large_mod_country_dry_run(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--style-mod".to_string(),
        style_mod.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let run_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus");
    let run_manifest = read_utf8_lossy(&run_dir.join("run.json")).unwrap();
    let focus_input = read_utf8_lossy(&run_dir.join("inputs").join("focus_layout.txt")).unwrap();
    let event_input = read_utf8_lossy(&run_dir.join("inputs").join("event_cards.txt")).unwrap();
    let feature_input = read_utf8_lossy(&run_dir.join("inputs").join("feature_cards.txt")).unwrap();
    let intent_input = read_utf8_lossy(&run_dir.join("inputs").join("intent.txt")).unwrap();
    let dynamic_input =
        read_utf8_lossy(&run_dir.join("inputs").join("dynamic_modifier_intent.txt")).unwrap();
    let loc_input =
        read_utf8_lossy(&run_dir.join("inputs").join("localisation_placeholders.txt")).unwrap();
    let style_context = read_utf8_lossy(&run_dir.join("inputs").join("style_context.md")).unwrap();
    let capability =
        read_utf8_lossy(&mod_root.join(".hoi4skill/capability_country_rus.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_country_dry_run.v1\""));
    assert!(report.contains("\"status\": \"sample_ready\""));
    assert!(report.contains("\"content_lanes\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]"));
    assert!(report.contains("run-work-package --mod-root"));
    assert!(report.contains("large-mod-capability-audit"));
    assert!(run_manifest.contains("\"style_context\""));
    assert!(focus_input.contains("没收资本家"));
    assert!(event_input.contains("后续事件A"));
    assert!(feature_input.contains("决议：没收资本家"));
    assert!(feature_input.contains("民族精神：资本家的反抗"));
    assert!(intent_input.contains("替换为 中国共产党的分裂"));
    assert!(dynamic_input.contains("custom_effect_tooltip"));
    assert!(loc_input.contains("【红色："));
    assert!(style_context.contains("hoi4skill.work_package_style_context.v1"));
    assert!(capability.contains("\"toolchain_ready\": true"));
    assert!(capability.contains("\"capability_ok_count\": 6"));
}

#[test]
fn large_mod_sample_acceptance_prepares_six_lane_acceptance_harness() {
    let root = unique_temp_dir("large-mod-sample-acceptance");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("sample_acceptance.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    let err = cmd_large_mod_sample_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--require-accepted".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    let run_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus");
    let focus_input = read_utf8_lossy(&run_dir.join("inputs").join("focus_layout.txt")).unwrap();
    let event_input = read_utf8_lossy(&run_dir.join("inputs").join("event_cards.txt")).unwrap();
    let feature_input = read_utf8_lossy(&run_dir.join("inputs").join("feature_cards.txt")).unwrap();
    let dynamic_input =
        read_utf8_lossy(&run_dir.join("inputs").join("dynamic_modifier_intent.txt")).unwrap();
    let loc_input =
        read_utf8_lossy(&run_dir.join("inputs").join("localisation_placeholders.txt")).unwrap();
    let dry_run =
        read_utf8_lossy(&mod_root.join(".hoi4skill/country_dry_run_country_rus.json")).unwrap();
    let content = read_utf8_lossy(&mod_root.join(".hoi4skill/content_country_rus.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_sample_acceptance.v1\""));
    assert!(report.contains("\"status\": \"sample_inputs_ready\""));
    assert!(report.contains("\"accepted\": false"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"content_ready\": false"));
    assert!(report.contains("\"six_content_families_ok\": false"));
    assert!(report.contains("\"content_family_matrix\": ["));
    assert!(report.contains("\"id\": \"national_focus\", \"ok\": false"));
    assert!(err.contains("did not accept the selected package"));
    assert!(report.contains("\"required_content_families\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]"));
    assert!(report.contains("run-work-package"));
    assert!(report.contains("large-mod-ai-output-insurance"));
    assert!(report.contains("large-mod-content-audit"));
    assert!(focus_input.contains("没收资本家"));
    assert!(event_input.contains("后续事件A"));
    assert!(feature_input.contains("民族精神：资本家的反抗"));
    assert!(dynamic_input.contains("custom_effect_tooltip"));
    assert!(loc_input.contains("【红色："));
    assert!(dry_run.contains("\"schema\": \"hoi4skill.large_mod_country_dry_run.v1\""));
    assert!(content.contains("\"schema\": \"hoi4skill.large_mod_content_audit.v1\""));
    assert!(content.contains("\"content_ready\": false"));
}

#[test]
fn large_mod_sample_acceptance_execute_requires_game_root() {
    let root = unique_temp_dir("large-mod-sample-acceptance-game-root");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    let err = cmd_large_mod_sample_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--execute".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("--execute requires --game-root"));
}

#[test]
fn run_work_package_execute_blocks_unresolved_localisation_placeholders() {
    let root = unique_temp_dir("run-work-package-blocks-loc-placeholders");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output_dir = root.join("run");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## add_war_support\n\n## country_event\n\n## news_event\n\n## add_ideas\n\n## swap_ideas\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("triggers_documentation.md"),
        "## Triggers\n\n## always\n\n## has_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "RUS = \"countries/Russia.txt\"\nCHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n RUS:0 \"俄罗斯\"\n RUS_DEF:0 \"俄罗斯\"\n RUS_ADJ:0 \"俄罗斯\"\n CHI:0 \"中华民国\"\n CHI_DEF:0 \"中华民国\"\n CHI_ADJ:0 \"中国\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_goal_generic_political_pressure\" texturefile = \"gfx/interface/goals/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_political_meeting\" texturefile = \"gfx/event/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_strike\" texturefile = \"gfx/event/strike.dds\" }\n spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/decisions/category.dds\" }\n spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/decision.dds\" }\n spriteType = { name = \"GFX_idea_generic_strike\" texturefile = \"gfx/interface/ideas/strike.dds\" }\n spriteType = { name = \"GFX_idea_generic_political_reform\" texturefile = \"gfx/interface/ideas/reform.dds\" }\n}\n",
    )
    .unwrap();

    cmd_large_mod_country_dry_run(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        output_dir
            .join("inputs")
            .join("localisation_placeholders.txt"),
        "【国民党图标】【中华民国国旗】中华民国国民政府宣布训政。\n",
    )
    .unwrap();

    let err = cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--allow-blocked".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let execution_report = read_utf8_lossy(&output_dir.join("execution_report.json")).unwrap();
    let placeholder_plan =
        read_utf8_lossy(&output_dir.join("execution").join("placeholder_plan.json")).unwrap();

    assert!(err.contains("work package run failed"));
    assert!(err.contains("repair_bundle_country_rus"));
    assert!(execution_report.contains("\"name\": \"placeholder_plan\""));
    assert!(execution_report.contains("\"kind\": \"pre_writer\""));
    assert!(execution_report.contains("\"status\": \"failed\""));
    assert!(!execution_report.contains("\"name\": \"apply_event_cards\""));
    assert!(execution_report.contains("author placeholder plan blocked unresolved placeholders"));
    assert!(placeholder_plan.contains("【国民党图标】"));
    assert!(placeholder_plan.contains("这个概念是否已有图标"));
    assert!(!mod_root
        .join("events")
        .join("rus_country_rus_events.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn large_mod_sample_acceptance_execute_accepts_written_six_lane_package() {
    let root = unique_temp_dir("large-mod-sample-acceptance-execute");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output = root.join("sample_acceptance.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## add_war_support\n\n## country_event\n\n## news_event\n\n## add_ideas\n\n## swap_ideas\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("triggers_documentation.md"),
        "## Triggers\n\n## always\n\n## has_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "RUS = \"countries/Russia.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n RUS:0 \"俄罗斯\"\n RUS_DEF:0 \"俄罗斯\"\n RUS_ADJ:0 \"俄罗斯\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_goal_generic_political_pressure\" texturefile = \"gfx/interface/goals/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_political_meeting\" texturefile = \"gfx/event/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_strike\" texturefile = \"gfx/event/strike.dds\" }\n spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/decisions/category.dds\" }\n spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/decision.dds\" }\n spriteType = { name = \"GFX_idea_generic_strike\" texturefile = \"gfx/interface/ideas/strike.dds\" }\n spriteType = { name = \"GFX_idea_generic_political_reform\" texturefile = \"gfx/interface/ideas/reform.dds\" }\n}\n",
    )
    .unwrap();

    cmd_large_mod_sample_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--require-accepted".to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("rus_rus_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("rus_rus_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    let execution_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus")
        .join("execution");
    let focus_apply = read_utf8_lossy(&execution_dir.join("apply_focus_layout.json")).unwrap();
    let event_apply = read_utf8_lossy(&execution_dir.join("apply_event_cards.json")).unwrap();
    let feature_apply = read_utf8_lossy(&execution_dir.join("apply_feature_cards.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"accepted\""));
    assert!(report.contains("\"accepted\": true"));
    assert!(report.contains("\"execution_status\": \"ok\""));
    assert!(report.contains("\"content_ready\": true"));
    assert!(report.contains("\"six_content_families_ok\": true"));
    assert!(report.contains("\"content_family_matrix\": ["));
    assert!(report.contains("\"id\": \"dynamic_modifiers\", \"ok\": true"));
    assert!(dynamic.contains("rus_rus_made_in_country"));
    assert!(scripted.contains("add_dynamic_modifier = { modifier = rus_rus_made_in_country }"));
    assert!(focus_apply.contains("\"schema\": \"hoi4skill.focus_layout_apply.v1\""));
    assert!(focus_apply.contains("\"changed_file_count\":"));
    assert!(event_apply.contains("\"schema\": \"hoi4skill.event_cards_apply.v1\""));
    assert!(event_apply.contains("\"changed_file_count\":"));
    assert!(feature_apply.contains("\"schema\": \"hoi4skill.feature_cards_apply.v1\""));
    assert!(feature_apply.contains("\"changed_file_count\":"));
}

#[test]
fn large_mod_batch_acceptance_execute_accepts_two_country_packages() {
    let root = unique_temp_dir("large-mod-batch-acceptance-execute");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output = root.join("batch_acceptance.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## add_war_support\n\n## country_event\n\n## news_event\n\n## add_ideas\n\n## swap_ideas\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("triggers_documentation.md"),
        "## Triggers\n\n## always\n\n## has_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "RUS = \"countries/Russia.txt\"\nGER = \"countries/Germany.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n RUS:0 \"俄罗斯\"\n RUS_DEF:0 \"俄罗斯\"\n RUS_ADJ:0 \"俄罗斯\"\n GER:0 \"德国\"\n GER_DEF:0 \"德国\"\n GER_ADJ:0 \"德国\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_goal_generic_political_pressure\" texturefile = \"gfx/interface/goals/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_political_meeting\" texturefile = \"gfx/event/political.dds\" }\n spriteType = { name = \"GFX_report_event_generic_strike\" texturefile = \"gfx/event/strike.dds\" }\n spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/decisions/category.dds\" }\n spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/decision.dds\" }\n spriteType = { name = \"GFX_idea_generic_strike\" texturefile = \"gfx/interface/ideas/strike.dds\" }\n spriteType = { name = \"GFX_idea_generic_political_reform\" texturefile = \"gfx/interface/ideas/reform.dds\" }\n}\n",
    )
    .unwrap();

    cmd_large_mod_batch_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-accepted".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let rus_dynamic = mod_root
        .join("common")
        .join("dynamic_modifiers")
        .join("rus_rus_dynamic_modifiers.txt");
    let ger_dynamic = mod_root
        .join("common")
        .join("dynamic_modifiers")
        .join("ger_ger_dynamic_modifiers.txt");
    let rus_dynamic_exists = rus_dynamic.exists();
    let ger_dynamic_exists = ger_dynamic.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_batch_acceptance.v1\""));
    assert!(report.contains("\"status\": \"accepted\""));
    assert!(report.contains("\"accepted\": true"));
    assert!(report.contains("\"selected_package_count\": 2"));
    assert!(report.contains("\"accepted_count\": 2"));
    assert!(report.contains("\"content_ready_count\": 2"));
    assert!(report.contains("\"six_content_families_ok_count\": 2"));
    assert!(report.contains("\"execution_ok_count\": 2"));
    assert!(report.contains("\"six_content_families_ok\": true"));
    assert!(report.contains("sample_acceptance_country_rus.json"));
    assert!(report.contains("sample_acceptance_country_ger.json"));
    assert!(rus_dynamic_exists);
    assert!(ger_dynamic_exists);
}

#[test]
fn large_mod_content_audit_detects_written_six_content_families() {
    let root = unique_temp_dir("large-mod-content-audit");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("content_audit.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    fs::create_dir_all(mod_root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(mod_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("national_focus")
            .join("tgc_rus_focus.txt"),
        "focus_tree = {\n id = tgc_rus_focus_tree\n country = { tag = RUS }\n focus = { id = tgc_rus_opening_congress x = 0 y = 0 completion_reward = { add_political_power = 50 } }\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("events").join("tgc_rus_events.txt"),
        "add_namespace = tgc_rus\ncountry_event = { id = tgc_rus.1 title = tgc_rus.1.t desc = tgc_rus.1.d is_triggered_only = yes option = { name = tgc_rus.1.a country_event = { id = tgc_rus.2 days = 1 } } }\ncountry_event = { id = tgc_rus.2 title = tgc_rus.2.t desc = tgc_rus.2.d is_triggered_only = yes option = { name = tgc_rus.2.a add_political_power = 25 } }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("decisions")
            .join("tgc_rus_decisions.txt"),
        "tgc_rus_reform_category = { tgc_rus_confiscate_assets = { icon = generic_political_reform cost = 50 visible = { always = yes } available = { has_political_power > 50 } complete_effect = { add_stability = -0.02 } } }\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("common").join("ideas").join("tgc_rus_ideas.txt"),
        "ideas = { country = { tgc_rus_capitalist_resistance_idea = { picture = generic_strike modifier = { stability_factor = -0.10 } } } }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("tgc_rus_dynamic.txt"),
        "tgc_rus_made_in_country = { icon = GFX_goal_generic_construct_civ_factory industrial_capacity_factory = temp_tgc_rus_made_in_country }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("tgc_rus_effects.txt"),
        "change_tgc_rus_made_in_country = { custom_effect_tooltip = tgc_rus_made_in_country_tt set_temp_variable = { temp_tgc_rus_made_in_country = 0.10 } add_dynamic_modifier = { modifier = tgc_rus_made_in_country } }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("tgc_rus_l_simp_chinese.yml"),
        "l_simp_chinese:\n tgc_rus_opening_congress:0 \"开局党政会议\"\n tgc_rus_opening_congress_desc:0 \"代表已经抵达首都。\"\n tgc_rus.1.t:0 \"会议召开\"\n tgc_rus.1.d:0 \"代表们讨论路线。\"\n tgc_rus.1.a:0 \"继续\"\n tgc_rus.2.t:0 \"后续会议\"\n tgc_rus.2.d:0 \"代表们继续讨论路线。\"\n tgc_rus.2.a:0 \"继续\"\n tgc_rus_confiscate_assets:0 \"没收资本家\"\n tgc_rus_capitalist_resistance_idea:0 \"资本家的反抗\"\n tgc_rus_made_in_country:0 \"中国制造\"\n tgc_rus_made_in_country_tt:0 \"中国制造发生变化。\"\n",
    )
    .unwrap();

    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_content_audit.v1\""));
    assert!(report.contains("\"status\": \"content_ready\""));
    assert!(report.contains("\"content_ready\": true"));
    assert!(report.contains("\"blocking_count\": 0"));
    assert!(report.contains("\"id\": \"national_focus\", \"ok\": true"));
    assert!(report.contains("\"id\": \"event_chain\", \"ok\": true"));
    assert!(report.contains("\"id\": \"decisions\", \"ok\": true"));
    assert!(report.contains("\"id\": \"national_spirits\", \"ok\": true"));
    assert!(report.contains("\"id\": \"dynamic_modifiers\", \"ok\": true"));
    assert!(report.contains("\"id\": \"localisation\", \"ok\": true"));
    assert!(report.contains("large-mod-release-gate"));
    let batch_written_output = root.join("batch_acceptance_check_written.json");
    cmd_large_mod_batch_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--check-written".to_string(),
        "--require-accepted".to_string(),
        "--output".to_string(),
        batch_written_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let batch_written_report = read_utf8_lossy(&batch_written_output).unwrap();
    assert!(batch_written_report.contains("\"accepted\": true"));
    assert!(batch_written_report.contains("\"check_written\": true"));
    assert!(batch_written_report.contains("\"execution_ok_count\": 0"));
    assert!(batch_written_report.contains("\"six_content_families_ok_count\": 1"));

    fs::write(
        mod_root.join("events").join("tgc_rus_events.txt"),
        "add_namespace = tgc_rus\ncountry_event = { id = tgc_rus.1 title = tgc_rus.1.t desc = tgc_rus.1.d is_triggered_only = yes option = { name = tgc_rus.1.a add_political_power = 25 } }\n",
    )
    .unwrap();
    let missing_event_chain_output = root.join("content_audit_missing_event_chain_edge.json");
    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        missing_event_chain_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_event_chain_report = read_utf8_lossy(&missing_event_chain_output).unwrap();
    assert!(missing_event_chain_report.contains("\"content_ready\": false"));
    assert!(missing_event_chain_report.contains("\"id\": \"event_chain\", \"ok\": false"));
    assert!(
        missing_event_chain_report.contains("no_matching_event_chain_edge_or_multi_event_content")
    );
    fs::write(
        mod_root.join("events").join("tgc_rus_events.txt"),
        "add_namespace = tgc_rus\ncountry_event = { id = tgc_rus.1 title = tgc_rus.1.t desc = tgc_rus.1.d is_triggered_only = yes option = { name = tgc_rus.1.a country_event = { id = tgc_rus.2 days = 1 } } }\ncountry_event = { id = tgc_rus.2 title = tgc_rus.2.t desc = tgc_rus.2.d is_triggered_only = yes option = { name = tgc_rus.2.a add_political_power = 25 } }\n",
    )
    .unwrap();

    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("tgc_rus_l_simp_chinese.yml"),
        "l_simp_chinese:\n tgc_rus_opening_congress:0 \"开局党政会议\"\n tgc_rus_opening_congress_desc:0 \"代表已经抵达首都。\"\n tgc_rus.1.t:0 \"会议召开\"\n tgc_rus.1.d:0 \"代表们讨论路线。\"\n tgc_rus.1.a:0 \"继续\"\n tgc_rus.2.t:0 \"后续会议\"\n tgc_rus.2.d:0 \"代表们继续讨论路线。\"\n tgc_rus.2.a:0 \"继续\"\n tgc_rus_confiscate_assets:0 \"没收资本家\"\n tgc_rus_made_in_country:0 \"中国制造\"\n tgc_rus_made_in_country_tt:0 \"中国制造发生变化。\"\n",
    )
    .unwrap();
    let missing_spirit_loc_output = root.join("content_audit_missing_spirit_loc.json");
    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        missing_spirit_loc_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_spirit_loc_report = read_utf8_lossy(&missing_spirit_loc_output).unwrap();
    assert!(missing_spirit_loc_report.contains("\"content_ready\": false"));
    assert!(missing_spirit_loc_report.contains("\"id\": \"national_spirits\", \"ok\": false"));
    assert!(missing_spirit_loc_report.contains("no_matching_national_spirit_localisation_content"));
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("tgc_rus_l_simp_chinese.yml"),
        "l_simp_chinese:\n tgc_rus_opening_congress:0 \"开局党政会议\"\n tgc_rus_opening_congress_desc:0 \"代表已经抵达首都。\"\n tgc_rus.1.t:0 \"会议召开\"\n tgc_rus.1.d:0 \"代表们讨论路线。\"\n tgc_rus.1.a:0 \"继续\"\n tgc_rus.2.t:0 \"后续会议\"\n tgc_rus.2.d:0 \"代表们继续讨论路线。\"\n tgc_rus.2.a:0 \"继续\"\n tgc_rus_confiscate_assets:0 \"没收资本家\"\n tgc_rus_capitalist_resistance_idea:0 \"资本家的反抗\"\n tgc_rus_made_in_country:0 \"中国制造\"\n",
    )
    .unwrap();
    let missing_dynamic_tooltip_loc_output =
        root.join("content_audit_missing_dynamic_tooltip_loc.json");
    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        missing_dynamic_tooltip_loc_output
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();
    let missing_dynamic_tooltip_loc_report =
        read_utf8_lossy(&missing_dynamic_tooltip_loc_output).unwrap();
    assert!(missing_dynamic_tooltip_loc_report.contains("\"content_ready\": false"));
    assert!(
        missing_dynamic_tooltip_loc_report.contains("\"id\": \"dynamic_modifiers\", \"ok\": false")
    );
    assert!(missing_dynamic_tooltip_loc_report
        .contains("no_matching_dynamic_modifier_tooltip_localisation_key"));
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("tgc_rus_l_simp_chinese.yml"),
        "l_simp_chinese:\n tgc_rus_opening_congress:0 \"开局党政会议\"\n tgc_rus_opening_congress_desc:0 \"代表已经抵达首都。\"\n tgc_rus.1.t:0 \"会议召开\"\n tgc_rus.1.d:0 \"代表们讨论路线。\"\n tgc_rus.1.a:0 \"继续\"\n tgc_rus.2.t:0 \"后续会议\"\n tgc_rus.2.d:0 \"代表们继续讨论路线。\"\n tgc_rus.2.a:0 \"继续\"\n tgc_rus_confiscate_assets:0 \"没收资本家\"\n tgc_rus_capitalist_resistance_idea:0 \"资本家的反抗\"\n tgc_rus_made_in_country:0 \"中国制造\"\n tgc_rus_made_in_country_tt:0 \"中国制造发生变化。\"\n",
    )
    .unwrap();

    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("tgc_rus_effects.txt"),
        "tgc_rus_unrelated_effect = { add_political_power = 1 }\n",
    )
    .unwrap();
    let missing_protocol_output = root.join("content_audit_missing_dynamic_protocol.json");
    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        missing_protocol_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_protocol_report = read_utf8_lossy(&missing_protocol_output).unwrap();
    assert!(missing_protocol_report.contains("\"content_ready\": false"));
    assert!(missing_protocol_report.contains("\"id\": \"dynamic_modifiers\", \"ok\": false"));
    assert!(missing_protocol_report.contains("no_matching_dynamic_modifier_protocol_content"));
    let sample_missing_dynamic = root.join("sample_acceptance_missing_dynamic.json");
    cmd_large_mod_sample_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--check-written".to_string(),
        "--output".to_string(),
        sample_missing_dynamic.to_string_lossy().to_string(),
    ])
    .unwrap();
    let sample_missing_dynamic_report = read_utf8_lossy(&sample_missing_dynamic).unwrap();
    assert!(sample_missing_dynamic_report.contains("\"status\": \"needs_content\""));
    assert!(sample_missing_dynamic_report.contains("\"check_written\": true"));
    assert!(sample_missing_dynamic_report.contains("\"six_content_families_ok\": false"));
    assert!(
        sample_missing_dynamic_report.contains("\"id\": \"national_focus\", \"ok\": true"),
        "{sample_missing_dynamic_report}"
    );
    assert!(sample_missing_dynamic_report.contains("\"id\": \"dynamic_modifiers\", \"ok\": false"));
    assert!(sample_missing_dynamic_report.contains("no_matching_dynamic_modifier_protocol_content"));
    let batch_missing_dynamic = root.join("batch_acceptance_missing_dynamic_check_written.json");
    let batch_err = cmd_large_mod_batch_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--check-written".to_string(),
        "--require-accepted".to_string(),
        "--output".to_string(),
        batch_missing_dynamic.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let batch_missing_dynamic_report = read_utf8_lossy(&batch_missing_dynamic).unwrap();
    assert!(batch_err.contains("did not accept every selected package"));
    assert!(batch_missing_dynamic_report.contains("\"status\": \"needs_content\""));
    assert!(batch_missing_dynamic_report.contains("\"check_written\": true"));
    assert!(batch_missing_dynamic_report.contains("\"accepted\": false"));
    assert!(batch_missing_dynamic_report.contains("\"six_content_families_ok_count\": 0"));

    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("tgc_rus_effects.txt"),
        "change_tgc_rus_made_in_country = { custom_effect_tooltip = tgc_rus_made_in_country_tt set_temp_variable = { temp_tgc_rus_made_in_country = 0.10 } add_dynamic_modifier = { modifier = tgc_rus_made_in_country } }\n",
    )
    .unwrap();
    fs::remove_file(
        mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("tgc_rus_dynamic.txt"),
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("tgc_rus_effects.txt"),
        "tgc_rus_fake_tooltip = { custom_effect_tooltip = tgc_rus_made_in_country_tt }\n",
    )
    .unwrap();
    let bad_output = root.join("content_audit_fake_dynamic_tooltip.json");
    cmd_large_mod_content_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        bad_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_report = read_utf8_lossy(&bad_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(bad_report.contains("\"content_ready\": false"));
    assert!(bad_report.contains("\"id\": \"dynamic_modifiers\", \"ok\": false"));
    assert!(bad_report.contains("no_matching_dynamic_modifiers_content"));
}

#[test]
fn large_mod_ai_output_insurance_retrieves_related_code_for_bad_ai_output() {
    let root = unique_temp_dir("large-mod-ai-output-insurance");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let output = root.join("ai_output_insurance.json");
    let markdown_output = root.join("ai_output_insurance.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("triggers_documentation.md"),
        "## Triggers\n\n## has_war\n\n## has_idea\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("dynamic_modifiers")
            .join("tgc_dynamic.txt"),
        "tgc_rus_made_in_country = { icon = GFX_goal_generic_construct_civ_factory production_factory_max_efficiency_factor = temp_tgc_rus_made_in_country }\n",
    )
    .unwrap();

    cmd_large_mod_ai_output_insurance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "AI输出：completion_reward = { add_politicalpower = 25 }\nvalidator: effect context `completion_reward` uses unknown effect `add_politicalpower`\nvalidator: trigger context `available` uses unknown trigger `haswar`\nlocalisation key `bad` uses unindexed icon `missing_icon`\n【国民党图标】宣布训政\n中国制造 的效果 建造速度+10%\nadd_ideas = tgc_rus_made_in_country".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let markdown = read_utf8_lossy(&markdown_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.ai_output_insurance.v1\""));
    assert!(json.contains("\"status\": \"ok\""));
    assert!(json.contains("\"retrieval_ok\": true"));
    assert!(json.contains("\"analysis\""));
    assert!(json.contains("\"direct_clausewitz_code\": true"));
    assert!(json.contains("\"dynamic_modifier_as_national_spirit\": true"));
    assert!(json.contains("\"blocking_count\": 3"));
    assert!(json.contains("\"repair_plan\""));
    assert!(json.contains("\"id\": \"direct_clausewitz_code\""));
    assert!(json.contains("\"id\": \"dynamic_modifier_as_national_spirit\""));
    assert!(json.contains("\"id\": \"suspicious_code_tokens\""));
    assert!(json.contains("\"id\": \"localisation_placeholder_or_icon\""));
    assert!(json.contains("plan-dynamic-modifier-change"));
    assert!(json.contains("do not replace add_dynamic_modifier/scripted_effect protocol"));
    assert!(json.contains("author-placeholder-plan"));
    assert!(json.contains("check-text-alignment"));
    assert!(json.contains("\"add_politicalpower\""));
    assert!(json.contains("check-code-symbol effect add_politicalpower"));
    assert!(json.contains("check-code-symbol trigger haswar"));
    assert!(json.contains("dynamic modifier scripted_effect protocol"));
    assert!(json.contains("localisation placeholders icon spriteType"));
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_retrieved_repair_context.v1\""));
    assert!(json.contains("add_political_power"));
    assert!(json.contains("has_war"));
    assert!(json.contains("tgc_rus_made_in_country"));
    assert!(json.contains("If retrieval_ok is false"));
    assert!(markdown.contains("AI Output Insurance"));
    assert!(markdown.contains("Blocking Analysis"));
    assert!(markdown.contains("direct_clausewitz_code: `true`"));
    assert!(markdown.contains("Repair Plan"));
    assert!(markdown.contains("dynamic_modifier_as_national_spirit"));
    assert!(markdown.contains("localisation_placeholder_or_icon"));
    assert!(markdown.contains("Suspect AI Output"));
    assert!(markdown.contains("Retrieved Local Evidence"));
    assert!(markdown.contains("Rust writers still assemble final Clausewitz"));
}

#[test]
fn ai_output_insurance_queries_extract_validation_error_symbols() {
    let package = WorkPackage {
        id: "country_rus".to_string(),
        kind: "country".to_string(),
        title: "RUS Country Content".to_string(),
        allowed_paths: Vec::new(),
        deliverables: Vec::new(),
        validation_steps: Vec::new(),
    };
    let map = parse_args(&[]);
    let queries = ai_output_insurance_queries(
        &package,
        "completion_reward = { add_politicalpower = 25 }\nerror: effect context `completion_reward` uses unknown effect `add_politicalpower`\nlocalisation key `bad` uses unindexed icon `missing_icon`\ntrigger context `available` uses unknown trigger haswar",
        &map,
    );

    assert!(queries.contains(&"add_politicalpower".to_string()));
    assert!(queries.contains(&"effect add_politicalpower".to_string()));
    assert!(queries.contains(&"check-code-symbol effect add_politicalpower".to_string()));
    assert!(queries.contains(&"compile-intent strict-code-index".to_string()));
    assert!(queries.contains(&"structured work package inputs".to_string()));
    assert!(queries.contains(&"haswar".to_string()));
    assert!(queries.contains(&"trigger haswar".to_string()));
    assert!(queries.contains(&"check-code-symbol trigger haswar".to_string()));
    assert!(queries.contains(&"missing_icon".to_string()));
    assert!(queries.contains(&"resource_id missing_icon".to_string()));
    assert!(queries.contains(&"check-code-symbol resource_id missing_icon".to_string()));
    assert!(queries.contains(&"localisation placeholders icon spriteType".to_string()));
    assert!(queries.contains(&"author-placeholder-plan localisation".to_string()));
}

#[test]
fn large_mod_ai_output_insurance_writes_default_markdown_context() {
    let root = unique_temp_dir("large-mod-ai-output-insurance-default-md");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output = root.join("insurance.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();

    cmd_large_mod_ai_output_insurance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "completion_reward = { add_politicalpower = 25 }".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown_path = mod_root
        .join(".hoi4skill")
        .join("ai_output_insurance_country_rus.md");
    let json = read_utf8_lossy(&output).unwrap();
    let markdown = read_utf8_lossy(&markdown_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.ai_output_insurance.v1\""));
    assert!(markdown.contains("# AI Output Insurance"));
    assert!(markdown.contains("Retrieved Local Evidence"));
    assert!(markdown.contains("Repair Plan"));
    assert!(markdown.contains("add_political_power"));
}

#[test]
fn run_work_packages_batches_ready_packages_and_skips_blocked_packages() {
    let root = unique_temp_dir("run-work-packages-batch");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let plan_output = root.join("run_queue_plan.json");
    let ready_output = root.join("run_queue_ready.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_run_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--max-packages".to_string(),
        "2".to_string(),
        "--output".to_string(),
        plan_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan = read_utf8_lossy(&plan_output).unwrap();
    assert!(plan.contains("\"schema\": \"hoi4skill.run_work_packages.v1\""));
    assert!(plan.contains("\"execute\": false"));
    assert!(plan.contains("\"selected_count\": 2"));
    assert!(plan.contains("\"status\": \"planned\""));
    assert!(plan.contains("run-work-package"));
    assert!(plan.contains("large-mod-capability-audit"));

    cmd_run_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--ready-only".to_string(),
        "--max-packages".to_string(),
        "16".to_string(),
        "--output".to_string(),
        ready_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let ready = read_utf8_lossy(&ready_output).unwrap();
    assert!(ready.contains("\"schema\": \"hoi4skill.run_work_packages.v1\""));
    assert!(ready.contains("\"status\": \"skipped_blocked\""));
    assert!(ready.contains("country_rus"));
    assert!(ready.contains("system_political_paths"));
    assert!(ready.contains("Batch execution is still package-scoped"));
}

#[test]
fn large_mod_production_workflow_runs_queue_evidence_and_gate_with_changed_scope() {
    let root = unique_temp_dir("large-mod-production-workflow");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output = root.join("production_workflow.json");
    fs::create_dir_all(game_root.join("documentation")).unwrap();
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
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Production Workflow Test\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Production Workflow Test".to_string(),
        "--acronym".to_string(),
        "PWT".to_string(),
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
    fs::create_dir_all(mod_root.join("common").join("national_focus")).unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("national_focus")
            .join("rus_focus.txt"),
        "focus_tree = { id = RUS_focus country = { factor = 0 modifier = { add = 10 tag = RUS } } }\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("changed_country_rus.txt"),
        "common/national_focus/rus_focus.txt\n",
    )
    .unwrap();

    cmd_large_mod_production_workflow(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--run-output".to_string(),
        root.join("run_queue.json").to_string_lossy().to_string(),
        "--evidence-output".to_string(),
        root.join("evidence.json").to_string_lossy().to_string(),
        "--gate-output".to_string(),
        root.join("production_gate.json")
            .to_string_lossy()
            .to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let changed = read_utf8_lossy(&mod_root.join(".hoi4skill/production_changed.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_production_workflow.v1\""));
    assert!(report.contains("\"run_report\""));
    assert!(report.contains("\"evidence_report\""));
    assert!(report.contains("\"production_gate_report\""));
    assert!(report.contains("\"changed_count\": 1"));
    assert!(report.contains("common/national_focus/rus_focus.txt"));
    assert!(changed.contains("common/national_focus/rus_focus.txt"));
}

#[test]
fn large_mod_run_summary_collects_queue_execution_and_repair_reports() {
    let root = unique_temp_dir("large-mod-run-summary");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let queue_output = mod_root.join(".hoi4skill").join("run_queue.json");
    let summary_output = root.join("run_summary.json");
    let repair_queue_output = root.join("input_repair_queue.json");
    let repair_cycle_output = root.join("repair_cycle.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    cmd_run_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--ready-only".to_string(),
        "--output".to_string(),
        queue_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let _ = cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        "C:\\Games\\Hearts of Iron IV".to_string(),
        "--execute".to_string(),
        "--output-dir".to_string(),
        mod_root
            .join(".hoi4skill/work_package_runs/country_rus")
            .to_string_lossy()
            .to_string(),
    ]);

    cmd_large_mod_run_summary(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        summary_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let summary = read_utf8_lossy(&summary_output).unwrap();
    assert!(summary.contains("\"schema\": \"hoi4skill.large_mod_run_summary.v1\""));
    assert!(summary.contains("\"status\": \"needs_review\""));
    assert!(summary.contains("run_queue.json"));
    assert!(summary.contains("execution_report.json"));
    assert!(summary.contains("repair_bundle_country_rus"));
    assert!(summary.contains("input_repair_prompt.md"));
    assert!(summary.contains("apply-work-package-repair"));
    assert!(summary.contains("\"repair_apply_command\""));
    assert!(summary.contains("\"repair_bundle_count\": 1"));
    assert!(summary.contains("\"failed_count\": 1"));
    assert!(summary.contains("\"ready_percent\""));
    assert!(summary.contains("\"executed_percent\""));
    assert!(summary.contains("\"repair_clear_percent\""));
    assert!(summary.contains("\"playtest_percent\""));
    assert!(summary.contains("\"overall_progress_percent\""));
    assert!(summary.contains("real in-game passed reports"));

    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let repair_queue = read_utf8_lossy(&repair_queue_output).unwrap();
    assert!(repair_queue.contains("\"schema\": \"hoi4skill.large_mod_input_repair_queue.v1\""));
    assert!(repair_queue.contains("\"status\": \"needs_context_evidence\""));
    assert!(repair_queue.contains("\"repair_item_count\": 1"));
    assert!(repair_queue.contains("\"prompt_ready_count\": 1"));
    assert!(repair_queue.contains("\"retrieval_blocked_count\": 1"));
    assert!(repair_queue.contains("\"retrieval_blocked\": true"));
    assert!(repair_queue.contains("\"input_repair_prompt_exists\": true"));
    assert!(repair_queue.contains("input_repair_prompt.md"));
    assert!(repair_queue.contains("retrieved_code_context.md"));
    assert!(repair_queue.contains("apply-work-package-repair"));
    assert!(repair_queue.contains("hoi4skill-input:<kind> fenced blocks only"));

    cmd_large_mod_repair_cycle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_cycle_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let repair_cycle = read_utf8_lossy(&repair_cycle_output).unwrap();
    assert!(repair_cycle.contains("\"schema\": \"hoi4skill.large_mod_repair_cycle.v1\""));
    assert!(repair_cycle.contains("\"status\": \"needs_context_evidence\""));
    assert!(repair_cycle.contains("\"run_summary_status\": \"needs_review\""));
    assert!(repair_cycle.contains("\"input_repair_queue_status\": \"needs_context_evidence\""));
    assert!(repair_cycle.contains("\"needs_context_evidence_count\": 1"));
    assert!(repair_cycle.contains("\"next_action\": \"gather_context_evidence\""));
    assert!(repair_cycle.contains("large-mod-context-evidence-brief"));
    assert!(repair_cycle.contains("large-mod-repair-cycle"));
    assert!(mod_root.join(".hoi4skill/run_summary.json").exists());
    assert!(mod_root.join(".hoi4skill/input_repair_queue.json").exists());
}

#[test]
fn large_mod_repair_cycle_surfaces_ai_output_insurance_repair_plan() {
    let root = unique_temp_dir("large-mod-repair-cycle-ai-insurance");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let repair_cycle_output = root.join("repair_cycle.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::write(
        mod_root.join(".hoi4skill/ai_output_insurance_system_political_paths.json"),
        "{\n  \"schema\": \"hoi4skill.ai_output_insurance.v1\",\n  \"status\": \"ok\",\n  \"retrieval_ok\": true,\n  \"analysis\": {\"direct_clausewitz_code\": true, \"dynamic_modifier_as_national_spirit\": true, \"suspicious_code_tokens\": [\"add_politicalpower\"], \"blocking_count\": 3},\n  \"repair_plan\": [{\"id\": \"direct_clausewitz_code\"}, {\"id\": \"dynamic_modifier_as_national_spirit\"}, {\"id\": \"suspicious_code_tokens\"}]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_output_insurance_system_political_paths.md"),
        "# AI Output Insurance\n\n## Repair Plan\n",
    )
    .unwrap();

    cmd_large_mod_repair_cycle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_cycle_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_cycle = read_utf8_lossy(&repair_cycle_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(repair_cycle.contains("\"schema\": \"hoi4skill.large_mod_repair_cycle.v1\""));
    assert!(repair_cycle.contains("\"status\": \"needs_ai_output_repair_plan\""));
    assert!(repair_cycle.contains("\"needs_ai_output_repair_plan_count\": 1"));
    assert!(repair_cycle.contains("\"package\": \"system_political_paths\""));
    assert!(repair_cycle.contains("\"ai_output_insurance_exists\": true"));
    assert!(repair_cycle.contains("\"ai_output_insurance_retrieval_ok\": true"));
    assert!(repair_cycle.contains("\"ai_output_insurance_blocking_count\": 3"));
    assert!(repair_cycle.contains("direct_clausewitz_code"));
    assert!(repair_cycle.contains("dynamic_modifier_as_national_spirit"));
    assert!(repair_cycle.contains("suspicious_code_tokens"));
    assert!(repair_cycle.contains("\"next_action\": \"repair_ai_output_with_insurance_plan\""));
    assert!(repair_cycle.contains("ai_output_insurance_system_political_paths.json"));
    assert!(repair_cycle.contains("hoi4skill-input fenced blocks"));
    assert!(repair_cycle.contains("large-mod-apply-repair-queue"));
}

#[test]
fn large_mod_input_repair_queue_blocks_contextless_ai_repairs() {
    let root = unique_temp_dir("large-mod-input-repair-contextless");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let repair_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_rus");
    let run_inputs = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus")
        .join("inputs");
    let repair_queue = mod_root.join(".hoi4skill").join("input_repair_queue.json");
    let evidence_brief = mod_root
        .join(".hoi4skill")
        .join("context_evidence_brief.md");
    let evidence_answers = root.join("context_answers.md");
    let evidence_answers_manifest = mod_root
        .join(".hoi4skill")
        .join("context_evidence_answers.json");
    let evidence_verification = mod_root
        .join(".hoi4skill")
        .join("context_evidence_verification.json");
    let gate = root.join("authoring_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(&repair_dir).unwrap();
    fs::create_dir_all(&run_inputs).unwrap();
    fs::write(
        repair_dir.join("repair_bundle.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_repair_bundle.v1",
            "status": "repair_prompt_ready",
            "validation_ok": false,
            "mod_root": mod_root.to_string_lossy(),
            "package": "country_rus",
            "retrieval_status": "no_matches",
            "artifacts": []
        })),
    )
    .unwrap();
    fs::write(
        repair_dir.join("input_repair_prompt.md"),
        "# repair\n\n```hoi4skill-input:event_cards\n事件：待修复\n```\n",
    )
    .unwrap();
    fs::write(
        repair_dir.join("retrieved_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_retrieved_repair_context.v1\",\n  \"status\": \"no_matches\",\n  \"retrieval_error\": \"No indexed code matched add_fake_power or GFX_fake_party_icon\",\n  \"queries\": [\"add_fake_power\", \"GFX_fake_party_icon\", \"中国制造动态修正\"]\n}\n",
    )
    .unwrap();
    fs::write(
        run_inputs.join("event_cards.txt"),
        "事件：测试\n效果A：add_fake_power = 10\n图片：GFX_fake_party_icon\n",
    )
    .unwrap();
    fs::write(
        run_inputs.join("dynamic_modifier_intent.txt"),
        "中国制造 的效果 建造速度 +10%\nchange_CHI_made_in_china9 = yes\n",
    )
    .unwrap();
    fs::write(
        run_inputs.join("localisation_placeholders.txt"),
        "【国民党图标】【中华人民共和国国旗】【中华人民共和国领导人】宣布建国\n",
    )
    .unwrap();

    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue.to_string_lossy().to_string(),
    ])
    .unwrap();
    let queue_text = read_utf8_lossy(&repair_queue).unwrap();
    assert!(queue_text.contains("\"status\": \"needs_context_evidence\""));
    assert!(queue_text.contains("\"retrieval_blocked_count\": 1"));
    assert!(queue_text.contains("\"retrieval_status\": \"no_matches\""));
    assert!(queue_text.contains("\"retrieval_blocked\": true"));
    assert!(queue_text.contains("\"answers_recorded\": false"));
    assert!(queue_text.contains("\"evidence_questions\""));
    assert!(queue_text.contains("Dynamic modifier evidence needed"));
    assert!(queue_text.contains("Sprite evidence needed for `GFX_fake_party_icon`"));
    assert!(queue_text.contains("Code symbol evidence needed for `add_fake_power`"));
    assert!(queue_text.contains("Country/cosmetic tag evidence needed"));
    assert!(queue_text.contains("Retrieval error evidence needed"));
    assert!(queue_text.contains("ask the user for the real symbol"));
    assert!(queue_text.contains("large-mod-context-evidence-brief"));

    cmd_large_mod_context_evidence_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_brief.to_string_lossy().to_string(),
    ])
    .unwrap();
    let brief_text = read_utf8_lossy(&evidence_brief).unwrap();
    assert!(brief_text.contains("hoi4skill.large_mod_context_evidence_brief.v1"));
    assert!(brief_text.contains("- status: `needs_context_evidence`"));
    assert!(brief_text.contains("### `country_rus`"));
    assert!(brief_text.contains("Dynamic modifier evidence needed"));
    assert!(brief_text.contains("Sprite evidence needed for `GFX_fake_party_icon`"));
    assert!(brief_text.contains("Country/cosmetic tag evidence needed"));
    assert!(brief_text.contains("- answers_recorded: `no`"));
    assert!(brief_text.contains("Do not invent HOI4 effects"));
    assert!(brief_text.contains("large-mod-context-evidence-answers"));

    fs::write(
        &evidence_answers,
        "### country_rus\n- GFX_fake_party_icon 不存在，授权创建新图标，语义名 fakepartyicon。\n- add_fake_power 不存在，改用 add_political_power。\n- change_CHI_made_in_china9 不存在，使用 scripted_effect change_CHI_made_in_china2。\n- 中华人民共和国用 CPC cosmetic tag，领导人取 CPC.GetLeader。\n",
    )
    .unwrap();
    cmd_large_mod_context_evidence_answers(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        evidence_answers.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_answers_manifest.to_string_lossy().to_string(),
    ])
    .unwrap();
    let answers_json = read_utf8_lossy(&evidence_answers_manifest).unwrap();
    assert!(answers_json.contains("hoi4skill.large_mod_context_evidence_answers.v1"));
    assert!(answers_json.contains("\"status\": \"recorded_not_verified\""));
    assert!(answers_json.contains("\"package_answer_count\": 1"));
    assert!(answers_json.contains("context_evidence_answers_country_rus.md"));
    assert!(answers_json.contains("Do not treat recorded answers as verified code-index evidence"));
    let answer_file = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("context_evidence_answers_country_rus.md"),
    )
    .unwrap();
    assert!(answer_file.contains("GFX_fake_party_icon 不存在"));
    assert!(answer_file.contains("recorded_not_verified"));

    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## change_CHI_made_in_china2\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CPC = \"countries/CPC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("chi_dynamic.txt"),
        "change_CHI_made_in_china2 = { add_political_power = 1 }\n",
    )
    .unwrap();
    cmd_large_mod_context_evidence_verify(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_verification.to_string_lossy().to_string(),
    ])
    .unwrap();
    let verification_json = read_utf8_lossy(&evidence_verification).unwrap();
    assert!(verification_json.contains("hoi4skill.large_mod_context_evidence_verification.v1"));
    assert!(verification_json.contains("\"status\": \"needs_evidence\""));
    assert!(verification_json.contains("\"token\": \"add_political_power\""));
    assert!(verification_json.contains("\"token\": \"change_CHI_made_in_china2\""));
    assert!(verification_json.contains("\"token\": \"CPC\""));
    assert!(verification_json.contains("\"token\": \"GFX_fake_party_icon\""));
    assert!(verification_json.contains("indexed local evidence found"));
    assert!(verification_json.contains("missing from local HOI4/dependency code index"));

    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue.to_string_lossy().to_string(),
    ])
    .unwrap();
    let answered_queue_text = read_utf8_lossy(&repair_queue).unwrap();
    assert!(answered_queue_text.contains("\"status\": \"needs_context_verification\""));
    assert!(answered_queue_text.contains("\"context_pending_count\": 1"));
    assert!(answered_queue_text.contains("\"context_verified_count\": 0"));
    assert!(answered_queue_text.contains("\"answers_recorded_count\": 1"));
    assert!(answered_queue_text.contains("\"answers_recorded\": true"));
    assert!(answered_queue_text.contains("\"context_verified\": false"));
    assert!(answered_queue_text.contains("context_evidence_answers_country_rus.md"));
    assert!(answered_queue_text.contains("large-mod-context-evidence-verify"));
    assert!(answered_queue_text.contains("Context evidence answers are recorded"));

    cmd_large_mod_context_evidence_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_brief.to_string_lossy().to_string(),
    ])
    .unwrap();
    let answered_brief_text = read_utf8_lossy(&evidence_brief).unwrap();
    assert!(answered_brief_text.contains("- status: `needs_context_verification`"));
    assert!(answered_brief_text.contains("- answers_recorded: `yes`"));

    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::write(
        game_root.join("interface").join("fake_icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_fake_party_icon\" texturefile = \"gfx/interface/goals/fake_party_icon.dds\" } }\n",
    )
    .unwrap();
    cmd_large_mod_context_evidence_verify(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_verification.to_string_lossy().to_string(),
    ])
    .unwrap();
    let verified_json = read_utf8_lossy(&evidence_verification).unwrap();
    assert!(verified_json.contains("\"status\": \"verified\""));
    assert!(verified_json.contains("\"missing_count\": 0"));
    assert!(verified_json.contains("\"answer_fingerprint\""));

    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue.to_string_lossy().to_string(),
    ])
    .unwrap();
    let verified_queue_text = read_utf8_lossy(&repair_queue).unwrap();
    assert!(verified_queue_text.contains("\"status\": \"needs_input_repair\""));
    assert!(verified_queue_text.contains("\"context_pending_count\": 0"));
    assert!(verified_queue_text.contains("\"context_verified_count\": 1"));
    assert!(verified_queue_text.contains("\"context_verified\": true"));
    assert!(verified_queue_text.contains("\"context_verification_fresh\": true"));

    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("context_evidence_answers_country_rus.md"),
        "# Context Evidence Answers\n\n- schema: `hoi4skill.context_evidence_answer.v1`\n- package: `country_rus`\n- status: `recorded_not_verified`\n\n## Answer\n\n- GFX_fake_party_icon 改成 GFX_changed_party_icon。\n- add_fake_power 不存在，改用 add_political_power。\n- change_CHI_made_in_china9 不存在，使用 change_CHI_made_in_china2。\n- CPC 继续使用。\n\n## Required Follow-Up\n\n- Regenerate repair context with local game/dependency paths.\n",
    )
    .unwrap();
    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue.to_string_lossy().to_string(),
    ])
    .unwrap();
    let stale_queue_text = read_utf8_lossy(&repair_queue).unwrap();
    assert!(stale_queue_text.contains("\"status\": \"needs_context_verification\""));
    assert!(stale_queue_text.contains("\"context_pending_count\": 1"));
    assert!(stale_queue_text.contains("\"context_verified\": false"));
    assert!(stale_queue_text.contains("\"context_verification_fresh\": false"));

    fs::write(
        game_root.join("interface").join("changed_icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_changed_party_icon\" texturefile = \"gfx/interface/goals/changed_party_icon.dds\" } }\n",
    )
    .unwrap();
    cmd_large_mod_context_evidence_verify(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output".to_string(),
        evidence_verification.to_string_lossy().to_string(),
    ])
    .unwrap();
    let refreshed_json = read_utf8_lossy(&evidence_verification).unwrap();
    assert!(refreshed_json.contains("\"status\": \"verified\""));
    assert!(refreshed_json.contains("\"token\": \"GFX_changed_party_icon\""));
    cmd_large_mod_input_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_queue.to_string_lossy().to_string(),
    ])
    .unwrap();
    let refreshed_queue_text = read_utf8_lossy(&repair_queue).unwrap();
    assert!(refreshed_queue_text.contains("\"status\": \"needs_input_repair\""));
    assert!(refreshed_queue_text.contains("\"context_verified\": true"));

    fs::write(
        mod_root.join(".hoi4skill").join("package_requests.md"),
        "## country_rus\n国策：测试\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("author_queue.json"),
        "{\n  \"schema\": \"hoi4skill.author_work_packages.v1\",\n  \"status\": \"planned\",\n  \"failed_repair_ready_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("run_summary.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_run_summary.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_text = read_utf8_lossy(&gate).unwrap();
    assert!(gate_text.contains("\"authoring_ready\": false"));
    assert!(gate_text.contains("\"input_repair_queue_status\": \"needs_input_repair\""));
    assert!(gate_text.contains("input repair queue still has pending items"));
}

#[test]
fn ingest_work_package_request_routes_user_text_into_all_input_lanes() {
    let root = unique_temp_dir("ingest-work-package-request");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "中国国策：没收资本家\n事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国\n决议：清查投机商\n民族精神：资本家的反抗\n效果：稳定度 -10%\n中国制造 的效果 建造速度 +10%\n生产效率上限 +0.05";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    assert!(report.contains("\"schema\": \"hoi4skill.work_package_request_ingest.v1\""));
    assert!(report.contains("\"national_focus\": true"));
    assert!(report.contains("\"event_chain\": true"));
    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"dynamic_modifiers\": true"));
    assert!(report.contains("\"localisation\": true"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(report.contains("\"warning_count\": 0"));
    assert!(report.contains("\"anti_hallucination_rule\""));
    assert!(report.contains("author-placeholder-plan"));
    assert!(report.contains(
        &output_dir
            .join("inputs")
            .join("localisation_placeholders.txt")
            .display()
            .to_string()
            .replace('\\', "\\\\")
    ));
    assert!(report.contains(
        &output_dir
            .join("inputs")
            .join("intent.txt")
            .display()
            .to_string()
            .replace('\\', "\\\\")
    ));
    assert!(!report.contains("--input inputs/"));

    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    assert!(focus.contains("没收资本家"));
    assert!(!focus.contains("事件文案："));
    assert!(!focus.contains("决议：清查投机商"));
    assert!(!focus.contains("民族精神：资本家的反抗"));
    assert!(!focus.contains("中国制造 的效果"));
    assert!(!focus.contains("生产效率上限 +0.05"));
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    assert!(events.contains("事件："));
    assert!(events.contains("中华人民共和国"));
    assert!(!events.contains("决议：清查投机商"));
    assert!(!events.contains("民族精神：资本家的反抗"));
    assert!(!events.contains("中国制造 的效果"));
    assert!(!events.contains("生产效率上限 +0.05"));
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    assert!(features.contains("决议：清查投机商"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(features.contains("稳定度 -10%"));
    assert!(!features.contains("事件文案："));
    assert!(!features.contains("【中共旗子】"));
    assert!(!features.contains("中国制造 的效果"));
    assert!(!features.contains("生产效率上限 +0.05"));
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    assert!(intent.contains("稳定度 -10%"));
    assert!(!intent.contains("事件文案："));
    assert!(!intent.contains("【中共旗子】"));
    assert!(!intent.contains("中国制造 的效果"));
    assert!(!intent.contains("生产效率上限 +0.05"));
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    assert!(dynamic.contains("中国制造"));
    assert!(dynamic.contains("生产效率上限 +0.05"));
    assert!(!dynamic.contains("民族精神：资本家的反抗"));
    assert!(!dynamic.contains("决议：清查投机商"));
    assert!(!dynamic.contains("事件文案："));
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    assert!(loc.contains("【中共旗子】"));
    assert!(loc.contains("事件文案："));
    assert!(!loc.contains("决议：清查投机商"));
    assert!(!loc.contains("民族精神：资本家的反抗"));
    assert!(!loc.contains("中国制造 的效果"));
    assert!(!loc.contains("生产效率上限 +0.05"));
}

#[test]
fn ingest_lane_isolation_warns_on_body_pollution_but_ignores_template_comments() {
    let dynamic_warnings = work_package_ingest_lane_warnings(
        "dynamic_modifiers",
        "# Use only for indexed dynamic modifiers; do not describe national spirits here.\n中国制造 的效果 建造速度 +10%\n民族精神：资本家的反抗\n",
    );
    assert_eq!(
        dynamic_warnings,
        vec!["dynamic_modifier_contains_feature_text".to_string()]
    );

    let clean_dynamic_warnings = work_package_ingest_lane_warnings(
        "dynamic_modifiers",
        "# Use only for indexed dynamic modifiers; do not describe national spirits here.\n中国制造 的效果 建造速度 +10%\n生产效率上限 +0.05\n",
    );
    assert!(clean_dynamic_warnings.is_empty());

    let intent_warnings = work_package_ingest_lane_warnings(
        "intent",
        "# Ingested user request: intent\n效果：稳定度 -10%\n事件文案：【国民党图标】宣布训政。\n",
    );
    assert_eq!(
        intent_warnings,
        vec!["intent_contains_localisation_text".to_string()]
    );
}

#[test]
fn lane_isolation_audit_splits_mixed_blocks_without_event_feature_pollution() {
    let root = unique_temp_dir("lane-isolation-audit-splits");
    let input = root.join("request.txt");
    let output = root.join("lane.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "国策：没收资本家 效果：增加民族精神 资本家的反抗\n\
事件：开局党政会议\n选项A：继续会议\n效果A：政治点+25\n\
民族精神：资本家的反抗\n效果：稳定度 -10%\n\
动态修正：中国制造 建造速度+10%\n\
本地化：【国民党图标】中华民国训政。\n",
    )
    .unwrap();

    cmd_lane_isolation_audit(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(report.contains("\"schema\": \"hoi4skill.lane_isolation_audit.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report
        .contains("\"event_chain\": \"事件：开局党政会议\\n选项A：继续会议\\n效果A：政治点+25\""));
    assert!(!report.contains(
        "\"event_chain\": \"事件：开局党政会议\\n选项A：继续会议\\n效果A：政治点+25\\n民族精神"
    ));
    assert!(report.contains(
        "\"decisions_or_national_spirits\": \"民族精神：资本家的反抗\\n效果：稳定度 -10%\""
    ));
    assert!(report.contains("\"dynamic_modifiers\": \"动态修正：中国制造 建造速度+10%\""));
}

#[test]
fn lane_isolation_audit_blocks_dynamic_modifier_pollution_inside_event_block() {
    let err = cmd_lane_isolation_audit(&[
        "--text".to_string(),
        "事件：开局会议\n中国制造 的效果 建造速度+10%\n选项A：继续".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("lane isolation audit failed"));
}

#[test]
fn ingest_work_package_request_splits_semicolon_inline_lanes() {
    let root = unique_temp_dir("ingest-work-package-inline-lanes");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_cpc");
    let report_path = root.join("ingest.json");
    let request = "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%；事件文案：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国成立；决议：镇压资本家 花费25政治点数 效果稳定度+5%；动态修正：中国制造 建造速度+10%；本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CPC\nregions: asia".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_cpc".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(report.contains("\"warning_count\": 0"));
    assert!(focus.contains("没收资本家"));
    assert!(!focus.contains("事件文案："));
    assert!(!focus.contains("动态修正："));
    assert!(events.contains("事件：用户需求事件"));
    assert!(events.contains(
        "描述：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国成立"
    ));
    assert!(!events.contains("决议：镇压资本家"));
    assert!(!events.contains("动态修正："));
    assert!(features.contains("决议：镇压资本家"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(!features.contains("事件文案："));
    assert!(!features.contains("【中共旗子】"));
    assert!(!features.contains("动态修正："));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(!dynamic.contains("决议：镇压资本家"));
    assert!(!dynamic.contains("【中共旗子】"));
    assert!(loc.contains("本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。"));
    assert!(!loc.contains("决议：镇压资本家"));
    assert!(!loc.contains("动态修正："));
}

#[test]
fn ingest_work_package_request_normalizes_national_spirit_replacement() {
    let root = unique_temp_dir("ingest-work-package-spirit-replacement");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "逆转改革开放国策 效果：\n民族精神：中国共产党的团结 替换为中国共产党的分裂 效果为 稳定度-50% 政治点数-1";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"national_focus\": true"));
    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(features.contains("旧民族精神：中国共产党的团结"));
    assert!(features.contains("新民族精神：中国共产党的分裂"));
    assert!(features.contains("民族精神：中国共产党的分裂"));
    assert!(features.contains("效果：稳定度-50% 政治点数-1"));
    assert!(features.contains("swap_ideas belongs in intent/compile-intent"));
    assert!(!features
        .lines()
        .any(|line| line.starts_with("民族精神：中国共产党的团结 替换为")));
    assert!(intent.contains("替换为中国共产党的分裂"));
}

#[test]
fn ingest_work_package_request_preserves_event_chain_edges() {
    let root = unique_temp_dir("ingest-work-package-event-chain");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "事件链：整风会议召开 -> 批评与自我批评 -> 改革路线公布\n事件文案：会议桌上的争论开始转向组织纪律。";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"event_chain\": true"));
    assert!(events.contains("事件键："));
    assert!(events.contains("事件：整风会议召开"));
    assert!(events.contains("事件：批评与自我批评"));
    assert!(events.contains("事件：改革路线公布"));
    assert!(events.contains("命名空间：rus_rus"));
    assert!(events.contains("后续事件A：批评与自我批评"));
    assert!(events.contains("后续事件A：改革路线公布"));
    assert_eq!(events.matches("延迟A：1").count(), 2);
    assert!(events.contains("描述：会议桌上的争论开始转向组织纪律。"));
    assert!(!events.contains("整风会议召开 -"));
}

#[test]
fn ingest_work_package_request_does_not_route_national_spirit_industry_effect_as_dynamic_modifier()
{
    let root = unique_temp_dir("ingest-work-package-spirit-industrial-effect");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "民族精神：工业动员 的效果 建造速度 +10%\n生产效率上限 +0.05";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(report.contains("\"dynamic_modifiers\": false"));
    assert!(features.contains("民族精神：工业动员 的效果 建造速度 +10%"));
    assert!(features.contains("生产效率上限 +0.05"));
    assert!(!dynamic.contains("Ingested user request: dynamic modifier"));
}

#[test]
fn ingest_work_package_request_cleans_nested_colon_national_spirit_title() {
    let root = unique_temp_dir("ingest-work-package-spirit-nested-colon");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "中国国策：没收资本家\n效果：增加民族精神：资本家的反抗：稳定度 -10%";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(focus.contains("没收资本家 | id = rus_rus_"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(!features
        .lines()
        .any(|line| line.starts_with("民族精神：资本家的反抗：")));
    assert!(features.contains("稳定度 -10%"));
}

#[test]
fn ingest_work_package_request_extracts_inline_focus_added_national_spirit() {
    let root = unique_temp_dir("ingest-work-package-inline-focus-added-spirit");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "中国国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(focus.contains("奖励 = "));
    assert!(focus.contains("没收资本家"));
    assert!(focus.contains("资本家的反抗"));
    assert!(focus.contains("稳定度 -10%"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(features.contains("稳定度 -10%"));
    assert!(!features.contains("决议：用户需求决议"));
}

#[test]
fn ingest_work_package_request_accepts_english_national_idea_synonyms() {
    let root = unique_temp_dir("ingest-work-package-english-national-idea");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request =
        "National idea: Capitalist Resistance effect: stability -10%\npolitical power gain -1";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(report.contains("\"dynamic_modifiers\": false"));
    assert!(features.contains("民族精神：Capitalist Resistance"));
    assert!(features.contains("stability -10%"));
    assert!(features.contains("political power gain -1"));
    assert!(!features.contains("决议：用户需求决议"));
    assert!(!dynamic.contains("Ingested user request: dynamic modifier"));
}

#[test]
fn ingest_work_package_request_accepts_docx_input() {
    let root = unique_temp_dir("ingest-work-package-docx-input");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let report_path = root.join("ingest.json");
    let input = root.join("request.docx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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
    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"national_focus\": true"));
    assert!(report.contains("\"event_chain\": true"));
    assert!(report.contains("\"dynamic_modifiers\": true"));
    assert!(report.contains("\"localisation\": true"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(focus.contains("没收资本家"));
    assert!(events.contains("后续事件A"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(loc.contains("【国民党图标】【中华民国国旗】"));
}

#[test]
fn ingest_work_package_request_accepts_xlsx_input() {
    let root = unique_temp_dir("ingest-work-package-xlsx-input");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let report_path = root.join("ingest.json");
    let input = root.join("request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_request_xlsx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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
    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"dynamic_modifiers\": true"));
    assert!(report.contains("\"localisation\": true"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(features.contains("决议：镇压资本家"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(loc.contains("【国民党图标】【中华民国国旗】"));
}

#[test]
fn ingest_work_package_request_routes_model_normalized_dynamic_modifier_to_dynamic_lane() {
    let root = unique_temp_dir("ingest-work-package-model-normalized-dynamic");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let report_path = root.join("ingest.json");
    let request = "hoi4skill_intent:\ntype: dynamic_modifier_change\ndynamic_modifier: 中国制造\neffect: 建造速度+10%";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let features = output_dir.join("inputs/feature_cards.txt");
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"dynamic_modifiers\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(report.contains("\"decisions_or_national_spirits\": false"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(dynamic.contains("type: dynamic_modifier_change"));
    assert!(dynamic.contains("dynamic_modifier: 中国制造"));
    assert!(dynamic.contains("effects: 建造速度+10%"));
    assert!(intent.contains("hoi4skill_intent:"));
    assert!(intent.contains("effect: 建造速度+10%"));
    assert!(!features.exists());
}

#[test]
fn ingest_work_package_request_routes_model_normalized_add_idea_to_spirit_lane() {
    let root = unique_temp_dir("ingest-work-package-model-normalized-add-idea");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let report_path = root.join("ingest.json");
    let request = "hoi4skill_intent:\ntype: add_idea\nidea_name: Capitalist Resistance\neffect: stability -10%";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = output_dir.join("inputs/dynamic_modifier_intent.txt");
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(report.contains("\"dynamic_modifiers\": false"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(features.contains("Ingested model-normalized request: national spirit"));
    assert!(features.contains("民族精神：Capitalist Resistance"));
    assert!(features.contains("效果：stability -10%"));
    assert!(intent.contains("type: add_idea"));
    assert!(intent.contains("effect: stability -10%"));
    assert!(!dynamic.exists());
}

#[test]
fn ingest_work_package_request_routes_model_normalized_replace_spirit_to_swap_lane() {
    let root = unique_temp_dir("ingest-work-package-model-normalized-replace-spirit");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let report_path = root.join("ingest.json");
    let request = "hoi4skill_intent:\n类型：替换民族精神\n旧民族精神：中国共产党的团结\n新民族精神：中国共产党的分裂\n效果：稳定度-50% 政治点数-1";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&report_path).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"decisions_or_national_spirits\": true"));
    assert!(report.contains("\"intent\": true"));
    assert!(report.contains("\"lane_isolation\": {\"ok\": true"));
    assert!(features.contains("旧民族精神：中国共产党的团结"));
    assert!(features.contains("新民族精神：中国共产党的分裂"));
    assert!(features.contains("民族精神：中国共产党的分裂"));
    assert!(features.contains("swap_ideas belongs in intent/compile-intent"));
    assert!(features.contains("效果：稳定度-50% 政治点数-1"));
    assert!(intent.contains("类型：替换民族精神"));
}

#[test]
fn ingest_work_package_request_keeps_multiline_localisation_text_without_feature_pollution() {
    let root = unique_temp_dir("ingest-work-package-multiline-localisation");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_rus");
    let report_path = root.join("ingest.json");
    let request = "事件文案：\n【国民党图标】【中华民国国旗】中华民国国民政府宣布训政继续。\n决议：整肃地方派系\n效果：政治点数 +25";

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_ingest_work_package_request(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        request.to_string(),
        "--replace".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        report_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("inputs/intent.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(loc.contains("事件文案："));
    assert!(loc.contains("【国民党图标】【中华民国国旗】"));
    assert!(!loc.contains("决议：整肃地方派系"));
    assert!(!loc.contains("政治点数 +25"));
    assert!(features.contains("决议：整肃地方派系"));
    assert!(events.contains("描述：【国民党图标】【中华民国国旗】中华民国国民政府宣布训政继续。"));
    assert!(!events.contains("决议：整肃地方派系"));
    assert!(!events.contains("政治点数 +25"));
    assert!(intent.contains("政治点数 +25"));
    assert!(!intent.contains("【国民党图标】"));
    assert!(!intent.contains("事件文案："));
}

#[test]
fn author_work_package_ingests_runs_and_surfaces_repair_bundle() {
    let root = unique_temp_dir("author-work-package");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let output_dir = root.join("author_run");
    let manifest = root.join("author_manifest.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("events")).unwrap();
    fs::create_dir_all(game_root.join("common").join("national_focus")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game_root.join("events").join("repair_events.txt"),
        "add_namespace = repair\ncountry_event = {\n id = repair.1\n is_triggered_only = yes\n option = { name = repair.1.a add_stability = 0.05 }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("national_focus")
            .join("repair_focus.txt"),
        "focus_tree = {\n id = repair_tree\n country = { factor = 0 modifier = { add = 10 tag = TST } }\n focus = { id = TST_repair_focus icon = GFX_goal_generic_political_pressure x = 0 y = 0 cost = 10 completion_reward = { add_stability = 0.05 } }\n}\n",
    )
    .unwrap();

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        "中国国策：没收资本家\n事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国\n效果：稳定度 -10%".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
        "--allow-failure".to_string(),
    ])
    .unwrap();

    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    assert!(manifest_text.contains("\"schema\": \"hoi4skill.work_package_author_request.v1\""));
    assert!(manifest_text.contains("\"status\": \"failed_repair_ready\""));
    assert!(manifest_text.contains("repair_bundle_country_rus"));
    let ingest_report = read_utf8_lossy(&output_dir.join("ingest_report.json")).unwrap();
    assert!(ingest_report.contains("\"schema\": \"hoi4skill.work_package_request_ingest.v1\""));
    assert!(ingest_report.contains("\"national_focus\": true"));
    assert!(ingest_report.contains("\"event_chain\": true"));
    let focus_input = read_utf8_lossy(&output_dir.join("inputs").join("focus_layout.txt")).unwrap();
    assert!(focus_input.contains("没收资本家"));
    let repair_context = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("repair_bundle_country_rus")
            .join("retrieved_code_context.md"),
    )
    .unwrap();
    assert!(repair_context.contains("hoi4skill.work_package_retrieved_repair_context.v1"));
    assert!(repair_context.contains("add_stability"));
}

#[test]
fn author_work_package_execute_accepts_inline_six_lane_user_request() {
    let root = unique_temp_dir("author-work-package-inline-six-lane");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output = root.join("author.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: CHI\nregions: asia".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## add_war_support\n\n## country_event\n\n## add_ideas\n\n## swap_ideas\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("triggers_documentation.md"),
        "## Triggers\n\n## always\n\n## has_political_power\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_gain\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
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
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI:0 \"中华民国\"\n CHI_DEF:0 \"中华民国\"\n CHI_ADJ:0 \"中国\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_goal_generic_political_pressure\" texturefile = \"gfx/interface/goals/political.dds\" }\n spriteType = { name = \"GFX_report_event_asian_politicians\" texturefile = \"gfx/event/asian_politicians.dds\" }\n spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/decisions/category.dds\" }\n spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/decision.dds\" }\n spriteType = { name = \"GFX_idea_generic_political_reform\" texturefile = \"gfx/interface/ideas/reform.dds\" }\n}\n",
    )
    .unwrap();

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--text".to_string(),
        "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%；事件文案：中共中央宣布清查资本家；决议：镇压资本家 花费25政治点数 效果稳定度+5%；动态修正：中国制造 建造速度+10%；本地化：中共中央宣布新的经济路线。".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--allow-blocked".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let execution_report = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join("country_chi")
            .join("execution_report.json"),
    )
    .unwrap();
    let content = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("content_audit_country_chi.json"),
    )
    .unwrap();
    let focus = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("national_focus")
            .join("chi_chi_CHI_focus.txt"),
    )
    .unwrap();
    let events = read_utf8_lossy(&mod_root.join("events").join("chi_chi_events.txt")).unwrap();
    let decisions = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("decisions")
            .join("chi_chi_decisions.txt"),
    )
    .unwrap();
    let ideas = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("ideas")
            .join("chi_chi_ideas.txt"),
    )
    .unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_chi_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("chi_chi_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    let sample_acceptance =
        read_utf8_lossy(&mod_root.join(".hoi4skill/sample_acceptance_country_chi.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"ok\""));
    assert!(execution_report.contains("\"status\": \"ok\""));
    assert!(execution_report.contains("\"name\": \"apply_focus_layout\""));
    assert!(execution_report.contains("\"name\": \"apply_event_cards\""));
    assert!(execution_report.contains("\"name\": \"apply_feature_cards\""));
    assert!(execution_report.contains("\"name\": \"dynamic_modifier_change\""));
    assert!(execution_report.contains("\"name\": \"package_text_alignment\""));
    assert!(execution_report.contains("\"name\": \"package_validation\""));
    assert!(execution_report.contains("\"name\": \"package_content_audit\""));
    assert!(execution_report.contains("\"name\": \"content_audit\""));
    assert!(execution_report.contains("\"name\": \"package_sample_acceptance\""));
    assert!(content.contains("\"status\": \"content_ready\""));
    assert!(content.contains("\"content_ready\": true"));
    assert!(sample_acceptance.contains("\"accepted\": true"));
    assert!(sample_acceptance.contains("\"check_written\": true"));
    assert!(sample_acceptance.contains("\"six_content_families_ok\": true"));
    assert!(focus.contains("completion_reward"));
    assert!(events.contains("country_event = {"));
    assert!(decisions.contains("complete_effect = {"));
    assert!(decisions.contains("add_stability = 0.05"));
    assert!(ideas.contains("stability_factor = -0.1"));
    assert!(dynamic.contains("chi_chi_dynamic_modifier"));
    assert!(scripted.contains("add_dynamic_modifier = { modifier = chi_chi_dynamic_modifier }"));
    assert!(loc.contains("没收资本家"));
    assert!(loc.contains("中共中央宣布清查资本家"));
    assert!(loc.contains("镇压资本家"));
    assert!(loc.contains("中共中央宣布新的经济路线"));
    assert!(!decisions.contains("raw_effect"));
    assert!(!ideas.contains("raw_effect"));
}

#[test]
fn large_mod_request_template_can_feed_author_work_packages() {
    let root = unique_temp_dir("large-mod-request-template");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let template = mod_root.join(".hoi4skill").join("package_requests.md");
    let manifest = mod_root.join(".hoi4skill").join("author_queue.json");
    let blocked_gate = root.join("authoring_gate_blocked.json");
    let ready_gate = root.join("authoring_gate_ready.json");
    let blocked_summary_gate = root.join("authoring_gate_blocked_summary.json");
    let repair_gate = root.join("authoring_gate_author_queue_repair.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        blocked_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let blocked_gate_text = read_utf8_lossy(&blocked_gate).unwrap();
    assert!(blocked_gate_text.contains("\"schema\": \"hoi4skill.large_mod_authoring_gate.v1\""));
    assert!(blocked_gate_text.contains("\"authoring_ready\": false"));
    assert!(blocked_gate_text.contains("missing package request template"));
    assert!(blocked_gate_text.contains("\"id\": \"national_focus\""));
    assert!(blocked_gate_text.contains("\"id\": \"events\""));
    assert!(blocked_gate_text.contains("\"id\": \"decisions\""));
    assert!(blocked_gate_text.contains("\"id\": \"national_spirits\""));
    assert!(blocked_gate_text.contains("\"id\": \"dynamic_modifiers\""));
    assert!(blocked_gate_text.contains("\"id\": \"localisation\""));

    cmd_large_mod_request_template(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        template.to_string_lossy().to_string(),
    ])
    .unwrap();
    let template_text = read_utf8_lossy(&template).unwrap();
    assert!(template_text.contains("hoi4skill.large_mod_request_template.v1"));
    assert!(template_text.contains("## country_rus"));
    assert!(template_text.contains("国策："));
    assert!(template_text.contains("事件文案："));
    assert!(template_text.contains("动态修正："));
    assert!(template_text.contains("本地化："));

    let unfilled = cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        template.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(unfilled.contains("no filled package requests found"));

    fs::write(
        &template,
        template_text.replace(
            "国策：TODO 写这个包要新增或修改的国策标题、路线和效果，例如：整顿政府，效果：政治点数 +50。",
            "国策：没收资本家，效果：稳定度 -10%",
        ),
    )
    .unwrap();

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        template.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    assert!(manifest_text.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(manifest_text.contains("\"status\": \"planned\""));
    assert!(manifest_text.contains("\"request_count\": 1"));
    assert!(manifest_text.contains("country_rus"));
    assert!(manifest_text.contains("\"project_author_queue\""));
    assert!(manifest_text.contains("\"refreshed_artifacts\""));
    assert!(manifest_text.contains("run_summary.json"));
    assert!(manifest_text.contains("input_repair_queue.json"));
    assert!(manifest_text.contains("authoring_gate.json"));
    let package_manifest = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("author_queue")
            .join("country_rus.json"),
    )
    .unwrap();
    assert!(package_manifest.contains("没收资本家"));
    assert!(!package_manifest.contains("TODO"));
    assert!(!package_manifest.contains("- title:"));
    assert!(mod_root.join(".hoi4skill/run_summary.json").is_file());
    assert!(mod_root
        .join(".hoi4skill/input_repair_queue.json")
        .is_file());
    assert!(mod_root.join(".hoi4skill/authoring_gate.json").is_file());
    let auto_gate = read_utf8_lossy(&mod_root.join(".hoi4skill/authoring_gate.json")).unwrap();
    assert!(auto_gate.contains("\"authoring_ready\": true"));
    assert!(auto_gate.contains("\"status\": \"ready\""));
    assert!(auto_gate.contains("\"author_queue_status\": \"planned\""));

    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        ready_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let ready_gate_text = read_utf8_lossy(&ready_gate).unwrap();
    assert!(ready_gate_text.contains("\"authoring_ready\": true"));
    assert!(ready_gate_text.contains("\"status\": \"ready\""));
    assert!(ready_gate_text.contains("\"package_request_template\""));
    assert!(ready_gate_text.contains("\"author_queue\""));
    assert!(ready_gate_text.contains("\"author_queue_status\": \"planned\""));
    assert!(ready_gate_text.contains("\"failed_repair_ready_count\": 0"));
    assert!(ready_gate_text.contains("\"input_repair_queue_status\": \"ok\""));

    fs::write(
        mod_root.join(".hoi4skill").join("run_summary.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_run_summary.v1\",\n  \"status\": \"needs_review\"\n}\n",
    )
    .unwrap();
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        blocked_summary_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let blocked_summary_text = read_utf8_lossy(&blocked_summary_gate).unwrap();
    assert!(blocked_summary_text.contains("\"authoring_ready\": false"));
    assert!(blocked_summary_text.contains("\"run_summary_status\": \"needs_review\""));
    assert!(blocked_summary_text.contains("run summary status is needs_review"));
    cmd_large_mod_run_summary(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root
            .join(".hoi4skill")
            .join("run_summary.json")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();

    fs::write(
        &manifest,
        "{\n  \"schema\": \"hoi4skill.author_work_packages.v1\",\n  \"status\": \"needs_repair\",\n  \"failed_repair_ready_count\": 1\n}\n",
    )
    .unwrap();
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let repair_gate_text = read_utf8_lossy(&repair_gate).unwrap();
    assert!(repair_gate_text.contains("\"authoring_ready\": false"));
    assert!(repair_gate_text.contains("\"status\": \"blocked\""));
    assert!(repair_gate_text.contains("\"author_queue_status\": \"needs_repair\""));
    assert!(repair_gate_text.contains("\"failed_repair_ready_count\": 1"));
    assert!(repair_gate_text.contains("author queue has packages needing repair"));
}

#[test]
fn large_mod_authoring_bootstrap_creates_safe_starting_artifacts() {
    let root = unique_temp_dir("large-mod-authoring-bootstrap");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let bootstrap = root.join("authoring_bootstrap.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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

    cmd_large_mod_authoring_bootstrap(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        bootstrap.to_string_lossy().to_string(),
    ])
    .unwrap();

    let bootstrap_text = read_utf8_lossy(&bootstrap).unwrap();
    assert!(bootstrap_text.contains("\"schema\": \"hoi4skill.large_mod_authoring_bootstrap.v1\""));
    assert!(bootstrap_text.contains("\"status\": \"bootstrapped\""));
    assert!(bootstrap_text.contains("package_requests.md"));
    assert!(bootstrap_text.contains("author-work-packages"));
    assert!(mod_root.join(".hoi4skill/package_requests.md").is_file());
    assert!(mod_root.join(".hoi4skill/run_summary.json").is_file());
    assert!(mod_root
        .join(".hoi4skill/input_repair_queue.json")
        .is_file());
    assert!(mod_root.join(".hoi4skill/authoring_gate.json").is_file());
    assert!(!mod_root.join(".hoi4skill/author_queue.json").is_file());

    let gate = read_utf8_lossy(&mod_root.join(".hoi4skill/authoring_gate.json")).unwrap();
    assert!(gate.contains("\"authoring_ready\": false"));
    assert!(gate.contains("missing author-work-packages manifest"));
    assert!(!gate.contains("missing package request template"));
    assert!(!gate.contains("missing run summary"));
    assert!(!gate.contains("missing input repair queue"));
}

#[test]
fn author_work_packages_batches_multiple_user_requests() {
    let root = unique_temp_dir("author-work-packages");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let requests = root.join("package_requests.md");
    let manifest = root.join("author_queue.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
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
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        &requests,
        "## country_rus\n中国国策：没收资本家\n事件文案：俄国政府宣布清算资本家\n效果：稳定度 -10%\n\npackage: system_political_paths\n决议：召开政治路线会议\n民族精神：路线争论\n效果：政治点数 +25\n",
    )
    .unwrap();

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        requests.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
        "--allow-failure".to_string(),
    ])
    .unwrap();

    let text = read_utf8_lossy(&manifest).unwrap();
    assert!(text.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(text.contains("\"request_count\": 2"));
    assert!(text.contains("country_rus"));
    assert!(text.contains("system_political_paths"));
    assert!(text.contains("author_queue"));
    assert!(text.contains("repair_bundle_country_rus"));
    assert!(text.contains("input_repair_prompt.md"));
    assert!(text.contains("apply-work-package-repair"));
    assert!(mod_root
        .join(".hoi4skill")
        .join("author_queue")
        .join("country_rus.json")
        .is_file());
    let project_manifest = mod_root.join(".hoi4skill").join("author_queue.json");
    assert!(project_manifest.is_file());
    let project_text = read_utf8_lossy(&project_manifest).unwrap();
    assert!(project_text.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(project_text.contains("\"refreshed_artifacts\""));
    assert!(mod_root.join(".hoi4skill/run_summary.json").is_file());
    assert!(mod_root
        .join(".hoi4skill/input_repair_queue.json")
        .is_file());
    assert!(mod_root.join(".hoi4skill/authoring_gate.json").is_file());
}

#[test]
fn author_work_packages_text_auto_dispatches_mixed_user_request() {
    let root = unique_temp_dir("author-work-packages-text-dispatch");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &blueprint_path,
        r#"schema: "hoi4skill.large_mod_blueprint.v1"
name: "Text Dispatch Test"
acronym: "TDT"
default_language: "simp_chinese"
summary: |-
  Test mixed natural-language request dispatch.
countries:
regions:
systems:
  - id: focus_content
    name: Focus Content
    priority: major
  - id: event_content
    name: Event Content
    priority: major
  - id: decision_content
    name: Decision Content
    priority: major
  - id: national_spirit_content
    name: National Spirit Content
    priority: major
  - id: dynamic_modifier_content
    name: Dynamic Modifier Content
    priority: major
  - id: localisation_content
    name: Localisation Content
    priority: major
milestones:
asset_needs:
localisation_languages:
  - simp_chinese
"#,
    )
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家 效果：增加民族精神 资本家的反抗；事件文案：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国成立；决议：镇压资本家 花费25政治点数 效果稳定度+5%；民族精神：资本家的反抗 稳定度 -10%；动态修正：中国制造 建造速度+10%；生产效率上限 +0.05；本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_text.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    assert!(mod_root.join(".hoi4skill/execution_queue.json").is_file());
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest_text.contains("\"request_source\": \"text\""));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
    assert!(manifest_text.contains("\"generated_request_file\":"));
    assert!(manifest_text.contains("execution_queue.json"));
    assert!(generated.contains("## system_focus_content"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("## system_event_content"));
    assert!(generated.contains("事件文案：【红色："));
    assert!(generated.contains("## system_decision_content"));
    assert!(generated.contains("决议：镇压资本家"));
    assert!(generated.contains("## system_national_spirit_content"));
    assert!(generated.contains("民族精神：资本家的反抗"));
    assert!(generated.contains("## system_dynamic_modifier_content"));
    assert!(generated.contains("动态修正：中国制造"));
    assert!(generated.contains("生产效率上限 +0.05"));
    assert!(generated.contains("## system_localisation_content"));
    assert!(generated.contains("本地化：【国民党图标】"));

    let focus_section = generated
        .split("## system_focus_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    let event_section = generated
        .split("## system_event_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    let dynamic_section = generated
        .split("## system_dynamic_modifier_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    let localisation_section = generated
        .split("## system_localisation_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    assert!(!focus_section.contains("动态修正"));
    assert!(!event_section.contains("本地化：【国民党图标】"));
    assert!(!dynamic_section.contains("民族精神："));
    assert!(!localisation_section.contains("决议：镇压资本家"));
}

#[test]
fn author_work_packages_xlsx_input_auto_dispatches_request_document() {
    let root = unique_temp_dir("author-work-packages-xlsx-input");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_request_xlsx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Xlsx Dispatch Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Xlsx Dispatch Test".to_string(),
        "--acronym".to_string(),
        "XDT".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest_text.contains("\"request_source\": \"input_document\""));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
    assert!(manifest_text.contains("\"generated_request_file\":"));
    assert!(manifest_text.contains("\"planned_count\": 1"));
    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("动态修正：中国制造"));
    assert!(generated.contains("本地化：【国民党图标】"));
}

#[test]
fn author_work_packages_xlsx_table_routes_rows_to_explicit_packages() {
    let root = unique_temp_dir("author-work-packages-xlsx-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_request_table_xlsx(
        &input,
        &[
            ("package", "lane", "text"),
            ("country_chi", "focus", "没收资本家 效果：政治点+25"),
            ("country_chi", "event", "事件链：开局党政会议 -> 建国宣言"),
            (
                "country_chi",
                "decision",
                "镇压资本家 花费25政治点数 效果稳定度+5%",
            ),
            ("country_chi", "national_spirit", "资本家的反抗 稳定度 -10%"),
            ("country_chi", "dynamic_modifier", "中国制造 建造速度+10%"),
            (
                "country_chi",
                "localisation",
                "【国民党图标】【中华民国国旗】中华民国国民政府训政。",
            ),
            (
                "system_political_paths",
                "decision",
                "召开政治路线会议 效果政治点+25",
            ),
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Xlsx Table Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Xlsx Table Dispatch Test".to_string(),
        "--acronym".to_string(),
        "XTD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家 效果：政治点+25"));
    assert!(generated.contains("事件链：开局党政会议 -> 建国宣言"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议 效果政治点+25"));
    assert!(manifest_text.contains("\"six_lane_dispatch_ready\": true"));
    assert!(manifest_text.contains("\"dispatch_lane_matrix\""));
    assert!(manifest_text.contains("\"package\": \"country_chi\""));
    assert!(manifest_text.contains("\"six_lane_package_ready\": true"));
}

#[test]
fn author_work_packages_markdown_pipe_table_skips_separator_row() {
    let root = unique_temp_dir("author-work-packages-markdown-pipe-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.md");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "| package | lane | title | effect | option_a | effect_a | key | value |\n\
| --- | --- | --- | --- | --- | --- | --- | --- |\n\
| country_chi | focus | 没收资本家 | 政治点+25 | | | | |\n\
| | event | 开局党政会议 | | 继续会议 | 政治点+25 | | |\n\
| | dynamic_modifier | 中国制造 | 建造速度+10% | | | | |\n\
| | localisation | | | | | chi_md_tt | 【国民党图标】训政开始。 |\n\
| system_political_paths | decision | 召开政治路线会议 | 稳定度+5% | | | | |\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Markdown Table Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Markdown Table Dispatch Test".to_string(),
        "--acronym".to_string(),
        "MTD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("效果A：政治点+25"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%"));
    assert!(generated.contains("本地化：chi_md_tt = 【国民党图标】训政开始"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议"));
    assert!(!generated.contains("国策：---"));
    assert!(!generated.contains("package `---`"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
}

#[test]
fn author_work_packages_csv_routes_quoted_rows_to_packages() {
    let root = unique_temp_dir("author-work-packages-csv-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "package,lane,title,effect,option_a,effect_a,key,value\n\
country_chi,focus,没收资本家,政治点+25,,,,\n\
,event,开局党政会议,,继续会议,政治点+25,,\n\
,dynamic_modifier,中国制造,\"建造速度+10%, 生产效率上限+0.05\",,,,\n\
,localisation,,,,,chi_csv_tt,\"【红色：中华民国】说：\"\"训政, 开始\"\"\"\n\
system_political_paths,decision,召开政治路线会议,稳定度+5%,,,,\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Csv Table Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Csv Table Dispatch Test".to_string(),
        "--acronym".to_string(),
        "CTD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("效果A：政治点+25"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%, 生产效率上限+0.05"));
    assert!(generated.contains("本地化：chi_csv_tt = 【红色：中华民国】说：\"训政, 开始\""));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
}

#[test]
fn author_work_packages_semicolon_table_accepts_header_aliases() {
    let root = unique_temp_dir("author-work-packages-semicolon-alias-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "package_id;content_type;title;effect;option_a;effect_a;loc_key;loc_value\n\
country_chi;focus;没收资本家;政治点+25;;;;\n\
;event;开局党政会议;;继续会议;政治点+25;;\n\
;dynamic_modifier;中国制造;建造速度+10%; ; ; ;\n\
;localisation;;;;;chi_semicolon_tt;【红色：中华民国】宣布训政继续\n\
system_political_paths;decision;召开政治路线会议;稳定度+5%;;;;\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Semicolon Alias Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Semicolon Alias Dispatch Test".to_string(),
        "--acronym".to_string(),
        "SAD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%"));
    assert!(generated.contains("本地化：chi_semicolon_tt = 【红色：中华民国】宣布训政继续"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
}

#[test]
fn author_work_packages_semicolon_table_accepts_english_natural_headers() {
    let root = unique_temp_dir("author-work-packages-english-natural-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "work package;type;name;description;event key;option 1;effect 1;localisation id;localisation text\n\
country_chi;event;Opening Congress;Delegates debate the new route.;opening_congress;Continue;政治点+25;;\n\
;localisation;;;;;;chi_english_alias_tt;【红色：中华民国】opens the congress\n\
system_political_paths;decision;Route Conference;Stability campaign;;;;;\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: English Natural Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "English Natural Dispatch Test".to_string(),
        "--acronym".to_string(),
        "END".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("事件：Opening Congress"));
    assert!(generated.contains("事件键：opening_congress"));
    assert!(generated.contains("选项A：Continue"));
    assert!(generated.contains("效果A：政治点+25"));
    assert!(
        generated.contains("本地化：chi_english_alias_tt = 【红色：中华民国】opens the congress")
    );
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：Route Conference"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
}

#[test]
fn author_work_packages_fullwidth_comma_table_accepts_chinese_headers() {
    let root = unique_temp_dir("author-work-packages-fullwidth-comma-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "包名，模块类型，标题，描述，效果，选项A，效果A\n\
country_chi，国策，没收资本家，，政治点+25，，\n\
，事件，开局党政会议，【国民党图标】【中华民国国旗】训政会议继续，，继续会议，政治点+25\n\
，动态修正，中国制造，，建造速度+10%，，\n\
system_political_paths，决议，召开政治路线会议，，稳定度+5%，，\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Fullwidth Comma Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Fullwidth Comma Dispatch Test".to_string(),
        "--acronym".to_string(),
        "FCD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家"));
    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("描述：【国民党图标】【中华民国国旗】训政会议继续"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
}

#[test]
fn author_work_packages_csv_keeps_multiline_event_description_cells() {
    let root = unique_temp_dir("author-work-packages-csv-multiline");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "package,lane,title,description,effect,option_a,effect_a\n\
country_chi,event,开局党政会议,\"第一段：各派抵达首都。\n\
第二段：会议继续推进。\",,继续会议,政治点+25\n\
system_political_paths,decision,召开政治路线会议,,稳定度+5%,,\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Csv Multiline Dispatch Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Csv Multiline Dispatch Test".to_string(),
        "--acronym".to_string(),
        "CMD".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("描述：第一段：各派抵达首都。\n第二段：会议继续推进"));
    assert!(generated.contains("选项A：继续会议"));
    assert!(generated.contains("效果A：政治点+25"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("决议：召开政治路线会议"));
    assert!(manifest_text.contains("\"planned_count\": 2"));
}

#[test]
fn author_work_package_csv_row_parser_handles_quotes_commas_and_escapes() {
    let cells = split_author_work_package_table_row(
        "lane,title,effect,\"文案, 带逗号\",\"他说\"\"开始\"\"\"",
    );

    assert_eq!(
        cells,
        vec![
            "lane".to_string(),
            "title".to_string(),
            "effect".to_string(),
            "文案, 带逗号".to_string(),
            "他说\"开始\"".to_string(),
        ]
    );

    let semicolon_cells = split_author_work_package_table_row(
        "package_id;content_type;title;effect;\"文案; 带分号\"",
    );
    assert_eq!(
        semicolon_cells,
        vec![
            "package_id".to_string(),
            "content_type".to_string(),
            "title".to_string(),
            "effect".to_string(),
            "文案; 带分号".to_string(),
        ]
    );

    let fullwidth_cells =
        split_author_work_package_table_row("包名，模块类型，标题，效果，\"文案，带全角逗号\"");
    assert_eq!(
        fullwidth_cells,
        vec![
            "包名".to_string(),
            "模块类型".to_string(),
            "标题".to_string(),
            "效果".to_string(),
            "文案，带全角逗号".to_string(),
        ]
    );
}

#[test]
fn author_work_package_csv_record_reader_merges_multiline_quoted_cells() {
    let records = author_work_package_table_records(
        "lane,title,description\n\
event,开局党政会议,\"第一段\n\
第二段\"\n\
focus,没收资本家,政治点+25\n",
    );

    assert_eq!(records.len(), 3);
    assert_eq!(
        records[1],
        "event,开局党政会议,\"第一段\n第二段\"".to_string()
    );
}

#[test]
fn author_work_packages_xlsx_structured_columns_build_lane_text() {
    let root = unique_temp_dir("author-work-packages-xlsx-structured-columns");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("structured_request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_author_table_xlsx(
        &input,
        &[
            &[
                "package",
                "lane",
                "title",
                "description",
                "effect",
                "cost",
                "option",
                "next",
                "delay",
                "id",
                "icon",
                "x",
                "y",
                "prerequisite",
                "event_key",
                "namespace",
            ],
            &[
                "country_chi",
                "focus",
                "没收资本家",
                "",
                "政治点+25",
                "",
                "",
                "",
                "",
                "chi_confiscate_assets",
                "",
                "1",
                "2",
                "chi_opening",
                "",
                "",
            ],
            &[
                "",
                "event",
                "开局党政会议",
                "各派抵达首都讨论路线",
                "政治点+25",
                "",
                "继续会议",
                "建国宣言",
                "3",
                "",
                "",
                "",
                "",
                "",
                "opening_congress",
                "chi_test",
            ],
            &[
                "",
                "",
                "建国宣言",
                "新政权公开宣告成立",
                "战争支持度+7%",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "",
                "decision",
                "镇压资本家",
                "清查资本网络",
                "稳定度+5%",
                "25",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "",
                "national_spirit",
                "资本家的反抗",
                "",
                "稳定度 -10%",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "",
                "dynamic_modifier",
                "中国制造",
                "",
                "建造速度+10%",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "",
                "localisation",
                "【国民党图标】【中华民国国旗】中华民国国民政府训政。",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Structured Xlsx Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Structured Xlsx Test".to_string(),
        "--acronym".to_string(),
        "SXT".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("国策：没收资本家 | id = chi_confiscate_assets"));
    assert!(generated.contains("| x = 1 | y = 2 | 前置 = chi_opening"));
    assert!(generated.contains("奖励 = 政治点+25"));
    assert!(!generated.contains("GFX_goal_generic_political_pressure"));
    assert!(generated.contains("事件键：opening_congress"));
    assert!(generated.contains("命名空间：chi_test"));
    assert!(generated.contains("事件：开局党政会议"));
    assert!(generated.contains("描述：各派抵达首都讨论路线"));
    assert!(generated.contains("选项A：继续会议"));
    assert!(generated.contains("后续事件A：建国宣言"));
    assert!(generated.contains("延迟A：3"));
    assert!(generated.contains("事件：建国宣言"));
    assert!(generated.contains("效果A：战争支持度+7%"));
    assert!(generated.contains("决议：镇压资本家"));
    assert!(generated.contains("花费：25"));
    assert!(generated.contains("效果：稳定度+5%"));
    assert!(generated.contains("民族精神：资本家的反抗"));
    assert!(generated.contains("效果：稳定度 -10%"));
    assert!(generated.contains("动态修正：中国制造 建造速度+10%"));
    assert!(generated.contains("国民党图标"));
    assert!(generated.contains("中华民国国旗"));
    assert!(manifest_text.contains("\"six_lane_dispatch_ready\": true"));
    assert!(manifest_text.contains("\"six_lane_package_ready\": true"));
}

#[test]
fn author_work_packages_docx_explicit_package_sections_are_preserved() {
    let root = unique_temp_dir("author-work-packages-docx-explicit-packages");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let input = root.join("request.docx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx(
        &input,
        &[
            "package: country_chi",
            "国策：没收资本家 效果：政治点+25",
            "事件链：开局党政会议 -> 建国宣言",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "民族精神：资本家的反抗 稳定度 -10%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
            "package: system_political_paths",
            "决议：召开政治路线会议 效果政治点+25",
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Docx Explicit Package Test\ncountries: CHI\nsystems: political paths".to_string(),
        "--name".to_string(),
        "Docx Explicit Package Test".to_string(),
        "--acronym".to_string(),
        "DEP".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("## system_political_paths"));
    assert!(generated.contains("动态修正：中国制造"));
    assert!(manifest_text.contains("\"request_count\": 2"));
    assert!(manifest_text.contains("\"six_lane_dispatch_ready\": true"));
}

#[test]
fn author_work_package_xlsx_input_feeds_single_package_inputs() {
    let root = unique_temp_dir("author-work-package-xlsx-input");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_request_xlsx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Single Xlsx Input Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Single Xlsx Input Test".to_string(),
        "--acronym".to_string(),
        "SXI".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(events.contains("后续事件A"));
    assert!(features.contains("决议：镇压资本家"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(loc.contains("【国民党图标】【中华民国国旗】"));
}

#[test]
fn author_work_package_xlsx_structured_table_feeds_single_package_inputs() {
    let root = unique_temp_dir("author-work-package-xlsx-structured-single");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("structured_request.xlsx");
    fs::create_dir_all(&root).unwrap();
    write_author_table_xlsx(
        &input,
        &[
            &[
                "lane",
                "title",
                "description",
                "effect",
                "option",
                "next",
                "delay",
                "id",
                "icon",
                "x",
                "y",
                "prerequisite",
                "event_key",
                "namespace",
                "option_b",
                "effect_b",
                "next_b",
                "delay_b",
                "target",
                "category",
                "category_id",
                "visible",
                "available",
                "cooldown",
                "remove",
            ],
            &[
                "focus",
                "没收资本家",
                "",
                "政治点+25",
                "",
                "",
                "",
                "chi_confiscate_assets",
                "",
                "1",
                "2",
                "chi_opening",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "event",
                "开局党政会议",
                "各派抵达首都讨论路线",
                "政治点+25",
                "继续会议",
                "建国宣言",
                "3",
                "",
                "",
                "",
                "",
                "",
                "opening_congress",
                "chi_test",
                "稳定局势",
                "稳定度+5%",
                "建国宣言",
                "5",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "decision",
                "镇压资本家",
                "清查资本网络",
                "稳定度+5%",
                "",
                "",
                "",
                "chi_crackdown_capitalists",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "改革整顿",
                "chi_reform_category",
                "完成前置整顿",
                "政治点数不少于25",
                "30",
                "",
            ],
            &[
                "national_spirit",
                "资本家的反抗",
                "资本网络正在反扑。",
                "稳定度 -10%",
                "",
                "",
                "",
                "chi_capitalist_resistance",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "不可手动移除",
            ],
            &[
                "dynamic_modifier",
                "中国制造",
                "",
                "建造速度+10%",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "localisation",
                "【国民党图标】【中华民国国旗】中华民国国民政府训政。",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Single Structured Xlsx Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Single Structured Xlsx Test".to_string(),
        "--acronym".to_string(),
        "SSX".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let features = read_utf8_lossy(&output_dir.join("inputs/feature_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(focus.contains("没收资本家 | id = chi_confiscate_assets"));
    assert!(focus.contains("| x = 1 | y = 2 | 前置 = chi_opening"));
    assert!(focus.contains("奖励 = 政治点+25"));
    assert!(!focus.contains("GFX_goal_generic_political_pressure"));
    assert!(events.contains("事件键：opening_congress"));
    assert!(events.contains("命名空间：chi_test"));
    assert!(events.contains("选项A：继续会议"));
    assert!(events.contains("效果A：add_political_power = 25"));
    assert!(events.contains("后续事件A：建国宣言"));
    assert!(events.contains("延迟A：3"));
    assert!(events.contains("选项B：稳定局势"));
    assert!(events.contains("效果B：add_stability = 0.05"));
    assert!(events.contains("后续事件B：建国宣言"));
    assert!(events.contains("延迟B：5"));
    assert!(features.contains("决议：镇压资本家"));
    assert!(features.contains("ID：chi_crackdown_capitalists"));
    assert!(!features.contains("目标：CHI"));
    assert!(features.contains("决议组：改革整顿"));
    assert!(features.contains("ID：chi_reform_category"));
    assert!(features.contains("可见：完成前置整顿"));
    assert!(features.contains("可用：政治点数不少于25"));
    assert!(features.contains("冷却：30"));
    assert!(features.contains("民族精神：资本家的反抗"));
    assert!(features.contains("ID：chi_capitalist_resistance"));
    assert!(features.contains("移除：不可手动移除"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(loc.contains("【国民党图标】【中华民国国旗】"));
}

#[test]
fn author_work_package_tab_text_event_table_preserves_advanced_event_fields() {
    let root = unique_temp_dir("author-work-package-tab-event-advanced");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("advanced_event_table.txt");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "lane\ttitle\tdescription\tevent_key\tnamespace\timmediate_effect\tafter_hidden_effect\toption_a\toption_a_condition\teffect_a\thidden_effect_a\toption_b\ttooltip_b\teffect_preview_b\teffect_b\tai_chance_b\n\
event\t战时会议\t战争委员会开始表决。\twartime_conference\tchi_chain\t政治点+25\t稳定度+1%\t继续战争\t战争中\t政治点+25\t设置旗标 war_meeting_seen\t暂缓\t该选项会降低风险。\t稳定度+1%\t稳定度+2%\t25\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Advanced Event Table Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Advanced Event Table Test".to_string(),
        "--acronym".to_string(),
        "AET".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(events.contains("事件键：wartime_conference"));
    assert!(events.contains("命名空间：chi_chain"));
    assert!(events.contains("立即效果：add_political_power = 25"));
    assert!(events.contains("收尾隐藏效果：add_stability = 0.01"));
    assert!(events.contains("选项A：继续战争"));
    assert!(events.contains("选项A条件：战争中"));
    assert!(events.contains("效果A：add_political_power = 25"));
    assert!(events.contains("隐藏效果A：设置旗标 war_meeting_seen"));
    assert!(events.contains("选项B：暂缓"));
    assert!(events.contains("提示B：该选项会降低风险"));
    assert!(events.contains("效果预览B：add_stability = 0.01"));
    assert!(events.contains("效果B：add_stability = 0.02"));
    assert!(events.contains("AI权重B：25"));
}

#[test]
fn author_work_package_tab_text_preserves_dynamic_modifier_and_localisation_tables() {
    let root = unique_temp_dir("author-work-package-tab-dynamic-loc");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("dynamic_loc_table.txt");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "lane\tmodifier\tdescription\teffect\tcustom_effect_tooltip\ttemp_variable\tchange_effect\tkey\tvalue\tlanguage\tcontext\n\
dynamic_modifier\t中国制造\t变量驱动工业修正\t建造速度+10%\tCHI_made_in_china_tt\t{ temp_CHI_made_in_china = 0.10 }\tchange_CHI_made_in_china\t\t\t\t\n\
localisation\t\t\t\t\t\t\tchi_reform_custom_tt\t【红色：【国民党图标】中华民国国民政府】宣布改革开始\tsimp_chinese\t事件描述\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Dynamic Localisation Table Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Dynamic Localisation Table Test".to_string(),
        "--acronym".to_string(),
        "DLT".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let ingest_report = read_utf8_lossy(&output_dir.join("ingest_report.json")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(dynamic.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(dynamic.contains("set_temp_variable = { temp_CHI_made_in_china = 0.10 }"));
    assert!(dynamic.contains("change_CHI_made_in_china = yes"));
    assert!(loc.contains(
        "本地化：chi_reform_custom_tt = 【红色：【国民党图标】中华民国国民政府】宣布改革开始"
    ));
    assert!(loc.contains("语言：simp_chinese"));
    assert!(loc.contains("上下文：事件描述"));
    assert!(ingest_report.contains("\"placeholder_preflight\""));
    assert!(ingest_report.contains("\"icon_count\": 1"));
}

#[test]
fn author_work_package_docx_table_feeds_structured_authoring_inputs() {
    let root = unique_temp_dir("author-work-package-docx-table");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("structured_table.docx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx_table(
        &input,
        &[
            &[
                "lane",
                "title",
                "effect",
                "event_key",
                "namespace",
                "option_a",
                "effect_a",
                "modifier",
                "custom_effect_tooltip",
                "temp_variable",
                "change_effect",
                "key",
                "value",
            ],
            &[
                "focus",
                "没收资本家",
                "政治点+25",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "event",
                "开局党政会议",
                "",
                "opening_congress",
                "chi_docx",
                "继续会议",
                "政治点+25",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "dynamic_modifier",
                "",
                "建造速度+10%",
                "",
                "",
                "",
                "",
                "中国制造",
                "CHI_made_in_china_tt",
                "{ temp_CHI_made_in_china = 0.10 }",
                "change_CHI_made_in_china",
                "",
                "",
            ],
            &[
                "localisation",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "chi_docx_tt",
                "【红色：【国民党图标】中华民国国民政府】宣布改革开始",
            ],
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Docx Table Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Docx Table Test".to_string(),
        "--acronym".to_string(),
        "DTT".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(focus.contains("没收资本家"));
    assert!(events.contains("事件键：opening_congress"));
    assert!(events.contains("命名空间：chi_docx"));
    assert!(events.contains("效果A：add_political_power = 25"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(dynamic.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(dynamic.contains("change_CHI_made_in_china = yes"));
    assert!(
        loc.contains("本地化：chi_docx_tt = 【红色：【国民党图标】中华民国国民政府】宣布改革开始")
    );
}

#[test]
fn author_work_package_docx_table_accepts_user_friendly_chinese_headers() {
    let root = unique_temp_dir("author-work-package-docx-chinese-headers");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("structured_table.docx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx_table(
        &input,
        &[
            &[
                "类型",
                "名称",
                "说明",
                "收益",
                "国策ID",
                "GFX",
                "列",
                "行",
                "前置国策",
                "事件ID",
                "命名空间",
                "选项一",
                "效果一",
                "动态修正",
                "提示",
                "临时变量",
                "脚本效果",
                "本地化ID",
                "本地化文本",
            ],
            &[
                "国策",
                "没收资本家",
                "收缴旧资本网络。",
                "政治点+25",
                "chi_confiscate_assets",
                "GFX_goal_generic_political_pressure",
                "1",
                "2",
                "chi_opening",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "事件",
                "开局党政会议",
                "各派抵达首都讨论路线。",
                "",
                "",
                "",
                "",
                "",
                "",
                "opening_congress",
                "chi_docx_cn",
                "继续会议",
                "政治点+25",
                "",
                "",
                "",
                "",
                "",
                "",
            ],
            &[
                "动态修正",
                "",
                "",
                "建造速度+10%",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "中国制造",
                "CHI_made_in_china_tt",
                "{ temp_CHI_made_in_china = 0.10 }",
                "change_CHI_made_in_china",
                "",
                "",
            ],
            &[
                "本地化",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "chi_docx_cn_tt",
                "【红色：【国民党图标】中华民国国民政府】宣布改革开始",
            ],
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Docx Chinese Header Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Docx Chinese Header Test".to_string(),
        "--acronym".to_string(),
        "DCH".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    let dynamic = read_utf8_lossy(&output_dir.join("inputs/dynamic_modifier_intent.txt")).unwrap();
    let loc = read_utf8_lossy(&output_dir.join("inputs/localisation_placeholders.txt")).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(
        focus.contains("没收资本家 | id = chi_confiscate_assets"),
        "{focus}"
    );
    assert!(focus.contains("icon = GFX_goal_generic_political_pressure"));
    assert!(focus.contains("前置 = chi_opening"));
    assert!(events.contains("事件键：opening_congress"));
    assert!(events.contains("命名空间：chi_docx_cn"));
    assert!(events.contains("选项A：继续会议"));
    assert!(events.contains("效果A：add_political_power = 25"));
    assert!(dynamic.contains("动态修正：中国制造 建造速度+10%"));
    assert!(dynamic.contains("custom_effect_tooltip = CHI_made_in_china_tt"));
    assert!(dynamic.contains("change_CHI_made_in_china = yes"));
    assert!(loc
        .contains("本地化：chi_docx_cn_tt = 【红色：【国民党图标】中华民国国民政府】宣布改革开始"));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn author_work_package_markdown_header_colons_feed_single_package_inputs() {
    let root = unique_temp_dir("author-work-package-markdown-header-colons");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("single_package_table.md");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "| 类型： | 标题： | 效果： | 选项A： | 效果A： | 事件键： | 命名空间： |\n\
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |\n\
| 国策 | 没收资本家 | 政治点+25 | | | | |\n\
| 事件 | 开局党政会议 | | 继续会议 | 政治点+25 | opening_congress | chi_md |\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Markdown Header Colon Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Markdown Header Colon Test".to_string(),
        "--acronym".to_string(),
        "MHC".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(focus.contains("没收资本家"));
    assert!(focus.contains("奖励 = 政治点+25"));
    assert!(events.contains("事件键：opening_congress"));
    assert!(events.contains("命名空间：chi_md"));
    assert!(events.contains("选项A：继续会议"));
    assert!(events.contains("效果A：add_political_power = 25"));
}

#[test]
fn author_work_package_csv_header_colons_feed_single_package_inputs() {
    let root = unique_temp_dir("author-work-package-csv-header-colons");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("single_package_table.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "类型：,标题：,效果：,选项A：,效果A：,事件键：,命名空间：\n\
国策,没收资本家,政治点+25,,,,\n\
事件,开局党政会议,,\"继续会议, 继续推进\",政治点+25,opening_congress,chi_csv\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Csv Header Colon Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Csv Header Colon Test".to_string(),
        "--acronym".to_string(),
        "CHC".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let focus = read_utf8_lossy(&output_dir.join("inputs/focus_layout.txt")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(focus.contains("没收资本家"));
    assert!(focus.contains("奖励 = 政治点+25"));
    assert!(events.contains("事件键：opening_congress"));
    assert!(events.contains("命名空间：chi_csv"));
    assert!(events.contains("选项A：继续会议, 继续推进"));
    assert!(events.contains("效果A：add_political_power = 25"));
}

#[test]
fn author_work_package_csv_multiline_description_feeds_single_package_inputs() {
    let root = unique_temp_dir("author-work-package-csv-multiline-single");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    let input = root.join("single_package_multiline.csv");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &input,
        "类型,标题,描述,选项A,效果A,事件键,命名空间\n\
事件,建国宣言,\"第一段：广场上人群聚集。\n\
第二段：新政府宣布成立。\",继续推进,政治点+25,founding_declaration,chi_csv\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Csv Multiline Single Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Csv Multiline Single Test".to_string(),
        "--acronym".to_string(),
        "CMS".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(events.contains("事件：建国宣言"));
    assert!(events.contains("描述：第一段：广场上人群聚集。\n第二段：新政府宣布成立"));
    assert!(events.contains("事件键：founding_declaration"));
    assert!(events.contains("命名空间：chi_csv"));
    assert!(events.contains("选项A：继续推进"));
    assert!(events.contains("效果A：add_political_power = 25"));
}

#[test]
fn dynamic_modifier_lane_warns_when_ai_uses_national_spirit_syntax() {
    let warnings = work_package_ingest_lane_warnings(
        "dynamic_modifiers",
        "动态修正：中国制造\nadd_ideas = CHI_made_in_china\nswap_ideas = { remove_idea = old add_idea = new }",
    );

    assert!(warnings
        .iter()
        .any(|warning| warning == "dynamic_modifier_uses_national_spirit_syntax"));
}

#[test]
fn author_work_package_text_preserves_event_options_and_placeholder_preflight() {
    let root = unique_temp_dir("author-work-package-event-options-preflight");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run_country_chi");
    let output = root.join("author.json");
    fs::create_dir_all(&root).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Event Option Preflight Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Event Option Preflight Test".to_string(),
        "--acronym".to_string(),
        "EOP".to_string(),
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

    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--text".to_string(),
        "事件链：开局党政会议 -> 建国宣言\n类型：news_event\n图片：GFX_report_event_generic_political_meeting\n触发：has_war = no\n描述：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国\n立即效果：政治点+10\n收尾隐藏效果：稳定度+1%\n选项A：继续会议\n选项A条件：战争中\n提示A：该选项会推进建国会议。\n效果预览A：政治点+25\n效果A：政治点+25\n隐藏效果A：设置旗标 congress_continued\n后续事件A：建国宣言\n延迟A：3\n选项B：稳定局势\n提示B：降低短期风险。\n效果B：稳定度+5%\nAI权重B：25\n本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。".to_string(),
        "--plan-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let ingest_report = read_utf8_lossy(&output_dir.join("ingest_report.json")).unwrap();
    let events = read_utf8_lossy(&output_dir.join("inputs/event_cards.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"planned\""));
    assert!(events.contains("类型：news_event"));
    assert!(events.contains("图片：GFX_report_event_generic_political_meeting"));
    assert!(events.contains("触发：has_war = no"));
    assert!(events.contains("立即效果：add_political_power = 10"));
    assert!(events.contains("收尾隐藏效果：add_stability = 0.01"));
    assert!(events.contains("选项A：继续会议"));
    assert!(events.contains("选项A条件：战争中"));
    assert!(events.contains("提示A：该选项会推进建国会议"));
    assert!(events.contains("效果预览A：add_political_power = 25"));
    assert!(events.contains("效果A：add_political_power = 25"));
    assert!(events.contains("隐藏效果A：设置旗标 congress_continued"));
    assert!(events.contains("后续事件A：建国宣言"));
    assert!(events.contains("延迟A：3"));
    assert!(events.contains("选项B：稳定局势"));
    assert!(events.contains("提示B：降低短期风险"));
    assert!(events.contains("效果B：add_stability = 0.05"));
    assert!(events.contains("AI权重B：25"));
    assert!(ingest_report.contains("\"placeholder_preflight\""));
    assert!(ingest_report.contains("\"icon_count\": 1"));
    assert!(ingest_report.contains("\"country_or_cosmetic_count\": 2"));
    assert!(ingest_report.contains("needs indexed icon evidence"));
    assert!(ingest_report.contains("needs country/cosmetic tag evidence"));
}

#[test]
fn event_cards_from_user_request_compiles_common_cn_option_effects() {
    let cards = event_cards_from_user_request(
        "事件链：一大召开 -> 建国宣言\n选项A：鼓舞群众\n效果A：战争支持度+7%\n选项B：稳住局势\n效果B：稳定度-3%",
        "chi_test",
    );

    assert!(cards.contains("事件：一大召开"));
    assert!(cards.contains("事件：建国宣言"));
    assert!(cards.contains("效果A：add_war_support = 0.07"));
    assert!(cards.contains("效果B：add_stability = -0.03"));
    assert!(cards.contains("后续事件A：建国宣言"));
    assert!(cards.contains("后续事件B：建国宣言"));
}

#[test]
fn localisation_placeholder_preflight_classifies_color_icon_country_and_unknown() {
    let (json, questions) = work_package_localisation_placeholder_preflight_json(
        "【红色：【国民党图标】【中华民国国旗】中华民国国民政府】【未知概念】",
    );

    assert!(json.contains("\"placeholder_count\": 4"));
    assert!(json.contains("\"kind\": \"color\""));
    assert!(json.contains("\"kind\": \"icon\""));
    assert!(json.contains("\"kind\": \"country_or_cosmetic_alias\""));
    assert!(json.contains("\"kind\": \"unknown\""));
    assert!(json.contains("\"requires_author_placeholder_plan\": true"));
    assert!(questions
        .iter()
        .any(|q| q.contains("indexed icon evidence")));
    assert!(questions
        .iter()
        .any(|q| q.contains("country/cosmetic tag evidence")));
    assert!(questions
        .iter()
        .any(|q| q.contains("not a built-in placeholder")));
}

#[test]
fn author_work_packages_docx_input_auto_dispatches_and_passes_semiauto_gate() {
    let root = unique_temp_dir("author-work-packages-docx-semiauto");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let manifest = root.join("author_queue.json");
    let semiauto = root.join("semiauto_gate.json");
    let input = root.join("request.docx");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "民族精神：资本家的反抗 稳定度 -10%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Docx Dispatch Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Docx Dispatch Test".to_string(),
        "--acronym".to_string(),
        "DDT".to_string(),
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
    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_country_chi.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ai_output_insurance.v1\",\n  \"retrieval_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_country_chi.md"),
        "# AI Output Insurance\n\n- dynamic modifier protocol verified\n",
    )
    .unwrap();

    cmd_large_mod_semi_auto_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-ready".to_string(),
        "--output".to_string(),
        semiauto.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    let gate = read_utf8_lossy(&semiauto).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest_text.contains("\"request_source\": \"input_document\""));
    assert!(manifest_text.contains("\"auto_dispatched\": true"));
    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("动态修正：中国制造"));
    assert!(gate.contains("\"status\": \"semiauto_ready\""));
    assert!(gate.contains("\"semiauto_ready\": true"));
    assert!(gate.contains("\"request_source\": \"input_document\""));
}

#[test]
fn large_mod_author_workflow_xlsx_input_writes_author_queue_and_gate() {
    let root = unique_temp_dir("large-mod-author-workflow-xlsx");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let input = root.join("request.xlsx");
    let output = root.join("large_mod_author_workflow.json");
    fs::create_dir_all(&root).unwrap();
    write_request_xlsx(
        &input,
        &[
            "国策：没收资本家 效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件文案：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国",
            "决议：镇压资本家 花费25政治点数 效果稳定度+5%",
            "民族精神：资本家的反抗 稳定度 -10%",
            "动态修正：中国制造 建造速度+10%",
            "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。",
        ],
    );
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Large Author Workflow Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Large Author Workflow Test".to_string(),
        "--acronym".to_string(),
        "LAW".to_string(),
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

    cmd_large_mod_author_workflow(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let author_queue = read_utf8_lossy(&mod_root.join(".hoi4skill/author_queue.json")).unwrap();
    let gate = read_utf8_lossy(&mod_root.join(".hoi4skill/semiauto_gate.json")).unwrap();
    let request = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_input.md"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_author_workflow.v1\""));
    assert!(report.contains("\"supported_input_modes\""));
    assert!(report.contains("xlsx_excel"));
    assert!(report.contains("\"required_content_lanes\""));
    assert!(report.contains("\"author_report\""));
    assert!(report.contains("\"semiauto_gate_report\""));
    assert!(author_queue.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(author_queue.contains("\"request_source\": \"input_document\""));
    assert!(gate.contains("\"schema\": \"hoi4skill.large_mod_semi_auto_gate.v1\""));
    assert!(request.contains("## country_chi"));
    assert!(request.contains("动态修正：中国制造"));
}

#[test]
fn author_work_packages_input_dir_merges_office_and_text_sources() {
    let root = unique_temp_dir("author-work-packages-input-dir");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let input_dir = root.join("requests");
    let nested_dir = input_dir.join("nested");
    let manifest = root.join("author_queue.json");
    let sources_report = root.join("request_sources.json");
    fs::create_dir_all(&nested_dir).unwrap();
    write_minimal_docx(
        &input_dir.join("01_focus.docx"),
        &[
            "国策：整顿党务",
            "效果：增加民族精神：资本家的反抗：稳定度 -10%",
        ],
    );
    write_request_xlsx(
        &input_dir.join("02_events.xlsx"),
        &[
            "事件：建国宣言 标题：中华人民共和国成立 描述：【红色：人民站起来了】 选项：万岁",
            "动态修正：中国制造 建造速度+10%",
        ],
    );
    fs::write(
        nested_dir.join("03_localisation.txt"),
        "本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。\n决议：镇压资本家 花费25政治点数\n",
    )
    .unwrap();
    fs::write(
        nested_dir.join("04_table.csv"),
        "package,lane,title,description,effect\ncountry_chi,event,建国宣言,【红色：人民站起来了】,add_political_power = 50\ncountry_chi,decision,镇压资本家,花费25政治点数,add_stability = 0.05\n",
    )
    .unwrap();
    fs::write(input_dir.join("ignored.tmp"), "不要读取我").unwrap();

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Input Dir Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Input Dir Test".to_string(),
        "--acronym".to_string(),
        "IDT".to_string(),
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

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input-dir".to_string(),
        input_dir.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--request-sources-output".to_string(),
        sources_report.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    let sources = read_utf8_lossy(&sources_report).unwrap();
    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_sources.md"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest_text.contains("\"request_source\": \"input_sources\""));
    assert!(manifest_text.contains("\"request_sources_report\""));
    assert!(sources.contains("\"schema\": \"hoi4skill.author_work_package_sources.v1\""));
    assert!(sources.contains("\"source_count\": 4"));
    assert!(sources.contains("\"ignored_source_count\": 1"));
    assert!(sources.contains("\"source_kinds\""));
    assert!(sources.contains("\"has_word_input\": true"));
    assert!(sources.contains("\"has_excel_input\": true"));
    assert!(sources.contains("\"has_plain_text_input\": true"));
    assert!(sources.contains("\"has_table_text_input\": true"));
    assert!(sources.contains("\"six_lane_source_coverage\": true"));
    assert!(sources.contains("\"source_lane_coverage_percent\": 100"));
    assert!(sources.contains("ignored.tmp"));
    assert!(sources.contains("docx_word"));
    assert!(sources.contains("xlsx_excel"));
    assert!(sources.contains("plain_text"));
    assert!(sources.contains("table_text"));
    assert!(sources.contains("\"packages\": [\"country_chi\"]"));
    assert!(sources.contains("dynamic_modifier"));
    assert!(sources.contains("localisation"));
    assert!(generated.contains("## country_chi"));
    assert!(generated.contains("整顿党务"));
    assert!(generated.contains("效果：增加民族精神：资本家的反抗：稳定度 -10%"));
    assert!(!generated.contains("效果：增加\n民族精神"));
    assert!(generated.contains("中国制造"));
    assert!(generated.contains("中华民国国民政府训政"));
    assert!(generated.contains("事件：建国宣言"));
    assert!(generated.contains("决议：镇压资本家"));
    assert!(!generated.contains("package,lane,title,description,effect"));
}

#[test]
fn author_work_packages_strict_input_sources_blocks_unsupported_files() {
    let root = unique_temp_dir("author-work-packages-strict-input-dir");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let input_dir = root.join("requests");
    fs::create_dir_all(&input_dir).unwrap();
    fs::write(input_dir.join("request.txt"), "国策：整顿党务").unwrap();
    fs::write(input_dir.join("notes.tmp"), "不支持的临时文件").unwrap();

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Strict Input Source Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Strict Input Source Test".to_string(),
        "--acronym".to_string(),
        "SIS".to_string(),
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

    let err = cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input-dir".to_string(),
        input_dir.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--strict-input-sources".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("--strict-input-sources"));
    assert!(err.contains("notes.tmp"));
}

#[test]
fn large_mod_author_workflow_repeated_inputs_builds_source_bundle() {
    let root = unique_temp_dir("large-mod-author-workflow-repeated-inputs");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let docx = root.join("focus.docx");
    let xlsx = root.join("events.xlsx");
    let text = root.join("spirits.txt");
    let output = root.join("workflow.json");
    fs::create_dir_all(&root).unwrap();
    write_minimal_docx(&docx, &["国策：没收资本家", "效果：稳定度 -10%"]);
    write_request_xlsx(
        &xlsx,
        &["事件：建国宣言 标题：中华人民共和国成立 描述：【红色：建国】 选项：确认"],
    );
    fs::write(
        &text,
        "民族精神：资本家的反抗 稳定度 -10%\n本地化：【中共旗子】中华人民共和国成立。\n",
    )
    .unwrap();

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Repeated Input Workflow\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Repeated Input Workflow".to_string(),
        "--acronym".to_string(),
        "RIW".to_string(),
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

    cmd_large_mod_author_workflow(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input".to_string(),
        docx.to_string_lossy().to_string(),
        "--input".to_string(),
        xlsx.to_string_lossy().to_string(),
        "--input".to_string(),
        text.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let author_queue = read_utf8_lossy(&mod_root.join(".hoi4skill/author_queue.json")).unwrap();
    let sources =
        read_utf8_lossy(&mod_root.join(".hoi4skill/package_request_sources.json")).unwrap();
    let request =
        read_utf8_lossy(&mod_root.join(".hoi4skill/package_requests_from_sources.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("multi_file_bundle"));
    assert!(author_queue.contains("\"request_source\": \"input_sources\""));
    assert!(author_queue.contains("\"request_sources_report\""));
    assert!(sources.contains("\"source_count\": 3"));
    assert!(sources.contains("\"ignored_source_count\": 0"));
    assert!(sources.contains("focus"));
    assert!(sources.contains("event"));
    assert!(sources.contains("national_spirit"));
    assert!(request.contains("没收资本家"));
    assert!(request.contains("建国宣言"));
    assert!(request.contains("资本家的反抗"));
}

#[test]
fn large_mod_build_workflow_runs_author_repair_and_production_from_input_dir() {
    let root = unique_temp_dir("large-mod-build-workflow");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let input_dir = root.join("requests");
    let repair_input_dir = root.join("ai_repair_inputs");
    let output = root.join("build_workflow.json");
    let author_output = root.join("author_workflow.json");
    let repair_output = root.join("repair_workflow.json");
    let production_output = root.join("production_workflow.json");
    let acceptance_output = root.join("build_acceptance.json");
    fs::create_dir_all(&input_dir).unwrap();
    fs::create_dir_all(&repair_input_dir).unwrap();
    fs::write(
        input_dir.join("request.csv"),
        "package,lane,title,description,effect\ncountry_chi,focus,没收资本家,整顿资本集团,增加民族精神：资本家的反抗：稳定度 -10%\ncountry_chi,event,建国宣言,【红色：中华人民共和国成立】,add_political_power = 50\ncountry_chi,decision,镇压资本家,花费25政治点数,add_stability = 0.05\n",
    )
    .unwrap();

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Build Workflow Test\ncountries: CHI\nregions: asia".to_string(),
        "--name".to_string(),
        "Build Workflow Test".to_string(),
        "--acronym".to_string(),
        "BWT".to_string(),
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

    cmd_large_mod_build_workflow(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input-dir".to_string(),
        input_dir.to_string_lossy().to_string(),
        "--repair-input-dir".to_string(),
        repair_input_dir.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--skip-evidence-refresh".to_string(),
        "--author-workflow-output".to_string(),
        author_output.to_string_lossy().to_string(),
        "--repair-workflow-output".to_string(),
        repair_output.to_string_lossy().to_string(),
        "--production-workflow-output".to_string(),
        production_output.to_string_lossy().to_string(),
        "--acceptance-output".to_string(),
        acceptance_output.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let author = read_utf8_lossy(&author_output).unwrap();
    let repair = read_utf8_lossy(&repair_output).unwrap();
    let production = read_utf8_lossy(&production_output).unwrap();
    let acceptance = read_utf8_lossy(&acceptance_output).unwrap();
    let generated =
        read_utf8_lossy(&mod_root.join(".hoi4skill/package_requests_from_sources.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_build_workflow.v1\""));
    assert!(report.contains("\"author_workflow\""));
    assert!(report.contains("\"repair_workflow\""));
    assert!(report.contains("\"production_workflow\""));
    assert!(report.contains("\"acceptance_report\""));
    assert!(report.contains("\"acceptance_status\""));
    assert!(report.contains("\"author_status\""));
    assert!(report.contains("\"repair_status\""));
    assert!(report.contains("\"production_status\""));
    assert!(report.contains("Use repair-input-dir only for AI repair fenced blocks"));
    assert!(author.contains("\"schema\": \"hoi4skill.large_mod_author_workflow.v1\""));
    assert!(repair.contains("\"schema\": \"hoi4skill.large_mod_repair_workflow.v1\""));
    assert!(production.contains("\"schema\": \"hoi4skill.large_mod_production_workflow.v1\""));
    assert!(acceptance.contains("\"schema\": \"hoi4skill.large_mod_build_acceptance.v1\""));
    assert!(acceptance.contains("\"raw_table_leak\": false"));
    assert!(acceptance.contains("\"source_lanes\""));
    assert!(generated.contains("事件：建国宣言"));
    assert!(generated.contains("决议：镇压资本家"));
    assert!(!generated.contains("package,lane,title,description,effect"));
}

#[test]
fn large_mod_build_acceptance_blocks_raw_table_leak_when_requested() {
    let root = unique_temp_dir("large-mod-build-acceptance-leak");
    let mod_root = root.join("mod");
    let hoi4 = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4).unwrap();
    let request = hoi4.join("package_requests_from_sources.md");
    let sources = hoi4.join("package_request_sources.json");
    let author = hoi4.join("large_mod_author_workflow.json");
    let repair = hoi4.join("large_mod_repair_workflow.json");
    let production = hoi4.join("large_mod_production_workflow.json");
    let output = root.join("acceptance.json");
    fs::write(
        &request,
        "# generated\npackage,lane,title,description,effect\ncountry_chi,event,建国宣言,文本,add_political_power = 50\n",
    )
    .unwrap();
    fs::write(
        &sources,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.author_work_package_sources.v1",
            "status": "ok",
            "request_file": request.to_string_lossy(),
            "source_count": 1,
            "sources": [
                {
                    "path": "request.csv",
                    "kind": "table_text",
                    "packages": ["country_chi"],
                    "lanes": ["event"]
                }
            ]
        })),
    )
    .unwrap();
    fs::write(
        &author,
        "{\n  \"schema\": \"hoi4skill.large_mod_author_workflow.v1\",\n  \"status\": \"planned\"\n}\n",
    )
    .unwrap();
    fs::write(
        &repair,
        "{\n  \"schema\": \"hoi4skill.large_mod_repair_workflow.v1\",\n  \"status\": \"needs_ai_input_repair\"\n}\n",
    )
    .unwrap();
    fs::write(
        &production,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": \"needs_review\", \"semiauto_ready\": false, \"release_ready\": false\n}\n",
    )
    .unwrap();

    let err = cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("ok=false"));
    assert!(report.contains("\"raw_table_leak\": true"));
    assert!(report.contains("request_file_contains_raw_table_header"));
}

#[test]
fn large_mod_build_acceptance_requires_strict_validation_and_text_alignment() {
    let root = unique_temp_dir("large-mod-build-acceptance-final-validation");
    let mod_root = root.join("mod");
    let hoi4 = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4).unwrap();
    let request = hoi4.join("package_requests_from_sources.md");
    let sources = hoi4.join("package_request_sources.json");
    let author = hoi4.join("large_mod_author_workflow.json");
    let repair = hoi4.join("large_mod_repair_workflow.json");
    let production = hoi4.join("large_mod_production_workflow.json");
    let validation = hoi4.join("validation.json");
    let text_alignment = hoi4.join("text_alignment.json");
    let output = root.join("acceptance.json");
    let repair_dir = root.join("build_acceptance_repair");
    fs::write(
        &request,
        "# generated\n事件：建国宣言\n效果：add_political_power = 50\n",
    )
    .unwrap();
    fs::write(
        &sources,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.author_work_package_sources.v1",
            "status": "ok",
            "request_file": request.to_string_lossy(),
            "source_count": 1,
            "sources": [
                {
                    "path": "request.txt",
                    "kind": "plain_text",
                    "packages": ["country_chi"],
                    "lanes": [
                        "focus",
                        "event",
                        "decision",
                        "national_spirit",
                        "dynamic_modifier",
                        "localisation"
                    ]
                }
            ]
        })),
    )
    .unwrap();
    fs::write(
        &author,
        "{\n  \"schema\": \"hoi4skill.large_mod_author_workflow.v1\",\n  \"status\": \"planned\"\n}\n",
    )
    .unwrap();
    fs::write(
        &repair,
        "{\n  \"schema\": \"hoi4skill.large_mod_repair_workflow.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        &production,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": \"ok\", \"semiauto_ready\": true, \"release_ready\": false\n}\n",
    )
    .unwrap();

    let missing_err = cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--validation-report".to_string(),
        validation.to_string_lossy().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment.to_string_lossy().to_string(),
        "--require-six-lanes".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--write-repair-context".to_string(),
        "--repair-output-dir".to_string(),
        repair_dir.to_string_lossy().to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing_report = read_utf8_lossy(&output).unwrap();
    assert!(missing_err.contains("ok=false"));
    assert!(missing_report.contains("missing_validation_report"));
    assert!(missing_report.contains("missing_text_alignment_report"));
    assert!(missing_report.contains("\"lane_completion_percent\": 100"));
    assert!(missing_report.contains("\"overall_completion_percent\""));
    assert!(repair_dir.join("manifest.json").exists());
    assert!(repair_dir.join("acceptance_repair_context.json").exists());
    assert!(repair_dir.join("acceptance_repair_context.md").exists());
    assert!(repair_dir.join("acceptance_repair_prompt.md").exists());
    let repair_manifest = read_utf8_lossy(&repair_dir.join("manifest.json")).unwrap();
    let repair_prompt = read_utf8_lossy(&repair_dir.join("acceptance_repair_prompt.md")).unwrap();
    assert!(
        repair_manifest.contains("\"schema\": \"hoi4skill.large_mod_build_acceptance_repair.v1\"")
    );
    assert!(repair_manifest.contains("\"retrieval_status\": \"missing_game_root\""));
    assert!(repair_prompt.contains("Large Mod Build Acceptance Repair Prompt"));
    assert!(repair_prompt.contains("Do not bypass build acceptance"));

    fs::write(
        &validation,
        "{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": true,\n  \"status\": \"ok\",\n  \"game_root\": \"C:/Games/Hearts of Iron IV\",\n  \"strict_code_index\": false,\n  \"effective_errors\": 1\n}\n",
    )
    .unwrap();
    fs::write(&text_alignment, clean_text_alignment_json()).unwrap();
    let bad_validation_err = cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--validation-report".to_string(),
        validation.to_string_lossy().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment.to_string_lossy().to_string(),
        "--require-six-lanes".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_validation_report = read_utf8_lossy(&output).unwrap();
    assert!(bad_validation_err.contains("ok=false"));
    assert!(bad_validation_report.contains("strict_code_index_missing_or_false"));
    assert!(bad_validation_report.contains("validation_errors_present"));
    assert!(bad_validation_report.contains("effective_errors=1"));

    fs::write(&validation, clean_strict_validation_report_json()).unwrap();
    cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--validation-report".to_string(),
        validation.to_string_lossy().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment.to_string_lossy().to_string(),
        "--require-six-lanes".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let ok_report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(ok_report.contains("\"ok\": true"));
    assert!(ok_report.contains("\"validation_ok\": true"));
    assert!(ok_report.contains("\"strict_code_index\": true"));
    assert!(ok_report.contains("\"text_alignment_ok\": true"));
    assert!(ok_report.contains("\"blocking_count\": 0"));
}

#[test]
fn large_mod_build_acceptance_requires_large_mod_input_modes() {
    let root = unique_temp_dir("large-mod-build-acceptance-input-modes");
    let mod_root = root.join("mod");
    let hoi4 = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4).unwrap();
    let request = hoi4.join("package_requests_from_sources.md");
    let sources = hoi4.join("package_request_sources.json");
    let author = hoi4.join("large_mod_author_workflow.json");
    let repair = hoi4.join("large_mod_repair_workflow.json");
    let production = hoi4.join("large_mod_production_workflow.json");
    let validation = hoi4.join("validation.json");
    let text_alignment = hoi4.join("text_alignment.json");
    let output = root.join("acceptance.json");
    fs::write(
        &request,
        "# generated\n国策：没收资本家\n事件：建国宣言\n决议：镇压资本家\n民族精神：资本家的反抗\n动态修正：中国制造\n本地化：【红色：人民站起来了】\n",
    )
    .unwrap();
    fs::write(
        &author,
        "{\n  \"schema\": \"hoi4skill.large_mod_author_workflow.v1\",\n  \"status\": \"planned\"\n}\n",
    )
    .unwrap();
    fs::write(
        &repair,
        "{\n  \"schema\": \"hoi4skill.large_mod_repair_workflow.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        &production,
        "{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": \"ok\", \"semiauto_ready\": true, \"release_ready\": false\n}\n",
    )
    .unwrap();
    fs::write(&validation, clean_strict_validation_report_json()).unwrap();
    fs::write(&text_alignment, clean_text_alignment_json()).unwrap();

    fs::write(
        &sources,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.author_work_package_sources.v1",
            "status": "ok",
            "request_file": request.to_string_lossy(),
            "source_count": 2,
            "sources": [
                {
                    "path": "request.docx",
                    "kind": "docx_word",
                    "packages": ["country_chi"],
                    "lanes": [
                        "focus",
                        "event",
                        "decision",
                        "national_spirit",
                        "dynamic_modifier",
                        "localisation"
                    ]
                },
                {
                    "path": "request.txt",
                    "kind": "plain_text",
                    "packages": ["country_chi"],
                    "lanes": [
                        "focus",
                        "event",
                        "decision",
                        "national_spirit",
                        "dynamic_modifier",
                        "localisation"
                    ]
                }
            ]
        })),
    )
    .unwrap();
    let err = cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--validation-report".to_string(),
        validation.to_string_lossy().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment.to_string_lossy().to_string(),
        "--require-six-lanes".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--require-large-mod-inputs".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert!(err.contains("ok=false"));
    assert!(blocked.contains("missing_required_input_kinds:xlsx_excel"));
    assert!(blocked.contains("\"has_word_input\": true"));
    assert!(blocked.contains("\"has_excel_input\": false"));
    assert!(blocked.contains("\"has_plain_text_input\": true"));
    assert!(blocked.contains("\"input_mode_completion_percent\": 66"));

    fs::write(
        &sources,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.author_work_package_sources.v1",
            "status": "ok",
            "request_file": request.to_string_lossy(),
            "source_count": 3,
            "sources": [
                {
                    "path": "request.docx",
                    "kind": "docx_word",
                    "packages": ["country_chi"],
                    "lanes": [
                        "focus",
                        "event",
                        "decision",
                        "national_spirit",
                        "dynamic_modifier",
                        "localisation"
                    ]
                },
                {
                    "path": "request.xlsx",
                    "kind": "xlsx_excel",
                    "packages": ["country_chi"],
                    "lanes": ["event", "decision"]
                },
                {
                    "path": "request.txt",
                    "kind": "plain_text",
                    "packages": ["country_chi"],
                    "lanes": [
                        "focus",
                        "event",
                        "decision",
                        "national_spirit",
                        "dynamic_modifier",
                        "localisation"
                    ]
                }
            ]
        })),
    )
    .unwrap();
    cmd_large_mod_build_acceptance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--author-report".to_string(),
        author.to_string_lossy().to_string(),
        "--repair-report".to_string(),
        repair.to_string_lossy().to_string(),
        "--production-report".to_string(),
        production.to_string_lossy().to_string(),
        "--request-sources-report".to_string(),
        sources.to_string_lossy().to_string(),
        "--validation-report".to_string(),
        validation.to_string_lossy().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment.to_string_lossy().to_string(),
        "--require-six-lanes".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--require-large-mod-inputs".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let accepted = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(accepted.contains("\"ok\": true"));
    assert!(accepted.contains("\"has_excel_input\": true"));
    assert!(accepted.contains("\"input_mode_completion_percent\": 100"));
    assert!(accepted.contains("\"missing_required_input_kinds\": []"));
}

#[test]
fn large_mod_capability_smoke_proves_office_text_six_lane_acceptance() {
    let root = unique_temp_dir("large-mod-capability-smoke");
    let target_mod = root.join("target_kxc_like_mod");
    let output = root.join("capability_smoke.json");
    fs::create_dir_all(&target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"KXC Like Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    fs::create_dir_all(target_mod.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(target_mod.join("events")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("decisions")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("ideas")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(target_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("national_focus")
            .join("CHI.txt"),
        "focus_tree = { id = CHI_focus }\n",
    )
    .unwrap();
    fs::write(
        target_mod.join("events").join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = { id = chi.1 title = chi.1.t }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("decisions")
            .join("CHI_decisions.txt"),
        "CHI_category = { icon = generic_prepare_civil_war }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("ideas")
            .join("CHI_ideas.txt"),
        "ideas = { country = { CHI_test_idea = { modifier = { stability_factor = -0.1 } } } }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("dynamic_modifiers")
            .join("CHI_dynamic.txt"),
        "CHI_made_in_china = { enable = { always = yes } }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("scripted_effects")
            .join("CHI_scripted_effects.txt"),
        "change_CHI_made_in_china = { custom_effect_tooltip = CHI_made_in_china_tt set_temp_variable = { temp_CHI_made_in_china = 0.10 } }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_test_idea: \"资本家的反抗\"\n",
    )
    .unwrap();

    cmd_large_mod_capability_smoke(&[
        "--output-dir".to_string(),
        root.to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--require-target-mod".to_string(),
        "--require-kxc-target-profile".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let sources = read_utf8_lossy(
        &root
            .join("mod")
            .join(".hoi4skill")
            .join("package_request_sources.json"),
    )
    .unwrap();
    let acceptance = read_utf8_lossy(&root.join("large_mod_build_acceptance.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_capability_smoke.v1\""));
    assert!(report.contains("\"smoke_passed\": true"));
    assert!(report.contains("\"has_word_input\": true"));
    assert!(report.contains("\"has_excel_input\": true"));
    assert!(report.contains("\"has_plain_text_input\": true"));
    assert!(report.contains("\"six_lane_source_coverage\": true"));
    assert!(report.contains("\"progress_percent\": 100"));
    assert!(report.contains("\"target_mod_exists\": true"));
    assert!(report.contains("\"target_descriptor_exists\": true"));
    assert!(report.contains("\"target_profile_required\": true"));
    assert!(report.contains("\"target_profile_ready\": true"));
    assert!(report.contains("\"target_profile_missing\": []"));
    assert!(report.contains("\"target_has_focus_content\": true"));
    assert!(report.contains("\"target_has_event_content\": true"));
    assert!(report.contains("\"target_has_decision_content\": true"));
    assert!(report.contains("\"target_has_national_spirit_content\": true"));
    assert!(report.contains("\"target_has_dynamic_modifier_content\": true"));
    assert!(report.contains("\"target_has_localisation_content\": true"));
    assert!(report.contains("\"objective_acceptance\""));
    assert!(report.contains("\"id\": \"word_input\""));
    assert!(report.contains("\"id\": \"excel_input\""));
    assert!(report.contains("\"id\": \"plain_text_input\""));
    assert!(report.contains("\"id\": \"six_content_lanes\""));
    assert!(report.contains("\"id\": \"build_acceptance\""));
    assert!(report.contains("\"id\": \"kxc_mdard_target_ready\""));
    assert!(report.contains("\"id\": \"target_large_mod_profile\""));
    assert!(sources.contains("\"source_count\": 3"));
    assert!(sources.contains("\"six_lane_source_coverage\": true"));
    assert!(sources.contains("docx_word"));
    assert!(sources.contains("xlsx_excel"));
    assert!(sources.contains("plain_text"));
    assert!(acceptance.contains("\"ok\": true"));
    assert!(acceptance.contains("\"require_final_validation\": true"));
    assert!(acceptance.contains("\"input_mode_completion_percent\": 100"));
}

#[test]
fn large_mod_capability_smoke_blocks_missing_target_profile_when_required() {
    let root = unique_temp_dir("large-mod-capability-smoke-missing-profile");
    let target_mod = root.join("thin_target_mod");
    let output = root.join("capability_smoke.json");
    fs::create_dir_all(&target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"Thin Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();

    let err = cmd_large_mod_capability_smoke(&[
        "--output-dir".to_string(),
        root.to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--require-kxc-target-profile".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "large-mod-capability-smoke did not pass");
    assert!(report.contains("\"smoke_passed\": false"));
    assert!(report.contains("\"target_mod_exists\": true"));
    assert!(report.contains("\"target_descriptor_exists\": true"));
    assert!(report.contains("\"target_profile_required\": true"));
    assert!(report.contains("\"target_profile_ready\": false"));
    assert!(report.contains("\"target_has_focus_content\": false"));
    assert!(report.contains("\"target_profile_missing\""));
    assert!(report.contains("common/national_focus"));
    assert!(report.contains("\"id\": \"target_large_mod_profile\""));
}

pub(super) fn write_kxc_like_target_profile_fixture(target_mod: &Path) {
    fs::create_dir_all(target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"KXC Like Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    fs::create_dir_all(target_mod.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(target_mod.join("events")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("decisions")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("ideas")).unwrap();
    fs::create_dir_all(target_mod.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(target_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("national_focus")
            .join("CHI.txt"),
        "focus_tree = { id = CHI_focus }\n",
    )
    .unwrap();
    fs::write(
        target_mod.join("events").join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = { id = chi.1 title = chi.1.t }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("decisions")
            .join("CHI_decisions.txt"),
        "CHI_category = { icon = generic_prepare_civil_war }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("ideas")
            .join("CHI_ideas.txt"),
        "ideas = { country = { CHI_test_idea = { modifier = { stability_factor = -0.1 } } } }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("common")
            .join("dynamic_modifiers")
            .join("CHI_dynamic.txt"),
        "CHI_made_in_china = { enable = { always = yes } }\n",
    )
    .unwrap();
    fs::write(
        target_mod
            .join("localisation")
            .join("simp_chinese")
            .join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_test_idea: \"资本家的反抗\"\n",
    )
    .unwrap();
}

pub(super) fn write_minimal_hoi4_game_root_fixture(game_root: &Path) {
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("gfx").join("interface").join("goals")).unwrap();
    fs::create_dir_all(game_root.join("gfx").join("event_pictures")).unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("english")).unwrap();
    fs::write(game_root.join("hoi4.exe"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_countries.txt"),
        "CHI = \"countries/China.txt\"\nCPC = \"countries/CommunistChina.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("smoke_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_report_event_asian_politicians\" texturefile = \"gfx/event_pictures/report_event_asian_politicians.dds\" }\n spriteType = { name = \"GFX_report_event_generic\" texturefile = \"gfx/event_pictures/report_event_generic.dds\" }\n spriteType = { name = \"GFX_news_event_generic_army\" texturefile = \"gfx/event_pictures/news_event_generic_army.dds\" }\n spriteType = { name = \"GFX_decision_category_generic_political_reform\" texturefile = \"gfx/interface/decisions/category_generic_political_reform.dds\" }\n spriteType = { name = \"GFX_decision_generic_political_reform\" texturefile = \"gfx/interface/decisions/decision_generic_political_reform.dds\" }\n spriteType = { name = \"GFX_idea_generic_production_bonus\" texturefile = \"gfx/interface/ideas/generic_production_bonus.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("goals.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_goal_generic_political_pressure\" texturefile = \"gfx/interface/goals/goal_generic_political_pressure.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n\n## custom_effect_tooltip\n\n## set_temp_variable\n\n## add_to_variable\n\n## add_dynamic_modifier\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("modifiers_documentation.md"),
        "## Modifiers\n\n## stability_factor\n\n## political_power_factor\n\n## production_speed_buildings_factor\n\n## production_factory_max_efficiency_factor\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("english")
            .join("core_l_english.yml"),
        "l_english:\n TEST: \"Test\"\n",
    )
    .unwrap();
}

#[test]
fn large_mod_real_readiness_smoke_runs_profile_and_final_validation() {
    let root = unique_temp_dir("large-mod-real-readiness-smoke");
    let target_mod = root.join("target_kxc_like_mod");
    let game_root = root.join("game");
    let output = root.join("real_readiness_smoke.json");
    let markdown = root.join("real_readiness_smoke.md");
    write_kxc_like_target_profile_fixture(&target_mod);
    write_minimal_hoi4_game_root_fixture(&game_root);

    cmd_large_mod_real_readiness_smoke(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let markdown_text = read_utf8_lossy(&markdown).unwrap();
    let validation =
        read_utf8_lossy(&root.join("out").join("validation_strict_code_index.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_real_readiness_smoke.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"capability_smoke_passed\": true"));
    assert!(report.contains("\"target_profile_ready\": true"));
    assert!(report.contains("\"final_validation_ok\": true"));
    assert!(report.contains("\"id\": \"word_excel_text_semiauto_inputs\""));
    assert!(report.contains("\"id\": \"kxc_mdard_target_profile\""));
    assert!(report.contains("\"id\": \"real_game_strict_validation\""));
    assert!(markdown_text.contains("# Real Mod Smoke"));
    assert!(markdown_text.contains("- ok: `true`"));
    assert!(validation.contains("\"ok\": true"));
    assert!(validation.contains("\"strict_code_index\": true"));
}

#[test]
fn large_mod_real_readiness_smoke_requires_target_root() {
    let root = unique_temp_dir("large-mod-real-readiness-smoke-no-target");
    let game_root = root.join("game");
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_real_readiness_smoke(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "missing --target-mod-root for real readiness smoke");
}

#[test]
fn large_mod_real_readiness_smoke_blocks_thin_target_profile() {
    let root = unique_temp_dir("large-mod-real-readiness-smoke-thin-target");
    let target_mod = root.join("thin_target_mod");
    let game_root = root.join("game");
    let output = root.join("real_readiness_smoke.json");
    fs::create_dir_all(&target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"Thin Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_real_readiness_smoke(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "large-mod-real-readiness-smoke did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"capability_smoke_passed\": false"));
    assert!(report.contains("\"target_profile_ready\": false"));
    assert!(report.contains("\"final_validation_ok\": false"));
    assert!(report.contains("\"capability_error\": \"large-mod-capability-smoke did not pass\""));
}

#[test]
fn large_mod_user_request_smoke_writes_six_lanes_and_validates() {
    let root = unique_temp_dir("large-mod-user-request-smoke");
    let target_mod = root.join("target_kxc_like_mod");
    let game_root = root.join("game");
    let output_dir = root.join("out");
    let output = root.join("user_request_smoke.json");
    write_kxc_like_target_profile_fixture(&target_mod);
    write_minimal_hoi4_game_root_fixture(&game_root);

    cmd_large_mod_user_request_smoke(&[
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let mod_root = output_dir.join("mod");
    let validation = read_utf8_lossy(
        &output_dir
            .join("reports")
            .join("validation_strict_code_index.json"),
    )
    .unwrap();
    let dynamic = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("dynamic_modifiers")
            .join("chi_smoke_dynamic_modifiers.txt"),
    )
    .unwrap();
    let scripted = read_utf8_lossy(
        &mod_root
            .join("common")
            .join("scripted_effects")
            .join("chi_smoke_dynamic_modifier_effects.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(&target_localisation_path(&mod_root, "CHI")).unwrap();
    let has_focus = mod_root
        .join("common")
        .join("national_focus")
        .join("chi_smoke_CHI_focus.txt")
        .exists();
    let has_events = mod_root
        .join("events")
        .join("chi_smoke_events.txt")
        .exists();
    let has_decisions = mod_root
        .join("common")
        .join("decisions")
        .join("chi_smoke_decisions.txt")
        .exists();
    let has_ideas = mod_root
        .join("common")
        .join("ideas")
        .join("chi_smoke_ideas.txt")
        .exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_user_request_smoke.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"id\": \"focus_writer\""));
    assert!(report.contains("\"id\": \"event_writer\""));
    assert!(report.contains("\"id\": \"decision_writer\""));
    assert!(report.contains("\"id\": \"national_spirit_writer\""));
    assert!(report.contains("\"id\": \"dynamic_modifier_writer\""));
    assert!(report.contains("\"id\": \"localisation_writer\""));
    assert!(report.contains("\"final_validation_ok\": true"));
    assert!(validation.contains("\"strict_code_index\": true"));
    assert!(has_focus);
    assert!(has_events);
    assert!(has_decisions);
    assert!(has_ideas);
    assert!(dynamic.contains("chi_smoke_dynamic_modifier"));
    assert!(scripted.contains("custom_effect_tooltip"));
    assert!(scripted.contains("set_temp_variable"));
    assert!(scripted.contains("add_dynamic_modifier"));
    assert!(loc.contains("中国制造"));
}

#[test]
fn large_mod_user_request_smoke_requires_target_root() {
    let root = unique_temp_dir("large-mod-user-request-smoke-no-target");
    let game_root = root.join("game");
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_user_request_smoke(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "missing --target-mod-root for user request smoke");
}

#[test]
fn large_mod_user_request_smoke_blocks_thin_target_profile() {
    let root = unique_temp_dir("large-mod-user-request-smoke-thin-target");
    let target_mod = root.join("thin_target_mod");
    let game_root = root.join("game");
    let output = root.join("user_request_smoke.json");
    fs::create_dir_all(&target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"Thin Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_user_request_smoke(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "large-mod-user-request-smoke did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"target_profile_ready\": false"));
}

#[test]
fn large_mod_completion_audit_proves_full_goal_matrix() {
    let root = unique_temp_dir("large-mod-completion-audit");
    let target_mod = root.join("target_kxc_like_mod");
    let game_root = root.join("game");
    let output_dir = root.join("out");
    let output = root.join("completion_audit.json");
    write_kxc_like_target_profile_fixture(&target_mod);
    write_minimal_hoi4_game_root_fixture(&game_root);

    cmd_large_mod_completion_audit(&[
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let real = read_utf8_lossy(&output_dir.join("real_readiness_smoke.json")).unwrap();
    let capability = read_utf8_lossy(
        &output_dir
            .join("real_readiness")
            .join("capability_smoke.json"),
    )
    .unwrap();
    let user = read_utf8_lossy(&output_dir.join("user_request_smoke.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_completion_audit.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"progress_percent\": 100"));
    for id in [
        "word_input",
        "excel_input",
        "plain_text_input",
        "six_lane_source_coverage",
        "kxc_mdard_target_profile",
        "generated_large_mod_profile",
        "focus_writer",
        "event_writer",
        "decision_writer",
        "national_spirit_writer",
        "dynamic_modifier_writer",
        "localisation_writer",
        "real_readiness_strict_validation",
        "user_request_strict_validation",
    ] {
        assert!(report.contains(&format!("\"id\": \"{id}\"")), "{id}");
    }
    assert!(real.contains("\"ok\": true"));
    assert!(capability.contains("\"has_word_input\": true"));
    assert!(capability.contains("\"has_excel_input\": true"));
    assert!(capability.contains("\"has_plain_text_input\": true"));
    assert!(user.contains("\"generated_profile_ready\": true"));
}

#[test]
fn large_mod_completion_audit_requires_target_root() {
    let root = unique_temp_dir("large-mod-completion-audit-no-target");
    let game_root = root.join("game");
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_completion_audit(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "missing --target-mod-root for completion audit");
}

#[test]
fn large_mod_completion_audit_blocks_thin_target_profile() {
    let root = unique_temp_dir("large-mod-completion-audit-thin-target");
    let target_mod = root.join("thin_target_mod");
    let game_root = root.join("game");
    let output = root.join("completion_audit.json");
    fs::create_dir_all(&target_mod).unwrap();
    fs::write(
        target_mod.join("descriptor.mod"),
        "name=\"Thin Target\"\nsupported_version=\"1.16.*\"\n",
    )
    .unwrap();
    write_minimal_hoi4_game_root_fixture(&game_root);

    let err = cmd_large_mod_completion_audit(&[
        "--output-dir".to_string(),
        root.join("out").to_string_lossy().to_string(),
        "--target-mod-root".to_string(),
        target_mod.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi_smoke".to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：建国宣言；决议：镇压资本家；民族精神：资本家的反抗；动态修正：中国制造 建造速度+10%；本地化：中国制造。"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err().to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "large-mod-completion-audit did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"id\": \"kxc_mdard_target_profile\""));
}

#[test]
fn large_mod_gui_pattern_audit_detects_decision_and_standalone_gui_patterns() {
    let root = unique_temp_dir("large-mod-gui-pattern-audit");
    let scripted_gui_dir = root.join("common").join("scripted_guis");
    let decisions_dir = root.join("common").join("decisions").join("categories");
    let effects_dir = root.join("common").join("scripted_effects");
    let interface_dir = root.join("interface");
    let output = root.join("gui_patterns.json");
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&decisions_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("test_gui.txt"),
        "scripted_gui = {\n  test_decision_gui = { context_type = decision_category window_name = \"test_decision_window\" }\n  test_standalone_gui = { context_type = player_context parent_window_token = top_bar window_name = \"test_standalone_window\" visible = { has_country_flag = open_test_gui } effects = { close_test_gui_click = { clr_country_flag = open_test_gui } } }\n}\n",
    )
    .unwrap();
    fs::write(
        decisions_dir.join("test_categories.txt"),
        "test_category = { scripted_gui = test_decision_gui visible_when_empty = yes }\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("test_gui_effects.txt"),
        "open_test_gui = { set_country_flag = open_test_gui set_temp_variable = { temp_test_gui = 1 } }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("TDR_map_GUI.gui"),
        "guiTypes = { containerWindowType = { name = \"test_decision_window\" } containerWindowType = { name = \"test_standalone_window\" } }\n",
    )
    .unwrap();

    cmd_large_mod_gui_pattern_audit(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--require-gui-patterns".to_string(),
        "--require-tdr-map-gui".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_gui_pattern_audit.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"decision_attached_gui\": true"));
    assert!(report.contains("\"standalone_gui\": true"));
    assert!(report.contains("\"mount_points\": true"));
    assert!(report.contains("\"scripted_effects\": true"));
    assert!(report.contains("\"tdr_map_gui\": true"));
    assert!(report.contains("\"scripted_gui\": \"test_decision_gui\""));
    assert!(report.contains("\"parent_window_token\": \"top_bar\""));
    assert!(report.contains("open_test_gui"));
}

#[test]
fn large_mod_gui_pattern_audit_blocks_missing_required_patterns() {
    let root = unique_temp_dir("large-mod-gui-pattern-audit-missing");
    let output = root.join("gui_patterns.json");
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::write(
        root.join("interface").join("empty.gui"),
        "guiTypes = { containerWindowType = { name = \"empty_window\" } }\n",
    )
    .unwrap();

    let err = cmd_large_mod_gui_pattern_audit(&[
        "--mod-root".to_string(),
        root.to_string_lossy().to_string(),
        "--require-gui-patterns".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "large-mod-gui-pattern-audit did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"decision_attached_gui\": false"));
}

#[test]
fn large_mod_gui_authoring_pack_writes_intent_contract_and_style_audit() {
    let root = unique_temp_dir("large-mod-gui-authoring-pack");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let decisions_dir = style.join("common").join("decisions").join("categories");
    let effects_dir = style.join("common").join("scripted_effects");
    let interface_dir = style.join("interface");
    let output_dir = root.join("gui_authoring");
    let output = root.join("gui_authoring_pack.json");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&decisions_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  style_decision_gui = { context_type = decision_category window_name = \"style_decision_window\" }\n  style_standalone_gui = { context_type = player_context parent_window_token = top_bar window_name = \"style_standalone_window\" visible = { has_country_flag = open_style_gui } effects = { close_style_gui_click = { clr_country_flag = open_style_gui } } }\n}\n",
    )
    .unwrap();
    fs::write(
        decisions_dir.join("style_category.txt"),
        "style_category = { scripted_gui = style_decision_gui visible_when_empty = yes }\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("style_gui_effects.txt"),
        "open_style_gui = { set_country_flag = open_style_gui set_temp_variable = { temp_style_gui = 1 } custom_effect_tooltip = style_gui_tt }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"style_decision_window\" } containerWindowType = { name = \"style_standalone_window\" } }\n",
    )
    .unwrap();

    cmd_large_mod_gui_authoring_pack(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--text".to_string(),
        "做一个独立界面 GUI，有打开按钮和关闭按钮".to_string(),
        "--gui-kind".to_string(),
        "standalone".to_string(),
        "--require-style-patterns".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent_template.md")).unwrap();
    let contract = read_utf8_lossy(&output_dir.join("gui_ai_contract.md")).unwrap();
    let pattern_audit = read_utf8_lossy(&output_dir.join("gui_pattern_audit.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(manifest.contains("\"schema\": \"hoi4skill.large_mod_gui_authoring_pack.v1\""));
    assert!(manifest.contains("\"writer_status\": \"intent_pack_only\""));
    assert!(manifest.contains("\"standalone_gui\": true"));
    assert!(manifest.contains("\"scripted_effects\": true"));
    assert!(intent.contains("schema: hoi4skill.gui_intent.v1"));
    assert!(intent.contains("  decision_category: <only for decision_attached>"));
    assert!(intent.contains("click_effect: <scripted effect id, not inline raw code>"));
    assert!(intent.contains("    click_effect: <scripted effect id, not inline raw code>"));
    assert!(contract.contains("AI may write GUI intent only"));
    assert!(contract.contains("Every scripted_gui window_name must resolve"));
    assert!(pattern_audit.contains("\"ok\": true"));
}

#[test]
fn gui_style_template_learns_parent_mod_gui_style() {
    let root = unique_temp_dir("gui-style-template");
    let parent = root.join("parent_mod");
    let scripted_gui_dir = parent.join("common").join("scripted_guis");
    let decisions_dir = parent.join("common").join("decisions").join("categories");
    let effects_dir = parent.join("common").join("scripted_effects");
    let interface_dir = parent.join("interface");
    let output_dir = root.join("style_template");
    let output = root.join("gui_style_template.json");
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&decisions_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("parent_gui.txt"),
        "scripted_gui = {\n  parent_decision_gui = { context_type = decision_category window_name = \"parent_decision_window\" }\n  parent_topbar_gui = { context_type = player_context parent_window_token = top_bar window_name = \"parent_topbar_window\" visible = { has_country_flag = open_parent_gui } effects = { close_parent_gui_click = { clr_country_flag = open_parent_gui } } }\n}\n",
    )
    .unwrap();
    fs::write(
        decisions_dir.join("parent_category.txt"),
        "parent_category = { scripted_gui = parent_decision_gui visible_when_empty = yes }\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("parent_gui_effects.txt"),
        "open_parent_gui = { set_country_flag = open_parent_gui set_temp_variable = { temp_parent_gui = 1 } custom_effect_tooltip = parent_gui_tt }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("parent_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"parent_topbar_window\" quadTextureSprite = \"GFX_parent_panel_bg\" buttonType = { name = \"close_parent_gui\" quadTextureSprite = \"GFX_parent_close_button\" buttonFont = \"hoi_18mbs\" } buttonType = { name = \"parent_action_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"parent_button_text\" } } containerWindowType = { name = \"parent_decision_window\" instantTextBoxType = { name = \"parent_title\" font = \"hoi_30header\" text = \"parent_title_text\" } } containerWindowType = { name = \"parent_list_detail_window\" listboxType = { name = \"parent_list\" } scrollbarType = { name = \"parent_scroll\" } instantTextBoxType = { name = \"parent_detail_text\" text = \"parent_detail_text\" font = \"hoi_18mbs\" } buttonType = { name = \"parent_prev_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"parent_prev_page_text\" } buttonType = { name = \"parent_next_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"parent_next_page_text\" } } }\n",
    )
    .unwrap();

    cmd_gui_style_template(&[
        "--parent-mod".to_string(),
        parent.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    let markdown = read_utf8_lossy(&output_dir.join("gui_style_template.md")).unwrap();
    let audit = read_utf8_lossy(&output_dir.join("gui_pattern_audit.json")).unwrap();
    let package_manifest =
        read_utf8_lossy(&output_dir.join("gui_style_template_package.json")).unwrap();
    let style_tokens = read_utf8_lossy(&output_dir.join("style_tokens.json")).unwrap();
    let control_examples = read_utf8_lossy(&output_dir.join("control_examples.json")).unwrap();
    let mount_examples = read_utf8_lossy(&output_dir.join("mount_examples.json")).unwrap();
    let resource_index = read_utf8_lossy(&output_dir.join("resource_index.json")).unwrap();
    let visual_template_examples =
        read_utf8_lossy(&output_dir.join("visual_template_examples.json")).unwrap();
    let package_validation = root.join("style_package_validation.json");
    cmd_gui_style_package_validate(&[
        "--input".to_string(),
        output_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        package_validation.to_string_lossy().to_string(),
    ])
    .unwrap();
    let package_validation = read_utf8_lossy(&package_validation).unwrap();
    let style_reuse_gate = root.join("style_reuse_gate.json");
    cmd_gui_style_reuse_gate(&[
        "--style-template-package".to_string(),
        output_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        style_reuse_gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let style_reuse_gate = read_utf8_lossy(&style_reuse_gate).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.gui_style_template.v1\""));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("parent_topbar_gui"));
    assert!(json.contains("GFX_parent_button"));
    assert!(json.contains("\"button_sprites\": [\"GFX_parent_button\"]"));
    assert!(json.contains("\"close_sprites\": [\"GFX_parent_close_button\"]"));
    assert!(json.contains("\"panel_sprites\": [\"GFX_parent_panel_bg\"]"));
    assert!(json.contains("top_bar"));
    assert!(markdown.contains("hoi4skill.gui_style_template.v1"));
    assert!(markdown.contains("parent_topbar_gui"));
    assert!(markdown.contains("button_sprites: `GFX_parent_button`"));
    assert!(markdown.contains("close_sprites: `GFX_parent_close_button`"));
    assert!(markdown.contains("panel_sprites: `GFX_parent_panel_bg`"));
    assert!(markdown.contains("schema: hoi4skill.gui_intent.v1"));
    assert!(audit.contains("\"standalone_gui\": true"));
    assert!(json.contains("style_tokens.json"));
    assert!(json.contains("control_examples.json"));
    assert!(json.contains("mount_examples.json"));
    assert!(json.contains("resource_index.json"));
    assert!(json.contains("visual_template_examples.json"));
    assert!(package_manifest.contains("\"schema\": \"hoi4skill.gui_style_template_package.v1\""));
    assert!(package_manifest.contains("style_tokens.json"));
    assert!(package_manifest.contains("visual_template_examples.json"));
    assert!(package_validation.contains("\"schema\": \"hoi4skill.gui_style_package_validate.v1\""));
    assert!(package_validation.contains("\"ok\": true"));
    assert!(package_validation.contains("\"visual_template_examples_ready\": true"));
    assert!(style_reuse_gate.contains("\"schema\": \"hoi4skill.gui_style_reuse_gate.v1\""));
    assert!(style_reuse_gate.contains("\"status\": \"style_reuse_ready\""));
    assert!(style_reuse_gate.contains("\"ok\": true"));
    assert!(style_reuse_gate.contains("\"token_evidence_ready\": true"));
    assert!(style_reuse_gate.contains("\"control_evidence_ready\": true"));
    assert!(style_reuse_gate.contains("\"structure_evidence_ready\": true"));
    assert!(style_reuse_gate.contains("\"component_template_ready\": true"));
    assert!(style_reuse_gate.contains("\"visual_template_ready\": true"));
    assert!(style_reuse_gate.contains("\"resource_index_ready\": true"));
    assert!(style_tokens.contains("\"schema\": \"hoi4skill.gui_style_tokens.v1\""));
    assert!(style_tokens.contains("\"structure_signatures\""));
    assert!(style_tokens.contains("structure:has_close_button"));
    assert!(style_tokens.contains("structure:has_panel_sprite"));
    assert!(style_tokens.contains("\"component_templates\""));
    assert!(style_tokens.contains("component:list_detail_scroll"));
    assert!(style_tokens.contains("component:pagination_buttons"));
    assert!(markdown.contains("component_templates:"));
    assert!(markdown.contains("component:list_detail_scroll"));
    assert!(control_examples.contains("\"schema\": \"hoi4skill.gui_control_examples.v1\""));
    assert!(control_examples.contains("\"control_type\": \"button\""));
    assert!(control_examples.contains("\"usable_by_writer\": true"));
    assert!(mount_examples.contains("\"schema\": \"hoi4skill.gui_mount_examples.v1\""));
    assert!(mount_examples.contains("parent_topbar_gui"));
    assert!(resource_index.contains("\"schema\": \"hoi4skill.gui_resource_index.v1\""));
    assert!(resource_index.contains("GFX_parent_button"));
    assert!(visual_template_examples
        .contains("\"schema\": \"hoi4skill.gui_visual_template_examples.v1\""));
    assert!(visual_template_examples.contains("\"visual_role\": \"panel_background\""));
    assert!(visual_template_examples.contains("\"visual_role\": \"close_button\""));
    assert!(visual_template_examples.contains("\"visual_role\": \"pagination_buttons\""));
}

#[test]
fn gui_style_reuse_gate_blocks_empty_style_package_evidence() {
    let root = unique_temp_dir("gui-style-reuse-empty-package");
    let package_dir = root.join("style_package");
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": [],\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"parent_mods\": [],\n  \"style_tokens\": {\"fonts\": [], \"sprites\": [], \"button_sprites\": [], \"close_sprites\": [], \"panel_sprites\": [], \"tab_sprites\": [], \"map_sprites\": [], \"parent_window_tokens\": [], \"visible_flags\": [], \"click_handlers\": [], \"scripted_effect_bridges\": [], \"window_names\": [], \"style_token_evidence\": [], \"control_type_evidence\": {}}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"parent_mods\": [],\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"parent_mods\": [],\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"parent_mods\": [],\n  \"sprites\": [],\n  \"button_sprites\": [],\n  \"close_sprites\": [],\n  \"panel_sprites\": [],\n  \"tab_sprites\": [],\n  \"map_sprites\": [],\n  \"fonts\": [],\n  \"evidence\": []\n}\n",
    )
    .unwrap();
    let validate_output = root.join("style_package_validate.json");
    cmd_gui_style_package_validate(&[
        "--input".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        validate_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_output = root.join("style_reuse_gate.json");
    let err = cmd_gui_style_reuse_gate(&[
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let validate_report = read_utf8_lossy(&validate_output).unwrap();
    let gate_report = read_utf8_lossy(&gate_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-style-reuse-gate did not pass");
    assert!(validate_report.contains("\"schema\": \"hoi4skill.gui_style_package_validate.v1\""));
    assert!(validate_report.contains("\"ok\": true"));
    assert!(gate_report.contains("\"schema\": \"hoi4skill.gui_style_reuse_gate.v1\""));
    assert!(gate_report.contains("\"status\": \"style_reuse_incomplete\""));
    assert!(gate_report.contains("\"ok\": false"));
    assert!(gate_report.contains("token_evidence_ready"));
    assert!(gate_report.contains("control_evidence_ready"));
    assert!(gate_report.contains("resource_index_ready"));
}

#[test]
fn gui_kind_template_gate_requires_kind_specific_template_evidence() {
    let root = unique_temp_dir("gui-kind-template-gate");
    let style_template = root.join("gui_style_template.json");
    let package_dir = root.join("style_package");
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        &style_template,
        "{\n  \"schema\": \"hoi4skill.gui_style_template.v1\",\n  \"ok\": true,\n  \"gui_kind\": \"standalone\",\n  \"patterns\": {\"decision_attached_gui\": false, \"standalone_gui\": true, \"mount_points\": false, \"tdr_map_gui\": false}\n}\n",
    )
    .unwrap();
    let blocked_output = root.join("blocked_kind_gate.json");
    let err = cmd_gui_kind_template_gate(&[
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--style-template".to_string(),
        style_template.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-kind-template-gate did not pass");
    assert!(blocked.contains("\"kind_template_ready\": false"));
    assert!(blocked.contains("kind_specific_template_evidence:decision_attached"));

    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": [\"parent\"],\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\",\n  \"visual_template_examples\": \"visual_template_examples.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"style_tokens\": {\"style_token_evidence\": [\"parent/interface/demo.gui:1\"], \"fonts\": [\"hoi_18mbs\"], \"sprites\": [\"GFX_panel\"]}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": [{\"control_type\": \"button\", \"usable_by_writer\": true, \"evidence\": [\"parent/interface/demo.gui:2\"]}]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {\"scripted_guis\": [{\"id\": \"parent_decision_gui\", \"context_type\": \"decision_category\", \"window_name\": \"parent_decision_window\"}]},\n  \"mount_contracts\": {\"decision_attached\": {\"requirements\": [\"context_type=decision_category\", \"decision category must mount scripted_gui\"]}}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_panel\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent/interface/demo.gfx:1\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"panel_background\"],\n  \"templates\": [{\"visual_role\": \"panel_background\", \"evidence\": [\"parent/interface/demo.gui:3\"]}]\n}\n",
    )
    .unwrap();
    let passed_output = root.join("passed_kind_gate.json");
    cmd_gui_kind_template_gate(&[
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"schema\": \"hoi4skill.gui_kind_template_gate.v1\""));
    assert!(passed.contains("\"kind_template_ready\": true"));
    assert!(passed.contains("\"package_mount_contract_ready\": true"));
    assert!(passed.contains("\"package_kind_example_ready\": true"));
}

#[test]
fn gui_unknown_blockers_gate_blocks_saved_guess_code_and_accepts_questions() {
    let root = unique_temp_dir("gui-unknown-blockers-gate");
    let workflow = root.join("gui_request_workflow.json");
    let apply = root.join("apply_gui_intent.json");
    let safe_output = root.join("safe_unknown_gate.json");
    let blocked_output = root.join("blocked_unknown_gate.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &workflow,
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"intent_blocked\",\n  \"ok\": false,\n  \"final_code_safety_status\": \"blocked_no_clausewitz_candidate\",\n  \"blockers\": [\"unknown_gui_sprite_ref:GFX_missing_icon\"],\n  \"questions\": [\"Should GFX_missing_icon be created or mapped to an existing icon?\"],\n  \"recommended_game_code\": [\n    {\"role\": \"sprite_candidate\", \"status\": \"evidence_required\", \"written_to_mod\": false}\n  ]\n}\n",
    )
    .unwrap();
    fs::write(
        &apply,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": false,\n  \"changed_files\": []\n}\n",
    )
    .unwrap();
    cmd_gui_unknown_blockers_gate(&[
        "--workflow-report".to_string(),
        workflow.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        safe_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let safe = read_utf8_lossy(&safe_output).unwrap();
    assert!(safe.contains("\"schema\": \"hoi4skill.gui_unknown_blockers_gate.v1\""));
    assert!(safe.contains("\"unknown_blockers_ready\": true"));
    assert!(safe.contains("\"no_guessed_code_saved\": true"));

    fs::write(
        &apply,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": false,\n  \"changed_files\": [\"interface/bad_guess.gui\"]\n}\n",
    )
    .unwrap();
    let err = cmd_gui_unknown_blockers_gate(&[
        "--workflow-report".to_string(),
        workflow.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-unknown-blockers-gate did not pass");
    assert!(blocked.contains("\"unknown_blockers_ready\": false"));
    assert!(blocked.contains("\"no_guessed_code_saved\": false"));
    assert!(blocked.contains("interface/bad_guess.gui"));
}

#[test]
fn validate_gui_intent_accepts_complete_standalone_intent_with_style_examples() {
    let root = unique_temp_dir("validate-gui-intent-ok");
    let style = root.join("style_mod");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let effects_dir = style.join("common").join("scripted_effects");
    let interface_dir = style.join("interface");
    let input = root.join("gui_intent.md");
    let output = root.join("gui_intent_validation.json");
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  style_standalone_gui = { context_type = player_context parent_window_token = top_bar window_name = \"style_standalone_window\" visible = { has_country_flag = open_style_gui } effects = { close_style_gui_click = { clr_country_flag = open_style_gui } } }\n}\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("style_gui_effects.txt"),
        "open_style_gui = { set_country_flag = open_style_gui set_temp_variable = { temp_style_gui = 1 } custom_effect_tooltip = style_gui_tt }\nclose_style_gui = { clr_country_flag = open_style_gui }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"style_standalone_window\" } }\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: test_gui\nscripted_gui_id: test_gui_main\nwindow_name: test_gui_window\ntitle: 测试界面\ndescription: 测试描述\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_test_gui\n  close_button: close_test_gui_click\nscripted_effects:\n  open_effect: open_test_gui\n  close_effect: close_test_gui\nwidgets:\n  - id: close_button\n    type: button\n    localisation: 关闭\n    click_effect: close_test_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    cmd_validate_gui_intent(&[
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
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_intent_validation.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"blocking_count\": 0"));
    assert!(report.contains("style_standalone_gui"));
    assert!(report.contains("open_style_gui"));
}

#[test]
fn validate_gui_intent_blocks_invalid_structured_widget_layout_fields() {
    let root = unique_temp_dir("validate-gui-intent-bad-widget-layout");
    let style = root.join("style_mod");
    let input = root.join("bad_layout_gui_intent.md");
    let output = root.join("bad_layout_gui_intent_validation.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: bad_layout_gui\nscripted_gui_id: bad_layout_gui_main\nwindow_name: bad_layout_gui_window\ntitle: 坏布局界面\ndescription: 布局字段必须被校验\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_bad_layout_gui\n  close_button: close_bad_layout_gui_click\nscripted_effects:\n  open_effect: open_bad_layout_gui\n  close_effect: close_bad_layout_gui\nwidgets:\n  - id: bad_list\n    type: listbox\n    localisation: 坏列表\n    x: abc\n    y: -1\n    width: 0\n    height: 220\n  - id: refresh_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_bad_layout_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_validate_gui_intent(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "validate-gui-intent did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("invalid_widget_layout_number:bad_list:x"));
    assert!(report.contains("widget_layout_out_of_range:bad_list:y:-1"));
    assert!(report.contains("widget_layout_out_of_range:bad_list:width:0"));
    assert!(report.contains("layout field `x` must be an integer"));
}

#[test]
fn validate_gui_intent_blocks_raw_gui_code_and_unfilled_placeholders() {
    let root = unique_temp_dir("validate-gui-intent-blocked");
    let style = root.join("style_mod");
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let effects_dir = style.join("common").join("scripted_effects");
    let interface_dir = style.join("interface");
    let input = root.join("bad_gui_intent.md");
    let output = root.join("bad_gui_intent_validation.json");
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  style_standalone_gui = { context_type = player_context window_name = \"style_standalone_window\" }\n}\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("style_gui_effects.txt"),
        "open_style_gui = { set_country_flag = open_style_gui set_temp_variable = { temp_style_gui = 1 } }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"style_standalone_window\" } }\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# bad output\n\nscripted_gui = { bad_gui = { context_type = player_context } }\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: <safe_lowercase_prefix>\nscripted_gui_id: bad_gui\nwindow_name: <prefix>_window\ntitle: 坏界面\ndescription: <player visible description>\nstate_protocol:\n  open_flag: <prefix>_open\nwidgets:\n  - id: bad_button\n    click_effect: bad_click = { clr_country_flag = open_bad_gui }\n```\n",
    )
    .unwrap();

    let err = cmd_validate_gui_intent(&[
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "validate-gui-intent did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("raw_clausewitz_gui_code_detected_use_intent_fields_only"));
    assert!(report.contains("missing_required_field:id_prefix"));
    assert!(report.contains("widget_click_effect_contains_inline_code"));
    assert!(report.contains("style_standalone_gui"));
}

#[test]
fn apply_gui_intent_blocks_unresolved_placeholders_and_unsafe_mount_before_write() {
    let root = unique_temp_dir("apply-gui-intent-block-unsafe-gui-intent");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let input = root.join("unsafe_gui_intent.md");
    let output = root.join("unsafe_gui_intent_report.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::write(
        &input,
        "# unsafe GUI intent\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: topbar_mount\nid_prefix: unsafe_gui\nscripted_gui_id: unsafe_gui_main\nwindow_name: unsafe_gui_window\ntitle: 显示【国民党图标】\ndescription: 测试未解析GUI资源\nmount:\n  parent_window_token: 政治界面\nstate_protocol:\n  open_flag: open_unsafe_gui\n  close_button: close_unsafe_gui_click\nscripted_effects:\n  open_effect: open_unsafe_gui\n  close_effect: close_unsafe_gui\nwidgets:\n  - id: unsafe_button\n    type: button\n    localisation: <visible label preserved from user request>\n    click_effect: refresh_unsafe_gui\nlocalisation_placeholders:\n  - 国民党图标\nquestions_for_user: []\n```\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("unsafe_identifier_field:mount.parent_window_token"));
    assert!(report.contains("unresolved_visible_text_placeholder:title"));
    assert!(report.contains("unresolved_visible_text_template:widget.localisation"));
    assert!(report.contains("\"executed\": false"));
    assert!(!report.contains("\"changed_files\": [\"common/scripted_guis/unsafe_gui_main.txt\""));
}

#[test]
fn apply_gui_intent_plans_without_writing_files() {
    let root = unique_temp_dir("apply-gui-intent-plan");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();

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

    assert!(report.contains("\"schema\": \"hoi4skill.apply_gui_intent.v1\""));
    assert!(report.contains("\"status\": \"planned\""));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("common/scripted_guis/test_gui_main.txt"));
    assert!(report.contains("interface/test_gui_window.gui"));
}

#[test]
fn apply_gui_intent_execute_requires_final_check_before_write() {
    let root = unique_temp_dir("apply-gui-intent-execute");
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
        "--require-passed".to_string(),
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
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("execute_requires_final_check"));
    assert!(report.contains("\"executed\": false"));
    assert!(!report.contains("\"changed_files\": [\"common/scripted_guis/test_gui_main.txt\""));
}

#[test]
fn apply_gui_intent_uses_parent_gui_style_template_tokens() {
    let root = unique_temp_dir("apply-gui-intent-style-template");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let input = root.join("gui_intent.md");
    let style_template = root.join("gui_style_template.json");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: styled_gui\nscripted_gui_id: styled_gui_main\nwindow_name: styled_gui_window\ntitle: 风格界面\ndescription: 测试父mod风格模板\nstate_protocol:\n  open_flag: open_styled_gui\n  close_button: close_styled_gui_click\nscripted_effects:\n  open_effect: open_styled_gui\n  close_effect: close_styled_gui\nwidgets:\n  - id: styled_button\n    type: button\n    localisation: 风格按钮\n    click_effect: refresh_styled_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();
    fs::write(
        &style_template,
        "{\"schema\":\"hoi4skill.gui_style_template.v1\",\"style_tokens\":{\"fonts\":[\"hoi_18mbs\"],\"sprites\":[\"GFX_parent_button\"],\"parent_window_tokens\":[\"top_bar\"]}}\n",
    )
    .unwrap();

    cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--style-template".to_string(),
        style_template.to_string_lossy().to_string(),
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
    assert!(report.contains("\"style_source\": \"style_template_file\""));
    assert!(report.contains("\"style_token_summary\""));
    assert!(report.contains("parent_window_token = top_bar"));
    assert!(report.contains("font = \\\"hoi_18mbs\\\""));
    assert!(report.contains("spriteType = \\\"GFX_parent_button\\\""));
    assert!(report.contains("quadTextureSprite = \\\"GFX_closebutton\\\""));
}

#[test]
fn apply_gui_intent_prewrite_blocks_untrusted_style_template_sprite_without_writing() {
    let root = unique_temp_dir("apply-gui-intent-prewrite-unknown-sprite");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let style_template = root.join("gui_style_template.json");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();
    fs::write(
        &style_template,
        "{\"schema\":\"hoi4skill.gui_style_template.v1\",\"style_tokens\":{\"fonts\":[\"hoi_18mbs\"],\"sprites\":[\"GFX_ai_invented_button\"],\"parent_window_tokens\":[\"top_bar\"]}}\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--style-template".to_string(),
        style_template.to_string_lossy().to_string(),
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
        .join("test_gui_main.txt")
        .exists());
    assert!(!target
        .join("interface")
        .join("test_gui_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("missing_style_token_evidence:button_sprite"));
    assert!(report.contains("missing_style_token_evidence:close_sprite"));
    assert!(report.contains("GFX_ai_invented_button"));
    assert!(report.contains("GFX_button_123x34"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(!report.contains("texturefile = \\\"gfx/interface/gui/ai_invented_button.dds\\\""));
}

#[test]
fn apply_gui_intent_execute_blocks_style_template_without_token_evidence() {
    let root = unique_temp_dir("apply-gui-intent-style-template-no-evidence");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let style_template = root.join("gui_style_template.json");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();
    fs::write(
        &style_template,
        "{\"schema\":\"hoi4skill.gui_style_template.v1\",\"style_tokens\":{\"fonts\":[\"hoi_18mbs\"],\"sprites\":[\"GFX_button_123x34\"],\"parent_window_tokens\":[\"top_bar\"]}}\n",
    )
    .unwrap();

    let err = cmd_apply_gui_intent(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--input".to_string(),
        input.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--style-template".to_string(),
        style_template.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    assert!(!target.join("common").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"style_source\": \"style_template_file\""));
    assert!(report.contains("missing_style_token_evidence:font"));
    assert!(report.contains("missing_style_token_evidence:button_sprite"));
    assert!(report.contains("missing_style_token_evidence:close_sprite"));
    assert!(report.contains("\"executed\": false"));
}

#[test]
fn apply_gui_intent_blocks_progressbar_without_style_evidence() {
    let root = unique_temp_dir("apply-gui-intent-unsupported-widget-type");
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
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: unsupported_widget_gui\nscripted_gui_id: unsupported_widget_gui_main\nwindow_name: unsupported_widget_gui_window\ntitle: 不支持控件界面\ndescription: progressbar 不能被按钮 writer 静默代写\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_unsupported_widget_gui\n  close_button: close_unsupported_widget_gui_click\nscripted_effects:\n  open_effect: open_unsupported_widget_gui\n  close_effect: close_unsupported_widget_gui\nwidgets:\n  - id: industrial_progress\n    type: progressbar\n    localisation: 工业进度\n    click_effect: refresh_unsupported_widget_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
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
        .join("unsupported_widget_gui_main.txt")
        .exists());
    assert!(!target
        .join("interface")
        .join("unsupported_widget_gui_window.gui")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("\"control_support_matrix\""));
    assert!(report.contains("\"intent_type\": \"progressbar\""));
    assert!(report.contains("\"requires_style_control_evidence\": true"));
    assert!(report.contains("missing_style_control_evidence:industrial_progress:progressbar"));
    assert!(report.contains("requires same-control parent-mod style evidence"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn apply_gui_intent_blocks_scripted_effect_id_that_looks_like_indexed_effect() {
    let root = unique_temp_dir("apply-gui-intent-effect-id-collision");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "add_political_power = {}\nset_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: bad_effect_name_gui\nscripted_gui_id: bad_effect_name_gui_main\nwindow_name: bad_effect_name_gui_window\ntitle: 坏效果名界面\ndescription: 不能把 vanilla effect 拼错后当 helper 名\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_bad_effect_name_gui\n  close_button: close_bad_effect_name_gui_click\nscripted_effects:\n  open_effect: open_bad_effect_name_gui\n  close_effect: close_bad_effect_name_gui\nwidgets:\n  - id: bad_effect_button\n    type: button\n    localisation: 刷新\n    click_effect: add_politicalpower\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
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
        .join("bad_effect_name_gui_main.txt")
        .exists());
    assert!(!target
        .join("common")
        .join("scripted_effects")
        .join("bad_effect_name_gui_main.txt")
        .exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains(
        "scripted_effect_id_collides_with_indexed_effect:widget.click_effect:bad_effect_button:add_politicalpower"
    ));
    assert!(report.contains("add_political_power"));
    assert!(report.contains("\"rollback\": null"));
    assert!(report.contains("\"executed\": false"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(!report.contains("candidate_unverified_not_written"));
}

#[test]
fn apply_gui_intent_final_check_accepts_clean_error_log_evidence() {
    let root = unique_temp_dir("apply-gui-intent-clean-error-log");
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
    fs::write(&error_log, "[23:00:00][game.cpp:1]: startup ok\n").unwrap();

    cmd_apply_gui_intent(&[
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
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let generated = target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt");
    assert!(generated.exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"error_log_ok\": true"));
    assert!(report.contains("error_log_report.json"));
}

#[test]
fn apply_gui_intent_writes_text_and_icon_widgets_with_strict_output_audit() {
    let root = unique_temp_dir("apply-gui-intent-text-icon-widgets");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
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
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: mixed_gui\nscripted_gui_id: mixed_gui_main\nwindow_name: mixed_gui_window\ntitle: 混合控件界面\ndescription: 文本和图标应由专用控件输出\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_mixed_gui\n  close_button: close_mixed_gui_click\nscripted_effects:\n  open_effect: open_mixed_gui\n  close_effect: close_mixed_gui\nwidgets:\n  - id: status_text\n    type: text\n    localisation: 当前状态稳定\n  - id: status_icon\n    type: icon\n    localisation: 状态图标\n    sprite: GFX_status_icon\n  - id: refresh_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_mixed_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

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
    let interface =
        read_utf8_lossy(&target.join("interface").join("mixed_gui_window.gui")).unwrap();
    let scripted_gui = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_guis")
            .join("mixed_gui_main.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"output_audit_ok\": true"));
    assert!(report.contains("\"final_code_safety_status\": \"written_after_final_check\""));
    assert!(report.contains("\"strict_code_index\": true"));
    assert!(interface.contains("instantTextBoxType"));
    assert!(interface.contains("name = \"status_text\""));
    assert!(interface.contains("iconType"));
    assert!(interface.contains("spriteType = \"GFX_status_icon\""));
    assert!(interface.contains("buttonType"));
    assert!(interface.contains("name = \"refresh_button\""));
    assert!(!scripted_gui.contains("status_text_click"));
    assert!(!scripted_gui.contains("status_icon_click"));
    assert!(scripted_gui.contains("refresh_button_click"));
}

#[test]
fn apply_gui_intent_require_ai_context_contract_blocks_direct_write() {
    let root = unique_temp_dir("apply-gui-intent-require-ai-context-blocks");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    write_gui_apply_test_game_root(&game_root);
    fs::create_dir_all(&target).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(&input, complete_standalone_gui_intent_text()).unwrap();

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
        "--require-ai-context-contract".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let generated = target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt");
    let generated_exists = generated.exists();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "apply-gui-intent did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"require_ai_context_contract\": true"));
    assert!(report.contains("\"ai_context_contract_report_available\": false"));
    assert!(report.contains("\"ai_context_contract_ready\": false"));
    assert!(report.contains("ai_context_contract_required_before_final_gui_write"));
    assert!(!generated_exists);
}

#[test]
fn apply_gui_intent_reports_ready_ai_context_and_user_text_source() {
    let root = unique_temp_dir("apply-gui-intent-context-text-ready");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let user_request = root.join("user_request.md");
    let ai_context = root.join("gui_ai_context_contract.json");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    write_gui_apply_test_game_root(&game_root);
    fs::create_dir_all(&target).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let intent_text = complete_standalone_gui_intent_text();
    fs::write(&input, intent_text).unwrap();
    fs::write(&user_request, complete_standalone_gui_intent_text()).unwrap();
    fs::write(&ai_context, valid_gui_ai_context_contract_text()).unwrap();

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
        "--require-ai-context-contract".to_string(),
        "--ai-context-contract".to_string(),
        ai_context.to_string_lossy().to_string(),
        "--require-user-text-source".to_string(),
        "--text-source".to_string(),
        user_request.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let generated = target
        .join("common")
        .join("scripted_guis")
        .join("test_gui_main.txt");
    let generated_exists = generated.exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(generated_exists);
    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"require_ai_context_contract\": true"));
    assert!(report.contains("\"ai_context_contract_report_available\": true"));
    assert!(report.contains("\"ai_context_contract_ready\": true"));
    assert!(report.contains("\"require_user_text_source\": true"));
    assert!(report.contains("\"user_text_source_explicit\": true"));
    assert!(report.contains("\"user_text_source_ready\": true"));
    assert!(report.contains("\"text_alignment_missing_count\": 0"));
    assert!(report.contains("\"text_alignment_ready\": true"));
}

#[test]
fn apply_gui_intent_preserves_dropdown_variant_widget_types() {
    let root = unique_temp_dir("apply-gui-intent-dropdown-variants");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("dropdown_variant_style.gui"),
        "guiTypes = { containerWindowType = { name = \"dropdown_variant_style_window\" dropdownType = { name = \"style_dropdown\" } comboBoxType = { name = \"style_combo\" } } }\n",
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
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: dropdown_variant_gui\nscripted_gui_id: dropdown_variant_gui_main\nwindow_name: dropdown_variant_gui_window\ntitle: 下拉变体界面\ndescription: 下拉控件变体必须原样输出\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_dropdown_variant_gui\n  close_button: close_dropdown_variant_gui_click\nscripted_effects:\n  open_effect: open_dropdown_variant_gui\n  close_effect: close_dropdown_variant_gui\nwidgets:\n  - id: filter_dropdown\n    type: dropdownType\n    localisation: 过滤器\n  - id: mode_combo\n    type: comboBoxType\n    localisation: 模式\n  - id: refresh_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_dropdown_variant_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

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
    let interface = read_utf8_lossy(
        &target
            .join("interface")
            .join("dropdown_variant_gui_window.gui"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"output_audit_ok\": true"));
    assert!(report.contains("control_type:dropdown:"));
    assert!(interface.contains("dropdownType"));
    assert!(interface.contains("comboBoxType"));
    assert!(interface.contains("name = \"filter_dropdown\""));
    assert!(interface.contains("name = \"mode_combo\""));
    assert!(!interface.contains("dropDownBoxType = {\n\t\t\tname = \"filter_dropdown\""));
    assert!(!interface.contains("dropDownBoxType = {\n\t\t\tname = \"mode_combo\""));
}

#[test]
fn apply_gui_intent_writes_structured_list_detail_pagination_layout() {
    let root = unique_temp_dir("apply-gui-intent-complex-layout");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let input = root.join("gui_intent.md");
    let output = root.join("apply_gui_intent.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style.join("interface").join("complex_controls.gui"),
        "guiTypes = { containerWindowType = { name = \"complex_style_window\" listboxType = { name = \"style_list\" } scrollbarType = { name = \"style_scroll\" } editBoxType = { name = \"style_edit\" } } }\n",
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
    fs::write(
        &input,
        "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: complex_gui\nscripted_gui_id: complex_gui_main\nwindow_name: complex_gui_window\ntitle: 工业列表界面\ndescription: 左侧列表右侧详情并带分页\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_complex_gui\n  close_button: close_complex_gui_click\nscripted_effects:\n  open_effect: open_complex_gui\n  close_effect: close_complex_gui\nwidgets:\n  - id: factory_list\n    type: listbox\n    localisation: 工厂列表\n    x: 40\n    y: 90\n    width: 260\n    height: 220\n    rows: 8\n  - id: factory_scroll\n    type: scrollbar\n    localisation: 工厂列表滚动\n    x: 310\n    y: 90\n    width: 18\n    height: 220\n  - id: factory_detail\n    type: text\n    localisation: 选择项目后显示详情\n    x: 350\n    y: 90\n    width: 180\n    height: 220\n  - id: search_box\n    type: editbox\n    localisation: 搜索\n    placeholder: 输入工厂名称\n    x: 40\n    y: 325\n    width: 220\n    height: 28\n  - id: prev_page_button\n    type: button\n    localisation: 上一页\n    click_effect: prev_complex_gui_page\n    x: 40\n    y: 365\n    width: 100\n    height: 34\n  - id: next_page_button\n    type: button\n    localisation: 下一页\n    click_effect: next_complex_gui_page\n    x: 155\n    y: 365\n    width: 100\n    height: 34\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n",
    )
    .unwrap();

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
    let interface =
        read_utf8_lossy(&target.join("interface").join("complex_gui_window.gui")).unwrap();
    let effects = read_utf8_lossy(
        &target
            .join("common")
            .join("scripted_effects")
            .join("complex_gui_main.txt"),
    )
    .unwrap();
    let loc = read_utf8_lossy(
        &target
            .join("localisation")
            .join("simp_chinese")
            .join("complex_gui_gui_l_simp_chinese.yml"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"output_audit_ok\": true"));
    assert!(report.contains("\"final_check_ok\": true"));
    assert!(report.contains("control_type:listbox:"));
    assert!(report.contains("control_type:scrollbar:"));
    assert!(interface.contains("listboxType"));
    assert!(interface.contains("name = \"factory_list\""));
    assert!(interface.contains("position = { x = 40 y = 90 }"));
    assert!(interface.contains("size = { width = 260 height = 220 }"));
    assert!(interface.contains("scrollbarType"));
    assert!(interface.contains("name = \"factory_scroll\""));
    assert!(interface.contains("instantTextBoxType"));
    assert!(interface.contains("name = \"factory_detail\""));
    assert!(interface.contains("editBoxType"));
    assert!(interface.contains("text = \"complex_gui_search_box_text_placeholder\""));
    assert!(interface.contains("name = \"prev_page_button\""));
    assert!(interface.contains("name = \"next_page_button\""));
    assert!(!interface.contains("\n\t\t\trows ="));
    assert!(effects.contains("prev_complex_gui_page = {"));
    assert!(effects.contains("next_complex_gui_page = {"));
    assert!(loc.contains("complex_gui_search_box_text_placeholder:0 \"输入工厂名称\""));
}
