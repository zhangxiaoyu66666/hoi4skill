//! Cross-feature wire contracts. Compare JSON structurally and generated files byte for byte.
use crate::{
    ir::{plan_authoring_ir, AuthoringIr},
    overlay::{MemorySourceOverlay, NeverCancel},
    validate::check_script_semantics,
    validation::{validation_report_json, Reporter, ValidationOptions, ValidationReport},
};
use serde_json::Value;
use std::path::Path;

#[test]
fn authoring_v1_uses_the_same_files_as_the_cli_preview() {
    let ir: AuthoringIr =
        serde_json::from_str(include_str!("../tests/golden/authoring_ir.v1.json")).unwrap();
    let patch = plan_authoring_ir(
        &MemorySourceOverlay::new(),
        &ir,
        None,
        ValidationOptions::default(),
        false,
        &NeverCancel,
    )
    .unwrap();
    assert_eq!(
        patch.unified_diff().unwrap(),
        include_str!("../tests/golden/authoring_ir.v1.diff").replace("\r\n", "\n")
    );
    let yml = patch
        .edits
        .iter()
        .find(|e| e.path().extension().is_some_and(|s| s == "yml"))
        .unwrap();
    assert!(yml.after().unwrap().starts_with(b"\xef\xbb\xbf"));
    let legacy: AuthoringIr = serde_json::from_str(r#"{"tag":"SOV","prefix":"wave"}"#).unwrap();
    assert!(
        legacy.dynamic_modifiers.is_empty()
            && legacy.on_actions.is_empty()
            && legacy.opinion_modifiers.is_empty()
            && legacy.scripted_localisation.is_empty()
    );
}

#[test]
fn validation_v1_preserves_text_groups_and_exact_token_coordinates() {
    let mut reporter = Reporter::default();
    check_script_semantics(
        Path::new("mod/common/national_focus/demo.txt"),
        concat!(
            "focus = {\n id = demo\n  completion_rewrad = { }\n",
            " icon = GFX_goal_generic_construct_civ_factory\n x = 0\n y = 0\n cost = 10\n",
            " completion_reward = { add_stability = 0.01 }\n ai_will_do = { factor = 1 }\n",
            " available = { always = yes }\n bypass = { always = no }\n",
            " cancel_if_invalid = yes\n continue_if_invalid = no\n available_if_capitulated = no\n}",
        ),
        None,
        &mut reporter,
    );
    let report = ValidationReport {
        mod_root: "mod".into(),
        game_root: None,
        dependency_mods: vec![],
        strict_code_index: false,
        total_errors: reporter.errors.len(),
        total_warnings: reporter.warnings.len(),
        baseline_errors: 0,
        baseline_warnings: 0,
        changed_files: vec!["common/national_focus/demo.txt".into()],
        layered_scan: None,
        effective_reporter: reporter,
    };
    let actual: Value = serde_json::from_str(&validation_report_json(&report)).unwrap();
    let expected: Value =
        serde_json::from_str(include_str!("../tests/golden/validation_report.v1.json")).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(serde_json::to_value(&report).unwrap(), expected);
}
