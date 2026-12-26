//! Desktop v1 data captured before the Serde migration (9aed03a8).
use hoi4skill_core::*;
use serde_json::{json, Value};
use std::path::Path;

fn decode(text: String) -> Value {
    serde_json::from_str(&text).expect("well-formed v1 report")
}

fn reports() -> Value {
    let mut source = MemorySourceOverlay::new();
    for (path, text) in [
        ("events/a.txt", "add_namespace = example\ncountry_event = { id = example.1 option = { name = hello country_event = { id = example.2 } } }\ncountry_event = { id = example.2 }"),
        ("common/national_focus/a.txt", "focus_tree = { id = demo focus = { id = TST_test x = -1 y = 2 } }"),
        ("common/ideas/a.txt", "ideas = { country = { TST_idea = { } } }"),
        ("draft/cards.md", "决议：工业动员\n目标：TST\n效果：外星工厂+5"),
        ("localisation/simp_chinese/a_l_simp_chinese.yml", "\u{feff}l_simp_chinese:\n TST_test:0 \"测试\"\n"),
    ] {
        source.insert_text(SourceLayer::ProjectMod, path, text).unwrap();
    }
    let resolved = ModRootResolution {
        root: "mod".into(),
        input: "input".into(),
        input_kind: "folder".into(),
    };
    let layout = parse_focus_layout_with_rewards(
        "整训舰队\n# completion_reward: 获得民族精神 舰队整训\n工业   互斥   农业",
        "TST",
        "demo",
    );
    let text = "决议：复兴\n效果：政治点数+25\n事件：工业\n";
    let input = AuthorCompilerInput {
        source_kind: "markdown".into(),
        source_ref: "input.md".into(),
        text: text.into(),
        source_items: vec![AuthorCompilerSourceItem {
            kind: "markdown".into(),
            locator: "1".into(),
            lane_hint: "focus".into(),
            reference: "来源\n\"abc\"".into(),
        }],
    };
    let plan = plan_author_input(&input);
    let files =
        knowledge_base_refresh_overlay(&source, &Default::default(), 4, &NeverCancel).unwrap();
    let cards = parse_feature_cards_overlay(
        &source,
        Path::new("draft/cards.md"),
        "TST",
        "demo",
        &NeverCancel,
    )
    .unwrap();
    let ir = import_mod_ir_overlay(&source, 1, true, &NeverCancel).unwrap();
    let graph = event_chain_graph_overlay(&source, 1, &NeverCancel).unwrap();
    let diagnostic = runtime_error_regression(
        "[00:00:01][effect.cpp:1]: Error: unknown effect in file: \"events/NEW.txt\" line: 1",
        &[],
        None,
        &[],
    )
    .remove(0);
    let index = build_mod_index_overlay(&source, &NeverCancel).unwrap();
    let impact =
        impact_overlay(&source, &index, Some("example.1"), None, 2, 3, &NeverCancel).unwrap();
    json!({
        "author": decode(author_compiler_json(false, Path::new("mod"), Path::new("game"), &["parent".into()], &input, &plan.lanes, &plan.changed_files, &plan.questions, &["blocked".into()])),
        "focus": decode(focus_layout_json(&layout, "TST", "demo")),
        "diagnostic": decode(error_log_diagnostic_json(&diagnostic)),
        "knowledge": decode(render_knowledge_base_refresh_json(&[KnowledgeRoot { kind: "game".into(), root: "game".into() }], &files, Some(Path::new("previous.json")), true, 4)),
        "cards": decode(cards.to_json()),
        "ir": decode(ir.to_json(&resolved)),
        "graph": decode(graph.to_json(&resolved.root)),
        "impact": decode(impact_report_json(&resolved, &impact)),
    })
}

#[cfg(feature = "excel")]
fn excel() -> Value {
    let mut layout = parse_focus_layout_with_rewards("示例", "TST", "demo");
    layout.focuses[0].x = 9;
    layout.focuses[0].relative_x = Some(-2);
    decode(focus_excel_layout_json(
        &layout,
        Path::new("示例.xlsx"),
        None,
        "TST",
        "demo",
    ))
}

#[test]
fn desktop_reports_keep_v1_payloads() {
    let mut expected: Value = serde_json::from_str(include_str!("golden/desktop.v1.json")).unwrap();
    let spreadsheet = expected.as_object_mut().unwrap().remove("excel").unwrap();
    #[cfg(feature = "excel")]
    assert_eq!(excel(), spreadsheet);
    #[cfg(not(feature = "excel"))]
    assert_eq!(spreadsheet["schema"], "hoi4skill.focus_excel.v1");
    let actual = reports();
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&actual[key], value, "desktop report {key}");
    }
    assert_eq!(actual, expected);
}

#[test]
fn hashes_belong_to_the_same_record_even_with_reordered_or_missing_fields() {
    let previous = r#"{
        "files": [
            {"cache_key":"missing"},
            {"hash":"abc","cache_key":"mod:\u4e2d\".txt"},
            {"cache_key":"next","change":"unchanged","hash":"xyz"}
        ]
    }"#;
    assert_eq!(
        parse_previous_knowledge_signatures(previous),
        [
            ("mod:中\".txt".into(), "abc".into()),
            ("next".into(), "xyz".into()),
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn io_errors_keep_the_path_until_the_host_boundary() {
    let _legacy: fn(&Path) -> Result<String, String> = read_utf8_lossy;
    let missing = Path::new("no-such-desktop-contract-fixture/absent.txt");
    let error = try_read_utf8_lossy(missing).unwrap_err();
    assert!(matches!(&error, EngineError::Read{path,..} if path == missing));
    assert_eq!(read_utf8_lossy(missing).unwrap_err(), error.to_string());
    #[cfg(feature = "excel")]
    {
        let _workbook: fn(&Path) -> Result<String, String> = read_spreadsheet_text;
        let missing = missing.with_extension("xlsx");
        let typed = try_read_spreadsheet_text(&missing).unwrap_err();
        assert!(typed.to_string().contains(&missing.display().to_string()));
        assert_eq!(
            read_spreadsheet_text(&missing).unwrap_err(),
            typed.to_string()
        );
        let result = try_parse_focus_excel(b"bad", None, "TST", "demo");
        assert!(matches!(result, Err(EngineError::Analysis(_))));
        let legacy: Result<_, String> = parse_focus_excel(b"bad", None, "TST", "demo");
        assert_eq!(legacy.err(), result.err().map(String::from));
    }
}
