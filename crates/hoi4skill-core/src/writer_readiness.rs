//! P65 writer readiness gate.
//!
//! The gate checks a transaction or author compiler plan before apply. It keeps
//! weak AI from slipping an operation into a system without a known writer
//! policy, and makes review-pack/manual gates explicit.

use crate::*;

pub struct WriterReadinessRow {
    pub system: &'static str,
    pub command: &'static str,
    pub status: &'static str,
    pub mutation: &'static str,
    pub final_gates: Vec<&'static str>,
}

pub fn writer_readiness_rows() -> Vec<WriterReadinessRow> {
    vec![
        writer_row(
            "focus",
            "apply-focus-layout / apply-focus-excel",
            "direct_writer",
            "focus_files",
            vec!["validate --strict-code-index", "check-text-alignment"],
        ),
        writer_row(
            "event",
            "apply-event-cards",
            "direct_writer",
            "event_files",
            vec![
                "route-blocker-audit",
                "validate --strict-code-index",
                "check-text-alignment",
            ],
        ),
        writer_row(
            "idea",
            "apply-feature-cards",
            "direct_writer",
            "idea_files",
            vec![
                "symbol-registration-audit",
                "scope-compat-audit",
                "validate --strict-code-index",
            ],
        ),
        writer_row(
            "dynamic_modifier",
            "apply-feature-cards",
            "direct_writer",
            "dynamic_modifier_files",
            vec!["scope-container-contract", "validate --strict-code-index"],
        ),
        writer_row(
            "decision",
            "apply-feature-cards",
            "direct_writer",
            "decision_files",
            vec!["route-blocker-audit", "validate --strict-code-index"],
        ),
        writer_row(
            "state_history",
            "state-transaction-apply --write-overrides",
            "direct_writer",
            "target_state_override",
            vec!["map-data-audit", "validate --strict-code-index"],
        ),
        writer_row(
            "map",
            "state-transaction-apply / supply-network-apply",
            "direct_writer",
            "state_or_network_override",
            vec!["map-release-gate"],
        ),
        writer_row(
            "asset",
            "flag-image-import / import-generated-icon / register-gfx-icons",
            "direct_writer",
            "asset_manifest",
            vec!["gfx-audit", "validate --strict-code-index"],
        ),
        writer_row(
            "localisation",
            "translate-localisation --apply",
            "direct_writer",
            "localisation_files",
            vec!["localisation-token-check", "check-text-alignment"],
        ),
        writer_row(
            "gui",
            "apply-gui-intent",
            "direct_writer",
            "gui_files",
            vec![
                "gui-runtime-evidence-contract",
                "validate --strict-code-index",
            ],
        ),
        writer_row(
            "history",
            "history-transaction-apply",
            "review_pack_writer",
            "history_patch_pack",
            vec!["validate --strict-code-index"],
        ),
        writer_row(
            "oob",
            "history-transaction-apply / oob-kind-apply",
            "review_pack_writer",
            "oob_patch_pack",
            vec!["unit-taxonomy-audit", "validate --strict-code-index"],
        ),
        writer_row(
            "map_topology",
            "map-topology-gate",
            "manual_gate",
            "no_direct_write",
            vec!["manual confirmation", "map-release-gate"],
        ),
        writer_row(
            "common_high_value",
            "common-release-gate",
            "planned_writer",
            "no_direct_write",
            vec!["common-release-gate"],
        ),
    ]
}

fn writer_row(
    system: &'static str,
    command: &'static str,
    status: &'static str,
    mutation: &'static str,
    final_gates: Vec<&'static str>,
) -> WriterReadinessRow {
    WriterReadinessRow {
        system,
        command,
        status,
        mutation,
        final_gates,
    }
}

pub fn writer_systems_from_plan(text: &str) -> Vec<String> {
    let mut systems = Vec::new();
    systems.extend(json::string_values(text, "system"));
    systems.extend(json::string_values(text, "lane"));
    systems.sort();
    systems.dedup();
    systems
}

pub fn writer_json_string_array(text: &str, key: &str) -> Vec<String> {
    json::nonempty_strings(text, key)
}

pub fn writer_readiness_gate_json(
    ok: bool,
    input: &Path,
    systems: &[String],
    changed_files: &[String],
    rows: &[WriterReadinessRow],
    blockers: &[String],
) -> String {
    json::report_object! {
        "blocker_count" => blockers.len(),
        "blockers" => blockers,
        "changed_files" => changed_files,
        "input" => input.to_string_lossy(),
        "ok" => ok,
        "rules" => [
            "writers may only touch transaction changed_files",
            "apply requires --execute --final-check --atomic",
            "review-pack and manual gates must be explicitly allowed",
            "final gates must include strict validation plus text/scope/symbol/runtime gates as applicable",
        ],
        "schema" => "hoi4skill.writer_readiness_gate.v1",
        "status" => if ok { "writer_ready" } else { "writer_blocked" },
        "systems" => systems,
        "writers" => json::embedded(&writer_rows_json(rows)),
    }
}

fn writer_rows_json(rows: &[WriterReadinessRow]) -> String {
    json::report_json(&rows.iter()
            .map(|row| {
                json::record!({
                    "command": row.command,
                    "final_gates": row.final_gates.iter().map(|gate| (*gate).to_string()).collect::<Vec<_>>(),
                    "mutation": row.mutation,
                    "status": row.status,
                    "system": row.system,
                })
            })
            .collect::<Vec<_>>())
}
