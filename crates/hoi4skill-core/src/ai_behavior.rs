//! P20 AI behavior and balance audit.
//!
//! AI authoring is useful only when its references are real and its route
//! behavior can be compared with the player route. This command is a pre-writer
//! gate for focus/strategy/template/equipment/event-option AI work.

use crate::*;

pub fn validate_indexed_values(
    label: &str,
    values: &[String],
    index: &BTreeSet<String>,
    blockers: &mut Vec<String>,
) {
    for value in values {
        if !index.contains(value) {
            blockers.push(format!("{label} `{value}` is not indexed"));
        }
    }
}

pub fn route_diff_rows(player_route: &[String], ai_route: &[String]) -> Vec<String> {
    let player = player_route.iter().cloned().collect::<BTreeSet<_>>();
    let ai = ai_route.iter().cloned().collect::<BTreeSet<_>>();
    let mut rows = Vec::new();
    for focus in player.difference(&ai) {
        rows.push(format!("player_only:{focus}"));
    }
    for focus in ai.difference(&player) {
        rows.push(format!("ai_only:{focus}"));
    }
    for focus in player.intersection(&ai) {
        rows.push(format!("shared:{focus}"));
    }
    rows
}

#[derive(Default)]
pub struct AiChanceScan {
    pub file_count: usize,
    pub ai_chance_count: usize,
    pub invalid_count: usize,
    pub invalid_items: Vec<String>,
}

pub fn scan_ai_chance(root: &Path) -> EngineResult<AiChanceScan> {
    let mut scan = AiChanceScan::default();
    for relative in ["events", "common/decisions"] {
        let dir = root.join(relative);
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file.extension().and_then(OsStr::to_str) != Some("txt") {
                continue;
            }
            scan.file_count += 1;
            let text = try_read_utf8_lossy(&file)?;
            for value in assignment_values_in_text(&text, "ai_chance") {
                scan.ai_chance_count += 1;
                let value = value.trim();
                if value.starts_with('{') || value.parse::<i64>().is_ok() {
                    continue;
                }
                scan.invalid_count += 1;
                scan.invalid_items.push(relative_slash_path(root, &file));
            }
        }
    }
    Ok(scan)
}

pub struct AiBehaviorReport<'a> {
    pub ok: bool,
    pub game_root: &'a Path,
    pub mod_root: Option<&'a Path>,
    pub focuses: &'a [String],
    pub technologies: &'a [String],
    pub equipment: &'a [String],
    pub wargoal_types: &'a [String],
    pub target_tags: &'a [String],
    pub target_filter: Option<&'a str>,
    pub strategy_types: &'a [String],
    pub route_diff: &'a [String],
    pub ai_chance: &'a AiChanceScan,
    pub blockers: &'a [String],
}

pub fn ai_behavior_audit_json(report: AiBehaviorReport<'_>) -> String {
    json::with_newline(json::report_object! {
        "ai_chance" => json::embedded(&ai_chance_scan_json(report.ai_chance)),
        "blockers" => report.blockers,
        "equipment" => report.equipment,
        "focuses" => report.focuses,
        "game_root" => report.game_root.to_string_lossy(),
        "integration_commands" => [
            "hoi4skill route-blocker-audit --mod-root <mod> --target-event <event> --require-passed",
            "hoi4skill runtime-error-regression --error-log <error.log> --baseline <baseline.json> --mod-root <mod> --require-passed",
        ],
        "mod_root" => report .mod_root.map(|path| path.to_string_lossy()).as_deref(),
        "ok" => report.ok,
        "route_diff" => report.route_diff,
        "rules" => [
            "AI focus/strategy/template references must be indexed".to_string(), "route-generated AI preferences must not collapse into a fixed tag shortcut".to_string(), "event and decision ai_chance must remain visible to route/blocker review".to_string(),
        ],
        "schema" => "hoi4skill.ai_behavior_audit.v1",
        "status" => if report.ok { "ai_behavior_audit_ready" } else { "ai_behavior_audit_blocked" },
        "strategy_types" => report.strategy_types,
        "target_filter" => report.target_filter,
        "target_tags" => report.target_tags,
        "technologies" => report.technologies,
        "wargoal_types" => report.wargoal_types,
    })
}

fn ai_chance_scan_json(scan: &AiChanceScan) -> String {
    json::report_object! {
        "file_count" => scan.file_count,
        "ai_chance_count" => scan.ai_chance_count,
        "invalid_count" => scan.invalid_count,
        "invalid_items" => scan.invalid_items,
    }
}

