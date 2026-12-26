//! Core IR contract report for large-mod authoring.
//!
//! This command is intentionally read-only. It gives CLI, tests, future desktop
//! UI, and agent integrations one explicit contract for the shared IR boundary.

use crate::*;

pub fn core_ir_contract_json() -> String {
    json::with_newline(json::report_object! {
        "schema" => "hoi4skill.core_ir_contract.v1",
        "ok" => true,
        "status" => "core_ir_contract_ready",
        "phase" => "P81",
        "ir_types" => json::embedded_rows(&core_ir_type_rows_json()),
        "report_schemas" => [
            "hoi4skill.author_compiler_plan.v1",
            "hoi4skill.mod_transaction_plan.v1",
            "hoi4skill.scope_container_contract.v1",
            "hoi4skill.writer_readiness_gate.v1",
            "hoi4skill.runtime_evidence_gate.v1",
            "hoi4skill.large_mod_release_gate.v1",
        ],
        "required_operation_fields" => [
            "operation_id",
            "lane",
            "source_kind",
            "source_ref",
            "target_file",
            "changed_files",
            "required_scopes",
            "required_symbols",
            "dependencies",
            "rollback_record",
            "questions",
        ],
        "required_gate_fields" => [ "schema", "ok", "status", "blockers", "next_commands", "stop_conditions", ],
        "runtime_acceptance_layers" => [ "prewrite_evidence_ready", "code_ready", "runtime_log_ready", "playable_ready", ],
        "writer_invariants" => [
            "writers only consume ModTransaction operations",
            "apply requires --execute --final-check --atomic",
            "writers may only change declared changed_files",
            "unknown symbols, stale evidence, wrong scope, wrong container, missing assets, and runtime blockers stop release",
            "prewrite_evidence_ready must not be treated as playable_ready",
        ],
        "ai_boundary" => "AI may provide AuthorIntent, candidates, questions, and repair suggestions; Rust writers assemble final HOI4 files from indexed local evidence only.",
        "next_commands" => [
            "hoi4skill core-capability-audit --phase P81 --require-passed",
            "hoi4skill author-compiler-plan --text <request> --game-root <hoi4> --mod-root <mod> --output .hoi4skill/author_plan.json",
            "hoi4skill mod-transaction-plan --input .hoi4skill/author_plan.json --output .hoi4skill/transaction.json",
        ],
    })
}

fn core_ir_type_rows_json() -> Vec<String> {
    core_ir_type_rows()
        .iter()
        .map(|row| {
            json::report_object! {
                "name" => row.name,
                "role" => row.role,
                "producer" => row.producer,
                "consumer" => row.consumer,
                "must_include_evidence" => row.must_include_evidence,
            }
        })
        .collect::<Vec<_>>()
}

pub struct CoreIrTypeRow {
    pub name: &'static str,
    pub role: &'static str,
    pub producer: &'static str,
    pub consumer: &'static str,
    pub must_include_evidence: bool,
}

fn core_ir_type_rows() -> Vec<CoreIrTypeRow> {
    vec![
        CoreIrTypeRow {
            name: "AuthorIntent",
            role: "normalized user request, document row, or asset input",
            producer: "author-compiler-plan",
            consumer: "mod-transaction-plan",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "ModTransaction",
            role: "atomic dependency graph of operations and changed files",
            producer: "mod-transaction-plan",
            consumer: "writer-readiness-gate and mod-transaction-apply",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "Operation",
            role: "single focus/event/idea/history/map/gui/asset/localisation action",
            producer: "author compiler or schema-specific planner",
            consumer: "system writer",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "ScopeContract",
            role: "container and scope compatibility rules from local indexed code",
            producer: "scope-container-contract",
            consumer: "scope-compat-audit and symbol-registration-audit",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "WriterPlan",
            role: "declared writer policy, apply flags, target files, and rollback record",
            producer: "writer-readiness-gate",
            consumer: "mod-transaction-apply",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "RuntimeEvidence",
            role: "validation, error-log, route, GUI, and map runtime acceptance layer",
            producer: "runtime-evidence-gate",
            consumer: "large-mod-release-gate",
            must_include_evidence: true,
        },
        CoreIrTypeRow {
            name: "ReleaseManifest",
            role:
                "reproducible release summary with inputs, knowledge version, reports, and rollback",
            producer: "large-mod-release-gate",
            consumer: "large-mod-release-workflow",
            must_include_evidence: true,
        },
    ]
}
