//! Ordered v1 wire models for map data reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct StateTransactionApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub execute: bool,
    pub final_check: bool,
    pub write_overrides: bool,
    pub output_dir: &'a str,
    pub changed_files: &'a [String],
    pub written_files: &'a [String],
    pub backup_files: &'a [String],
    pub changed_files_report: &'a str,
    pub rollback_plan: &'a str,
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct SupplyNetworkApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub execute: bool,
    pub final_check: bool,
    pub write_overrides: bool,
    pub output_dir: &'a str,
    pub changed_files: &'a [String],
    pub written_files: &'a [String],
    pub backup_files: &'a [String],
    pub changed_files_report: &'a str,
    pub rollback_plan: &'a str,
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct MapTopologyGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub manual_confirmation: bool,
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct GateInput<'a> {
    pub path: std::borrow::Cow<'a, str>,
    pub schema: String,
    pub ok: bool,
}

#[derive(serde::Serialize)]
pub(super) struct MapTransactionGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub report_count: usize,
    pub reports: &'a [GateInput<'a>],
    pub schemas: &'a BTreeSet<String>,
    pub risk_lanes: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct MapTopologyPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub risk: &'static str,
    pub review_only: bool,
    pub mod_root: &'a str,
    pub game_root: Option<&'a str>,
    pub new_province: Option<i64>,
    pub delete_province: Option<i64>,
    pub rgb: Option<&'a str>,
    pub state_id: Option<i64>,
    pub required_files: &'a [NetworkFileEvidence],
    pub delete_references: &'a [String],
    pub adjacency_requests: Vec<&'a str>,
    pub changed_files: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct MapRuntimeGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub log_count: usize,
    pub new_error_count: usize,
    pub new_errors: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub manual_smoke_checklist: &'static [&'static str],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct StrategicRegionPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub game_root: Option<&'a str>,
    pub region_count: usize,
    pub regions: Vec<RegionView<'a>>,
    pub operations: Vec<json::ReportPart<'a>>,
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub changed_files: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct SupplyNetworkPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub game_root: Option<&'a str>,
    pub state_id: Option<i64>,
    pub network_files: &'a [NetworkFileEvidence],
    pub operation_count: usize,
    pub operations: &'a [SupplyNetworkOperation],
    pub changed_files: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}
