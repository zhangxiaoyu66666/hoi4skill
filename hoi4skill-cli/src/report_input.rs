//! Read only the v1 fields needed by CLI gates, skipping unrelated payloads.

use serde::Deserialize;

#[derive(Default, Deserialize)]
pub(crate) struct ReportStatus {
    pub(crate) schema: Option<String>,
    pub(crate) ok: Option<bool>,
    pub(crate) status: Option<String>,
}

pub(crate) fn report_status(text: &str) -> ReportStatus {
    fields(text)
}

pub(crate) fn fields<'a, T: Deserialize<'a> + Default>(text: &'a str) -> T {
    // Missing or malformed evidence must not provide a positive signal.
    // Callers retain their command-specific blockers for missing fields.
    serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_default()
}
