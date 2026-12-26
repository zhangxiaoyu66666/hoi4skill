//! Ordered v1 common writers reports.

#[derive(serde::Serialize)]
pub(super) struct CommonWriterApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub execute: bool,
    pub final_check: bool,
    pub atomic: bool,
    pub changed_files: &'a [String],
    pub changed_files_report: &'a str,
    pub rollback_plan: &'a str,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}
