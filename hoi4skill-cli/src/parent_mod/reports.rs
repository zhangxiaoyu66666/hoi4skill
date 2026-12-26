//! Ordered v1 parent mod reports.

#[derive(serde::Serialize)]
pub(super) struct ParentModDiffPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub changed: &'a str,
    pub relation: &'a str,
    pub target_file: &'a str,
    pub parent_file: &'a str,
    pub target_hash: Option<&'a str>,
    pub parent_hash: Option<&'a str>,
    pub recommended_refresh: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct FileOverlap<'a> {
    pub file: &'a str,
    pub target_hash: String,
    pub parent_hash: String,
    pub same: bool,
}

#[derive(serde::Serialize)]
pub(super) struct OverrideRiskAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub target_file_count: usize,
    pub parent_file_count: usize,
    pub overlap_count: usize,
    pub overlaps: &'a [FileOverlap<'a>],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct RootFingerprint<'a> {
    pub kind: &'a str,
    pub root: std::borrow::Cow<'a, str>,
    pub fingerprint: String,
}

#[derive(serde::Serialize)]
pub(super) struct DependencyFreshnessCheck<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub root_count: usize,
    pub roots: &'a [RootFingerprint<'a>],
    pub recommended_refresh: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct StaleTemplateAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub knowledge: &'a str,
    pub stale_detected: bool,
    pub refresh_scope: &'static [&'static str],
    pub rule: &'static str,
}
