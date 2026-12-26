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
    use hoi4skill_core::json::{embedded, report_json};

    let fields = std::collections::BTreeMap::from([
        ("one", embedded(r#"{"a":[true,null,"x\"y"]}"#)),
        ("two", embedded(r#"false, "extra": 1"#)),
    ]);
    assert_eq!(
        decode(report_json(&fields)),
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

#[test]
fn yaml_scalars_and_blueprint_lists_keep_their_quoted_layout() {
    use hoi4skill_core::{yaml_hoi4_value, yaml_key, yaml_string};

    assert_eq!(
        yaml_string("中\"\\\n\t\r\u{0001}"),
        r#""中\"\\\n\t\r\u0001""#
    );
    assert_eq!(yaml_key("simple-key"), "simple-key");
    assert_eq!(yaml_key("x: #1"), r##""x: #1""##);
    assert_eq!(yaml_hoi4_value("yes"), "true");
    assert_eq!(yaml_hoi4_value("no"), "false");
    assert_eq!(yaml_hoi4_value("012"), "012");
    let blueprint = LargeModBlueprint {
        name: r#"示例 "A" E:\工程"#.into(),
        acronym: "A:B".into(),
        default_language: "simp_chinese".into(),
        summary: "第一行\n第二行".into(),
        countries: vec![BlueprintItem::new("no", "a: #1", "major")],
        regions: vec![],
        systems: vec![],
        milestones: vec!["001".into(), r#"引号 "路径\""#.into()],
        asset_needs: vec!["".into()],
        localisation_languages: vec!["yes".into()],
    };
    let yaml = blueprint.to_yaml();
    assert_eq!(
        yaml,
        r##"schema: "hoi4skill.large_mod_blueprint.v1"
name: "示例 \"A\" E:\\工程"
acronym: "A:B"
default_language: "simp_chinese"
summary: |-
  第一行
  第二行
countries:
  - id: "no"
    name: "a: #1"
    priority: "major"
regions:
systems:
milestones:
  - "001"
  - "引号 \"路径\\\""
asset_needs:
  - ""
localisation_languages:
  - "yes"
"##
    );
    let restored = parse_large_mod_blueprint(&yaml).unwrap();
    assert_eq!(restored.name, blueprint.name);
    assert_eq!(restored.countries[0].name, blueprint.countries[0].name);
    assert_eq!(restored.milestones, blueprint.milestones);
    assert_eq!(restored.to_yaml(), yaml);
}

#[test]
fn feature_markdown_titles_stay_on_one_line_and_keep_json_escapes() {
    use hoi4skill_core::{feature_context_markdown, FeatureContext, ModRootResolution, ModSymbol};

    let root = ModRootResolution {
        input: "fixture".into(),
        root: "fixture".into(),
        input_kind: "directory".into(),
    };
    let symbol = ModSymbol {
        kind: "focus".into(),
        id: "TST_demo".into(),
        file: "demo.txt".into(),
        owner: None,
        parent: None,
        title: Some("中文 \"标题\"\nE:\\路径\t#".into()),
        extra: Default::default(),
    };
    let context = FeatureContext {
        tag: None,
        system: None,
        symbols: vec![&symbol],
        references: vec![],
        files: vec![],
        allowed_paths: vec![],
        suggested_commands: vec![],
    };
    let markdown = feature_context_markdown(&root, &context);
    let title = markdown
        .lines()
        .find_map(|s| s.split_once(" title="))
        .unwrap()
        .1;
    assert_eq!(title, r##""中文 \"标题\"\nE:\\路径\t#""##);
    assert_eq!(
        serde_json::from_str::<String>(title).unwrap(),
        symbol.title.unwrap()
    );
}

#[test]
fn explicit_gui_inputs_preserve_the_failed_path() {
    use hoi4skill_core::EngineError;
    let root = Path::new("no-such-workflow-fixture");
    let missing = root.join("缺少的报告.json");
    for index in 0..3 {
        let mut files = [None; 3];
        files[index] = Some(missing.as_path());
        let err =
            gui_objective_audit_report_for_paths(root, files[0], files[1], files[2], false, false)
                .unwrap_err();
        assert!(matches!(err, EngineError::Read { path, message }
            if path == missing && !message.is_empty()));
    }
    // Probes can be run before a capture exists.
    assert!(read_optional_existing_report(Some(&missing))
        .unwrap()
        .is_empty());
    let report = decode(gui_runtime_launch_plan_json(
        root,
        root,
        Some(&missing),
        None,
    ));
    assert_eq!(report.get("code_passed"), Some(&Value::Null));
}

#[test]
fn gui_probes_share_log_comparison_without_losing_case_sensitive_evidence() {
    let dir = std::env::temp_dir().join(format!("hoi4skill-log-comparison-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let log = dir.join("after.log");
    std::fs::write(&log, "窗口 OpenUI\nUnKnOwN WiNdOw TyPe\n").unwrap();
    let state = decode(gui_runtime_state_probe_report_json(
        &dir,
        None,
        Some("OpenUI"),
        Some(&log),
        Some(&log),
        None,
        None,
        &["OpenUI".into(), "openui".into()],
        false,
    ));
    let click = decode(gui_runtime_click_probe_report_json(
        &dir,
        Some("OpenUI"),
        None,
        false,
        "OpenUI",
        None,
        Some(&log),
        true,
    ));
    let probe = decode(gui_runtime_log_probe_report_json(
        &dir,
        &log,
        Some(&log),
        Some("窗口 openui"),
        true,
    ));
    std::fs::remove_file(&log).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(state["expected_token_hits"], json!(["OpenUI"]));
    assert_eq!(state["log_pair_ready"], true);
    assert_eq!(state["log_changed"], false);
    assert_eq!(state["after_log_gui_error_free"], false);
    assert_eq!(click["log_change_ok"], true);
    assert_eq!(click["after_log_gui_error_free"], false);
    assert_eq!(probe["window_evidence"], true);
    assert_eq!(
        probe["matched_gui_error_keywords"],
        json!(["unknown window type"])
    );
}

#[test]
fn edit_context_checks_the_actual_v1_workflow_lanes() {
    use hoi4skill_core::{edit_context_blocked_until_verified, run_workflow_json};

    let blocked = |text: &str| {
        edit_context_blocked_until_verified(&[], text, false, false)
            .iter()
            .any(|line| line.contains("not parsed into a focus layout"))
    };
    let workflow = run_workflow_json("", None, "AAA", "aaa", None, true, None).unwrap();
    assert!(blocked(&workflow));
    let mut parsed = decode(workflow);
    assert_eq!(
        parsed["detected"],
        json!({
            "focus_layout": false,
            "feature_cards": 0,
            "event_cards": 0,
            "dynamic_modifier_intents": 0,
            "localisation_entries": 0,
            "localisation_token_issues": 0
        })
    );
    assert!(blocked(&parsed.to_string()));
    assert!(!blocked(&json!({"other": parsed}).to_string()));
    parsed["detected"]["localisation_token_issues"] = json!(1);
    assert!(blocked(&parsed.to_string()));
    for lane in [
        "feature_cards",
        "event_cards",
        "dynamic_modifier_intents",
        "localisation_entries",
    ] {
        parsed["detected"][lane] = json!(1);
        assert!(!blocked(&parsed.to_string()), "{lane}");
        parsed["detected"][lane] = json!(0);
    }
    parsed["detected"]["focus_layout"] = json!(true);
    assert!(!blocked(&parsed.to_string()));
}

#[test]
fn context_sidecar_selects_the_top_level_contract_and_preserves_its_bytes() {
    use hoi4skill_core::{markdown_fence, write_ai_context_contract_sidecar};

    let dir =
        std::env::temp_dir().join(format!("hoi4skill-context-sidecar-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("contract.json");
    let save = |context: &str| {
        write_ai_context_contract_sidecar(context, &dir, Some(path.to_str().unwrap()), false)
    };
    let other = markdown_fence(
        "json",
        r#"{"nested": {"schema": "hoi4skill.ai_context_contract.v1"}}"#,
    );
    let payload = r#"{"unknown":1.2300,"schema":"hoi4skill.ai_context_contract.v1","ok":true}"#;
    let context = format!("{other}{}", markdown_fence("json", payload));
    assert_eq!(
        save(&context.replace('\n', "\r\n")).unwrap(),
        Some(path.clone())
    );
    assert!(save(&other).is_err());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("{payload}\n")
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn alignment_gate_keeps_workflow_shape_separate_from_apply_evidence() {
    let dir = std::env::temp_dir().join(format!("hoi4skill-alignment-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let workflow = dir.join("workflow.json");
    for (schema, valid) in [
        ("hoi4skill.gui_request_workflow.v1", true),
        ("other", false),
    ] {
        let input = json!({
            "schema": schema,
            "ok": false,
            "status": "intent_blocked",
            "final_code_safety_status": "blocked_no_clausewitz_candidate"
        });
        std::fs::write(&workflow, input.to_string()).unwrap();
        let (report, ok) = gui_text_alignment_gate_report_for_workflow(&workflow, &dir).unwrap();
        let report = decode(report);
        assert_eq!(ok, valid);
        assert_eq!(report["workflow_shape_ok"], valid);
        assert_eq!(report["ok"], true);
        assert_eq!(report["status"], "text_alignment_not_required_blocked");
    }
    let (direct, ok) = gui_text_alignment_gate_report_for_apply(
        &dir.join("apply_gui_intent.json"),
        None,
        "apply_report_only",
        false,
    )
    .unwrap();
    let direct = decode(direct);
    assert_eq!(direct["workflow_shape_ok"], true);
    assert_eq!(direct["ok"], ok);
    assert!(!ok);
    std::fs::remove_file(workflow).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
