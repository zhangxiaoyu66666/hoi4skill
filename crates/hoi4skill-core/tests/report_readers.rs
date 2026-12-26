//! Cross-entry tests for v1 evidence, import plans, and repair reports.
#![cfg(feature = "cli-workflows")]

use hoi4skill_core::large_mod::{json_object_id_has_bool, phase_ready};
use hoi4skill_core::*;
use serde_json::json;

#[test]
fn field_order_and_null_slots_survive_nested_reports_and_jsonl() {
    let data = concat!(
        "\u{feff}",
        r#"{"z":{"name":"\uD83D\uDE80","line":-1},"a":{"name":null,"line":null}}"#,
        "\r\n",
        r#"{"name":"a\nb","line":12,"name":"duplicate","nested":{"line":2.5}}"#
    );
    assert_eq!(json_string_field(data, "name").as_deref(), Some("🚀"));
    assert_eq!(
        json_string_values_for_field(data, "name"),
        ["🚀", "", "a\nb", "duplicate"]
    );
    assert_eq!(
        json_i64_values_for_field(data, "line"),
        [Some(-1), None, Some(12)]
    );
    assert!(json_string_field(r#"{"name":null,"nested":{"name":"wrong"}}"#, "name").is_none());
}

#[test]
fn changed_file_consumers_preserve_escaped_delimiters_and_filter_empty_names() {
    let report = r#"{"note":"\"changed_files\": [\"fake\"]","changed\u005ffiles"
                    : ["a,b]c.txt","d\\e.txt","","a,b]c.txt"]}"#;
    for reader in [
        writer_json_string_array,
        stale_plan_json_string_array,
        mod_transaction_json_string_array,
        json_string_array_field_simple,
    ] {
        assert_eq!(
            reader(report, "changed_files"),
            ["a,b]c.txt", "d\\e.txt", "a,b]c.txt"]
        );
    }
    assert_eq!(
        json::json_string_array_field(report, "changed_files").len(),
        4
    );
}

#[test]
fn repair_evidence_does_not_shift_when_an_earlier_row_omits_fields() {
    let report = json!({"schema":"hoi4skill.error_log_report.v1", "diagnostics":[
        {"raw":"first","file":"a"},
        {"raw":"second","resolved_file":"b","line":29,"message":"specific","suggestion":"fix"}
    ]});
    let report = serde_json::to_string_pretty(&report).unwrap();
    let kind = classify_failed_output_source(&report, "auto").unwrap();
    assert_eq!(kind, "error_log_report");
    let issues = failed_output_issues(&report, kind, &FailedOutputContext::default(), 10);
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].message, "first");
    assert_eq!(issues[0].file.as_deref(), Some("a"));
    assert!(issues[0].line.is_none() && issues[0].suggestion.is_none());
    assert_eq!(issues[1].message, "specific");
    assert_eq!(issues[1].file.as_deref(), Some("b"));
    assert_eq!(issues[1].line, Some(29));

    let logic = r#"{"issues":[{"detail":"first"},{"detail":"second","kind":"cycle","id":"B"}]}"#;
    let issues = failed_output_issues(
        logic,
        "logic_audit_report",
        &FailedOutputContext::default(),
        10,
    );
    assert_eq!(issues[0].kind, "logic_audit_issue");
    assert_eq!(issues[1].kind, "cycle");
    assert!(issues[1].suggestion.as_deref().unwrap().contains("B"));
}

#[test]
fn gates_keep_evidence_scoped_to_the_selected_object() {
    let report = r#"{"ok":false, "phases":[
        {"ready":false,"id":"P1","child":{"ok":true}},
        {"note":"}","id":"P2","ready":true,"ok":true}
    ]}"#;
    assert!(phase_ready(report, "P2"));
    assert!(!json_object_id_has_bool(report, "P1", "ok", true));
    assert!(!json_report_contains_marker(report, r#""ok": true"#));
    assert!(!json_report_contains_marker(
        r#"{"status":"not ready"}"#,
        r#""status": "notready""#
    ));
    assert!(json_report_contains_marker("route_ready", "route_ready"));
    let missing = runtime_release_missing_phases(&["P1".into(), "P2".into()], &[report.into()]);
    assert_eq!(missing, ["P1"]);
}

#[test]
fn plans_keep_unit_fields_together_without_relying_on_neighboring_keys() {
    let plan = r#"{"operations":[],"regiments":[
        {"sub_unit":"incomplete"},{"count":999},
        {"count":3,"sub_unit":"a],}b"}
    ],"oob":{"id":"base"},"leader_matches":[{"id":"leader"}]}"#;
    let units = oob_regiments_from_plan_json(plan);
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].count, 3);
    assert_eq!(units[0].sub_unit, "a],}b");
    assert_eq!(
        division_specs_from_plan_json(plan, "regiments")[0].sub_unit,
        "a],}b"
    );
    assert_eq!(
        first_history_scenario_leader_id(plan).as_deref(),
        Some("leader")
    );
    assert_eq!(first_history_scenario_oob_id(plan).as_deref(), Some("base"));

    let entries = parse_unit_taxonomy_entries(
        r#"{"blockers":[],"units":[{"aliases":["a,b","c]"],"id":"d}","evidence":["\u4e2d"]}]}"#,
    );
    assert_eq!(entries[0].aliases, ["a,b", "c]"]);
    assert_eq!(entries[0].class, "special_or_unknown");
    assert_eq!(entries[0].evidence, ["中"]);
}

#[test]
fn stale_evidence_and_questions_respect_sibling_fields() {
    let report = r#"[{"change":"same","cache_key":"old","child":{"stale":true}},
        {"stale":true,"cache_key":"a}b"},{"cache_key":"a}b","change":"changed"},
        {"kind":"prompt","text":"}","id":"a\"b"},{"id":"not_a_question"}]"#;
    assert_eq!(stale_knowledge_changed_cache_keys(report), ["a}b"]);
    assert_eq!(json_question_ids(report), ["a\"b"]);
}
