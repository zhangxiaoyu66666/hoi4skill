//! Optional playtest evidence and release gates.
use crate::*;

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
        if let Some(row) = json::matching_object(text, "id", phase) {
            if let Some(ready) = json::top_field::<bool>(row, "ready") {
                return ready;
            }
            if json::top_field::<bool>(row, "ok") == Some(true) {
                return true;
            }
        }
        json::top_field::<String>(text, "phase_filter").as_deref() == Some(phase)
            && ["ok", "ready", "all_selected_ready"]
                .iter()
                .any(|key| json::top_field::<bool>(text, key) == Some(true))
    })
}

#[derive(serde::Serialize)]
pub struct RuntimePhaseStatus<'a> {
    pub phase: &'a str,
    pub ready: bool,
}

pub fn runtime_release_phase_status<'a>(
    required: &'a [String],
    reports: &[String],
) -> Vec<RuntimePhaseStatus<'a>> {
    required
        .iter()
        .map(|phase| RuntimePhaseStatus {
            phase,
            ready: runtime_release_phase_ready(phase, reports),
        })
        .collect()
}

pub fn runtime_release_phase_status_json(required: &[String], reports: &[String]) -> String {
    json::report_json(&runtime_release_phase_status(required, reports))
}

pub fn runtime_release_repair_commands() -> Vec<String> {
    vec![
        "hoi4skill validate <mod> --game-root <hoi4> --strict-code-index --output .hoi4skill/validation.json".to_string(),
        "hoi4skill runtime-error-regression --error-log <after/error.log> --baseline .hoi4skill/runtime_baseline.json --require-passed --output .hoi4skill/runtime_error_regression.json".to_string(),
        "hoi4skill runtime-evidence-gate --mod-root <mod> --game-root <hoi4> --transaction <transaction.json> --validation .hoi4skill/validation.json --error-regression .hoi4skill/runtime_error_regression.json --require-passed --output .hoi4skill/runtime_evidence_gate.json".to_string(),
        "hoi4skill validate-repair-context <mod> --game-root <hoi4> --request <literal-user-request> --output .hoi4skill/ai_repair_context.json".to_string(),
    ]
}

pub fn json_report_contains_marker(text: &str, marker: &str) -> bool {
    // Runtime checks also accept literal, non-JSON evidence markers.
    if !marker.trim_start().starts_with('"') {
        return text.contains(marker);
    }
    let Some(expected) = json::parse_status_json_value(marker) else {
        return false;
    };
    let Some(expected) = expected.as_object() else {
        return text.contains(marker);
    };
    let Ok(report) = serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
    else {
        return false;
    };
    expected
        .iter()
        .all(|(key, value)| report.get(key) == Some(value))
}
