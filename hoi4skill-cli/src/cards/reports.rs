//! Ordered v1 cards reports.
use super::json;

#[derive(serde::Serialize)]
pub(super) struct AuthorIntentPlan<'a> {
    pub schema: &'static str,
    pub input: &'a str,
    pub intent: &'a str,
    pub systems: &'a [String],
    pub primary_writer: &'a str,
    pub context: &'a str,
    pub ok: bool,
    pub ready_to_execute: bool,
    pub strict_code_index: bool,
    pub code_index_checked: bool,
    pub effect_strategies: &'a [String],
    pub intent_compile: json::ReportPart<'a>,
    pub writer_commands: &'a [String],
    pub parent_templates: json::ReportPart<'a>,
    pub questions_for_user: &'a [String],
    pub blockers: &'a [String],
    pub anti_hallucination_rules: &'a [String],
}
