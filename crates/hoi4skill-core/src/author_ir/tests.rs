use super::*;

const STRICT: ValidationOptions = ValidationOptions {
    strict_code_index: true,
};

fn fixture() -> (MemorySourceOverlay, IndexSnapshot, AuthoringIr) {
    let mut source = MemorySourceOverlay::new();
    for (path,text) in [
        ("documentation/effects_documentation.md","## set_variable\n## add_dynamic_modifier\n## add_opinion_modifier\n"),
        ("documentation/triggers_documentation.md","## always\n"),
        ("documentation/modifiers_documentation.md","## stability_factor\n"),
        ("events/base.txt","add_namespace = base\ncountry_event = { id = base.1 hidden = yes immediate = { country_event = { id = base.2 } } }"),
        ("common/opinion_modifiers/base.txt","opinion_modifiers = { common_good = { value = 15 } }"),
    ]{source.insert_text(SourceLayer::Game,path,text).unwrap();}
    let snapshot = IndexSnapshot::build(&source, GameIndexProfile::Full, &NeverCancel).unwrap();
    let ir=serde_json::from_str(r#"{
        "tag":"TST","prefix":"demo",
        "dynamic_modifiers":[{"id":"growth","name":"Growth","scripted_effect":"init_growth",
            "entries":[{"modifier":"stability_factor","variable":"growth_rate","initial":0.05}]}],
        "on_actions":[{"hook":"on_startup","event":"base.1"}],
        "scripted_localisation":[{"name":"GetHome","texts":[{"key":"home_name","text":"【我国】","trigger":[{"op":"assign","key":"always","value":true}]}]}],
        "opinion_modifiers":[{"id":"ties","name":"Ties","value":10,"months":12,"decay":1}],
        "scripted_effects":[{"id":"run_demo","body":[
            {"op":"assign","key":"init_growth","value":true},
            {"op":"block","key":"add_opinion_modifier","body":[
                {"op":"assign","key":"target","value":"FROM"},
                {"op":"assign","key":"modifier","value":"ties"}]},
            {"op":"assign","key":"add_opinion_modifier","value":{"target":"FROM","modifier":"common_good"}}
        ]}]
    }"#).unwrap();
    (source, snapshot, ir)
}

#[test]
fn common_systems_compile_validate_and_reapply() {
    let (source, snap, mut ir) = fixture();
    assert_eq!(
        snap.index().event_ids,
        BTreeSet::from(["base.1".to_string()])
    );
    let patch = plan_authoring_ir(
        &source,
        &ir,
        Some(&snap.index()),
        STRICT,
        true,
        &NeverCancel,
    )
    .unwrap();
    let diff = patch.unified_diff().unwrap();
    for expected in [
        "set_variable = { growth_rate = 0.05 }",
        "add_dynamic_modifier = { modifier = growth }",
        "stability_factor = growth_rate",
        "events = { base.1 }",
        "localization_key = home_name",
        "[ROOT.GetName]",
        "months = 12",
        "Ties",
    ] {
        assert!(diff.contains(expected), "{expected} absent from {diff}");
    }
    let preview = patch
        .preview(
            &source,
            &snap,
            STRICT,
            ValidationPurpose::ProjectCheck,
            &NeverCancel,
        )
        .unwrap();
    assert!(
        preview.report.errors.is_empty(),
        "{:?}",
        preview.report.errors
    );
    let index = preview.snapshot.index();
    assert!(
        index.opinion_modifiers.contains("ties")
            && index.dynamic_modifiers.contains("growth")
            && index.effects.contains("init_growth")
    );
    assert!(plan_authoring_ir(
        &preview.overlay,
        &ir,
        Some(&index),
        STRICT,
        true,
        &NeverCancel
    )
    .unwrap()
    .edits
    .is_empty());
    ir.on_actions.push(OnActionIr {
        hook: "on_daily".into(),
        event: "base.1".into(),
    });
    let next = plan_authoring_ir(
        &preview.overlay,
        &ir,
        Some(&index),
        STRICT,
        true,
        &NeverCancel,
    )
    .unwrap();
    assert_eq!(
        next.changed_paths().unwrap(),
        [PathBuf::from("common/on_actions/demo_on_daily_base.1.txt")]
    );
}

