//! Ordered v1 history scenario reports.

#[derive(serde::Serialize)]
pub(super) struct HistoryTransactionAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct HistoryStartdateGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub taxonomy: Option<&'a str>,
    pub planned_files: &'a [String],
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}
