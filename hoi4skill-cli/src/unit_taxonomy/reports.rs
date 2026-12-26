//! Ordered v1 wire models for unit taxonomy reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct OobTemplateResolve<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub taxonomy: &'a str,
    pub text: &'a str,
    pub kind: &'a str,
    pub matches: &'a [UnitTaxonomyEntry],
    pub regiments: &'a [DivisionUnitSpec],
    pub support: &'a [DivisionUnitSpec],
    pub questions: &'a [String],
    pub blockers: &'a [String],
    pub next_commands: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct UnitTaxonomyAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub taxonomy: &'a str,
    pub unit_count: usize,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct DivisionTemplateAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct DivisionTemplateApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub changed_files: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct OobKindClassify<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub kind: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct OobKindApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub changed_files: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct ParentCompatReleaseGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub inputs: &'a [String],
    pub blockers: &'a [String],
    pub required_final_checks: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct TypedOobPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub kind: &'a str,
    pub tag: &'a str,
    pub text: &'a str,
    pub equipment: &'a str,
    pub province: i64,
    pub amount: i64,
    pub required_building: &'a str,
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}