#[test]
fn modifier_definitions_compile_before_ideas_and_dynamic_entries() {
    let (mut source, _, mut ir) = fixture();
    assert!(ir.modifier_definitions.is_empty());
    source
        .insert_text(
            SourceLayer::Game,
            "interface/ideas.gfx",
            "spriteTypes = {\n spriteType = {\n name = \"GFX_idea_test\"\n }\n}",
        )
        .unwrap();
    let snap = IndexSnapshot::build(&source, GameIndexProfile::Full, &NeverCancel).unwrap();
    ir.modifier_definitions = serde_json::from_str(
        r#"[{
        "id":"coordination","name":"统筹度","color_type":"good","value_type":"percentage",
        "precision":1,"postfix":"none","categories":["country","army","country"]
    }]"#,
    )
    .unwrap();
    ir.ideas = serde_json::from_str(
        r#"[{
        "id":"demo_idea","name":"统筹","description":"工业统筹","picture":"test",
        "modifier":{"coordination":0.1}
    }]"#,
    )
    .unwrap();
    ir.dynamic_modifiers[0].entries[0].modifier = "coordination".into();
    let preflight =
        validate_authoring_ir_in_memory(&ir, &snap.index(), STRICT, true, &NeverCancel).unwrap();
    assert!(preflight.errors.is_empty(), "{:?}", preflight.errors);
    let patch = plan_authoring_ir(
        &source,
        &ir,
        Some(&snap.index()),
        STRICT,
        true,
        &NeverCancel,
    )
    .unwrap();
    let diff = patch.unified_diff().unwrap();
    assert!(diff.contains("common/modifier_definitions/demo_modifier_definitions.txt"));
    assert_eq!(diff.matches("category = country").count(), 1);
    assert!(diff.contains("coordination = 0.1") && diff.contains("coordination = growth_rate"));
    let preview = patch
        .preview(
            &source,
            &snap,
            STRICT,
            ValidationPurpose::ProjectCheck,
            &NeverCancel,
        )
        .unwrap();
    assert!(
        preview.report.errors.is_empty(),
        "{:?}",
        preview.report.errors
    );
    let index = preview.snapshot.index();
    let definition = &index.modifier_definitions["coordination"];
    assert_eq!(definition.categories, ["country", "army"]);
    assert_eq!(definition.precision, Some(1));
    assert_eq!(definition.color_type.as_deref(), Some("good"));
    assert_eq!(definition.value_type.as_deref(), Some("percentage"));
    assert_eq!(definition.postfix.as_deref(), Some("none"));
    assert_eq!(index.localisation_entries["coordination"], "统筹度");
    let loc = patch
        .changed_paths()
        .unwrap()
        .into_iter()
        .find(|p| p.extension().is_some_and(|e| e == "yml"))
        .unwrap();
    assert!(preview
        .overlay
        .read(&loc, &NeverCancel)
        .unwrap()
        .starts_with(b"\xef\xbb\xbf"));
    assert!(!snap.index().modifiers.contains("coordination"));
    assert!(plan_authoring_ir(
        &preview.overlay,
        &ir,
        Some(&index),
        STRICT,
        true,
        &NeverCancel
    )
    .unwrap()
    .edits
    .is_empty());

    ir.modifier_definitions[0].categories = vec!["state".into()];
    let invalid =
        validate_authoring_ir_in_memory(&ir, &snap.index(), STRICT, true, &NeverCancel).unwrap();
    assert!(invalid
        .errors
        .iter()
        .any(|e| e.contains("coordination") && e.contains("state")));
}