pub struct AiBehaviorSkeleton<'a> {
    pub prefix: &'a str,
    pub focuses: &'a [String],
    pub technologies: &'a [String],
    pub equipment: &'a [String],
    pub wargoal_types: &'a [String],
    pub target_tags: &'a [String],
    pub strategy_types: &'a [String],
    pub route_diff: &'a [String],
}

pub fn ai_behavior_skeleton_files(input: AiBehaviorSkeleton<'_>) -> Vec<(String, String)> {
    let stem = sanitize_ai_behavior_file_stem(input.prefix);
    vec![
        (
            format!("common/ai_strategy/{stem}_ai_strategy.txt"),
            ai_strategy_skeleton(&stem, &input),
        ),
        (
            format!("common/ai_strategy_plans/{stem}_ai_strategy_plan.txt"),
            ai_strategy_plan_skeleton(&stem, &input),
        ),
        (
            format!("common/ai_focuses/{stem}_ai_focuses.txt"),
            ai_focuses_skeleton(&stem, &input),
        ),
        (
            format!("common/ai_templates/{stem}_ai_templates.txt"),
            ai_templates_skeleton(&stem, &input),
        ),
    ]
}

fn ai_strategy_skeleton(stem: &str, input: &AiBehaviorSkeleton<'_>) -> String {
    format!(
        "# Generated by hoi4skill P20 ai-behavior-apply.\n# prefix = {stem}\n# strategy_types = {}\n# target_tags = {}\n# target_filter must stay in the audited route context; do not replace it with a fixed shortcut.\n# wargoal_types = {}\n",
        input.strategy_types.join(", "),
        input.target_tags.join(", "),
        input.wargoal_types.join(", ")
    )
}

fn ai_strategy_plan_skeleton(stem: &str, input: &AiBehaviorSkeleton<'_>) -> String {
    format!(
        "# Generated by hoi4skill P20 ai-behavior-apply.\n# plan_id = {stem}_plan\n# route_diff = {}\n# technologies = {}\n# Fill with schema-specific AI strategy plan entries only after route-blocker-audit passes.\n",
        input.route_diff.join(", "),
        input.technologies.join(", ")
    )
}

fn ai_focuses_skeleton(stem: &str, input: &AiBehaviorSkeleton<'_>) -> String {
    format!(
        "# Generated by hoi4skill P20 ai-behavior-apply.\n# focus_preference_set = {stem}\n# indexed_focuses = {}\n# Keep player_only/ai_only differences visible in review; do not hide route divergence.\n",
        input.focuses.join(", ")
    )
}

fn ai_templates_skeleton(stem: &str, input: &AiBehaviorSkeleton<'_>) -> String {
    format!(
        "# Generated by hoi4skill P20 ai-behavior-apply.\n# template_set = {stem}\n# indexed_equipment = {}\n# Fill division/template details only from indexed unit and equipment evidence.\n",
        input.equipment.join(", ")
    )
}

fn sanitize_ai_behavior_file_stem(value: &str) -> String {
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
        "ai_behavior".to_string()
    } else {
        stem
    }
}

pub fn write_ai_behavior_transaction(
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

pub fn rollback_ai_behavior_files(changed: &[PathBuf]) -> Vec<String> {
    let mut blockers = Vec::new();
    for path in changed.iter().rev() {
        if let Err(err) = fs::remove_file(path) {
            blockers.push(format!("rollback remove {}: {err}", path.display()));
        }
    }
    blockers
}

pub fn ai_behavior_apply_json(
    input: &Path,
    ok: bool,
    prefix: &str,
    changed_files: &[String],
    blockers: &[String],
    rollback_blockers: &[String],
) -> String {
    json::with_newline(json::report_object! {
        "blockers" => blockers,
        "changed_files" => changed_files,
        "final_check" => "run route-blocker-audit, validate --strict-code-index, and runtime-error-regression after filling AI behavior skeletons",
        "input" => input.to_string_lossy(),
        "ok" => ok,
        "prefix" => prefix,
        "rollback_blockers" => rollback_blockers,
        "rollback_ok" => rollback_blockers.is_empty(),
        "schema" => "hoi4skill.ai_behavior_apply.v1",
        "status" => if ok { "ai_behavior_applied" } else { "ai_behavior_apply_blocked" },
        "transaction" => if ok { "committed_ai_behavior_skeleton_files" } else if changed_files.is_empty() { "not_started_no_files_changed" } else { "rollback_attempted" },
    })
}
