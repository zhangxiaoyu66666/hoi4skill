use crate::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use SourceLayer::*;

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap()
}

fn metadata() -> ModRootResolution {
    ModRootResolution {
        input: ".".into(),
        root: ".".into(),
        input_kind: "overlay".into(),
    }
}

const FOCUS: &str = "common/national_focus/test.txt";
const LOC: &str = "localisation/simp_chinese/test_l_simp_chinese.yml";
const EVENTS: &str = "events/chain.txt";

fn project() -> MemorySourceOverlay {
    let mut source = MemorySourceOverlay::new();
    source
        .insert_text(ParentMod, LOC, "l_simp_chinese:\n TST_a:0 \"继承\"")
        .unwrap();
    source.insert_text(ProjectMod, LOC, "\u{feff}l_simp_chinese:\n TST_a:0 \"草稿\"\n unused:0 \"§Y错误\"\n unused:0 \"重复\"\n").unwrap();
    source
        .insert_text(
            ProjectMod,
            FOCUS,
            "focus_tree = { id = test_tree\n focus = { id = TST_a }\n}",
        )
        .unwrap();
    source.insert_text(ProjectMod, EVENTS, "add_namespace = draft\ncountry_event = { id = draft.2 }\ncountry_event = { id = draft.1\n immediate = { country_event = { id = draft.2 } }\n}").unwrap();
    source
}

#[test]
fn loc_audit_overlay_resolves_drafts_and_filters_findings_not_totals() {
    let source = project();
    let report = loc_audit_overlay(&source, false, &[], &NeverCancel).unwrap();
    assert_eq!(report.files_total, 1);
    assert_eq!(
        report.duplicate[0].files,
        [format!("{LOC}:3"), format!("{LOC}:4")]
    );
    assert_eq!(report.token_issues[0].line, 3);
    assert_eq!(report.orphan[0].key, "unused");
    let selected =
        loc_audit_overlay(&source, true, &[FOCUS.replace('/', "\\")], &NeverCancel).unwrap();
    assert_eq!(selected.refs_total, report.refs_total);
    assert_eq!(selected.keys_total, 2);
    assert_eq!(selected.missing.len(), 1);
    assert_eq!(selected.missing[0].key, "TST_a_desc");
    assert!(
        selected.orphan.is_empty()
            && selected.duplicate.is_empty()
            && selected.token_issues.is_empty()
    );
    assert!(loc_audit_overlay(&source, true, &[], &NeverCancel).is_err());
}

#[test]
fn gfx_audit_overlay_reads_virtual_headers_and_tracks_changed_or_deleted_images() {
    let mut source = MemorySourceOverlay::new();
    let gfx = "interface/test.gfx";
    source
        .insert_text(
            ParentMod,
            gfx,
            r#"
spriteTypes = {
    spriteType = { name = "GFX_visible" texturefile = "gfx/visible.dds" }
    spriteType = { name = "GFX_gone" texturefile = "gfx/gone.dds" }
}"#,
        )
        .unwrap();
    source
        .insert_text(
            ProjectMod,
            FOCUS,
            "icon = GFX_visible\nicon = GFX_unresolved\n",
        )
        .unwrap();
    let mut header = vec![0u8; 128];
    header[..4].copy_from_slice(b"DDS ");
    header[4] = 124;
    header[12] = 64;
    header[16] = 64;
    source.insert_bytes(Dlc, "gfx/Visible.dds", header).unwrap();
    let report = gfx_audit_overlay(&source, false, &[], &NeverCancel).unwrap();
    assert_eq!(report.sprites_total, 2);
    assert!(report.invalid_textures.is_empty() && report.unregistered_images.is_empty());
    assert_eq!(report.missing_textures.len(), 1);
    assert_eq!(report.missing_textures[0].id, "GFX_gone");
    assert_eq!(report.missing_sprites[0].id, "GFX_unresolved");
    source
        .insert_bytes(ProjectMod, "gfx/visible.dds", b"DDS ".as_slice())
        .unwrap();
    let changed = vec!["gfx\\VISIBLE.dds".into()];
    let report = gfx_audit_overlay(&source, true, &changed, &NeverCancel).unwrap();
    assert!(report.missing_textures.is_empty() && report.missing_sprites.is_empty());
    assert_eq!(report.invalid_textures.len(), 1);
    assert_eq!(report.invalid_textures[0].id, "gfx/visible.dds");
    assert_eq!(
        json(&gfx_audit_json(&metadata(), &report, &changed, 10))["invalid_textures_count"],
        1
    );
    source.remove("gfx/visible.dds").unwrap();
    let deleted = gfx_audit_overlay(&source, true, &changed, &NeverCancel).unwrap();
    assert_eq!(deleted.missing_textures.len(), 1);
    assert_eq!(deleted.missing_textures[0].id, "GFX_visible");
    assert!(gfx_audit_overlay(&source, true, &[], &NeverCancel).is_err());
}

