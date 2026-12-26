//! v1 samples captured from the pre-migration report renderers.
use hoi4skill_core::{
    game_index::{
        check_code_symbol_json, code_catalog_json, game_index_json, mod_dependency_report_json,
        LauncherDependencyCandidate, ModDependencyReport, ResolvedModDependency,
    },
    mod_scan::{CharacterStyle, EventNamespaceStats, HistoryStateStyle},
    scan::{character_styles_json, event_namespace_stats_json, history_states_json},
    GameIndex,
};
use serde_json::{json, Value};

fn decode(text: String) -> Value {
    serde_json::from_str(&text).expect("well-formed v1 report")
}

fn reports() -> Value {
    let mut index = GameIndex {
        game_root: "游戏".into(),
        indexed_roots: vec!["游戏".into(), "子模块".into()],
        country_tags: ["AAA".into(), "BBB".into()].into(),
        effects: ["add_example".into(), "add_other".into()].into(),
        state_ids: [2, 10, 100].into(),
        province_ids: [7].into(),
        ..GameIndex::default()
    };
    index
        .country_name_tags
        .insert("混合\"名称".into(), index.country_tags.clone());
    let dep = ModDependencyReport {
        mod_root: "root".into(),
        descriptor: "test.mod".into(),
        dependency_names: vec!["名称".into()],
        searched_dirs: vec![],
        recommended_roots: vec![],
        dependencies: vec![ResolvedModDependency {
            name: "名称".into(),
            status: "missing".into(),
            candidates: vec![LauncherDependencyCandidate {
                launcher_file: "a.mod".into(),
                root: None,
                exists: false,
                match_kind: "name".into(),
                metadata: Default::default(),
            }],
        }],
    };
    let character = CharacterStyle {
        file: "a.txt".into(),
        id: "x".into(),
        roles: vec!["country_leader".into()],
        traits: vec!["a".into(), "a".into()],
    };
    let namespace = EventNamespaceStats {
        country_events: 2,
        ..EventNamespaceStats::default()
    };
    let state = HistoryStateStyle {
        file: "state.txt".into(),
        id: Some(7),
        name: None,
        manpower: Some(-1),
        state_category: None,
        owner: Some("AAA".into()),
        controller: None,
        cores: vec![],
        province_count: 2,
        province_sample: vec![2, 7],
        victory_point_provinces: vec![],
        buildings: vec![],
        resources: vec![],
    };
    json!({
        "index": decode(game_index_json(&index)),
        "catalog": decode(code_catalog_json(&index, 1)),
        "symbol": decode(check_code_symbol_json(&index, "add_example", None).0),
        "dependencies": decode(mod_dependency_report_json(&dep)),
        "characters": decode(character_styles_json(&[character])),
        "namespaces": decode(event_namespace_stats_json(&[("ns".into(),namespace)].into())),
        "states": decode(history_states_json(&[state])),
    })
}

#[test]
fn index_and_scan_reports_match_v1() {
    let expected: Value = serde_json::from_str(include_str!("golden/index.v1.json")).unwrap();
    assert_eq!(reports(), expected);
}

#[test]
fn v1_cycles_are_text_but_layers_are_nested_arrays() {
    use hoi4skill_core::event_cards::{event_chain_cycles_json, event_chain_layers_json};
    let rows = vec![vec![
        "a.1".to_string(),
        "b.1".to_string(),
        "a.1".to_string(),
    ]];
    assert_eq!(
        decode(event_chain_cycles_json(&rows)),
        json!(["a.1 -> b.1 -> a.1"])
    );
    assert_eq!(
        decode(event_chain_layers_json(&rows)),
        json!([["a.1", "b.1", "a.1"]])
    );
}

#[test]
fn nested_report_rows_keep_declaration_order() {
    let rows = [(
        "ns".to_string(),
        EventNamespaceStats {
            max_id: Some(17),
            ..Default::default()
        },
    )]
    .into();
    assert!(event_namespace_stats_json(&rows).starts_with(r#"[{"namespace": "ns", "max_id": 17,"#));
}
