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
) -> Result<Vec<String>, String> {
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
) -> Result<UiCosmeticAssetStatus, String> {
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
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.ui_cosmetic_common_plan.v1"),
    );
    map.insert("ok".to_string(), json_bool(report.ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if report.ok {
            "ui_cosmetic_plan_ready"
        } else {
            "ui_cosmetic_plan_blocked"
        }),
    );
    map.insert("common_dir".to_string(), json_str(report.common_dir));
    map.insert("id".to_string(), json_str(report.id));
    map.insert(
        "target_root".to_string(),
        json_str(&report.target_root.display().to_string()),
    );
    map.insert(
        "template_evidence".to_string(),
        json_array(report.template_evidence),
    );
    map.insert(
        "asset".to_string(),
        ui_cosmetic_asset_json(report.asset_status),
    );
    map.insert("sprite".to_string(), json_optional_str(report.sprite));
    map.insert(
        "sprite_registered".to_string(),
        json_optional_bool(report.sprite_registered),
    );
    map.insert(
        "visual_runtime_smoke".to_string(),
        json_array(&[
            "gui-visual-smoke or gui-runtime-visual-probe for display changes".to_string(),
            "runtime-error-regression before release gate".to_string(),
            "release gate should warn but not block core content for cosmetic-only TODOs"
                .to_string(),
        ]),
    );
    map.insert("todos".to_string(), json_array(report.todos));
    map.insert("blockers".to_string(), json_array(report.blockers));
    map.insert(
        "rules".to_string(),
        json_array(&[
            "P21 only registers resources, learns templates, and validates references".to_string(),
            "missing template means TODO/plan only, no execute".to_string(),
            "cosmetic risk must be visible in release gate but should not block core content generation".to_string(),
        ]),
    );
    json_raw_object(&map) + "\n"
}

fn ui_cosmetic_asset_json(status: Option<&UiCosmeticAssetStatus>) -> String {
    let Some(status) = status else {
        return "null".to_string();
    };
    format!(
        "{{\"requested\": {}, \"resolved\": {}, \"exists\": {}, \"extension\": {}}}",
        json_str(&status.requested),
        json_optional_str(status.resolved.as_deref()),
        json_bool(status.exists),
        json_optional_str(status.extension.as_deref())
    )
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
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.ui_cosmetic_common_apply.v1"),
    );
    map.insert("ok".to_string(), json_bool(ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if ok {
            "ui_cosmetic_applied"
        } else {
            "ui_cosmetic_apply_blocked"
        }),
    );
    map.insert("input".to_string(), json_str(&input.display().to_string()));
    map.insert("common_dir".to_string(), json_str(common_dir));
    map.insert("id".to_string(), json_str(id));
    map.insert(
        "transaction".to_string(),
        json_str(if ok {
            "committed_ui_cosmetic_skeleton_files"
        } else if changed_files.is_empty() {
            "not_started_no_files_changed"
        } else {
            "rollback_attempted"
        }),
    );
    map.insert("changed_files".to_string(), json_array(changed_files));
    map.insert(
        "rollback_ok".to_string(),
        json_bool(rollback_blockers.is_empty()).to_string(),
    );
    map.insert(
        "rollback_blockers".to_string(),
        json_array(rollback_blockers),
    );
    map.insert("blockers".to_string(), json_array(blockers));
    map.insert(
        "final_check".to_string(),
        json_str("run gui-visual-smoke or gui-runtime-visual-probe plus runtime-error-regression after filling cosmetic skeletons"),
    );
    json_raw_object(&map) + "\n"
}