#[test]
fn parse_feature_cards_overlay_matches_cli_safety_and_fields() {
    let input = Path::new("draft/cards.md");
    let mut source = MemorySourceOverlay::new();
    let text = "决议：神秘工业动员\n目标：KOR\n效果：外星工厂+5";
    source
        .insert_text(ProjectMod, input, format!("\u{feff}{text}"))
        .unwrap();
    let report =
        parse_feature_cards_overlay(&source, input, "KOR", "kor_ai", &NeverCancel).unwrap();
    assert_eq!(report.features.len(), 1);
    assert_eq!(report.features[0].card.title, "神秘工业动员");
    assert_eq!(report.features[0].kind, "decision");
    assert_eq!(
        report.to_json(),
        parse_decision_idea_cards_json(text, "KOR", "kor_ai")
    );
    let rendered = json(&report.to_json());
    assert_eq!(rendered["feature_blocking_safety_count"], 2);
    assert_eq!(rendered["features"][0]["id"], report.features[0].id);
    assert!(matches!(
        parse_feature_cards_overlay(
            &source,
            Path::new("../cards.md"),
            "KOR",
            "kor_ai",
            &NeverCancel
        ),
        Err(EngineError::InvalidPath(_))
    ));
}

#[test]
fn import_mod_ir_overlay_caps_sections_and_can_skip_localisation() {
    let mut source = project();
    source
        .insert_text(
            ProjectMod,
            "common/ideas/test.txt",
            "ideas = { country = { TST_idea = { } } }",
        )
        .unwrap();
    source
        .insert_text(
            ProjectMod,
            "common/decisions/categories/a.txt",
            "TST_category = { }",
        )
        .unwrap();
    source
        .insert_text(
            ProjectMod,
            "common/decisions/a.txt",
            "TST_category = { TST_choice = { cost = 10 } }",
        )
        .unwrap();
    let ir = import_mod_ir_overlay(&source, 1, true, &NeverCancel).unwrap();
    assert_eq!(ir.focuses[0].title.as_deref(), Some("草稿"));
    assert_eq!(ir.focuses[0].file, FOCUS);
    assert_eq!(ir.ideas[0].id, "TST_idea");
    assert_eq!(ir.decision_categories[0].id, "TST_category");
    assert_eq!(ir.decisions[0].id, "TST_choice");
    assert_eq!((ir.events_total, ir.events.len()), (2, 1));
    let rendered = json(&ir.to_json(&metadata()));
    assert_eq!(rendered["counts"]["events_total"], 2);
    assert_eq!(rendered["localisation"]["keys_total"], 2);
    let skipped = import_mod_ir_overlay(&source, 10, false, &NeverCancel).unwrap();
    assert_eq!(skipped.focuses[0].title, None);
    assert_eq!(skipped.localisation_total, 0);
}

#[test]
fn event_chain_graph_overlay_preserves_edges_beyond_limit() {
    let source = project();
    let graph = event_chain_graph_overlay(&source, 1, &NeverCancel).unwrap();
    assert_eq!(
        (graph.node_count, graph.edge_count, graph.nodes.len()),
        (2, 1, 1)
    );
    assert_eq!(graph.nodes[0].file, EVENTS);
    assert_eq!(graph.nodes[0].id, "draft.1");
    assert_eq!(graph.nodes[0].outgoing, ["draft.2"]);
    let rendered = json(&graph.to_json(Path::new(".")));
    assert_eq!(rendered["nodes"][0]["outgoing"][0], "draft.2");
    assert_eq!(rendered["node_count"], 2);
    assert!(event_chain_graph_overlay(&source, 0, &NeverCancel)
        .unwrap()
        .nodes
        .is_empty());
}

#[test]
fn knowledge_base_refresh_overlay_reuses_previous_hashes_and_honours_limit() {
    let mut source = project();
    source
        .insert_text(Game, "events/other.txt", "game")
        .unwrap();
    source.insert_text(Dlc, "dlc/text.yml", "dlc").unwrap();
    source
        .insert_text(ParentMod, "common/ideas/sample.txt", "parent")
        .unwrap();
    source
        .insert_bytes(ProjectMod, "gfx/ignored.dds", vec![0u8; 4])
        .unwrap();
    let files =
        knowledge_base_refresh_overlay(&source, &BTreeMap::new(), 10, &NeverCancel).unwrap();
    assert_eq!(files.len(), 6);
    let report = render_knowledge_base_refresh_json(&[], &files, None, false, 10);
    let previous = parse_previous_knowledge_signatures(&report);
    assert!(previous.contains_key("dependency_mod:common/ideas/sample.txt"));
    assert!(previous.contains_key("dlc:dlc/text.yml"));
    source.insert_text(ProjectMod, EVENTS, "# changed").unwrap();
    let next = knowledge_base_refresh_overlay(&source, &previous, 3, &NeverCancel).unwrap();
    assert_eq!(next.len(), 3);
    assert!(next.iter().all(|f| f.root_kind == "target_mod"));
    assert_eq!(next.iter().filter(|f| f.change == "unchanged").count(), 2);
    assert_eq!(
        next.iter().find(|f| f.change == "changed").unwrap().path,
        EVENTS
    );
}

