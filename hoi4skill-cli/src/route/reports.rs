//! Ordered v1 wire models for route reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct RouteGuide<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub start: &'a str,
    pub step_count: usize,
    pub steps: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct TransactionRoutePlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub needs_route: bool,
    pub systems: &'a BTreeSet<String>,
    pub changed_files: &'a [String],
    pub dependency_graph: &'a [String],
    pub blockers: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct TriggerSourceGraph<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub target_event: &'a str,
    pub target_exists: bool,
    pub incoming_count: usize,
    pub incoming_sources: &'a [&'a EventSource],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct OnActionGraph<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub on_action_count: usize,
    pub on_actions: &'a [EventSource],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct DeadEvent<'a> {
    pub id: &'a str,
    pub file: &'a str,
    pub outgoing_count: usize,
}

#[derive(serde::Serialize)]
pub(super) struct DeadEventAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub event_count: usize,
    pub dead_event_count: usize,
    pub dead_events: &'a [DeadEvent<'a>],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct RouteBlockerAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub target_event: &'a str,
    pub incoming_count: usize,
    pub incoming_sources: &'a [&'a EventSource],
    pub unknown_triggers: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct IconGeneratePlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub id: &'a str,
    pub kind: &'a str,
    pub sprite: &'a str,
    pub texturefile: &'a str,
    pub prompt: &'a str,
    pub next_commands: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct ImportGeneratedIcon<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub sprite: &'a str,
    pub texturefile: &'a str,
    pub gfx_file: &'a str,
    pub artifacts: &'a [String],
    pub rule: &'static str,
}
