//! Ordered v1 runtime session reports.

#[derive(serde::Serialize)]
pub(super) struct Hoi4RuntimeSessionPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub mod_root: &'a str,
    pub game_root: &'a str,
    pub launcher_dir: &'a str,
    pub logs_dir: &'a str,
    pub hoi4_exe: &'a str,
    pub expected_logs: &'a [String],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub manual_steps: &'static [&'static str],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct LogEvidence {
    pub path: String,
    pub exists: bool,
    pub bytes: u64,
}

#[derive(serde::Serialize)]
pub(super) struct Hoi4RuntimeSessionRunner<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub input: &'a str,
    pub manual_confirmed: bool,
    pub logs_dir: &'a str,
    pub logs: &'a [LogEvidence],
    pub blocking_count: usize,
    pub blockers: &'a [String],
    pub next_commands: &'static [&'static str],
    pub rules: &'static [&'static str],
}
