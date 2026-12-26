//! Ordered v1 blueprint packages reports.
use super::AuthorPackageEntry;
use super::DispatchLane;

#[derive(serde::Serialize)]
pub(super) struct AuthorWorkPackages<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub r#mod: &'a str,
    pub acronym: &'a str,
    pub mod_root: &'a str,
    pub blueprint: &'a str,
    pub request_source: &'a str,
    pub auto_dispatched: bool,
    pub request_file: &'a str,
    pub generated_request_file: Option<&'a str>,
    pub request_sources_report: Option<&'a str>,
    pub request_count: usize,
    pub required_content_lanes: &'a [String],
    pub six_lane_dispatch_ready: bool,
    pub dispatch_lane_matrix: &'a [DispatchLane<'a>],
    pub ok_count: usize,
    pub planned_count: usize,
    pub failed_repair_ready_count: usize,
    pub blocked_count: usize,
    pub project_author_queue: &'a str,
    pub refreshed_artifacts: &'a [String],
    pub entries: &'a [AuthorPackageEntry],
    pub next_commands: &'a [String],
    pub stop_conditions: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct SkippedStage<'a> {
    pub schema: &'a str,
    pub status: &'static str,
    pub ok: bool,
    pub mod_root: &'a str,
    pub reason: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct LargeModProductionEvidenceRefresh<'a> {
    pub schema: &'static str,
    pub status: &'static str,
    pub semiauto_ready: bool,
    pub release_ready: bool,
    pub mod_root: &'a str,
    pub changed_file_count: usize,
    pub changed_file: &'a str,
    pub reason: &'static str,
}

// A claim can contain other IDs in its evidence. Only package.id owns it.
#[derive(serde::Deserialize)]
pub(super) struct Claim {
    pub schema: String,
    pub package: Option<ClaimPackage>,
}

#[derive(serde::Deserialize)]
pub(super) struct ClaimPackage {
    pub id: String,
}
