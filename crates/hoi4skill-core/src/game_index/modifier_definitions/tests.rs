use super::*;

const STRICT: ValidationOptions = ValidationOptions {
    strict_code_index: true,
};
const PURPOSE: ValidationPurpose = ValidationPurpose::ProjectCheck;

#[test]
fn metadata_and_static_keys_are_distinct_and_queryable() {
    let mut source = MemorySourceOverlay::new();
    source
        .insert_text(
            SourceLayer::Game,
            "common/modifier_definitions/values.txt",
            r#"
        coordination = {
            color_type = good value_type = percentage_in_hundred precision = 2 postfix = days
            category_type = country categories = { "army" air country } category = navy
            category = ARMY # repeats must not change the original order
            nested = { category = state }
        }
        untyped = { precision = invalid }
    "#,
        )
        .unwrap();
    source
        .insert_text(
            SourceLayer::ParentMod,
            "common/modifiers/static.txt",
            r#"
        direct = { stability_factor = 0.05 }
        modifiers = { wrapped = {} }
        static_modifiers = { old_format = {} }
        dynamic_modifiers = { legacy = {} }
        icon = {} cost = {} "bad key" = {} scalar = 42
    "#,
        )
        .unwrap();
    source
        .insert_text(
            SourceLayer::ParentMod,
            "localisation/simp_chinese/values_l_simp_chinese.yml",
            "\u{feff}l_simp_chinese:\n coordination:0 \"统筹度\"\n",
        )
        .unwrap();
    let snap = IndexSnapshot::build(&source, GameIndexProfile::Full, &NeverCancel).unwrap();
    let index = snap.index();
    let d = &index.modifier_definitions["coordination"];
    assert_eq!(d.color_type.as_deref(), Some("good"));
    assert_eq!(d.value_type.as_deref(), Some("percentage_in_hundred"));
    assert_eq!(d.precision, Some(2));
    assert_eq!(d.postfix.as_deref(), Some("days"));
    assert_eq!(d.categories, ["country", "army", "air", "navy"]);
    assert_eq!(
        index.modifier_definitions["untyped"],
        ModifierDefinition::default()
    );
    assert_eq!(
        index
            .modifiers
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        [
            "coordination",
            "direct",
            "legacy",
            "old_format",
            "untyped",
            "wrapped"
        ]
    );
    assert!(index.dynamic_modifiers.is_empty());

    let (json, ok) = check_code_symbol_json(&index, "coordination", Some("modifier"));
    assert!(ok);
    let query: serde_json::Value = serde_json::from_str(&json).unwrap();
    let mut expected = serde_json::to_value(d).unwrap();
    expected["display_name"] = "统筹度".into();
    assert_eq!(query["modifier_definition"], expected);
    for (id, kind) in [("direct", "modifier"), ("coordination", "trigger")] {
        let (json, _) = check_code_symbol_json(&index, id, Some(kind));
        assert!(serde_json::from_str::<serde_json::Value>(&json)
            .unwrap()
            .get("modifier_definition")
            .is_none());
    }
    let catalog: serde_json::Value = serde_json::from_str(&code_catalog_json(&index, 1)).unwrap();
    let category = catalog["categories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == "modifier_definitions")
        .unwrap();
    assert_eq!(category["count"], 2);
    assert_eq!(category["truncated"], true);
    assert_eq!(category["items"], serde_json::json!(["coordination"]));

    let mut old = serde_json::to_value(index.as_ref()).unwrap();
    old.as_object_mut().unwrap().remove("modifier_definitions");
    let legacy: GameIndex = serde_json::from_value(old).unwrap();
    assert!(legacy.modifier_definitions.is_empty());
    assert!(index.estimated_heap_bytes() > legacy.estimated_heap_bytes());
}

#[test]
fn incremental_definitions_follow_layer_priority_and_restore_lower_metadata() {
    let mut source = MemorySourceOverlay::new();
    source
        .insert_text(
            SourceLayer::Game,
            "common/modifier_definitions/z.txt",
            "custom = { color_type = bad category = state }",
        )
        .unwrap();
    source
        .insert_text(
            SourceLayer::ParentMod,
            "common/modifier_definitions/b.txt",
            "custom = { precision = 2 }",
        )
        .unwrap();
    let parent = IndexSnapshot::build(&source, GameIndexProfile::Validation, &NeverCancel).unwrap();
    assert_eq!(
        parent.index().modifier_definitions["custom"],
        ModifierDefinition {
            precision: Some(2),
            ..Default::default()
        }
    );
    let path = "common/modifier_definitions/a.txt";
    source
        .insert_text(
            SourceLayer::ProjectMod,
            path,
            "custom = { category = state }",
        )
        .unwrap();
    let project = parent.updated(&source, &[], &NeverCancel).unwrap();
    assert!(project.index().modifier_definitions["custom"].state_only());
    source
        .insert_text(
            SourceLayer::ProjectMod,
            path,
            "custom = { category = naval }",
        )
        .unwrap();
    let edited = project.updated(&source, &[], &NeverCancel).unwrap();
    assert_eq!(
        edited.index().modifier_definitions["custom"].categories,
        ["naval"]
    );
    assert!(project.index().modifier_definitions["custom"].state_only());
    source.remove(path).unwrap();
    let restored = edited.updated(&source, &[], &NeverCancel).unwrap();
    assert_eq!(
        restored.index().modifier_definitions,
        parent.index().modifier_definitions
    );
}

#[test]
fn only_direct_state_only_keys_in_country_ideas_report_a_precise_span() {
    let mut source = MemorySourceOverlay::new();
    for (layer, path, text) in [
        (SourceLayer::Game, "documentation/modifiers_documentation.md", "## stability_factor\n"),
        (SourceLayer::ParentMod, "common/modifier_definitions/base.txt",
            "regional = { category_type = state categories = { states } } inherited = { category = country }"),
        (SourceLayer::ProjectMod, "common/modifier_definitions/local.txt",
            "open_key = {} local_key = { categories = { state all } } mixed = { category = state category = army }"),
        (SourceLayer::ProjectMod, "common/dynamic_modifiers/local.txt",
            "dynamic = { regional = 0.5 inherited = 0.5 local_key = 0.5 }"),
    ] {
        source.insert_text(layer, path, text).unwrap();
    }
    let path = "common/ideas/one.txt";
    let clean = "\u{feff}ideas = { country = { sample = { modifier = {\r\n\
        inherited = 1 open_key = 2 local_key = 3 mixed = 4 stability_factor = 0.1\r\n";
    let end = "} } } }";
    source
        .insert_text(SourceLayer::ProjectMod, path, format!("{clean}{end}"))
        .unwrap();
    let snap = IndexSnapshot::build(&source, GameIndexProfile::Full, &NeverCancel).unwrap();
    let report = validate_snapshot(&source, &snap, STRICT, PURPOSE, &NeverCancel).unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    let text = format!("{clean}# 地区修正\r\n    regional = 5\r\n{end}");
    source
        .insert_text(SourceLayer::ProjectMod, path, &text)
        .unwrap();
    let snap = snap.updated(&source, &[], &NeverCancel).unwrap();
    for report in [
        validate_snapshot(&source, &snap, STRICT, PURPOSE, &NeverCancel).unwrap(),
        validate_overlay_targets(
            &source,
            &snap,
            &[path.into()],
            STRICT,
            PURPOSE,
            &NeverCancel,
        )
        .unwrap(),
        validate_overlay(&source, &snap.index(), STRICT, PURPOSE, &NeverCancel).unwrap(),
    ] {
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        let diag = report
            .effective_diagnostics()
            .into_iter()
            .find(|d| d.code == "modifier_scope_mismatch")
            .unwrap();
        assert_eq!(diag.symbol.as_deref(), Some("regional"));
        assert_eq!(diag.severity, "error");
        assert!(diag.message_zh.contains("state, states"));
        let span = diag.span.unwrap();
        assert_eq!((span.line, span.column), (4, 5));
        assert_eq!(&text[span.byte_start..span.byte_end], "regional");
    }
}
