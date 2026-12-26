//! Ordered v1 safety reports.
use super::json;
use super::WeakAiRegressionCase;

#[derive(serde::Serialize)]
pub(super) struct ModifierScope<'a> {
    pub modifier: &'a str,
    pub scope_class: &'a str,
    pub shared: bool,
    pub rule: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct ModifierScopeCatalog<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub modifier_count: usize,
    pub reported_count: usize,
    pub rules: &'a [String],
    pub modifiers: &'a [ModifierScope<'a>],
}

#[derive(serde::Serialize)]
pub(super) struct ScopeCompatAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub modifier: &'a str,
    pub container: &'a str,
    pub scope_class: &'a str,
    pub blockers: &'a [String],
    pub rule: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct WeakAiRegressionSuite<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub game_root: Option<&'a str>,
    pub mod_root: Option<&'a str>,
    pub case_count: usize,
    pub cases: &'a [WeakAiRegressionCase],
    pub blockers: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct SemanticRepairSearch<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub query: &'a str,
    pub error_type: &'a str,
    pub kind: Option<&'a str>,
    pub symbol: Option<&'a str>,
    pub local_index_only: bool,
    pub stores_source_code: bool,
    pub candidate_count: usize,
    pub candidates: Vec<json::ReportPart<'a>>,
    pub blockers: &'a [String],
    pub repair_rules: &'static [&'static str],
    pub next_commands: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct IteratorGate<'a> {
    pub schema: &'a str,
    pub ok: bool,
    pub status: &'a str,
    pub iterator: &'a str,
    pub condition: &'a str,
    pub effect: &'a str,
    pub scope_stack: &'static [&'static str],
    pub clausewitz_shape: &'a str,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}
