//! Ordered v1 character reports.
use super::CharacterTemplate;

#[derive(serde::Serialize)]
pub(super) struct CharacterIntentPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub tag: Option<&'a str>,
    pub role: &'a str,
    pub id: &'a str,
    pub name: &'a str,
    pub ideology: Option<&'a str>,
    pub traits: &'a [String],
    pub portrait: Option<&'a str>,
    pub planned_files: &'static [&'static str],
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct CharacterTemplateRecommend<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub role: &'a str,
    pub templates: &'a [CharacterTemplate],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct PortraitRegisterPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub role: &'a str,
    pub file: &'a str,
    pub sprite: &'a str,
    pub texturefile: &'a str,
    pub planned_files: [&'a str; 2],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct CharacterScopeAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub character: &'a str,
    pub role: &'a str,
    pub usage: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}
