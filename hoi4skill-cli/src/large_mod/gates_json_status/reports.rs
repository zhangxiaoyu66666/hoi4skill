//! Ordered v1 wire models for gates json status reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct WorkPackageRunPackage<'a> {
    pub id: &'a str,
    pub kind: &'a str,
    pub title: &'a str,
    pub token: &'a str,
    pub tag: Option<&'a str>,
    pub namespace: &'a str,
    pub state: &'a str,
    pub can_author: bool,
    pub blocked_by: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct WorkPackageRunAuthoringPack<'a> {
    pub dir: &'a str,
    pub start: &'a str,
    pub plan: &'a str,
    pub context: &'a str,
    pub assets: &'a str,
    pub manifest: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct WorkPackageRunSafety {
    pub final_code_allowed: bool,
    pub requires_game_root_before_final_code: bool,
    pub requires_strict_code_index: bool,
    pub requires_text_alignment: bool,
    pub requires_boundary_gate: bool,
    pub requires_release_gate: bool,
    pub blocked_until_writer_outputs_exist: bool,
}

#[derive(serde::Serialize)]
pub(super) struct WorkPackageRun<'a> {
    pub schema: &'static str,
    pub r#mod: &'a str,
    pub acronym: &'a str,
    pub mod_root: &'a str,
    pub blueprint: &'a str,
    pub output_dir: &'a str,
    pub request: &'a str,
    pub game_root: &'a str,
    pub mod_paths: &'a [String],
    pub style_mods: &'a [String],
    pub package: WorkPackageRunPackage<'a>,
    pub authoring_pack: WorkPackageRunAuthoringPack<'a>,
    pub input_templates: &'a [WorkPackageRunInputTemplate],
    pub content_lanes: Vec<json::ReportPart<'a>>,
    pub ai_output_contract: json::ReportPart<'a>,
    pub evidence_commands: &'a [String],
    pub writer_commands: &'a [String],
    pub gate_commands: &'a [String],
    pub artifacts: Vec<json::ReportPart<'a>>,
    pub safety: WorkPackageRunSafety,
    pub stop_conditions: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct RepairArtifact<'a> {
    pub name: &'a str,
    pub path: String,
}

#[derive(serde::Serialize)]
pub(super) struct AiRepairBundle<'a> {
    pub schema: &'static str,
    pub status: &'static str,
    pub validation_ok: bool,
    pub mod_root: &'a str,
    pub game_root: Option<&'a str>,
    pub output_dir: &'a str,
    pub package: &'a str,
    pub source: &'static str,
    pub retrieval_status: &'a str,
    pub artifacts: &'a [RepairArtifact<'a>],
    pub next_commands: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct PlaytestReport<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub result: &'a str,
    pub r#mod: &'a str,
    pub acronym: &'a str,
    pub mod_root: &'a str,
    pub blueprint: &'a str,
    pub package: &'a str,
    pub kind: &'a str,
    pub title: &'a str,
    pub tester: Option<&'a str>,
    pub summary: &'a [String],
    pub finding_count: usize,
    pub findings: &'a [String],
    pub evidence: &'a [String],
    pub playtest_focus: &'a [String],
    pub validation_report: Option<&'a str>,
    pub error_log_report: Option<&'a str>,
    pub save_file: Option<&'a str>,
    pub next_commands: &'a [String],
    pub stop_conditions: &'a [String],
}
