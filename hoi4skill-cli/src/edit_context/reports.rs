//! Ordered v1 edit context reports.

#[derive(serde::Serialize)]
pub(super) struct RepairArtifact<'a> {
    pub name: &'a str,
    pub path: &'a str,
}

#[derive(serde::Serialize)]
pub(super) struct AiRepairBundle<'a> {
    pub schema: &'static str,
    pub status: &'static str,
    pub validation_ok: bool,
    pub mod_root: &'a str,
    pub game_root: &'a str,
    pub edit_context: &'a str,
    pub output_dir: &'a str,
    pub artifacts: &'a [RepairArtifact<'a>],
    pub next_commands: &'a [String],
}