#[test]
fn focus_layout_text_and_runtime_reports_are_in_memory() {
    let text = "整训舰队\n# completion_reward: 获得民族精神 舰队整训\n";
    let layout = parse_focus_layout_with_rewards(text, "TST", "demo");
    let report = json(&parse_focus_layout_json(text, "TST", "demo"));
    assert_eq!(report["focuses"][0]["id"], layout.focuses[0].id);
    assert_eq!(report["focuses"][0]["title"], "整训舰队");
    assert_eq!(report["safety"]["status"], "blocked");
    let before =
        "[00:00:01][effect.cpp:1]: Error: unknown effect in file: \"events/OLD.txt\" line: 1";
    let after = format!(
        "{before}\n{}\n{}",
        before.replace("OLD", "NEW"),
        before.replace("OLD", "ALT")
    );
    let baseline = runtime_error_baseline(before);
    assert_eq!(baseline, [before]);
    let regressions = runtime_error_regression(&after, &baseline, None, &["events/NEW.txt".into()]);
    assert_eq!(regressions.len(), 1);
    assert!(regressions[0].raw.contains("NEW"));
}

struct CancelOnRead {
    source: MemorySourceOverlay,
    cancelled: AtomicBool,
}

impl SourceOverlay for CancelOnRead {
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        self.source.files(cancel)
    }
    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        let bytes = self.source.read(path, cancel)?;
        self.cancelled.store(true, Ordering::Relaxed);
        Ok(bytes)
    }
}

#[test]
fn overlay_calls_return_typed_cancellation_during_reads() {
    let source = CancelOnRead {
        source: project(),
        cancelled: AtomicBool::new(false),
    };
    let cancel = &source.cancelled;
    macro_rules! cancelled {
        ($call:expr) => {{
            cancel.store(false, Ordering::Relaxed);
            assert!(matches!($call, Err(EngineError::Cancelled)));
            assert!(cancel.load(Ordering::Relaxed));
        }};
    }
    cancelled!(loc_audit_overlay(&source, false, &[], cancel));
    cancelled!(gfx_audit_overlay(&source, false, &[], cancel));
    cancelled!(parse_feature_cards_overlay(
        &source,
        Path::new(FOCUS),
        "TST",
        "demo",
        cancel
    ));
    cancelled!(import_mod_ir_overlay(&source, 10, true, cancel));
    cancelled!(event_chain_graph_overlay(&source, 10, cancel));
    cancelled!(knowledge_base_refresh_overlay(
        &source,
        &BTreeMap::new(),
        10,
        cancel
    ));
}

#[cfg(feature = "excel")]
#[test]
fn excel_feature_parses_a_workbook_from_memory_with_cli_focuses() {
    use std::io::{Cursor, Write};
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, xml) in [
        (
            "xl/workbook.xml",
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Draft" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
        (
            "xl/worksheets/sheet1.xml",
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
          <row r="1"><c r="A1" t="inlineStr"><is><t>工业复兴|industrial_revival</t></is></c></row>
          <row r="2"><c r="A2" t="inlineStr"><is><t>整顿军队</t></is></c></row>
        </sheetData></worksheet>"#,
        ),
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(xml.as_bytes()).unwrap();
    }
    let workbook = zip.finish().unwrap().into_inner();
    let layout = parse_focus_excel(&workbook, Some("Draft"), "TST", "demo").unwrap();
    assert_eq!(layout.focuses.len(), 2);
    let report = json(&focus_excel_layout_json(
        &layout,
        Path::new("memory.xlsx"),
        Some("Draft"),
        "TST",
        "demo",
    ));
    assert_eq!(report["schema"], "hoi4skill.focus_excel.v1");
    assert_eq!(report["sheet"], "Draft");
    assert_eq!(report["focuses"][0]["title"], "工业复兴");
    assert_eq!(report["focuses"][0]["id"], layout.focuses[0].id);
    assert_eq!(
        report["focuses"][1]["prerequisite"][0],
        layout.focuses[0].id
    );
    assert!(parse_focus_excel(&workbook, Some("Unknown"), "TST", "demo").is_err());
    assert!(parse_focus_excel(b"invalid", None, "TST", "demo").is_err());
}
