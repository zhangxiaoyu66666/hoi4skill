//! P21 UI/profile/cosmetic common-system plan gate.
//!
//! These systems affect polish more than core gameplay. The gate checks assets,
//! sprite registration, parent/template evidence, and visual/runtime smoke
//! requirements without pretending to generate complex UI logic.

use crate::*;

pub const UI_COSMETIC_COMMON_DIRS: &[&str] = &[
    "profile_backgrounds",
    "profile_pictures",
    "ribbons",
    "medals",
    "unit_medals",
    "map_modes",
    "focus_inlay_windows",
    "frontend",
];

pub fn ui_cosmetic_roots(
    target_root: &Path,
    parent_roots: &[PathBuf],
    game_root: Option<&Path>,
) -> Vec<(&'static str, PathBuf)> {
    let mut roots = vec![("target", target_root.to_path_buf())];
    for root in parent_roots {
        roots.push(("parent", root.clone()));
    }
    if let Some(root) = game_root {
        roots.push(("game", root.to_path_buf()));
    }
    roots
}

pub fn ui_cosmetic_template_evidence(
    roots: &[(&'static str, PathBuf)],
    common_dir: &str,
) -> EngineResult<Vec<String>> {
    let mut out = Vec::new();
    for (role, root) in roots {
        let dir = root.join("common").join(common_dir);
        if !dir.is_dir() {
            continue;
        }
        let count = collect_files(&dir)?
            .into_iter()
            .filter(|file| file.extension().and_then(OsStr::to_str) == Some("txt"))
            .count();
        if count > 0 {
            out.push(format!("{role}:common/{common_dir}:files={count}"));
        }
    }
    if out.is_empty() {
        out.push(format!("none:common/{common_dir}:files=0"));
    }
    Ok(out)
}

pub struct UiCosmeticAssetStatus {
    pub requested: String,
    pub resolved: Option<String>,
    pub exists: bool,
    pub extension: Option<String>,
}

pub fn ui_cosmetic_asset_status(
    roots: &[(&'static str, PathBuf)],
    asset: &str,
) -> EngineResult<UiCosmeticAssetStatus> {
    let path = PathBuf::from(asset);
    let candidates = if path.is_absolute() {
        vec![path]
    } else {
        roots.iter().map(|(_, root)| root.join(asset)).collect()
    };
    let resolved = candidates.into_iter().find(|path| path.is_file());
    let extension = resolved
        .as_ref()
        .unwrap_or(&PathBuf::from(asset))
        .extension()
        .and_then(OsStr::to_str)
        .map(|value| value.to_ascii_lowercase());
    Ok(UiCosmeticAssetStatus {
        requested: asset.to_string(),
        resolved: resolved.as_ref().map(|path| path.display().to_string()),
        exists: resolved.is_some(),
        extension,
    })
}

pub struct UiCosmeticReport<'a> {
    pub ok: bool,
    pub target_root: &'a Path,
    pub common_dir: &'a str,
    pub id: &'a str,
    pub asset_status: Option<&'a UiCosmeticAssetStatus>,
    pub sprite: Option<&'a str>,
    pub sprite_registered: Option<bool>,
    pub template_evidence: &'a [String],
    pub todos: &'a [String],
    pub blockers: &'a [String],
}

pub fn ui_cosmetic_plan_json(report: UiCosmeticReport<'_>) -> String {
    json::with_newline(json::report_object! {
        "asset" => json::embedded(&ui_cosmetic_asset_json(report.asset_status)),
        "blockers" => report.blockers,
        "common_dir" => report.common_dir,
        "id" => report.id,
        "ok" => report.ok,
        "rules" => [
            "P21 only registers resources, learns templates, and validates references",
            "missing template means TODO/plan only, no execute",
            "cosmetic risk must be visible in release gate but should not block core content generation",
        ],
        "schema" => "hoi4skill.ui_cosmetic_common_plan.v1",
        "sprite" => report.sprite,
        "sprite_registered" => report.sprite_registered,
        "status" => if report.ok { "ui_cosmetic_plan_ready" } else { "ui_cosmetic_plan_blocked" },
        "target_root" => report.target_root.to_string_lossy(),
        "template_evidence" => report.template_evidence,
        "todos" => report.todos,
        "visual_runtime_smoke" => [
            "gui-visual-smoke or gui-runtime-visual-probe for display changes".to_string(), "runtime-error-regression before release gate".to_string(), "release gate should warn but not block core content for cosmetic-only TODOs".to_string(),
        ],
    })
}

fn ui_cosmetic_asset_json(status: Option<&UiCosmeticAssetStatus>) -> String {
    let Some(status) = status else {
        return "null".to_string();
    };
    json::report_object! {
        "requested" => status.requested,
        "resolved" => status.resolved.as_deref(),
        "exists" => status.exists,
        "extension" => status.extension.as_deref(),
    }
}

pub fn sanitize_ui_cosmetic_file_stem(value: &str) -> String {
    let stem = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    if stem.is_empty() {
        "ui_cosmetic".to_string()
    } else {
        stem
    }
}

pub fn ui_cosmetic_skeleton(common_dir: &str, id: &str, sprite: &str, asset: &str) -> String {
    format!(
        "# Generated by hoi4skill P21 ui-cosmetic-common-apply.\n# common_dir = {common_dir}\n# id = {id}\n# sprite = {sprite}\n# asset = {asset}\n# This is an inert registration skeleton. Fill it from parent/game template evidence,\n# then run visual/runtime smoke and runtime-error-regression before release.\n"
    )
}

pub fn write_ui_cosmetic_transaction(
    write_plan: &[(String, PathBuf, String)],
) -> Result<Vec<String>, (String, Vec<PathBuf>)> {
    let mut changed = Vec::new();
    for (_, path, content) in write_plan {
        if let Some(parent) = path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                return Err((format!("create {}: {err}", parent.display()), changed));
            }
        }
        if let Err(err) = fs::write(path, content) {
            return Err((format!("write {}: {err}", path.display()), changed));
        }
        changed.push(path.clone());
    }
    Ok(changed
        .iter()
        .map(|path| path.display().to_string())
        .collect())
}

pub fn rollback_ui_cosmetic_files(changed: &[PathBuf]) -> Vec<String> {
    let mut blockers = Vec::new();
    for path in changed.iter().rev() {
        if let Err(err) = fs::remove_file(path) {
            blockers.push(format!("rollback remove {}: {err}", path.display()));
        }
    }
    blockers
}

pub fn ui_cosmetic_apply_json(
    input: &Path,
    ok: bool,
    common_dir: &str,
    id: &str,
    changed_files: &[String],
    blockers: &[String],
    rollback_blockers: &[String],
) -> String {
    json::with_newline(json::report_object! {
        "blockers" => blockers,
        "changed_files" => changed_files,
        "common_dir" => common_dir,
        "final_check" => "run gui-visual-smoke or gui-runtime-visual-probe plus runtime-error-regression after filling cosmetic skeletons",
        "id" => id,
        "input" => input.to_string_lossy(),
        "ok" => ok,
        "rollback_blockers" => rollback_blockers,
        "rollback_ok" => rollback_blockers.is_empty(),
        "schema" => "hoi4skill.ui_cosmetic_common_apply.v1",
        "status" => if ok { "ui_cosmetic_applied" } else { "ui_cosmetic_apply_blocked" },
        "transaction" => if ok { "committed_ui_cosmetic_skeleton_files" } else if changed_files.is_empty() { "not_started_no_files_changed" } else { "rollback_attempted" },
    })
}
