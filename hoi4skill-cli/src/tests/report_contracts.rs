use super::*;
use hoi4skill_core::large_mod::{
    author_work_packages_collect_source_dir, classify_work_package_source,
    collect_large_mod_reports, gui_runtime_session_plan_ready, LargeModReportScope,
};
use serde_json::Value;

#[test]
fn cli_reports_preserve_order_escapes_and_nested_types() {
    let root = unique_temp_dir("cli-report-contracts");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("out.json");
    let output = path.display().to_string();
    let request = "甲 \"乙\"\nC:\\工程";
    crate::ideation::cmd_focus_ideation_plan(&[
        "--text".into(),
        request.into(),
        "--output".into(),
        output.clone(),
    ])
    .unwrap();
    let text = fs::read_to_string(&path).unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["text"], request);
    assert_eq!(data["schema"], "hoi4skill.focus_ideation_plan.v1");
    assert!(data["nodes"][0]["prerequisite"].is_null());
    assert_eq!(data["nodes"][1]["prerequisite"], data["nodes"][0]["id"]);
    assert_eq!(data["node_count"], data["nodes"].as_array().unwrap().len());
    let mut rest = text.as_str();
    for key in [
        "schema",
        "ok",
        "status",
        "text",
        "node_count",
        "nodes",
        "id",
        "title",
        "x",
        "y",
        "prerequisite",
        "rule",
    ] {
        rest = rest.split_once(&format!("\"{key}\": ")).unwrap().1;
    }
    let phase = root.join("phase.json");
    fs::write(&phase, r#"{"phase_filter":"P7","ok":true}"#).unwrap();
    crate::runtime_gate::cmd_runtime_release_gate(&[
        "--require-phase".into(),
        "p7".into(),
        "--require-phase".into(),
        "p8".into(),
        "--phase-report".into(),
        phase.display().to_string(),
        "--output".into(),
        output.clone(),
    ])
    .unwrap();
    let data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        data["phase_status"],
        serde_json::json!([
            {"phase": "P7", "ready": true}, {"phase": "P8", "ready": false}
        ])
    );
    assert_eq!(data["missing_phases"], serde_json::json!(["P8"]));
    assert_eq!(data["checks"]["map_runtime_required"], false);
    crate::transaction::cmd_writer_coverage_audit(&["--output".into(), output]).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    assert!(data["mod_root"].is_null());
    assert_eq!(
        data["writer_count"],
        data["writers"].as_array().unwrap().len()
    );
    assert!(text.contains(&writer_coverage_row_json(&writer_coverage_rows()[0])));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn large_mod_inventory_preserves_each_commands_scope() {
    use LargeModReportScope::*;
    let root = unique_temp_dir("large-mod-inventory");
    let dir = root.join(".hoi4skill");
    let status = [
        "validation.json",
        "repair_bundle/logic_audit.json",
        "repair_bundle_x/repair_bundle.json",
    ];
    let release = [
        "status_x.json",
        "work_package_runs/a/execution_report.json",
        "work_package_runs/a/ingest_report.json",
        "work_package_runs/a/execution/apply_focus_layout.json",
    ];
    let fix = ["review_x.json", "playtest_x.json", "release_gate.json"];
    for name in status.into_iter().chain(release).chain(fix).chain([
        "run_queue_a.json",
        "playtest_x.txt",
        "unknown.json",
    ]) {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "{}").unwrap();
    }
    let check = |scope, names: &[&str]| {
        let mut expected = names.iter().map(|name| dir.join(name)).collect::<Vec<_>>();
        expected.sort();
        assert_eq!(collect_large_mod_reports(&root, scope).unwrap(), expected);
    };
    check(Status, &status);
    check(Release, &[&status[..], &release[..]].concat());
    check(FixQueue, &[&status[..], &release[..], &fix[..]].concat());
    check(Playtest, &["playtest_x.json"]);
    check(
        RunSummary,
        &["run_queue_a.json", status[2], release[1], fix[2]],
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn source_classification_and_session_readiness_match_both_entry_points() {
    let root = unique_temp_dir("large-mod-inputs");
    fs::create_dir_all(&root).unwrap();
    let mut explicit = (BTreeSet::new(), BTreeSet::new());
    for name in ["input.XLSX", "other.bin", "draft.md"] {
        let path = root.join(name);
        fs::write(&path, "").unwrap();
        classify_work_package_source(path, &mut explicit.0, &mut explicit.1);
    }
    fs::write(root.join("~pending.md"), "").unwrap();
    let mut scanned = (BTreeSet::new(), BTreeSet::new());
    author_work_packages_collect_source_dir(&root, &mut scanned.0, &mut scanned.1).unwrap();
    assert_eq!(explicit, scanned);
    assert!(scanned.0.contains(&root.join("input.XLSX")));
    assert!(scanned.1.contains(&root.join("other.bin")));
    assert!(gui_runtime_session_plan_ready(false, ""));
    assert!(!gui_runtime_session_plan_ready(true, ""));
    assert!(!gui_runtime_session_plan_ready(
        true,
        r#"{"schema":"hoi4skill.gui_runtime_session_plan.v1","x":{"session_plan_ready":true}}"#
    ));
    assert!(gui_runtime_session_plan_ready(
        true,
        r#"{"schema":"hoi4skill.gui_runtime_session_plan.v1","session_plan_ready":true}"#
    ));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn ordered_rows_preserve_page_totals_template_keys_and_empty_glossary_notes() {
    let root = unique_temp_dir("ordered-reports");
    let parent = root.join("parent");
    let target = root.join("target");
    for dir in [&parent, &target] {
        fs::create_dir_all(dir).unwrap();
        for file in ["a.txt", "b.txt", "c.txt"] {
            fs::write(dir.join(file), "sample = yes").unwrap();
        }
    }
    let path = root.join("report.json");
    let output = path.display().to_string();
    for size in [0usize, 1, 3] {
        cmd_override_risk_audit(&[
            "--mod-root".into(),
            target.display().to_string(),
            "--mod-path".into(),
            parent.display().to_string(),
            "--max-items".into(),
            size.to_string(),
            "--output".into(),
            output.clone(),
        ])
        .unwrap();
        let data: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(data["overlap_count"], 3);
        let rows = data["overlaps"].as_array().unwrap();
        assert_eq!(rows.len(), size);
        assert!(rows
            .iter()
            .all(|row| row["same"] == true && row["target_hash"] == row["parent_hash"]));
    }
    cmd_character_template_recommend(&[
        "--role".into(),
        "advisor".into(),
        "--output".into(),
        output.clone(),
    ])
    .unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#""templates": [{"id": "political_advisor_character", "role": "advisor", "required_fields": ["#));
    cmd_localisation_glossary(&[
        "--mod-root".into(),
        target.display().to_string(),
        "--from".into(),
        "simp_chinese".into(),
        "--to".into(),
        "english".into(),
        "--set".into(),
        "名称=Name".into(),
        "--output".into(),
        output,
    ])
    .unwrap();
    let report: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(report["entries"][0]["note"], "");
    assert_eq!(report["violations"], serde_json::json!([]));
    let disk: Value =
        serde_json::from_slice(&fs::read(target.join(DEFAULT_LOCALISATION_GLOSSARY)).unwrap())
            .unwrap();
    assert!(disk["entries"][0].get("note").is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dispatch_readiness_counts_the_union_of_known_work_packages() {
    use hoi4skill_core::large_mod::{
        dispatch_lanes, dispatch_ready, large_mod_content_family_ids, AuthorWorkPackageRequest,
    };
    let required = large_mod_content_family_ids();
    let requests = required
        .iter()
        .map(|lane| AuthorWorkPackageRequest {
            package: lane.clone(),
            text: String::new(),
        })
        .collect::<Vec<_>>();
    let mut valid: BTreeSet<_> = required.iter().cloned().collect();
    let rows = dispatch_lanes(&requests, &valid, &required);
    assert!(dispatch_ready(&rows, &required));
    let json = serde_json::to_value(&rows).unwrap();
    assert!(json
        .as_array()
        .unwrap()
        .iter()
        .all(|row| row["six_lane_package_ready"] == false));
    valid.remove(&required[0]);
    let partial = dispatch_lanes(&requests, &valid, &required);
    assert!(!dispatch_ready(&partial, &required));
    let unknown = serde_json::to_value(partial.last().unwrap()).unwrap();
    assert_eq!(unknown["package_exists"], false);
    assert_eq!(unknown["missing_lanes"], serde_json::json!(required));
}

#[test]
fn pixel_report_keeps_flat_coordinates_and_six_decimal_places() {
    use hoi4skill_core::large_mod::{GuiPixelRegionProbe, GuiPixelTarget};
    let probe = GuiPixelRegionProbe {
        target: GuiPixelTarget {
            name: "甲".into(),
            x: -1,
            y: 3,
            width: 6,
            height: 1,
        },
        within_screenshot: false,
        sample_count: 6,
        opaque_pixels: 2,
        nonblank_pixels: 1,
        opaque_ratio: 2.0 / 6.0,
        nonblank_ratio: 1.0 / 6.0,
        color_range: 42,
        ready: false,
        blockers: vec![],
    };
    let actual = json::report_json(&probe);
    assert!(
        actual.starts_with(r#"{"target_widget": "甲", "x": -1, "y": 3, "width": 6, "height": 1,"#)
    );
    assert!(actual.contains(r#""opaque_ratio": 0.333333, "nonblank_ratio": 0.166667"#));
}
