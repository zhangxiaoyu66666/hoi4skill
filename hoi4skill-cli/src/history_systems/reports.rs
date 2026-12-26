//! Ordered v1 history systems reports.

#[derive(serde::Serialize)]
pub(super) struct OobPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub text: &'a str,
    pub oob_id: &'a str,
    pub sub_units: &'a [String],
    pub equipment: &'a [String],
    pub planned_files: &'a [String],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct OobRelocationApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub changed_files: &'a [String],
    pub backup_file: Option<&'a str>,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct TechEquipmentPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub text: &'a str,
    pub technologies: &'a [String],
    pub equipment: &'a [String],
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct HistoryCountryPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub capital_province_id: i64,
    pub ruling_party: Option<&'a str>,
    pub oob: Option<&'a str>,
    pub planned_file: &'a str,
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}
