use crate::*;
mod reports;

pub(crate) fn cmd_parent_mod_diff_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let target = required_root_value(&map, "mod-root")?;
    let parent = required_root_value(&map, "mod-path")?;
    let changed = require_value(&map, "changed")?;
    let target_file = target.join(changed.replace('/', "\\"));
    let parent_file = parent.join(changed.replace('/', "\\"));
    let target_exists = target_file.exists();
    let parent_exists = parent_file.exists();
    let target_hash = target_exists
        .then(|| file_hash_hex(&target_file))
        .transpose()?;
    let parent_hash = parent_exists
        .then(|| file_hash_hex(&parent_file))
        .transpose()?;
    let relation = if target_exists && parent_exists {
        if target_hash == parent_hash {
            "same_as_parent"
        } else {
            "overrides_parent"
        }
    } else if target_exists {
        "target_only"
    } else if parent_exists {
        "parent_only"
    } else {
        "missing_both"
    };
    let blockers = if target_exists {
        Vec::new()
    } else {
        vec![format!("target changed file `{changed}` does not exist")]
    };
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::ParentModDiffPlan {
        schema: "hoi4skill.parent_mod_diff_plan.v1",
        ok,
        status: if ok { "parent_diff_ready" } else { "blocked" },
        changed: &changed,
        relation,
        target_file: &target_file.to_string_lossy(),
        parent_file: &parent_file.to_string_lossy(),
        target_hash: target_hash.as_deref(),
        parent_hash: parent_hash.as_deref(),
        recommended_refresh: std::slice::from_ref(&changed),
        blockers: &blockers,
        rule: "parent-mod edits compare same relative paths and refresh only \
            affected templates/files",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_override_risk_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let target = required_root_value(&map, "mod-root")?;
    let parent = required_root_value(&map, "mod-path")?;
    let target_files = indexed_text_files(&target)?;
    let parent_files = indexed_text_files(&parent)?;
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let mut overlap_count = 0;
    let mut rows = Vec::new();
    // indexed_text_files already sorts the paths. Keep only the requested
    // evidence but still report read failures beyond the displayed page.
    for file in &target_files {
        if parent_files.binary_search(file).is_err() {
            continue;
        }
        overlap_count += 1;
        let relative = file.replace('/', "\\");
        let target_hash = file_hash_hex(&target.join(&relative))?;
        let parent_hash = file_hash_hex(&parent.join(&relative))?;
        if rows.len() < max_items {
            rows.push(reports::FileOverlap {
                file,
                same: target_hash == parent_hash,
                target_hash,
                parent_hash,
            });
        }
    }
    let json = json::report_json(&reports::OverrideRiskAudit {
        schema: "hoi4skill.override_risk_audit.v1",
        ok: true,
        status: if overlap_count == 0 {
            "no_overrides_found"
        } else {
            "override_risk_reported"
        },
        target_file_count: target_files.len(),
        parent_file_count: parent_files.len(),
        overlap_count,
        overlaps: &rows,
        rule: "same relative-path files are override risks; inspect hash changes \
            before letting AI rewrite inherited systems",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_dependency_freshness_check(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let target = required_root_value(&map, "mod-root")?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let parents = repeated_values(&map, "mod-path")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if parents.is_empty() {
        return Err(EngineError::Analysis("missing --mod-path".to_string()));
    }
    let roots = game_root
        .iter()
        .map(|root| ("game", root))
        .chain(parents.iter().map(|root| ("parent_mod", root)))
        .chain(std::iter::once(("target_mod", &target)));
    let rows = roots
        .map(|(kind, root)| {
            let hash = root_fingerprint(root).unwrap_or_else(|_| "missing".to_string());
            reports::RootFingerprint {
                kind,
                root: root.to_string_lossy(),
                fingerprint: hash,
            }
        })
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::DependencyFreshnessCheck {
        schema: "hoi4skill.dependency_freshness_check.v1",
        ok: true,
        status: "freshness_snapshot_ready",
        root_count: rows.len(),
        roots: &rows,
        recommended_refresh: &[
            "knowledge-base-refresh --incremental --previous <old> with only \
            changed roots/files",
        ],
        rule: "freshness checks produce fingerprints for incremental comparison; do \
            not rebuild all templates when only a subset changed",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_stale_template_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let knowledge = normalize_path(&require_value(&map, "knowledge")?)?;
    let text = try_read_utf8_lossy(&knowledge)?;
    let stale_markers = [
        "\"change\": \"changed\"",
        "\"stale\": true",
        "parent_hash_changed",
    ];
    let stale = stale_markers.iter().any(|marker| text.contains(marker));
    let json = json::report_json(&reports::StaleTemplateAudit {
        schema: "hoi4skill.stale_template_audit.v1",
        ok: !stale,
        status: if stale {
            "stale_templates_detected"
        } else {
            "templates_current"
        },
        knowledge: &knowledge.to_string_lossy(),
        stale_detected: stale,
        refresh_scope: &["refresh only changed file hashes and their related templates"],
        rule: "AI must not reuse stale parent-mod templates after dependency \
            fingerprints change",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && stale {
        return Err(EngineError::Analysis(
            "stale templates detected".to_string(),
        ));
    }
    Ok(())
}

fn required_root_value(map: &ArgMap, key: &str) -> EngineResult<PathBuf> {
    normalize_path(&require_value(map, key)?)
}
