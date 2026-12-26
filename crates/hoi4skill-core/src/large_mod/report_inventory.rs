//! Read the top-level report directory once per request. Each command still
//! selects its own evidence, including different work-package run artifacts.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LargeModReportScope {
    Status,
    Release,
    FixQueue,
    Playtest,
    RunSummary,
}

const STATUS: &[&str] = &[
    "mod_index.json",
    "ownership_map.json",
    "dependency_graph.json",
    "mod_dependencies.json",
    "dependency_resolution.json",
    "resolved_dependencies.json",
    "mod_knowledge.json",
    "knowledge_base.json",
    "loc_audit.json",
    "text_alignment.json",
    "loc_sync.json",
    "loc_token_check.json",
    "localisation_token_check.json",
    "translation_apply.json",
    "ai_repair_context.json",
    "validation_repair_context.json",
    "repair_context.json",
    "ai_context_contract.json",
    "context_contract.json",
    "placeholder_plan.json",
    "author_placeholder_plan.json",
    "gfx_register.json",
    "gfx_registration.json",
    "gfx_report.json",
    "register_gfx_icons.json",
    "intent.json",
    "intent_compile.json",
    "compile_intent.json",
    "dynamic_modifier_change_plan.json",
    "event_cards.json",
    "feature_cards.json",
    "focus_layout.json",
    "gfx_audit.json",
    "logic_audit.json",
    "error_log_report.json",
    "error_log.json",
    "validation.json",
    "runtime_evidence.json",
    "runtime_evidence_gate.json",
    "merge_gate.json",
    "regression_gate.json",
    "playtest_gate.json",
    "capability_audit.json",
    "content_audit.json",
    "work_package_status.json",
    "readiness.json",
];
const REPAIR: &[&str] = &[
    "repair_bundle.json",
    "ai_repair_context.json",
    "validation_repair_context.json",
    "repair_context.json",
    "validation.json",
    "logic_audit.json",
    "loc_audit.json",
    "gfx_audit.json",
    "boundary.json",
    "error_log_report.json",
];

fn release_report(name: &str) -> bool {
    name.starts_with("boundary_")
        || name.starts_with("status_")
        || name.starts_with("plan_")
        || name.starts_with("author_intent_")
        || name.starts_with("apply_focus_")
        || name.starts_with("apply_events_")
        || name.starts_with("apply_features_")
        || name.starts_with("compile_intent_")
        || name.starts_with("ingest_")
        || name.starts_with("dynamic_modifier_change_plan_")
        || name.starts_with("event_cards_")
        || name.starts_with("feature_cards_")
        || name.starts_with("focus_layout_")
        || name.starts_with("ai_output_insurance_")
        || name.starts_with("placeholder_plan_")
        || name.starts_with("author_placeholder_plan_")
        || name.starts_with("translation_apply_")
        || is_gfx_registration_report_name(name)
}

fn fix_queue_report(name: &str) -> bool {
    name.starts_with("validation_")
        || name.starts_with("error_log_")
        || name.starts_with("playtest_")
        || name.starts_with("merge_gate_")
        || name.starts_with("review_")
        || matches!(
            name,
            "validation.json"
                | "error_log.json"
                | "error_log_report.json"
                | "loc_audit.json"
                | "loc_sync.json"
                | "gfx_audit.json"
                | "logic_audit.json"
                | "playtest_gate.json"
                | "merge_gate.json"
                | "release_gate.json"
        )
}

fn add_existing(paths: &mut Vec<PathBuf>, dir: &Path, names: &[&str]) {
    paths.extend(
        names
            .iter()
            .map(|name| dir.join(name))
            .filter(|p| p.exists()),
    );
}

pub fn collect_large_mod_reports(
    root: &Path,
    scope: LargeModReportScope,
) -> EngineResult<Vec<PathBuf>> {
    use LargeModReportScope::*;
    let dir = root.join(".hoi4skill");
    let mut paths = Vec::new();
    if !dir.is_dir() {
        return Ok(paths);
    }
    let include_status = matches!(scope, Status | Release | FixQueue);
    if include_status {
        // Direct lookups also honor case-insensitive filesystems.
        add_existing(&mut paths, &dir, STATUS);
        add_existing(&mut paths, &dir.join("repair_bundle"), REPAIR);
    }
    let read_error = |e| format!("read {}: {e}", dir.display());
    for entry in fs::read_dir(&dir).map_err(read_error)? {
        let path = entry.map_err(read_error)?.path();
        let Some(name) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        if name.starts_with("repair_bundle") && path.is_dir() {
            if scope == RunSummary {
                add_existing(&mut paths, &path, &["repair_bundle.json"]);
            } else if include_status && name != "repair_bundle" {
                add_existing(&mut paths, &path, REPAIR);
            }
        }
        if scope == RunSummary && name == "work_package_runs" {
            paths.extend(collect_run_reports(&path, true)?);
        }
        if path.extension() != Some(OsStr::new("json")) {
            continue;
        }
        let include = match scope {
            Status => false,
            Release => release_report(name),
            FixQueue => release_report(name) || fix_queue_report(name),
            Playtest => name.starts_with("playtest_"),
            RunSummary => {
                (name.starts_with("run_queue")
                    || matches!(
                        name,
                        "playtest_gate.json"
                            | "release_gate.json"
                            | "fix_queue.json"
                            | "repair_cycle.json"
                    ))
                    && path.is_file()
            }
        };
        if include {
            paths.push(path);
        }
    }
    if matches!(scope, Release | FixQueue) {
        paths.extend(collect_work_package_run_execution_reports(root)?);
    }
    paths.sort_unstable();
    paths.dedup();
    Ok(paths)
}

pub fn collect_work_package_run_execution_reports(root: &Path) -> EngineResult<Vec<PathBuf>> {
    let runs_dir = root.join(".hoi4skill").join("work_package_runs");
    collect_run_reports(&runs_dir, false)
}

fn collect_run_reports(runs_dir: &Path, summary_only: bool) -> EngineResult<Vec<PathBuf>> {
    if !runs_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(runs_dir).map_err(|e| format!("read {}: {e}", runs_dir.display()))? {
        let entry = entry.map_err(|e| format!("read {}: {e}", runs_dir.display()))?;
        let path = entry.path();
        let report = path.join("execution_report.json");
        if summary_only {
            if report.exists() {
                paths.push(report);
            }
            continue;
        }
        if !path.is_dir() {
            continue;
        }
        if report.is_file() {
            paths.push(report);
        }
        let ingest_report = path.join("ingest_report.json");
        if ingest_report.is_file() {
            paths.push(ingest_report);
        }
        let execution_dir = path.join("execution");
        if execution_dir.is_dir() {
            for name in [
                "apply_focus_layout.json",
                "apply_event_cards.json",
                "apply_feature_cards.json",
                "dynamic_modifier_change_plan.json",
                "placeholder_plan.json",
                "translation_apply.json",
            ] {
                let report_path = execution_dir.join(name);
                if report_path.is_file() {
                    paths.push(report_path);
                }
            }
        }
    }
    Ok(paths)
}
