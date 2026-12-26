//! Ordered v1 work package ops reports.
use super::ProductionEvidenceStep;

#[derive(serde::Serialize)]
pub(super) struct LargeModProductionEvidenceRefreshDependencyMode<'a> {
    pub explicit_dependency_count: usize,
    pub auto_mod_paths: bool,
    pub resolve_dependencies: bool,
    pub launcher_dir: Option<&'a str>,
}

#[derive(serde::Serialize)]
pub(super) struct LargeModProductionEvidenceRefresh<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub semiauto_ready: bool,
    pub release_ready: bool,
    pub r#mod: &'a str,
    pub acronym: &'a str,
    pub mod_root: &'a str,
    pub blueprint: &'a str,
    pub dependency_mode: LargeModProductionEvidenceRefreshDependencyMode<'a>,
    pub changed_source_count: usize,
    pub changed_file_count: usize,
    pub changed_files: &'a [String],
    pub step_count: usize,
    pub failed_step_count: usize,
    pub production_blocking_count: Option<usize>,
    pub steps: &'a [ProductionEvidenceStep<'a>],
    pub next_commands: &'a [String],
    pub stop_conditions: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct LargeModPackageContextRefresh<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub context_ready: bool,
    pub r#mod: &'a str,
    pub acronym: &'a str,
    pub mod_root: &'a str,
    pub blueprint: &'a str,
    pub selected_package_count: usize,
    pub generated_count: usize,
    pub entries: &'a [ContextEntry<'a>],
    pub next_commands: &'a [String],
    pub stop_conditions: &'a [String],
}

#[derive(serde::Serialize)]
pub(super) struct ContextEntry<'a> {
    pub package: &'a str,
    pub ok: bool,
    pub context: String,
    pub manifest: String,
    pub error: Option<String>,
}
