//! Ordered v1 scope systems reports.

#[derive(serde::Serialize)]
pub(super) struct MioIntentPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub modifiers: &'a [String],
    pub planned_files: &'static [&'static str],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct TechScopeAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub technology: &'a str,
    pub effect: &'a str,
    pub compatible_containers: &'static [&'static str],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct EquipmentScopeAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub equipment: &'a str,
    pub container: &'a str,
    pub allowed_containers: &'static [&'static str],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct ModifierFamily<'a> {
    pub modifier: &'a str,
    pub family: &'a str,
    pub rule: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct ModifierFamilyCatalog<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub family: &'a str,
    pub reported_count: usize,
    pub modifiers: &'a [ModifierFamily<'a>],
    pub rule: &'static str,
}
