//! Ordered v1 wire models for ideation reports.

#[derive(serde::Serialize)]
pub(super) struct FocusIdea<'a> {
    pub id: String,
    pub title: &'a str,
    pub x: usize,
    pub y: usize,
    pub prerequisite: Option<String>,
}

#[derive(serde::Serialize)]
pub(super) struct FocusIdeationPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub text: &'a str,
    pub node_count: usize,
    pub nodes: &'a [FocusIdea<'a>],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct ExportMod<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub output_dir: &'a str,
    pub export_id: &'a str,
    pub destination_root: &'a str,
    pub launcher_descriptor: &'a str,
    pub execute: bool,
    pub overwrite: bool,
    pub descriptor_exists: bool,
    pub runtime_release_gate: Option<&'a str>,
    pub runtime_release_ready: bool,
    pub source_file_count: usize,
    pub written_file_count: usize,
    pub manifest: &'a str,
    pub rollback_plan: &'a str,
    pub backup_dir: &'a str,
    pub blockers: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct StateBatchPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub indexed_validation: bool,
    pub states: &'a [String],
    pub owner: Option<&'a str>,
    pub controller: Option<&'a str>,
    pub resources: &'a [String],
    pub population: Option<&'a str>,
    pub victory_points: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct StateBatchApply<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub execute: bool,
    pub plan_schema_detected: bool,
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct ConsoleCommandHelp<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub text: &'a str,
    pub command: &'a str,
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct GameplayGuide<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'static str,
    pub route: &'a str,
    pub text: &'a str,
    pub steps: &'static [&'static str],
    pub rule: &'static str,
}
