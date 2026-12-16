//! P15 runtime error-log regression and playable acceptance gates.

use crate::*;

/// Raw lines in CLI baseline order, including repeated diagnostics.
pub fn runtime_error_baseline(text: &str) -> Vec<String> {
    analyze_error_log(text, None)
        .into_iter()
        .map(|d| d.raw)
        .collect()
}

/// Compare post-run text against a baseline. An empty changed list includes all paths.
pub fn runtime_error_regression(
    text: &str,
    baseline_raw: &[String],
    mod_root: Option<&Path>,
    changed: &[String],
) -> Vec<ErrorLogDiagnostic> {
    let baseline = baseline_raw.iter().collect::<BTreeSet<_>>();
    let mut diagnostics = analyze_error_log(text, mod_root);
    diagnostics.retain(|d| {
        !baseline.contains(&d.raw)
            && (changed.is_empty() || diagnostic_runtime_touches_changed(d, changed))
    });
    diagnostics
}

pub fn runtime_evidence_lanes(changed_files: &[String]) -> Vec<String> {
    let mut lanes = BTreeSet::new();
    for file in changed_files {
        let normalized = file.replace('\\', "/").to_ascii_lowercase();
        let lane = if normalized.starts_with("common/national_focus/") {
            "focus"
        } else if normalized.starts_with("events/") {
            "event"
        } else if normalized.starts_with("common/decisions/") {
            "decision"
        } else if normalized.starts_with("common/ideas/") {
            "idea"
        } else if normalized.starts_with("common/on_actions/") {
            "on_action"
        } else if normalized.starts_with("common/scripted_effects/") {
            "scripted_effect"
        } else if normalized.starts_with("gfx/")
            || normalized.ends_with(".gfx")
            || normalized.contains("sprite")
            || normalized.contains("flag")
        {
            "asset"
        } else if normalized.starts_with("interface/")
            || normalized.starts_with("common/scripted_guis/")
            || normalized.ends_with(".gui")
        {
            "gui"
        } else if normalized.starts_with("map/") {
            "map"
        } else if normalized.starts_with("history/") {
            "history"
        } else if normalized.starts_with("localisation/") || normalized.starts_with("localization/")
        {
            "localisation"
        } else {
            "content"
        };
        lanes.insert(lane.to_string());
    }
    lanes.into_iter().collect()
}

pub fn runtime_evidence_next_commands(
    requires_route: bool,
    requires_map: bool,
    requires_gui: bool,
) -> Vec<String> {
    let mut commands = vec![
        "hoi4skill validate <mod> --game-root <hoi4> --strict-code-index --output .hoi4skill/validation.json".to_string(),
        "hoi4skill runtime-error-regression --error-log <after/error.log> --baseline .hoi4skill/runtime_baseline.json --require-passed --output .hoi4skill/runtime_error_regression.json".to_string(),
    ];
    if requires_route {
        commands.push("hoi4skill route-blocker-audit --mod-root <mod> --target-event <event> --require-passed --output .hoi4skill/route_blockers.json".to_string());
    }
    if requires_map {
        commands.push("hoi4skill map-runtime-gate --error-log <error.log> --map-log <map.log> --baseline <baseline> --require-passed --output .hoi4skill/map_runtime_gate.json".to_string());
    }
    if requires_gui {
        commands.push("hoi4skill gui-runtime-evidence-contract --mod-root <mod> --require-passed --output .hoi4skill/gui_runtime_evidence_contract.json".to_string());
    }
    commands
}

pub fn runtime_release_missing_phases(required: &[String], reports: &[String]) -> Vec<String> {
    required
        .iter()
        .filter(|phase| !runtime_release_phase_ready(phase, reports))
        .cloned()
        .collect()
}

fn runtime_release_phase_ready(phase: &str, reports: &[String]) -> bool {
    reports.iter().any(|text| {
        (json_report_contains_marker(text, &format!("\"phase_filter\": \"{phase}\""))
            || json_report_contains_marker(text, &format!("\"id\": \"{phase}\"")))
            && (json_report_contains_marker(text, "\"ok\": true")
                || json_report_contains_marker(text, "\"ready\": true")
                || json_report_contains_marker(text, "\"all_selected_ready\": true"))
    })
}

pub fn runtime_release_phase_status_json(required: &[String], reports: &[String]) -> String {
    let rows = required
        .iter()
        .map(|phase| {
            format!(
                "{{\"phase\": {}, \"ready\": {}}}",
                json_str(phase),
                json_bool(runtime_release_phase_ready(phase, reports))
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", rows.join(", "))
}

pub fn runtime_release_repair_commands() -> Vec<String> {
    vec![
        "hoi4skill validate <mod> --game-root <hoi4> --strict-code-index --output .hoi4skill/validation.json".to_string(),
        "hoi4skill runtime-error-regression --error-log <after/error.log> --baseline .hoi4skill/runtime_baseline.json --require-passed --output .hoi4skill/runtime_error_regression.json".to_string(),
        "hoi4skill runtime-evidence-gate --mod-root <mod> --game-root <hoi4> --transaction <transaction.json> --validation .hoi4skill/validation.json --error-regression .hoi4skill/runtime_error_regression.json --require-passed --output .hoi4skill/runtime_evidence_gate.json".to_string(),
        "hoi4skill validate-repair-context <mod> --game-root <hoi4> --request <literal-user-request> --output .hoi4skill/ai_repair_context.json".to_string(),
    ]
}

pub fn diagnostic_runtime_touches_changed(
    diagnostic: &ErrorLogDiagnostic,
    changed_files: &[String],
) -> bool {
    let haystack = format!(
        "{}\n{}\n{}",
        diagnostic.raw,
        diagnostic.file.as_deref().unwrap_or(""),
        diagnostic.resolved_file.as_deref().unwrap_or("")
    )
    .replace('\\', "/")
    .to_ascii_lowercase();
    changed_files.iter().any(|file| {
        let file = file.replace('\\', "/").to_ascii_lowercase();
        haystack.contains(&file)
    })
}

pub fn json_report_contains_marker(text: &str, marker: &str) -> bool {
    if text.contains(marker) {
        return true;
    }
    let compact_text = text
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    let compact_marker = marker
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    compact_text.contains(&compact_marker)
}

pub fn json_string_array_field(text: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{key}\"");
    let Some(start) = text.find(&needle) else {
        return Vec::new();
    };
    let Some(array_start_rel) = text[start..].find('[') else {
        return Vec::new();
    };
    let mut values = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    let mut current = String::new();
    for ch in text[start + array_start_rel + 1..].chars() {
        if in_string {
            if escaped {
                current.push(match ch {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '"' => '"',
                    '\\' => '\\',
                    other => other,
                });
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                values.push(current.clone());
                current.clear();
                in_string = false;
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            in_string = true;
        } else if ch == ']' {
            break;
        }
    }
    values
}
