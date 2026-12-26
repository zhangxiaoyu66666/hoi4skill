//! Ordered v1 wire models for transaction reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct ModTransactionPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub transaction_stage: &'static str,
    pub requires_atomic: bool,
    pub mod_root: &'a str,
    pub game_root: Option<&'a str>,
    pub dependency_roots: &'a [String],
    pub intent_source: &'a str,
    pub operation_count: usize,
    pub operations: Vec<json::ReportPart<'a>>,
    pub dependency_graph: &'a [String],
    pub changed_files: &'a [String],
    pub created_files: [String; 0],
    pub deleted_files: [String; 0],
    pub review_pack_contract: json::ReportPart<'a>,
    pub rollback_records: Vec<RollbackRecord<'a>>,
    pub evidence: &'a [String],
    pub final_gates: &'static [&'static str],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct ModTransactionApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub transaction_stage: &'static str,
    pub input: &'a str,
    pub execute: bool,
    pub final_check: bool,
    pub atomic: bool,
    pub output_dir: &'a str,
    pub dependency_graph: &'a [String],
    pub changed_files: &'a [String],
    pub created_files: [String; 0],
    pub deleted_files: [String; 0],
    pub changed_files_report: &'a str,
    pub rollback_plan: &'a str,
    pub review_pack: json::ReportPart<'a>,
    pub rollback_records: Vec<RollbackRecord<'a>>,
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct WriterCoverageAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: Option<&'a str>,
    pub writer_count: usize,
    pub writers: &'a [WriterCoverageRow],
    pub direct_writer_missing: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct CodeTemplateRecommend<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub kind: &'a str,
    pub template_count: usize,
    pub templates: &'a [CodeTemplate],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct AssembleCode<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub kind: &'a str,
    pub id: &'a str,
    pub template: &'static str,
    pub modifier: &'a str,
    pub scope_class: &'a str,
    pub blockers: &'a [String],
    pub code: &'a str,
}
