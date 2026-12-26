use super::*;
use serde_json::{json, Value};

#[test]
fn history_audit_reads_components_from_the_plan_in_any_key_order() {
    let root = unique_temp_dir("history-transaction-evidence");
    fs::create_dir_all(&root).unwrap();
    let input = root.join("plan.json");
    let output = root.join("audit.json");
    let args = [
        "--input".to_string(),
        input.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
        "--require-passed".to_string(),
    ];
    let mut plan = json!({
        "schema": "hoi4skill.history_transaction_plan.v1",
        "ok": true,
        "components": [
            {"component": "country_history", "note": "test", "status": "ready"},
            {"component": "state_history", "status": "ready"},
            {"component": "oob", "status": "ready"},
            {"component": "diplomacy", "status": "ready"}
        ]
    });
    fs::write(&input, plan.to_string()).unwrap();
    cmd_history_transaction_audit(&args).unwrap();
    plan["components"][2]["status"] = json!("blocked");
    plan["other"] = json!({"component": "oob", "status": "ready", "ok": true});
    plan["ok"] = json!(false);
    fs::write(&input, fixture_report(plan)).unwrap();
    let err = cmd_history_transaction_audit(&args).unwrap_err();
    let report: Value = serde_json::from_slice(&fs::read(output).unwrap()).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["blockers"],
        json!([
            "history transaction plan is not ok",
            "history transaction component `oob` is not ready"
        ])
    );
    assert_eq!(
        err.to_string(),
        "history transaction plan is not ok; history transaction component `oob` is not ready"
    );
}

#[test]
fn runtime_release_uses_the_gate_status_and_ignores_markers_in_its_rule() {
    let root = unique_temp_dir("runtime-gate-evidence");
    fs::create_dir_all(&root).unwrap();
    let validation = root.join("validation.json");
    let regression = root.join("regression.txt");
    let route = root.join("route.json");
    let runtime = root.join("runtime.json");
    let output = root.join("release.json");

    fs::write(&validation, json!({"status": "passed"}).to_string()).unwrap();
    fs::write(&regression, "runtime check: no_runtime_regression").unwrap();
    let base = vec![
        "--mod-root".to_string(),
        root.display().to_string(),
        "--game-root".to_string(),
        root.display().to_string(),
        "--validation".to_string(),
        validation.display().to_string(),
        "--error-regression".to_string(),
        regression.display().to_string(),
    ];
    let mut gate = base.clone();
    gate.extend([
        "--changed".to_string(),
        "events/sample.txt".to_string(),
        "--output".to_string(),
        runtime.display().to_string(),
    ]);
    let mut release = base;
    release.extend([
        "--runtime-evidence".to_string(),
        runtime.display().to_string(),
        "--output".to_string(),
        output.display().to_string(),
        "--require-passed".to_string(),
    ]);

    cmd_runtime_evidence_gate(&gate).unwrap();
    let report: Value = serde_json::from_slice(&fs::read(&runtime).unwrap()).unwrap();
    assert_eq!(report["status"], "blocked");
    assert!(report["rule"]
        .as_str()
        .unwrap()
        .contains("prewrite_evidence_ready"));
    let err = cmd_runtime_release_gate(&release).unwrap_err();
    assert_eq!(
        err.to_string(),
        "runtime-evidence-gate report is missing or not passing"
    );

    fs::write(
        &route,
        json!({
            "ok": true, "schema": "hoi4skill.transaction_route_plan.v1"
        })
        .to_string(),
    )
    .unwrap();
    gate.extend(["--route-guide".to_string(), route.display().to_string()]);
    cmd_runtime_evidence_gate(&gate).unwrap();
    let report: Value = serde_json::from_slice(&fs::read(&runtime).unwrap()).unwrap();
    assert_eq!(report["checks"]["route_ready"], true);
    assert_eq!(report["checks"]["route_prewrite_only"], true);
    assert_eq!(report["status"], "prewrite_evidence_ready");
    cmd_runtime_release_gate(&release).unwrap();
    fs::remove_dir_all(&root).unwrap();
}
