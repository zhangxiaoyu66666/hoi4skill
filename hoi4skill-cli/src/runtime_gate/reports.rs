//! Ordered v1 wire models for runtime gate reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct RuntimeErrorBaseline<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub error_log: &'a str,
    pub diagnostic_count: usize,
    pub baseline_raw: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct RuntimeErrorRegression<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub error_log: &'a str,
    pub baseline: &'a str,
    pub changed_files: &'a [String],
    pub new_diagnostic_count: usize,
    pub new_diagnostics: &'a [ErrorLogDiagnostic],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct PlayableSmokePlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub mod_root: &'a str,
    pub game_root: &'a str,
    pub package: &'a str,
    pub required_evidence: &'static [&'static str],
    pub next_commands: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct PlayableAcceptanceGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub validation_ready: bool,
    pub runtime_regression_ready: bool,
    pub route_ready: bool,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct RuntimeEvidenceGateChecks {
    pub validation_ready: bool,
    pub runtime_regression_ready: bool,
    pub route_required: bool,
    pub route_ready: bool,
    pub route_prewrite_only: bool,
    pub map_runtime_required: bool,
    pub map_runtime_ready: bool,
    pub gui_runtime_required: bool,
    pub gui_runtime_ready: bool,
}

#[derive(serde::Serialize)]
pub(super) struct RuntimeEvidenceGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: Option<&'a str>,
    pub game_root: Option<&'a str>,
    pub transaction: Option<&'a str>,
    pub changed_files: &'a [String],
    pub lanes: &'a [String],
    pub checks: RuntimeEvidenceGateChecks,
    pub blockers: &'a [String],
    pub next_commands: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct RuntimeReleaseGateChecks {
    pub validation_ready: bool,
    pub runtime_error_regression_ready: bool,
    pub runtime_evidence_ready: bool,
    pub map_runtime_required: bool,
    pub map_runtime_ready: bool,
    pub gui_runtime_required: bool,
    pub gui_runtime_ready: bool,
    pub loc_audit_required: bool,
    pub loc_audit_ready: bool,
    pub gfx_audit_required: bool,
    pub gfx_audit_ready: bool,
}

#[derive(serde::Serialize)]
pub(super) struct RuntimeReleaseGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: Option<&'a str>,
    pub game_root: Option<&'a str>,
    pub checks: RuntimeReleaseGateChecks,
    pub required_phases: &'a [String],
    pub phase_status: &'a [RuntimePhaseStatus<'a>],
    pub missing_phases: &'a [&'a str],
    pub blocker_count: usize,
    pub blockers: &'a [String],
    pub repair_context_commands: &'a [String],
    pub release_gate_rule: &'static str,
}
