//! Ordered v1 ambiguity reports.

#[derive(serde::Serialize)]
pub(super) struct ResolvedIntent<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub answers: &'a str,
    pub question_ids: &'a [String],
    pub unresolved_question_ids: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct AmbiguityGate<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}
