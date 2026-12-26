//! Workflow reports from the CLI-only core before its Serde migration.
#![cfg(feature = "cli-workflows")]

use hoi4skill_core::large_mod::*;
use hoi4skill_core::{core_ir_contract_json, workflow_validation_json};
use serde_json::{json, Value};
use std::path::Path;

fn decode(text: String) -> Value {
    serde_json::from_str(&text).expect("well-formed workflow v1 report")
}

fn recommendations(ok: bool, apply_error: Option<&str>, mount_error: Option<&str>) -> Value {
    let compiled = GuiRequestCompiledIntent {
        ok: true,
        intent_markdown: String::new(),
        blockers: vec![],
        questions: vec![],
        asset_questions: vec![],
        asset_todo: vec![],
        action_intent: GuiRequestActionIntent {
            requested: false,
            status: "none".into(),
            verified_scripted_effect: None,
            generated_click_effect: String::new(),
            blocker_count: 0,
            blockers: vec![],
            evidence: vec![],
        },
        asset_pipeline: GuiRequestAssetPipeline {
            status: "none".into(),
            missing_sprite_count: 0,
            question_count: 0,
            todo_count: 0,
            blocking: false,
        },
        component_template_plan: Default::default(),
        resource_resolution: vec![],
        requested_control_support: vec![],
        recommended_game_code: vec![],
    };
    let path = Path::new("missing-workflow-evidence");
    let package = GuiRequestStyleTemplatePackage {
        manifest: path.into(),
        style_tokens: path.into(),
        control_examples: path.into(),
        mount_examples: path.into(),
        resource_index: path.into(),
        visual_template_examples: None,
        source_status: "none".into(),
        source_manifest: None,
    };
    let report = decode(gui_request_workflow_report_json(
        path,
        path,
        &[],
        "test",
        &compiled,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        path,
        &package,
        apply_error,
        mount_error,
        ok,
    ));
    report["recommended_game_code"].clone()
}

fn reports() -> Value {
    let steps = [
        WorkPackageRunStep {
            kind: "audit".into(),
            name: "步骤 \"1\"".into(),
            command: "validate".into(),
            status: "failed".into(),
            error: Some("a\nb".into()),
        },
        WorkPackageRunStep {
            kind: "check".into(),
            name: "next".into(),
            command: "context".into(),
            status: "ok".into(),
            error: None,
        },
    ];
    json!({
        "steps": decode(work_package_run_steps_json("hoi4skill.work_package_run_steps.v1", &steps)),
        "validation": decode(workflow_validation_json(None)),
        "lanes": decode(lane_isolation_audit_json("国策：\n标题：示例\n事件：\n标题：测试")),
        "ir": decode(core_ir_contract_json()),
        "success": recommendations(true, None, None),
        "apply_failure": recommendations(false, Some("invalid \"asset\""), None),
        "mount_failure": recommendations(false, None, Some("no mount")),
    })
}

#[test]
fn workflow_subreports_preserve_v1_types_and_error_branches() {
    let expected: Value = serde_json::from_str(include_str!("golden/workflows.v1.json")).unwrap();
    assert_eq!(reports(), expected);
}

#[test]
fn embedded_objects_cannot_inject_additional_fields() {
    let fields = [
        ("one".to_string(), r#"{"a":[true,null,"x\"y"]}"#.to_string()),
        ("two".to_string(), r#"false, "extra": 1"#.to_string()),
    ]
    .into();
    assert_eq!(
        decode(hoi4skill_core::json::json_raw_object(&fields)),
        json!({"one":{"a":[true,null,"x\"y"]}, "two":r#"false, "extra": 1"#})
    );
}

#[test]
fn map_plans_keep_empty_arrays_when_no_index_is_provided() {
    let plan =
        decode(hoi4skill_core::map_intent_plan_json("review", None, None, &[], None).unwrap());
    assert_eq!(plan["compiled_state_resources"], json!([]));
    assert_eq!(plan["compiled_supply_routes"], json!([]));
}

#[test]
fn capability_arrays_and_rollback_entries_stay_structured() {
    let phases = hoi4skill_core::selected_phase_rows(Some("P0")).unwrap();
    let capabilities = hoi4skill_core::selected_capability_rows(Some("P0"));
    let report = decode(hoi4skill_core::render_core_capability_audit_json(
        Some("P0"),
        &phases,
        &capabilities,
        true,
    ));
    assert_eq!(report["phases"][0]["id"], "P0");
    assert!(report["capabilities"][0]["command"].is_string());
    let rows = hoi4skill_core::mod_transaction_rollback_record_json_array(&[
        "first".into(),
        "a,b]c".into(),
    ]);
    let list = decode(format!("[{rows}]"));
    assert_eq!(list[0]["id"], "rollback_001");
    assert_eq!(list[1]["target_file"], "a,b]c");
    assert!(hoi4skill_core::mod_transaction_rollback_record_json_array(&[]).is_empty());
}
