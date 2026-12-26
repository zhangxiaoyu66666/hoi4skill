use super::*;

#[test]
fn state_plans_read_each_edit_and_its_own_status_independent_of_line_breaks() {
    let edit = |state_id, ok| StateTransactionOperation {
        state_id,
        field: "owner".into(),
        old_value: "OLD".into(),
        new_value: format!("NEW{state_id}"),
        source_layer: "target".into(),
        source_file: format!("history/states/{state_id}-a]b.txt"),
        risk: String::new(),
        ok,
        blocker: (!ok).then(|| "blocked".into()),
    };
    let plan = state_transaction_plan_json(
        Path::new("target"),
        None,
        &[],
        false,
        &[edit(1, true), edit(2, false)],
        &[],
        false,
    );
    let mut input: serde_json::Value = serde_json::from_str(&plan).unwrap();
    for text in [plan, serde_json::to_string_pretty(&input).unwrap()] {
        let edits = state_transaction_direct_operations(&text);
        assert_eq!(edits.len(), 2);
        assert!(edits[0].ok);
        assert!(!edits[1].ok);
        assert_eq!(edits[1].source_file, "history/states/2-a]b.txt");
        assert_eq!(edits[1].new_value, "NEW2");
    }
    input["operations"][1]["state_id"] = serde_json::Value::Null;
    assert!(state_transaction_direct_operations(&input.to_string()).is_empty());
}

#[test]
fn network_plans_reject_a_malformed_row_before_writing_anything() {
    let mut plan = serde_json::json!({
        "ok": true,
        "operations": [
            {"kind":"railway","province_ids":[1,2],"level":2,"source_file":"railways.txt","ok":true},
            {"kind":"supply_node","province_ids":[3],"level":null,"source_file":"nodes.txt","ok":false}
        ]
    });
    let rows = supply_network_direct_operations(&plan.to_string());
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].level, Some(2));
    assert_eq!(rows[1].level, None);
    assert!(!rows[1].ok);
    plan["operations"][0]["province_ids"] = serde_json::Value::Null;
    assert!(supply_network_direct_operations(&plan.to_string()).is_empty());
}
