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