#[test]
fn invalid_modifier_definitions_cannot_reach_a_patch() {
    let (source, snap, mut ir) = fixture();
    ir.modifier_definitions = serde_json::from_str(
        r#"[
        {"id":"bad key","name":"无效"},
        {"id":"bad_meta","name":"名称","color_type":"typo","value_type":"unknown",
         "precision":-1,"postfix":"x }","categories":["country\nbad = yes"]},
        {"id":"bad_meta","name":"重复"},
        {"id":"blank","name":" "}
    ]"#,
    )
    .unwrap();
    let report =
        validate_authoring_ir_in_memory(&ir, &snap.index(), STRICT, true, &NeverCancel).unwrap();
    for reason in [
        "bad key",
        "color_type",
        "value_type",
        "precision",
        "postfix",
        "category",
        "duplicate",
        "blank",
    ] {
        assert!(
            report.errors.iter().any(|e| e.contains(reason)),
            "{reason}: {:?}",
            report.errors
        );
    }
    assert!(plan_authoring_ir(
        &source,
        &ir,
        Some(&snap.index()),
        STRICT,
        true,
        &NeverCancel
    )
    .is_err());
}

#[test]
fn strict_checks_reject_unknown_references_and_duplicate_bindings() {
    let (_, snap, mut ir) = fixture();
    ir.on_actions[0].event = "base.2".into();
    ir.opinion_modifiers.clear();
    ir.scripted_localisation[0].texts[0].text = "£not_indexed".into();
    let spec = &mut ir.dynamic_modifiers[0];
    spec.entries[0].modifier = "not_a_modifier".into();
    spec.entries.push(spec.entries[0].clone());
    let result =
        validate_authoring_ir_in_memory(&ir, &snap.index(), STRICT, true, &NeverCancel).unwrap();
    for symbol in [
        "base.2",
        "ties",
        "not_indexed",
        "not_a_modifier",
        "duplicate binding",
    ] {
        assert!(
            result.errors.iter().any(|e| e.contains(symbol)),
            "{symbol}: {:?}",
            result.errors
        );
    }
}

#[test]
fn refuses_to_replace_inherited_or_hand_edited_files() {
    let (mut source, snap, ir) = fixture();
    for layer in [SourceLayer::ParentMod, SourceLayer::ProjectMod] {
        source
            .insert_text(
                layer,
                "common/on_actions/demo_on_startup_base.1.txt",
                "# owned elsewhere",
            )
            .unwrap();
        let err = plan_authoring_ir(
            &source,
            &ir,
            Some(&snap.index()),
            STRICT,
            true,
            &NeverCancel,
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("demo_on_startup_base.1.txt"),
            "{err}"
        );
    }
}

#[test]
fn new_event_can_be_hooked_once_and_an_offline_opinion_must_resolve() {
    let source = MemorySourceOverlay::new();
    let mut ir:AuthoringIr=serde_json::from_str(r#"{
        "tag":"TST","prefix":"demo",
        "events":[{"id":"own.1","namespace":"own","title":"Title","description":"Text","options":[{"name":"Ok"}]}],
        "on_actions":[{"hook":"on_daily","event":"own.1"}],
        "scripted_effects":[{"id":"sample","body":[{"op":"assign","key":"add_opinion_modifier","value":{"target":"ROOT","modifier":"missing"}}]}]
    }"#).unwrap();
    let plan = |ir: &AuthoringIr| {
        plan_authoring_ir(
            &source,
            ir,
            None,
            ValidationOptions::default(),
            true,
            &NeverCancel,
        )
    };
    assert!(plan(&ir).unwrap_err().to_string().contains("missing"));
    ir.scripted_effects.clear();
    let patch = plan(&ir).unwrap();
    assert!(patch.unified_diff().unwrap().contains("events = { own.1 }"));
    ir.on_actions.push(ir.on_actions[0].clone());
    assert!(plan(&ir).unwrap_err().to_string().contains("duplicate"));
}
