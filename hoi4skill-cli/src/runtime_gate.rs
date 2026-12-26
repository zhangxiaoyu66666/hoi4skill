use crate::*;
mod reports;

pub(crate) fn cmd_runtime_error_baseline(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let error_log = normalize_path(&require_value(&map, "error-log")?)?;
    let text = try_read_utf8_lossy(&error_log)?;
    let raw = runtime_error_baseline(&text);
    let json = json::report_json(&reports::RuntimeErrorBaseline {
        schema: "hoi4skill.runtime_error_baseline.v1",
        ok: true,
        status: "baseline_ready",
        error_log: &error_log.to_string_lossy(),
        diagnostic_count: raw.len(),
        baseline_raw: &raw,
        rule: "baseline records existing diagnostics so regression checks can \
            report only new runtime errors",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_runtime_error_regression(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let error_log = normalize_path(&require_value(&map, "error-log")?)?;
    let baseline = normalize_path(&require_value(&map, "baseline")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let changed_files = runtime_changed_files(&map)?;
    let text = try_read_utf8_lossy(&error_log)?;
    let baseline_text = try_read_utf8_lossy(&baseline)?;
    let baseline_raw = json_string_array_field(&baseline_text, "baseline_raw");
    let diagnostics =
        runtime_error_regression(&text, &baseline_raw, mod_root.as_deref(), &changed_files);
    let ok = diagnostics.is_empty();
    let json = json::report_json(&reports::RuntimeErrorRegression {
        schema: "hoi4skill.runtime_error_regression.v1",
        ok,
        status: if ok {
            "no_runtime_regression"
        } else {
            "runtime_regression_found"
        },
        error_log: &error_log.to_string_lossy(),
        baseline: &baseline.to_string_lossy(),
        changed_files: &changed_files,
        new_diagnostic_count: diagnostics.len(),
        new_diagnostics: &diagnostics,
        rule: "runtime regression compares post-run error.log to baseline and \
            optionally narrows diagnostics to changed files",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(format!(
            "{} new runtime diagnostics",
            diagnostics.len()
        )));
    }
    Ok(())
}

pub(crate) fn cmd_playable_smoke_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let package = require_value(&map, "package")?;
    let json = json::report_json(&reports::PlayableSmokePlan {
        schema: "hoi4skill.playable_smoke_plan.v1",
        ok: true,
        status: "playable_smoke_plan_ready",
        mod_root: &mod_root.to_string_lossy(),
        game_root: &game_root.to_string_lossy(),
        package: &package,
        required_evidence: &[
            "validate --strict-code-index report",
            "runtime-error-baseline before launch",
            "runtime-error-regression after launch",
            "route-guide or package playtest report",
        ],
        next_commands: &[
            "hoi4skill validate <mod> --game-root <hoi4> --strict-code-index \
            --output validation.json",
            "hoi4skill runtime-error-baseline --error-log <before error.log> \
            --output baseline.json",
            "hoi4skill runtime-error-regression --error-log <after error.log> \
            --baseline baseline.json --require-passed --output regression.json",
        ],
        rule: "playable smoke is a plan only; final acceptance requires validation, \
            runtime regression, and route/playtest evidence",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_playable_acceptance_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let validation = read_optional_report(&map, "validation", validation_ready)?;
    let regression = read_optional_report(&map, "error-regression", regression_ready)?;
    let route = read_optional_report(&map, "route-guide", |text| {
        marked_ready(text, &report_status(text), &["route_ready"])
    })?;
    let mut blockers = Vec::new();
    if !validation {
        blockers.push("validation evidence is missing or not passing".to_string());
    }
    if !regression {
        blockers.push("runtime error regression evidence is missing or not passing".to_string());
    }
    if !route {
        blockers.push("route/playability evidence is missing or not passing".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::PlayableAcceptanceGate {
        schema: "hoi4skill.playable_acceptance_gate.v1",
        ok,
        status: if ok {
            "playable_acceptance_passed"
        } else {
            "blocked"
        },
        validation_ready: validation,
        runtime_regression_ready: regression,
        route_ready: route,
        blockers: &blockers,
        rule: "release/playable acceptance requires static validation plus runtime \
            error regression plus route or playtest evidence",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_runtime_evidence_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let transaction = value(&map, "transaction").map(normalize_path).transpose()?;
    let changed_files = runtime_evidence_changed_files(&map, transaction.as_deref())?;
    let validation = read_optional_report(&map, "validation", validation_ready)?;
    let regression = read_optional_report(&map, "error-regression", regression_ready)?;
    let (route, route_prewrite_only) = read_optional_report(&map, "route-guide", route_evidence)?;
    let map_runtime = read_optional_report(&map, "map-runtime", map_ready)?;
    let gui_runtime = read_optional_report(&map, "gui-runtime", gui_ready)?;
    let lanes = runtime_evidence_lanes(&changed_files);
    let requires_route = lanes.iter().any(|lane| {
        matches!(
            lane.as_str(),
            "focus" | "event" | "decision" | "on_action" | "scripted_effect"
        )
    });
    let requires_map = lanes
        .iter()
        .any(|lane| matches!(lane.as_str(), "map" | "history"));
    let requires_gui = lanes.iter().any(|lane| lane == "gui");
    let mut blockers = Vec::new();
    if mod_root.is_none() {
        blockers.push("runtime-evidence-gate requires --mod-root".to_string());
    }
    if game_root.is_none() {
        blockers.push("runtime-evidence-gate requires --game-root".to_string());
    }
    if !validation {
        blockers.push("validation evidence is missing or not passing".to_string());
    }
    if !regression {
        blockers.push("runtime error regression evidence is missing or not passing".to_string());
    }
    if requires_route && !route {
        blockers.push("route evidence is required for focus/event/decision changes".to_string());
    }
    if requires_map && !map_runtime {
        blockers.push("map runtime evidence is required for map/history/OOB changes".to_string());
    }
    if requires_gui && !gui_runtime {
        blockers.push("GUI runtime evidence is required for GUI changes".to_string());
    }
    if changed_files.is_empty() {
        blockers.push(
            "runtime-evidence-gate needs changed_files from --transaction or --changed".to_string(),
        );
    }
    let ok = blockers.is_empty();
    let status = if ok && route_prewrite_only {
        "prewrite_evidence_ready"
    } else if ok {
        "runtime_evidence_ready"
    } else {
        "blocked"
    };
    let report = json::report_json(&reports::RuntimeEvidenceGate {
        schema: "hoi4skill.runtime_evidence_gate.v1",
        ok,
        status,
        mod_root: mod_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        game_root: game_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        transaction: transaction
            .as_ref()
            .map(|path| path.to_string_lossy())
            .as_deref(),
        changed_files: &changed_files,
        lanes: &lanes,
        checks: reports::RuntimeEvidenceGateChecks {
            validation_ready: validation,
            runtime_regression_ready: regression,
            route_required: requires_route,
            route_ready: route,
            route_prewrite_only,
            map_runtime_required: requires_map,
            map_runtime_ready: map_runtime,
            gui_runtime_required: requires_gui,
            gui_runtime_ready: gui_runtime,
        },
        blockers: &blockers,
        next_commands: &runtime_evidence_next_commands(requires_route, requires_map, requires_gui),
        rule: "Do not claim playable acceptance from prewrite_evidence_ready; \
            transaction-route-plan is pre-write topology evidence and must be \
            followed by real route/runtime checks after writers apply.",
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_runtime_release_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let validation = read_optional_report(&map, "validation", validation_ready)?;
    let regression = read_optional_report(&map, "error-regression", regression_ready)?;
    let runtime_evidence = read_optional_report(&map, "runtime-evidence", |text| {
        marked_ready(
            text,
            &report_status(text),
            &["runtime_evidence_ready", "prewrite_evidence_ready"],
        )
    })?;
    let map_runtime = read_optional_report(&map, "map-runtime", map_ready)?;
    let gui_runtime = read_optional_report(&map, "gui-runtime", gui_ready)?;
    let loc_audit = read_optional_report(&map, "loc-audit", audit_ready)?;
    let gfx_audit = read_optional_report(&map, "gfx-audit", audit_ready)?;
    let required_phases = if map.flags.contains("require-p101-p108") {
        (101..=108).map(|id| format!("P{id}")).collect::<Vec<_>>()
    } else {
        repeated_values(&map, "require-phase")
            .into_iter()
            .map(|phase| phase.to_ascii_uppercase())
            .collect::<Vec<_>>()
    };
    let phase_reports = runtime_release_phase_reports(&map)?;
    let phase_status = runtime_release_phase_status(&required_phases, &phase_reports);
    let missing_phases = phase_status
        .iter()
        .filter(|item| !item.ready)
        .map(|item| item.phase)
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    if mod_root.is_none() {
        blockers.push("runtime-release-gate requires --mod-root".to_string());
    }
    if game_root.is_none() {
        blockers.push("runtime-release-gate requires --game-root".to_string());
    }
    if !validation {
        blockers.push("strict validation evidence is missing or not passing".to_string());
    }
    if !regression {
        blockers.push("runtime error regression evidence is missing or not passing".to_string());
    }
    if !runtime_evidence {
        blockers.push("runtime-evidence-gate report is missing or not passing".to_string());
    }
    if map.flags.contains("require-map-runtime") && !map_runtime {
        blockers.push("map-runtime-gate report is missing or not passing".to_string());
    }
    if map.flags.contains("require-gui-runtime") && !gui_runtime {
        blockers.push("GUI runtime report is missing or not passing".to_string());
    }
    if map.flags.contains("require-loc-audit") && !loc_audit {
        blockers.push("loc-audit report is missing or not passing".to_string());
    }
    if map.flags.contains("require-gfx-audit") && !gfx_audit {
        blockers.push("gfx-audit report is missing or not passing".to_string());
    }
    for phase in &missing_phases {
        blockers.push(format!("{phase} phase report is missing or not ready"));
    }
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::RuntimeReleaseGate {
        schema: "hoi4skill.runtime_release_gate.v1",
        ok,
        status: if ok {
            "runtime_release_ready"
        } else {
            "blocked"
        },
        mod_root: mod_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        game_root: game_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        checks: reports::RuntimeReleaseGateChecks {
            validation_ready: validation,
            runtime_error_regression_ready: regression,
            runtime_evidence_ready: runtime_evidence,
            map_runtime_required: map.flags.contains("require-map-runtime"),
            map_runtime_ready: map_runtime,
            gui_runtime_required: map.flags.contains("require-gui-runtime"),
            gui_runtime_ready: gui_runtime,
            loc_audit_required: map.flags.contains("require-loc-audit"),
            loc_audit_ready: loc_audit,
            gfx_audit_required: map.flags.contains("require-gfx-audit"),
            gfx_audit_ready: gfx_audit,
        },
        required_phases: &required_phases,
        phase_status: &phase_status,
        missing_phases: &missing_phases,
        blocker_count: blockers.len(),
        blockers: &blockers,
        repair_context_commands: &runtime_release_repair_commands(),
        release_gate_rule: "Release is blocked unless strict validation, runtime error \
            regression, runtime evidence, required lane runtime reports, and \
            required P-stage reports all pass.",
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn runtime_changed_files(map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut out = repeated_values(map, "changed")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    for file in repeated_values(map, "changed-file") {
        let text = try_read_utf8_lossy(&normalize_path(file)?)?;
        out.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string),
        );
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn runtime_evidence_changed_files(
    map: &ArgMap,
    transaction: Option<&Path>,
) -> EngineResult<Vec<String>> {
    let mut out = runtime_changed_files(map)?;
    if let Some(transaction) = transaction {
        let text = try_read_utf8_lossy(transaction)?;
        out.extend(json_string_array_field(&text, "changed_files"));
    }
    out.sort();
    out.dedup();
    Ok(out)
}

fn runtime_release_phase_reports(map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut reports = Vec::new();
    for key in ["phase-report", "phase", "report"] {
        for path in repeated_values(map, key) {
            reports.push(try_read_utf8_lossy(&normalize_path(path)?)?);
        }
    }
    Ok(reports)
}

fn read_optional_report<T: Default>(
    map: &ArgMap,
    key: &str,
    check: impl FnOnce(&str) -> T,
) -> EngineResult<T> {
    let Some(path) = value(map, key) else {
        return Ok(T::default());
    };
    let text = try_read_utf8_lossy(&normalize_path(path)?)?;
    Ok(check(&text))
}

fn validation_ready(text: &str) -> bool {
    let report = report_status(text);
    report.ok == Some(true) || report.status.as_deref() == Some("passed")
}

fn audit_ready(text: &str) -> bool {
    let report = report_status(text);
    report.ok == Some(true) || report.status.as_deref() == Some("ok")
}

// Some runtime tools also emit literal markers in plain-text evidence.
fn marked_ready(text: &str, report: &report_input::ReportStatus, markers: &[&str]) -> bool {
    if text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with(['{', '['])
    {
        report.ok == Some(true)
            || report
                .status
                .as_deref()
                .is_some_and(|status| markers.contains(&status))
    } else {
        markers.iter().any(|marker| text.contains(marker))
    }
}

fn regression_ready(text: &str) -> bool {
    marked_ready(text, &report_status(text), &["no_runtime_regression"])
}

fn map_ready(text: &str) -> bool {
    marked_ready(text, &report_status(text), &["map_runtime_gate_ready"])
}

fn gui_ready(text: &str) -> bool {
    #[derive(Default, serde::Deserialize)]
    struct GuiEvidence {
        ok: Option<bool>,
        runtime_evidence_ready: Option<bool>,
        playable_ready: Option<bool>,
    }
    let report: GuiEvidence = report_input::fields(text);
    report.ok == Some(true)
        || report.runtime_evidence_ready == Some(true)
        || report.playable_ready == Some(true)
}

fn route_evidence(text: &str) -> (bool, bool) {
    let report = report_status(text);
    let ready = marked_ready(
        text,
        &report,
        &["route_ready", "route_guide_ready", "route_plan_ready"],
    );
    let prewrite = report.schema.as_deref() == Some("hoi4skill.transaction_route_plan.v1");
    (ready, prewrite)
}
