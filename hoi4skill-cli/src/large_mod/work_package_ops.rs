#[allow(unused_imports)]
use super::*;

pub(super) fn run_work_packages_entry_json(
    package: &WorkPackage,
    state: &WorkPackageStartState,
    status: &str,
    command: Option<&str>,
    error: Option<&str>,
    mod_root: &Path,
) -> String {
    let output_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join(&package.id);
    format!(
        "    {{\"id\": {}, \"kind\": {}, \"title\": {}, \"state\": {}, \"status\": {}, \"blocked_by\": {}, \"output_dir\": {}, \"command\": {}, \"error\": {}}}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&state.state),
        json_str(status),
        json_array(&state.blocked_by),
        json_str(&output_dir.display().to_string()),
        json_optional_str(command),
        json_optional_str(error),
    )
}

pub(super) fn run_work_packages_stop_conditions() -> Vec<String> {
    vec![
        "Do not execute blocked packages unless --allow-blocked is explicitly passed to the single-package command after reviewing dependencies.".to_string(),
        "Do not treat a queue manifest with failed_count > 0 as release evidence.".to_string(),
        "Batch execution is still package-scoped; each package must keep its own changed-file, handoff, playtest, and release-gate evidence.".to_string(),
    ]
}

pub(super) struct LargeModCapabilityRequirement {
    pub(super) id: &'static str,
    pub(super) input_file: &'static str,
    pub(super) lane_marker: &'static str,
    pub(super) writer_marker: &'static str,
    pub(super) final_gate_marker: &'static str,
}

pub(super) fn large_mod_capability_requirements() -> &'static [LargeModCapabilityRequirement] {
    &[
        LargeModCapabilityRequirement {
            id: "national_focus",
            input_file: "focus_layout.txt",
            lane_marker: "\"national_focus\"",
            writer_marker: "apply-focus-layout",
            final_gate_marker: "--final-check",
        },
        LargeModCapabilityRequirement {
            id: "event_chain",
            input_file: "event_cards.txt",
            lane_marker: "\"event_chain\"",
            writer_marker: "apply-event-cards",
            final_gate_marker: "--final-check",
        },
        LargeModCapabilityRequirement {
            id: "decisions",
            input_file: "feature_cards.txt",
            lane_marker: "\"decisions\"",
            writer_marker: "apply-feature-cards",
            final_gate_marker: "--final-check",
        },
        LargeModCapabilityRequirement {
            id: "national_spirits",
            input_file: "intent.txt",
            lane_marker: "\"national_spirits\"",
            writer_marker: "author-intent",
            final_gate_marker: "add_ideas/remove_ideas/swap_ideas",
        },
        LargeModCapabilityRequirement {
            id: "dynamic_modifiers",
            input_file: "dynamic_modifier_intent.txt",
            lane_marker: "\"dynamic_modifiers\"",
            writer_marker: "plan-dynamic-modifier-change",
            final_gate_marker: "scripted_effect protocol",
        },
        LargeModCapabilityRequirement {
            id: "localisation",
            input_file: "localisation_placeholders.txt",
            lane_marker: "\"localisation\"",
            writer_marker: "author-placeholder-plan",
            final_gate_marker: "check-text-alignment",
        },
    ]
}

pub(super) fn large_mod_capability_audit_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    selected: &[&WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    require_style_context: bool,
) -> Result<String, String> {
    let mut ready_packages = 0usize;
    let mut production_ready_packages = 0usize;
    let mut blocking_count = 0usize;
    let mut package_json = Vec::new();
    for package in selected {
        let audit = large_mod_package_capability_audit_json(
            packages,
            package,
            mod_root,
            require_style_context,
        )?;
        if audit.toolchain_ready {
            ready_packages += 1;
        }
        if audit.production_ready {
            production_ready_packages += 1;
        }
        blocking_count += audit.blockers.len();
        package_json.push(audit.json);
    }
    let status = if production_ready_packages == selected.len() {
        "production_ready"
    } else if ready_packages == selected.len() {
        "toolchain_ready"
    } else {
        "needs_setup"
    };
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!("hoi4skill run-work-packages --mod-root {root} --ready-only --max-packages 4 --output .hoi4skill/run_queue.json"),
        format!("hoi4skill run-work-package --mod-root {root} --package <package> --game-root <HOI4 root> --output-dir .hoi4skill/work_package_runs/<package> --output .hoi4skill/work_package_runs/<package>/run.json"),
        format!("hoi4skill large-mod-capability-audit --mod-root {root} --output .hoi4skill/capability_audit.json"),
        format!("hoi4skill large-mod-content-audit --mod-root {root} --output .hoi4skill/content_audit.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_capability_audit.v1\",\n  \"status\": {},\n  \"toolchain_ready\": {},\n  \"production_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"selected_package_count\": {},\n  \"toolchain_ready_count\": {},\n  \"production_ready_count\": {},\n  \"blocking_count\": {},\n  \"required_content_lanes\": {},\n  \"require_style_context\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ready_packages == selected.len()),
        json_bool(production_ready_packages == selected.len()),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        selected.len(),
        ready_packages,
        production_ready_packages,
        blocking_count,
        json_array(
            &large_mod_capability_requirements()
                .iter()
                .map(|requirement| requirement.id.to_string())
                .collect::<Vec<_>>()
        ),
        json_bool(require_style_context),
        package_json.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_capability_audit_stop_conditions()),
    ))
}

pub(super) struct LargeModPackageCapabilityAudit {
    pub(super) toolchain_ready: bool,
    pub(super) production_ready: bool,
    pub(super) blockers: Vec<String>,
    pub(super) json: String,
}

pub(super) fn large_mod_package_capability_audit_json(
    packages: &[WorkPackage],
    package: &WorkPackage,
    mod_root: &Path,
    require_style_context: bool,
) -> Result<LargeModPackageCapabilityAudit, String> {
    let run_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join(&package.id);
    let run_manifest_path = run_dir.join("run.json");
    let run_manifest = read_utf8_lossy(&run_manifest_path).ok();
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    let mut blockers = Vec::new();
    for dependency in &start_state.blocked_by {
        blockers.push(format!("blocked_by_dependency:{dependency}"));
    }
    if run_manifest.is_none() {
        blockers.push("missing_run_manifest".to_string());
    }
    let inputs_dir = run_dir.join("inputs");
    let mut capability_json = Vec::new();
    let mut capability_ok_count = 0usize;
    for requirement in large_mod_capability_requirements() {
        let input_path = inputs_dir.join(requirement.input_file);
        let mut missing = Vec::new();
        if !input_path.exists() {
            missing.push("input_file".to_string());
        }
        if !run_manifest
            .as_deref()
            .map(|text| text.contains(requirement.lane_marker))
            .unwrap_or(false)
        {
            missing.push("content_lane".to_string());
        }
        if !run_manifest
            .as_deref()
            .map(|text| text.contains(requirement.writer_marker))
            .unwrap_or(false)
        {
            missing.push("writer_command".to_string());
        }
        if !run_manifest
            .as_deref()
            .map(|text| text.contains(requirement.final_gate_marker))
            .unwrap_or(false)
        {
            missing.push("final_gate".to_string());
        }
        let ok = missing.is_empty();
        if ok {
            capability_ok_count += 1;
        } else {
            blockers.push(format!("{}_{}", package.id, requirement.id));
        }
        capability_json.push(format!(
            "      {{\"id\": {}, \"ok\": {}, \"input\": {}, \"input_exists\": {}, \"lane_marker\": {}, \"writer_marker\": {}, \"final_gate_marker\": {}, \"missing\": {}}}",
            json_str(requirement.id),
            json_bool(ok),
            json_str(&input_path.display().to_string()),
            json_bool(input_path.exists()),
            json_str(requirement.lane_marker),
            json_str(requirement.writer_marker),
            json_str(requirement.final_gate_marker),
            json_array(&missing),
        ));
    }
    let style_context_path = inputs_dir.join("style_context.md");
    let style_context_text = read_utf8_lossy(&style_context_path).ok();
    let style_context_generated = style_context_text
        .as_deref()
        .map(|text| text.contains("hoi4skill.work_package_style_context.v1"))
        .unwrap_or(false);
    let style_context_template = style_context_text
        .as_deref()
        .map(|text| text.contains("hoi4skill.work_package_input.style_context.v1"))
        .unwrap_or(false);
    let style_context_ready =
        style_context_generated || (!require_style_context && style_context_template);
    let style_context_kind = if style_context_generated {
        "generated_profile"
    } else if style_context_template {
        "template"
    } else {
        "missing"
    };
    if require_style_context && !style_context_generated {
        blockers.push("missing_style_context".to_string());
    }
    let safety_ready = run_manifest
        .as_deref()
        .map(|text| {
            text.contains("\"model_final_code_allowed\": false")
                && text.contains("\"requires_strict_code_index\": true")
                && text.contains("\"requires_text_alignment\": true")
                && text.contains("large-mod-release-gate")
        })
        .unwrap_or(false);
    if !safety_ready {
        blockers.push("missing_safety_contract".to_string());
    }
    let execution_report = run_dir.join("execution_report.json");
    let execution_status = if execution_report.exists() {
        read_work_package_report_status(&execution_report)
            .map(|report| report.status)
            .unwrap_or_else(|_| "needs_review".to_string())
    } else {
        "missing".to_string()
    };
    let playtest_report = mod_root
        .join(".hoi4skill")
        .join(format!("playtest_{}.json", package.id));
    let playtest_status = if playtest_report.exists() {
        read_work_package_report_status(&playtest_report)
            .map(|report| report.status)
            .unwrap_or_else(|_| "needs_review".to_string())
    } else {
        "missing".to_string()
    };
    let toolchain_ready = run_manifest.is_some()
        && capability_ok_count == large_mod_capability_requirements().len()
        && safety_ready
        && (!require_style_context || style_context_ready);
    let production_ready = toolchain_ready
        && start_state.blocked_by.is_empty()
        && execution_status == "ok"
        && playtest_status == "ok";
    let next_commands = large_mod_package_capability_commands(package, mod_root, &run_dir);
    let json = format!(
        "    {{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"toolchain_ready\": {},\n      \"production_ready\": {},\n      \"blocked_by\": {},\n      \"run_manifest\": {},\n      \"run_manifest_exists\": {},\n      \"style_context\": {{\"path\": {}, \"ready\": {}, \"kind\": {}}},\n      \"safety_ready\": {},\n      \"execution_report\": {},\n      \"execution_status\": {},\n      \"playtest_report\": {},\n      \"playtest_status\": {},\n      \"capability_ok_count\": {},\n      \"capabilities\": [\n{}\n      ],\n      \"blockers\": {},\n      \"next_commands\": {}\n    }}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_bool(toolchain_ready),
        json_bool(production_ready),
        json_array(&start_state.blocked_by),
        json_str(&run_manifest_path.display().to_string()),
        json_bool(run_manifest_path.exists()),
        json_str(&style_context_path.display().to_string()),
        json_bool(style_context_ready),
        json_str(style_context_kind),
        json_bool(safety_ready),
        json_str(&execution_report.display().to_string()),
        json_str(&execution_status),
        json_str(&playtest_report.display().to_string()),
        json_str(&playtest_status),
        capability_ok_count,
        capability_json.join(",\n"),
        json_array(&blockers),
        json_array(&next_commands),
    );
    Ok(LargeModPackageCapabilityAudit {
        toolchain_ready,
        production_ready,
        blockers,
        json,
    })
}

pub(super) fn large_mod_package_capability_commands(
    package: &WorkPackage,
    mod_root: &Path,
    run_dir: &Path,
) -> Vec<String> {
    let root = mod_root.display().to_string();
    vec![
        format!(
            "hoi4skill run-work-package --mod-root {root} --package {} --game-root <HOI4 root> --output-dir {} --output {}",
            package.id,
            run_dir.display(),
            run_dir.join("run.json").display()
        ),
        format!(
            "hoi4skill run-work-package --mod-root {root} --package {} --execute --game-root <HOI4 root> --output-dir {}",
            package.id,
            run_dir.display()
        ),
        format!(
            "hoi4skill work-package-playtest-report --mod-root {root} --package {} --result passed --output .hoi4skill/playtest_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill large-mod-capability-audit --mod-root {root} --package {} --output .hoi4skill/capability_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill large-mod-content-audit --mod-root {root} --package {} --output .hoi4skill/content_{}.json",
            package.id, package.id
        ),
    ]
}

pub(super) fn large_mod_capability_audit_stop_conditions() -> Vec<String> {
    vec![
        "toolchain_ready means the package has the six required content lanes, writer commands, input templates, and safety gates; it is not release approval.".to_string(),
        "production_ready additionally requires dependency readiness, successful execution, and passed playtest evidence.".to_string(),
        "Do not claim KXC/MDARD-scale generation readiness while any required content lane is missing or any writer bypasses final-check/strict-code-index gates.".to_string(),
    ]
}

pub(super) fn large_mod_production_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let report_specs = [
        (
            "capability_audit",
            hoi4skill_dir.join("capability_audit.json"),
            "toolchain_ready",
            "large-mod-capability-audit",
        ),
        (
            "content_audit",
            hoi4skill_dir.join("content_audit.json"),
            "content_ready",
            "large-mod-content-audit",
        ),
        (
            "batch_acceptance",
            hoi4skill_dir.join("batch_acceptance.json"),
            "accepted",
            "large-mod-batch-acceptance --execute",
        ),
        (
            "strict_validation",
            hoi4skill_dir.join("validation.json"),
            "ok",
            "validate --strict-code-index",
        ),
        (
            "ai_context_contract",
            hoi4skill_dir.join("ai_context_contract.json"),
            "ai_context_ready",
            "prepare-edit-context",
        ),
        (
            "ownership_map",
            hoi4skill_dir.join("ownership_map.json"),
            "ownership_ready",
            "large-mod-ownership-map",
        ),
        (
            "dependency_graph",
            hoi4skill_dir.join("dependency_graph.json"),
            "dependency_ready",
            "large-mod-dependency-graph",
        ),
        (
            "text_alignment",
            hoi4skill_dir.join("text_alignment.json"),
            "text_aligned",
            "check-text-alignment",
        ),
        (
            "localisation_audit",
            hoi4skill_dir.join("loc_audit.json"),
            "loc_clean",
            "loc-audit",
        ),
        (
            "gfx_audit",
            hoi4skill_dir.join("gfx_audit.json"),
            "gfx_clean",
            "gfx-audit",
        ),
        (
            "logic_audit",
            hoi4skill_dir.join("logic_audit.json"),
            "logic_clean",
            "logic-audit",
        ),
        (
            "readiness",
            hoi4skill_dir.join("readiness.json"),
            "ready",
            "work-package-readiness",
        ),
        (
            "repair_queue",
            hoi4skill_dir.join("input_repair_queue.json"),
            "clear",
            "large-mod-input-repair-queue",
        ),
        (
            "playtest_gate",
            hoi4skill_dir.join("playtest_gate.json"),
            "playtest_complete",
            "large-mod-playtest-gate",
        ),
        (
            "release_gate",
            hoi4skill_dir.join("release_gate.json"),
            "releasable",
            "large-mod-release-gate",
        ),
    ];
    let mut items = Vec::new();
    let mut blockers = Vec::new();
    let mut semiauto_ok = BTreeMap::new();
    let mut release_ok = BTreeMap::new();
    let expected_package_count = packages.len() as i64;
    let expected_country_package_count = packages
        .iter()
        .filter(|package| package.kind == "country")
        .count() as i64;
    let root = mod_root.display().to_string();
    let changed_scope = large_mod_production_gate_changed_scope(
        &hoi4skill_dir,
        &root,
        &blueprint_path.display().to_string(),
    )?;
    let scoped_expected_package_count = changed_scope
        .as_ref()
        .map(|scope| scope.expected_package_count)
        .unwrap_or(expected_package_count);
    let scoped_expected_country_package_count = changed_scope
        .as_ref()
        .map(|scope| scope.expected_country_package_count)
        .unwrap_or(expected_country_package_count);
    for (id, path, expectation, command) in report_specs {
        let expectation =
            large_mod_changed_scope_report_expectation(id, expectation, changed_scope.as_ref());
        let (ok, detail) =
            large_mod_production_gate_report_ok(id, &path, expectation, changed_scope.as_ref())?;
        if !ok {
            blockers.push(format!("{id}:{detail}"));
        }
        if matches!(
            id,
            "capability_audit"
                | "content_audit"
                | "batch_acceptance"
                | "strict_validation"
                | "ai_context_contract"
                | "ownership_map"
                | "dependency_graph"
                | "text_alignment"
                | "localisation_audit"
                | "gfx_audit"
                | "logic_audit"
                | "readiness"
                | "repair_queue"
        ) {
            semiauto_ok.insert(id, ok);
        }
        if matches!(id, "playtest_gate" | "release_gate") {
            release_ok.insert(id, ok);
        }
        items.push(format!(
            "    {{\"id\": {}, \"ok\": {}, \"path\": {}, \"expectation\": {}, \"detail\": {}, \"command\": {}}}",
            json_str(id),
            json_bool(ok),
            json_str(&path.display().to_string()),
            json_str(expectation),
            json_str(&detail),
            json_str(command),
        ));
    }
    let required_lanes = large_mod_content_family_ids();
    let capability_text = read_utf8_lossy(&hoi4skill_dir.join("capability_audit.json")).ok();
    let content_text = read_utf8_lossy(&hoi4skill_dir.join("content_audit.json")).ok();
    let lane_matrix_ok = if changed_scope.is_some() {
        true
    } else {
        capability_text
            .as_deref()
            .is_some_and(|text| large_mod_report_contains_all_families(text, &required_lanes))
            && content_text
                .as_deref()
                .is_some_and(|text| large_mod_report_contains_all_families(text, &required_lanes))
    };
    if !lane_matrix_ok {
        blockers.push("six_content_lane_matrix:missing_or_incomplete".to_string());
    }
    let (coverage_ok, coverage_items, coverage_blockers) = large_mod_production_gate_coverage_json(
        &hoi4skill_dir,
        scoped_expected_package_count,
        scoped_expected_country_package_count,
        changed_scope.as_ref(),
    )?;
    blockers.extend(coverage_blockers);
    let (scope_ok, scope_items, scope_blockers) = large_mod_production_gate_scope_json(
        &hoi4skill_dir,
        &root,
        &blueprint_path.display().to_string(),
        changed_scope.as_ref(),
    )?;
    blockers.extend(scope_blockers);
    let (package_context_ok, package_context_item, package_context_blockers) =
        large_mod_production_gate_package_context_json(mod_root, blueprint_path, packages)?;
    blockers.extend(package_context_blockers);
    let (repair_apply_ok, repair_apply_item, repair_apply_blockers) =
        large_mod_production_gate_repair_apply_json(
            &hoi4skill_dir,
            &root,
            &blueprint_path.display().to_string(),
        )?;
    blockers.extend(repair_apply_blockers);
    let (loc_token_ok, loc_token_item, loc_token_blockers) =
        large_mod_production_gate_localisation_token_check_json(&hoi4skill_dir)?;
    blockers.extend(loc_token_blockers);
    let (placeholder_plan_ok, placeholder_plan_item, placeholder_plan_blockers) =
        large_mod_production_gate_placeholder_plans_json(&hoi4skill_dir)?;
    blockers.extend(placeholder_plan_blockers);
    let (lane_isolation_ok, lane_isolation_item, lane_isolation_blockers) =
        large_mod_production_gate_lane_isolation_json(&hoi4skill_dir, changed_scope.as_ref())?;
    blockers.extend(lane_isolation_blockers);
    let (sample_acceptance_ok, sample_acceptance_item, sample_acceptance_blockers) =
        large_mod_production_gate_sample_acceptance_json(&hoi4skill_dir, changed_scope.as_ref())?;
    blockers.extend(sample_acceptance_blockers);
    let semiauto_ready = semiauto_ok.values().all(|ok| *ok)
        && lane_matrix_ok
        && coverage_ok
        && scope_ok
        && package_context_ok
        && repair_apply_ok
        && loc_token_ok
        && placeholder_plan_ok
        && lane_isolation_ok
        && sample_acceptance_ok;
    let changed_scope_active = changed_scope.is_some();
    let release_ready =
        !changed_scope_active && semiauto_ready && release_ok.values().all(|ok| *ok);
    let status = if release_ready {
        "release_ready"
    } else if changed_scope_active && semiauto_ready {
        "changed_scope_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "blocked"
    };
    let next_commands = vec![
        format!("hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill prepare-edit-context --input <request-or-workbook> --mod-root {root} --tag <TAG> --prefix <prefix> --game-root <HOI4 root> --output .hoi4skill/edit_context.md"),
        format!("hoi4skill ingest-work-package-request --request <author-request.txt> --mod-root {root} --package <package> --output-dir .hoi4skill/work_package_runs/<package> --output .hoi4skill/ingest_<package>.json"),
        format!("hoi4skill large-mod-ownership-map --mod-root {root} --output .hoi4skill/ownership_map.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill check-text-alignment --mod-root {root} --input <request-or-workbook> --output .hoi4skill/text_alignment.json"),
        format!("hoi4skill loc-audit {root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {root} --output .hoi4skill/gfx_audit.json"),
        format!("hoi4skill logic-audit {root} --output .hoi4skill/logic_audit.json"),
        format!("hoi4skill validate-repair-context {root} --game-root <HOI4 root> --output .hoi4skill/ai_repair_context.json"),
        format!("hoi4skill large-mod-input-repair-queue --mod-root {root} --output .hoi4skill/input_repair_queue.json"),
        format!("hoi4skill large-mod-apply-repair-queue --mod-root {root} --input-dir .hoi4skill/ai_repair_inputs --output .hoi4skill/repair_queue_apply.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_gate.v1\",\n  \"status\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"expected_package_count\": {},\n  \"expected_country_package_count\": {},\n  \"changed_scope\": {},\n  \"required_content_families\": {},\n  \"six_content_lane_matrix_ok\": {},\n  \"coverage_ok\": {},\n  \"scope_ok\": {},\n  \"package_context_ok\": {},\n  \"repair_apply_ok\": {},\n  \"localisation_token_check_ok\": {},\n  \"placeholder_plan_ok\": {},\n  \"lane_isolation_ok\": {},\n  \"sample_acceptance_ok\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"reports\": [\n{}\n  ],\n  \"coverage\": [\n{}\n  ],\n  \"scope\": [\n{}\n  ],\n  \"package_context\": {},\n  \"repair_apply\": {},\n  \"localisation_token_check\": {},\n  \"placeholder_plans\": {},\n  \"lane_isolation\": {},\n  \"sample_acceptance\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        scoped_expected_package_count,
        scoped_expected_country_package_count,
        large_mod_changed_scope_summary_json(changed_scope.as_ref()),
        json_array(&required_lanes),
        json_bool(lane_matrix_ok),
        json_bool(coverage_ok),
        json_bool(scope_ok),
        json_bool(package_context_ok),
        json_bool(repair_apply_ok),
        json_bool(loc_token_ok),
        json_bool(placeholder_plan_ok),
        json_bool(lane_isolation_ok),
        json_bool(sample_acceptance_ok),
        blockers.len(),
        json_array(&blockers),
        items.join(",\n"),
        coverage_items.join(",\n"),
        scope_items.join(",\n"),
        package_context_item,
        repair_apply_item,
        loc_token_item,
        placeholder_plan_item,
        lane_isolation_item,
        sample_acceptance_item,
        json_array(&next_commands),
        json_array(&large_mod_production_gate_stop_conditions()),
    ))
}

pub(super) struct LargeModSemiAutoGateReport {
    pub(super) semiauto_ready: bool,
    pub(super) json: String,
    pub(super) markdown: String,
}

pub(super) fn large_mod_semi_auto_gate_report(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<LargeModSemiAutoGateReport, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let root = mod_root.display().to_string();
    let package_ids = packages
        .iter()
        .map(|package| package.id.clone())
        .collect::<BTreeSet<_>>();
    let required_lanes = large_mod_content_family_ids();

    let author_queue_path = hoi4skill_dir.join("author_queue.json");
    let author_queue_text = read_utf8_lossy(&author_queue_path).ok();
    let author_queue_status = author_queue_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"))
        .unwrap_or_else(|| "missing".to_string());
    let author_request_source = author_queue_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "request_source"))
        .unwrap_or_else(|| "missing".to_string());
    let author_generated_request_file = author_queue_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "generated_request_file"));
    let author_auto_dispatched = author_queue_text
        .as_deref()
        .map(|text| status_json_bool_field_has_value(text, "auto_dispatched", true))
        .unwrap_or(false);
    let author_request_count = author_queue_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "request_count"))
        .unwrap_or(0);
    let author_failed_count = author_queue_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "failed_repair_ready_count"))
        .unwrap_or(0);
    let author_blocked_count = author_queue_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "blocked_count"))
        .unwrap_or(0);
    let author_queue_ready = author_queue_path.exists()
        && author_auto_dispatched
        && matches!(author_request_source.as_str(), "text" | "input_document")
        && author_request_count > 0
        && author_failed_count == 0
        && author_blocked_count == 0
        && matches!(author_queue_status.as_str(), "planned" | "ok");

    let request_path = author_generated_request_file
        .as_deref()
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .unwrap_or_else(|| {
            let input_request_path = hoi4skill_dir.join("package_requests_from_input.md");
            if input_request_path.exists() {
                input_request_path
            } else {
                hoi4skill_dir.join("package_requests_from_text.md")
            }
        });
    let request_text = read_utf8_lossy(&request_path).ok();
    let mut requested_lanes = BTreeSet::new();
    let mut request_entries_json = Vec::new();
    let mut unknown_packages = Vec::new();
    if let Some(text) = request_text.as_deref() {
        for request in parse_author_work_packages_requests(text)? {
            if !package_ids.contains(&request.package) {
                unknown_packages.push(request.package.clone());
            }
            let lanes = large_mod_semiauto_request_lanes(&request.package, &request.text);
            for lane in &lanes {
                requested_lanes.insert(lane.clone());
            }
            request_entries_json.push(format!(
                "    {{\"package\": {}, \"package_exists\": {}, \"lanes\": {}, \"text_length\": {}}}",
                json_str(&request.package),
                json_bool(package_ids.contains(&request.package)),
                json_array(&lanes),
                request.text.chars().count(),
            ));
        }
    }
    let mut lane_json = Vec::new();
    let mut missing_lanes = Vec::new();
    for lane in &required_lanes {
        let present = requested_lanes.contains(lane);
        if !present {
            missing_lanes.push(lane.clone());
        }
        lane_json.push(format!(
            "    {{\"id\": {}, \"request_present\": {}}}",
            json_str(lane),
            json_bool(present),
        ));
    }

    let execution_queue_path = hoi4skill_dir.join("execution_queue.json");
    let execution_queue_text = read_utf8_lossy(&execution_queue_path).ok();
    let execution_queue_schema_ok = execution_queue_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "schema"))
        .as_deref()
        == Some("hoi4skill.large_mod_execution_queue.v1");
    let execution_package_count = execution_queue_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "package_count"))
        .unwrap_or(0);
    let execution_queue_ready = execution_queue_path.exists()
        && execution_queue_schema_ok
        && execution_package_count == packages.len();

    let repair_context_json = hoi4skill_dir.join("ai_repair_context.json");
    let repair_context_md = hoi4skill_dir.join("ai_repair_context.md");
    let validation_repair_context_ready =
        repair_context_json.exists() && repair_context_md.exists();
    let insurance = large_mod_semiauto_insurance_summary(&hoi4skill_dir)?;
    let dynamic_modifier_requested = requested_lanes.contains("dynamic_modifiers");
    let dynamic_modifier_insurance_ready =
        !dynamic_modifier_requested || insurance.dynamic_modifier_markdown_count > 0;
    let safety_evidence_ready = validation_repair_context_ready
        || (insurance.json_count > 0 && insurance.markdown_count > 0);

    let mut blockers = Vec::new();
    if request_text.is_none() {
        blockers.push("request_dispatch:missing_package_requests".to_string());
    }
    if !unknown_packages.is_empty() {
        blockers.push(format!(
            "request_dispatch:unknown_packages={}",
            unknown_packages.join("|")
        ));
    }
    for lane in &missing_lanes {
        blockers.push(format!("six_lane_dispatch:missing_{lane}"));
    }
    if !author_queue_ready {
        blockers.push("author_queue:not_ready_for_text_dispatched_work".to_string());
    }
    if !execution_queue_ready {
        blockers.push("execution_queue:missing_or_stale".to_string());
    }
    if !safety_evidence_ready {
        blockers.push("ai_output_insurance:missing_json_or_markdown_evidence".to_string());
    }
    if !dynamic_modifier_insurance_ready {
        blockers.push("dynamic_modifier:missing_ai_output_insurance_markdown".to_string());
    }

    let six_lane_dispatch_ready = missing_lanes.is_empty()
        && request_text.is_some()
        && unknown_packages.is_empty()
        && !request_entries_json.is_empty();
    let semiauto_ready = six_lane_dispatch_ready
        && author_queue_ready
        && execution_queue_ready
        && safety_evidence_ready
        && dynamic_modifier_insurance_ready;
    let status = if semiauto_ready {
        "semiauto_ready"
    } else {
        "blocked"
    };
    let artifact_json = [
        large_mod_semiauto_artifact_json(
            "request_dispatch",
            &request_path,
            request_text.is_some(),
            if request_text.is_some() {
                "present"
            } else {
                "missing"
            },
            request_text.is_some(),
        ),
        large_mod_semiauto_artifact_json(
            "author_queue",
            &author_queue_path,
            author_queue_path.exists(),
            &author_queue_status,
            author_queue_ready,
        ),
        large_mod_semiauto_artifact_json(
            "execution_queue",
            &execution_queue_path,
            execution_queue_path.exists(),
            if execution_queue_schema_ok {
                "schema_ok"
            } else {
                "missing_or_bad_schema"
            },
            execution_queue_ready,
        ),
        large_mod_semiauto_artifact_json(
            "validation_repair_context_json",
            &repair_context_json,
            repair_context_json.exists(),
            if repair_context_json.exists() {
                "present"
            } else {
                "missing"
            },
            repair_context_json.exists(),
        ),
        large_mod_semiauto_artifact_json(
            "validation_repair_context_markdown",
            &repair_context_md,
            repair_context_md.exists(),
            if repair_context_md.exists() {
                "present"
            } else {
                "missing"
            },
            repair_context_md.exists(),
        ),
    ];
    let next_commands = vec![
        format!("hoi4skill author-work-packages --mod-root {root} --text \"国策+事件+决议+民族精神+动态修正+本地化需求\" --plan-only --output .hoi4skill/author_queue.json"),
        format!("hoi4skill large-mod-ai-output-insurance --mod-root {root} --package <package> --text <AI output> --game-root <HOI4 root>"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill large-mod-capability-audit --mod-root {root} --output .hoi4skill/capability_audit.json"),
        format!("hoi4skill large-mod-content-audit --mod-root {root} --output .hoi4skill/content_audit.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    let json = format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_semi_auto_gate.v1\",\n  \"status\": {},\n  \"semiauto_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"required_content_lanes\": {},\n  \"six_lane_dispatch_ready\": {},\n  \"author_queue_ready\": {},\n  \"execution_queue_ready\": {},\n  \"safety_evidence_ready\": {},\n  \"dynamic_modifier_insurance_ready\": {},\n  \"request_dispatch\": {{\"path\": {}, \"exists\": {}, \"entry_count\": {}, \"unknown_packages\": {}}},\n  \"author_queue\": {{\"path\": {}, \"status\": {}, \"request_source\": {}, \"auto_dispatched\": {}, \"request_count\": {}, \"failed_repair_ready_count\": {}, \"blocked_count\": {}}},\n  \"execution_queue\": {{\"path\": {}, \"schema_ok\": {}, \"package_count\": {}}},\n  \"ai_output_insurance\": {{\"json_count\": {}, \"markdown_count\": {}, \"dynamic_modifier_markdown_count\": {}, \"files\": {}}},\n  \"validation_repair_context\": {{\"json\": {}, \"markdown\": {}, \"ready\": {}}},\n  \"lane_matrix\": [\n{}\n  ],\n  \"request_entries\": [\n{}\n  ],\n  \"artifacts\": [\n{}\n  ],\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(semiauto_ready),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        json_array(&required_lanes),
        json_bool(six_lane_dispatch_ready),
        json_bool(author_queue_ready),
        json_bool(execution_queue_ready),
        json_bool(safety_evidence_ready),
        json_bool(dynamic_modifier_insurance_ready),
        json_str(&request_path.display().to_string()),
        json_bool(request_text.is_some()),
        request_entries_json.len(),
        json_array(&unknown_packages),
        json_str(&author_queue_path.display().to_string()),
        json_str(&author_queue_status),
        json_str(&author_request_source),
        json_bool(author_auto_dispatched),
        author_request_count,
        author_failed_count,
        author_blocked_count,
        json_str(&execution_queue_path.display().to_string()),
        json_bool(execution_queue_schema_ok),
        execution_package_count,
        insurance.json_count,
        insurance.markdown_count,
        insurance.dynamic_modifier_markdown_count,
        json_array(&insurance.files),
        json_str(&repair_context_json.display().to_string()),
        json_str(&repair_context_md.display().to_string()),
        json_bool(validation_repair_context_ready),
        lane_json.join(",\n"),
        request_entries_json.join(",\n"),
        artifact_json.join(",\n"),
        blockers.len(),
        json_array(&blockers),
        json_array(&next_commands),
        json_array(&large_mod_semi_auto_gate_stop_conditions()),
    );
    let markdown = large_mod_semi_auto_gate_markdown(
        &blueprint.name,
        status,
        semiauto_ready,
        &missing_lanes,
        &blockers,
        &next_commands,
    );
    Ok(LargeModSemiAutoGateReport {
        semiauto_ready,
        json,
        markdown,
    })
}

pub(super) fn large_mod_semiauto_request_lanes(package_id: &str, text: &str) -> Vec<String> {
    let lower_package = package_id.to_ascii_lowercase();
    let lower = text.to_ascii_lowercase();
    let lanes = classify_work_package_request_lanes(text);
    let mut out = BTreeSet::new();
    if lanes.focus || lower_package.contains("focus") {
        out.insert("national_focus".to_string());
    }
    if lanes.event || lower_package.contains("event") {
        out.insert("event_chain".to_string());
    }
    if request_mentions_decision(text, &lower) || lower_package.contains("decision") {
        out.insert("decisions".to_string());
    }
    if request_mentions_national_spirit(text, &lower)
        || lower_package.contains("national_spirit")
        || lower_package.contains("spirit")
    {
        out.insert("national_spirits".to_string());
    }
    if lanes.dynamic_modifier || lower_package.contains("dynamic_modifier") {
        out.insert("dynamic_modifiers".to_string());
    }
    if lanes.localisation
        || lower_package.contains("localisation")
        || lower_package.contains("localization")
    {
        out.insert("localisation".to_string());
    }
    out.into_iter().collect()
}

pub(super) struct LargeModSemiAutoInsuranceSummary {
    pub(super) json_count: usize,
    pub(super) markdown_count: usize,
    pub(super) dynamic_modifier_markdown_count: usize,
    pub(super) files: Vec<String>,
}

pub(super) fn large_mod_semiauto_insurance_summary(
    hoi4skill_dir: &Path,
) -> Result<LargeModSemiAutoInsuranceSummary, String> {
    let mut json_count = 0usize;
    let mut markdown_count = 0usize;
    let mut dynamic_modifier_markdown_count = 0usize;
    let mut files = Vec::new();
    if !hoi4skill_dir.is_dir() {
        return Ok(LargeModSemiAutoInsuranceSummary {
            json_count,
            markdown_count,
            dynamic_modifier_markdown_count,
            files,
        });
    }
    for entry in
        fs::read_dir(hoi4skill_dir).map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        if !name.starts_with("ai_output_insurance_") {
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".json") {
            json_count += 1;
        } else if lower.ends_with(".md") {
            markdown_count += 1;
            let markdown_text = read_utf8_lossy(&path).unwrap_or_default();
            let markdown_lower = markdown_text.to_ascii_lowercase();
            if lower.contains("dynamic_modifier")
                || lower.contains("dynamic-modifier")
                || lower.contains("dynamic modifier")
                || markdown_lower.contains("dynamic_modifier")
                || markdown_lower.contains("dynamic-modifier")
                || markdown_lower.contains("dynamic modifier")
                || markdown_text.contains("动态修正")
            {
                dynamic_modifier_markdown_count += 1;
            }
        } else {
            continue;
        }
        files.push(path.display().to_string());
    }
    files.sort();
    Ok(LargeModSemiAutoInsuranceSummary {
        json_count,
        markdown_count,
        dynamic_modifier_markdown_count,
        files,
    })
}

pub(super) fn large_mod_semiauto_artifact_json(
    id: &str,
    path: &Path,
    exists: bool,
    status: &str,
    ready: bool,
) -> String {
    format!(
        "    {{\"id\": {}, \"path\": {}, \"exists\": {}, \"status\": {}, \"ready\": {}}}",
        json_str(id),
        json_str(&path.display().to_string()),
        json_bool(exists),
        json_str(status),
        json_bool(ready),
    )
}

pub(super) fn large_mod_semi_auto_gate_markdown(
    mod_name: &str,
    status: &str,
    ready: bool,
    missing_lanes: &[String],
    blockers: &[String],
    next_commands: &[String],
) -> String {
    let mut out = String::new();
    out.push_str("# Large Mod Semi-Auto Gate\n\n");
    out.push_str(&format!("- mod: `{}`\n", mod_name));
    out.push_str(&format!("- status: `{}`\n", status));
    out.push_str(&format!("- semiauto_ready: `{}`\n", ready));
    if !missing_lanes.is_empty() {
        out.push_str(&format!(
            "- missing_lanes: `{}`\n",
            missing_lanes.join(", ")
        ));
    }
    if blockers.is_empty() {
        out.push_str("\n## Blockers\n\nNone.\n");
    } else {
        out.push_str("\n## Blockers\n\n");
        for blocker in blockers {
            out.push_str(&format!("- `{}`\n", blocker));
        }
    }
    out.push_str("\n## Next Commands\n\n");
    for command in next_commands {
        out.push_str(&format!("- `{}`\n", command));
    }
    out.push_str("\n## Stop Conditions\n\n");
    for condition in large_mod_semi_auto_gate_stop_conditions() {
        out.push_str(&format!("- {}\n", condition));
    }
    out
}

pub(super) fn large_mod_semi_auto_gate_stop_conditions() -> Vec<String> {
    vec![
        "semiauto_ready only means user natural-language requests are split into six controllable content lanes with queues and AI-output insurance; it is not release approval.".to_string(),
        "Missing dynamic-modifier insurance is blocking when the user request includes dynamic modifiers, because model output must not treat them as national spirits.".to_string(),
        "Before final game files are trusted, run strict-code-index validation, text alignment, content audit, capability audit, and production gate.".to_string(),
    ]
}

pub(super) fn large_mod_production_evidence_refresh_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let root = mod_root.display().to_string();
    let mut steps = Vec::new();

    let semiauto_json = hoi4skill_dir.join("semiauto_gate.json");
    let semiauto_md = hoi4skill_dir.join("semiauto_gate.md");
    let semiauto_report =
        large_mod_semi_auto_gate_report(blueprint, packages, blueprint_path, mod_root);
    let semiauto_result = semiauto_report.and_then(|report| {
        fs::write(&semiauto_json, &report.json)
            .map_err(|e| format!("write {}: {e}", semiauto_json.display()))?;
        fs::write(&semiauto_md, &report.markdown)
            .map_err(|e| format!("write {}: {e}", semiauto_md.display()))?;
        Ok(())
    });
    steps.push(large_mod_production_evidence_step_json(
        "semiauto_gate",
        &semiauto_json,
        "large-mod-semi-auto-gate",
        semiauto_result,
    ));

    let capability_path = hoi4skill_dir.join("capability_audit.json");
    let capability_json = large_mod_capability_audit_json(
        blueprint,
        packages,
        &packages.iter().collect::<Vec<_>>(),
        blueprint_path,
        mod_root,
        false,
    );
    let capability_result = capability_json.and_then(|json| {
        fs::write(&capability_path, json)
            .map_err(|e| format!("write {}: {e}", capability_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "capability_audit",
        &capability_path,
        "large-mod-capability-audit",
        capability_result,
    ));

    let content_path = hoi4skill_dir.join("content_audit.json");
    let content_json = large_mod_content_audit_json(
        blueprint,
        &packages.iter().collect::<Vec<_>>(),
        blueprint_path,
        mod_root,
    );
    let content_result = content_json.and_then(|json| {
        fs::write(&content_path, json).map_err(|e| format!("write {}: {e}", content_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "content_audit",
        &content_path,
        "large-mod-content-audit",
        content_result,
    ));

    let ownership_path = hoi4skill_dir.join("ownership_map.json");
    let ownership_json =
        large_mod_ownership_map_json(blueprint, packages, blueprint_path, Some(mod_root));
    let ownership_result = fs::write(&ownership_path, ownership_json)
        .map_err(|e| format!("write {}: {e}", ownership_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "ownership_map",
        &ownership_path,
        "large-mod-ownership-map",
        ownership_result,
    ));

    let dependency_path = hoi4skill_dir.join("dependency_graph.json");
    let dependency_json =
        large_mod_dependency_graph_json(blueprint, packages, blueprint_path, Some(mod_root));
    let dependency_result = fs::write(&dependency_path, dependency_json)
        .map_err(|e| format!("write {}: {e}", dependency_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "dependency_graph",
        &dependency_path,
        "large-mod-dependency-graph",
        dependency_result,
    ));

    let readiness_path = hoi4skill_dir.join("readiness.json");
    let readiness_json =
        work_package_readiness_json(blueprint, packages, blueprint_path, Some(mod_root))?;
    let readiness_result = fs::write(&readiness_path, readiness_json)
        .map_err(|e| format!("write {}: {e}", readiness_path.display()));
    steps.push(large_mod_production_evidence_step_json(
        "readiness",
        &readiness_path,
        "work-package-readiness",
        readiness_result,
    ));

    let package_context_path = hoi4skill_dir.join("package_context_refresh.json");
    let package_context_json =
        large_mod_package_context_refresh_json(blueprint, packages, blueprint_path, mod_root, map);
    let package_context_result = package_context_json.and_then(|json| {
        fs::write(&package_context_path, json)
            .map_err(|e| format!("write {}: {e}", package_context_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "package_context_refresh",
        &package_context_path,
        "large-mod-package-context-refresh",
        package_context_result,
    ));

    let ai_context_contract_path = hoi4skill_dir.join("ai_context_contract.json");
    let ai_context_contract_json =
        large_mod_ai_context_contract_json(blueprint, packages, blueprint_path, mod_root, map);
    let ai_context_contract_result = ai_context_contract_json.and_then(|json| {
        fs::write(&ai_context_contract_path, json)
            .map_err(|e| format!("write {}: {e}", ai_context_contract_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "ai_context_contract",
        &ai_context_contract_path,
        "large-mod-ai-context-contract",
        ai_context_contract_result,
    ));

    let validation_changed_paths =
        collect_optional_production_validation_changed_paths(map, mod_root)?;

    if !validation_changed_paths.is_empty() {
        let changed_scope_path = hoi4skill_dir.join("changed_scope.json");
        let changed_scope = large_mod_changed_scope_json(
            blueprint,
            packages,
            blueprint_path,
            mod_root,
            &validation_changed_paths,
        );
        let affected_country_packages =
            parse_json_string_array_field(&changed_scope, "affected_country_packages");
        let changed_scope_result = fs::write(&changed_scope_path, changed_scope)
            .map_err(|e| format!("write {}: {e}", changed_scope_path.display()));
        steps.push(large_mod_production_evidence_step_json(
            "changed_scope",
            &changed_scope_path,
            "identify-work-packages --changed-only-scope",
            changed_scope_result,
        ));
        for package_id in affected_country_packages {
            let sample_path = hoi4skill_dir.join(format!("sample_acceptance_{package_id}.json"));
            let sample_output_dir = hoi4skill_dir.join("work_package_runs").join(&package_id);
            let mut sample_args = vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package_id.clone(),
                "--output-dir".to_string(),
                sample_output_dir.display().to_string(),
                "--check-written".to_string(),
                "--output".to_string(),
                sample_path.display().to_string(),
            ];
            if let Some(game_root) = value(map, "game-root") {
                sample_args.push("--game-root".to_string());
                sample_args.push(game_root.to_string());
            }
            steps.push(large_mod_production_evidence_step_json(
                &format!("sample_acceptance_{package_id}"),
                &sample_path,
                "large-mod-sample-acceptance --check-written",
                cmd_large_mod_sample_acceptance(&sample_args),
            ));
        }
    }

    if !map.flags.contains("skip-audits") || !validation_changed_paths.is_empty() {
        let loc_path = hoi4skill_dir.join("loc_audit.json");
        let mut loc_args = vec![
            root.clone(),
            "--output".to_string(),
            loc_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut loc_args);
        steps.push(large_mod_production_evidence_step_json(
            "localisation_audit",
            &loc_path,
            if validation_changed_paths.is_empty() {
                "loc-audit"
            } else {
                "loc-audit --changed-only"
            },
            cmd_loc_audit(&loc_args),
        ));

        let gfx_path = hoi4skill_dir.join("gfx_audit.json");
        let mut gfx_args = vec![
            root.clone(),
            "--output".to_string(),
            gfx_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut gfx_args);
        steps.push(large_mod_production_evidence_step_json(
            "gfx_audit",
            &gfx_path,
            if validation_changed_paths.is_empty() {
                "gfx-audit"
            } else {
                "gfx-audit --changed-only"
            },
            cmd_gfx_audit(&gfx_args),
        ));

        let logic_path = hoi4skill_dir.join("logic_audit.json");
        let mut logic_args = vec![
            root.clone(),
            "--output".to_string(),
            logic_path.display().to_string(),
        ];
        append_changed_only_args(&validation_changed_paths, &mut logic_args);
        steps.push(large_mod_production_evidence_step_json(
            "logic_audit",
            &logic_path,
            if validation_changed_paths.is_empty() {
                "logic-audit"
            } else {
                "logic-audit --changed-only"
            },
            cmd_logic_audit(&logic_args),
        ));
    }

    let text_alignment_path = hoi4skill_dir.join("text_alignment.json");
    let explicit_text_alignment = production_refresh_has_explicit_text_alignment(map);
    let generated_text_source = hoi4skill_dir.join("package_requests_from_text.md");
    if explicit_text_alignment
        || generated_text_source.exists()
        || !validation_changed_paths.is_empty()
    {
        let text_result = if explicit_text_alignment {
            let mut text_args = vec![
                "--mod-root".to_string(),
                root.clone(),
                "--output".to_string(),
                text_alignment_path.display().to_string(),
            ];
            append_text_alignment_args(map, &mut text_args);
            cmd_check_text_alignment(&text_args)
        } else if validation_changed_paths.is_empty() {
            let text_args = vec![
                "--mod-root".to_string(),
                root.clone(),
                "--input".to_string(),
                generated_text_source.display().to_string(),
                "--output".to_string(),
                text_alignment_path.display().to_string(),
            ];
            cmd_check_text_alignment(&text_args)
        } else {
            write_empty_text_alignment_report(mod_root, &text_alignment_path)
        };
        steps.push(large_mod_production_evidence_step_json(
            "text_alignment",
            &text_alignment_path,
            if explicit_text_alignment {
                "check-text-alignment --explicit-user-text"
            } else if validation_changed_paths.is_empty() {
                "check-text-alignment --generated-package-requests"
            } else {
                "check-text-alignment --no-user-text-for-changed-only"
            },
            text_result,
        ));
    }
    if let Some(game_root) = value(map, "game-root") {
        let validation_baseline_path = hoi4skill_dir.join("validation_baseline.json");
        let validation_full_path = hoi4skill_dir.join("validation_full.json");
        let validation_path = hoi4skill_dir.join("validation.json");
        let mut baseline_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_baseline_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut baseline_args);
        if validation_changed_paths.is_empty()
            || map.flags.contains("refresh-validation-baseline")
            || map.flags.contains("write-validation-baseline")
        {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                cmd_validation_baseline(&baseline_args),
            ));
        } else if !validation_baseline_path.exists() {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                Err("missing pre-change validation baseline; run large-mod-production-evidence-refresh before AI writes, or run validation-baseline before changed-only evidence".to_string()),
            ));
        } else {
            steps.push(large_mod_production_evidence_step_json(
                "validation_baseline",
                &validation_baseline_path,
                "validation-baseline --strict-code-index",
                Ok(()),
            ));
        }

        let mut full_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_full_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut full_args);
        steps.push(large_mod_production_evidence_step_json(
            "strict_validation_full_snapshot",
            &validation_full_path,
            "validation-baseline --strict-code-index --output validation_full.json",
            cmd_validation_baseline(&full_args),
        ));

        let mut validate_args = vec![
            root.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_path.display().to_string(),
        ];
        append_validation_dependency_args(map, &mut validate_args);
        let validation_result = if validation_changed_paths.is_empty() {
            cmd_validate(&validate_args)
        } else if validation_baseline_path.exists() {
            validate_args.push("--baseline".to_string());
            validate_args.push(validation_baseline_path.display().to_string());
            validate_args.push("--changed-only".to_string());
            for changed in &validation_changed_paths {
                validate_args.push("--changed".to_string());
                validate_args.push(changed.clone());
            }
            cmd_validate(&validate_args)
        } else {
            Err(
                "changed-only strict validation requires a pre-change validation_baseline.json"
                    .to_string(),
            )
        };
        steps.push(large_mod_production_evidence_step_json(
            "strict_validation",
            &validation_path,
            if validation_changed_paths.is_empty() {
                "validate --strict-code-index"
            } else {
                "validate --strict-code-index --baseline validation_baseline.json --changed-only"
            },
            validation_result,
        ));
    }

    let production_path = hoi4skill_dir.join("production_gate.json");
    let production_json =
        large_mod_production_gate_json(blueprint, packages, blueprint_path, mod_root);
    let production_result = production_json.and_then(|json| {
        fs::write(&production_path, json)
            .map_err(|e| format!("write {}: {e}", production_path.display()))
    });
    steps.push(large_mod_production_evidence_step_json(
        "production_gate",
        &production_path,
        "large-mod-production-gate",
        production_result,
    ));

    let production_text = read_utf8_lossy(&production_path).ok();
    let semiauto_ready = production_text
        .as_deref()
        .map(|text| status_json_bool_field_has_value(text, "semiauto_ready", true))
        .unwrap_or(false);
    let release_ready = production_text
        .as_deref()
        .map(|text| status_json_bool_field_has_value(text, "release_ready", true))
        .unwrap_or(false);
    let production_blocking_count = production_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "blocking_count"));
    let failed_step_count = steps
        .iter()
        .filter(|step| step.contains("\"ok\": false"))
        .count();
    let status = if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "needs_more_evidence"
    };
    let next_commands = vec![
        format!("hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"),
        format!("hoi4skill prepare-edit-context --input <request-or-workbook> --mod-root {root} --tag <TAG> --prefix <prefix> --game-root <HOI4 root> --context-contract-output .hoi4skill/ai_context_contract.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    let explicit_dependency_count = repeated_values(map, "mod-path").len()
        + repeated_values(map, "dependency-mod").len()
        + repeated_values(map, "dependency-mod-path").len();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\",\n  \"status\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"dependency_mode\": {{\"explicit_dependency_count\": {}, \"auto_mod_paths\": {}, \"resolve_dependencies\": {}, \"launcher_dir\": {}}},\n  \"changed_source_count\": {},\n  \"changed_file_count\": {},\n  \"changed_files\": {},\n  \"step_count\": {},\n  \"failed_step_count\": {},\n  \"production_blocking_count\": {},\n  \"steps\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        explicit_dependency_count,
        json_bool(map.flags.contains("auto-mod-paths")),
        json_bool(map.flags.contains("resolve-dependencies")),
        json_optional_str(value(map, "launcher-dir")),
        validation_changed_paths.len(),
        validation_changed_paths.len(),
        json_array(&validation_changed_paths),
        steps.len(),
        failed_step_count,
        production_blocking_count
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        steps.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_production_evidence_refresh_stop_conditions()),
    ))
}

pub(super) fn large_mod_production_evidence_step_json(
    id: &str,
    path: &Path,
    command: &str,
    result: Result<(), String>,
) -> String {
    match result {
        Ok(()) => format!(
            "    {{\"id\": {}, \"ok\": true, \"path\": {}, \"exists\": {}, \"command\": {}, \"error\": null}}",
            json_str(id),
            json_str(&path.display().to_string()),
            json_bool(path.exists()),
            json_str(command),
        ),
        Err(error) => format!(
            "    {{\"id\": {}, \"ok\": false, \"path\": {}, \"exists\": {}, \"command\": {}, \"error\": {}}}",
            json_str(id),
            json_str(&path.display().to_string()),
            json_bool(path.exists()),
            json_str(command),
            json_str(&error),
        ),
    }
}

pub(super) fn append_validation_dependency_args(map: &ArgMap, args: &mut Vec<String>) {
    for dep in repeated_values(map, "mod-path") {
        args.push("--mod-path".to_string());
        args.push(dep.to_string());
    }
    for dep in repeated_values(map, "dependency-mod") {
        args.push("--dependency-mod".to_string());
        args.push(dep.to_string());
    }
    for dep in repeated_values(map, "dependency-mod-path") {
        args.push("--dependency-mod-path".to_string());
        args.push(dep.to_string());
    }
    if map.flags.contains("auto-mod-paths") {
        args.push("--auto-mod-paths".to_string());
    }
    if map.flags.contains("resolve-dependencies") {
        args.push("--resolve-dependencies".to_string());
    }
    if let Some(launcher_dir) = value(map, "launcher-dir") {
        args.push("--launcher-dir".to_string());
        args.push(launcher_dir.to_string());
    }
}

pub(super) fn workflow_output_path(
    map: &ArgMap,
    mod_root: &Path,
    key: &str,
    default_name: &str,
) -> Result<PathBuf, String> {
    value(map, key)
        .map(normalize_path)
        .transpose()
        .map(|path| path.unwrap_or_else(|| mod_root.join(".hoi4skill").join(default_name)))
}

pub(super) fn workflow_request_text_source(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Option<PathBuf>, String> {
    if value(map, "text").is_none()
        || production_refresh_has_explicit_text_alignment(map)
        || value(map, "workflow-text-source").is_some()
    {
        return value(map, "workflow-text-source")
            .map(normalize_path)
            .transpose();
    }
    let path = mod_root
        .join(".hoi4skill")
        .join("author_intent_workflow_request.txt");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&path, value(map, "text").unwrap())
        .map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(Some(path))
}

pub(super) struct AuthorIntentWorkflowRun {
    pub(super) changed_files: Vec<String>,
    pub(super) result: Result<(), String>,
}

pub(super) struct AuthorIntentWorkflowBatch {
    pub(super) id: String,
    pub(super) system: String,
    pub(super) text: String,
    pub(super) output: PathBuf,
}

pub(super) fn run_author_intent_workflow_authoring(
    args: &[String],
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    author_output: &Path,
) -> AuthorIntentWorkflowRun {
    let input_text = match intent_text_from_args(map) {
        Ok(text) => text,
        Err(error) => {
            return AuthorIntentWorkflowRun {
                changed_files: Vec::new(),
                result: Err(error),
            };
        }
    };
    let batches = author_intent_workflow_batches(&input_text, mod_root, author_output);
    if batches.is_empty() {
        let author_args = author_intent_workflow_author_args(args, game_root, author_output, None);
        let result = run_author_intent_workflow_author_command(author_args, map);
        let changed_files = if result.is_ok() {
            author_intent_workflow_changed_files(author_output, mod_root).unwrap_or_default()
        } else {
            Vec::new()
        };
        return AuthorIntentWorkflowRun {
            changed_files,
            result,
        };
    }

    let mut entries = Vec::new();
    let mut changed_files = BTreeSet::new();
    let mut errors = Vec::new();
    for batch in &batches {
        let result = run_author_intent_workflow_batch_command(args, map, game_root, batch);
        let mut batch_error: Option<String> = None;
        if result.is_ok() {
            match author_intent_workflow_changed_files(&batch.output, mod_root) {
                Ok(batch_changed) => {
                    for changed in batch_changed {
                        changed_files.insert(changed);
                    }
                }
                Err(error) => {
                    batch_error = Some(format!("{} changed_files: {error}", batch.id));
                }
            }
        } else if let Err(error) = result {
            batch_error = Some(format!("{}: {error}", batch.id));
        }
        if let Some(error) = batch_error.as_ref() {
            errors.push(error.clone());
        }
        entries.push(author_intent_workflow_batch_entry_json(
            batch,
            batch_error.as_deref(),
        ));
    }
    let manifest = author_intent_workflow_author_manifest_json(&batches, &entries, &errors);
    let write_result = write_or_print(&manifest, Some(&author_output.display().to_string()));
    if let Err(error) = write_result {
        errors.push(error);
    }
    AuthorIntentWorkflowRun {
        changed_files: changed_files.into_iter().collect(),
        result: if errors.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "author-intent workflow batch authoring failed: {}",
                errors.join("; ")
            ))
        },
    }
}

pub(super) fn run_author_intent_workflow_author_command(
    mut author_args: Vec<String>,
    map: &ArgMap,
) -> Result<(), String> {
    if !map.flags.contains("execute") {
        author_args.push("--execute".to_string());
    }
    if !map.flags.contains("final-check") {
        author_args.push("--final-check".to_string());
    }
    cmd_author_intent(&author_args)
}

pub(super) fn run_author_intent_workflow_batch_command(
    args: &[String],
    map: &ArgMap,
    game_root: &Path,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    if batch.system == "localisation" {
        return run_author_intent_workflow_localisation_command(map, batch);
    }
    if batch.system == "event" && author_intent_workflow_event_cards_batch(&batch.text) {
        return run_author_intent_workflow_event_cards_command(map, game_root, batch);
    }
    if batch.system == "dynamic_modifier" {
        let mut dynamic_args = author_intent_workflow_author_args(
            args,
            game_root,
            &batch.output,
            Some(batch.text.as_str()),
        );
        if !map.flags.contains("execute") {
            dynamic_args.push("--execute".to_string());
        }
        if !map.flags.contains("final-check") {
            dynamic_args.push("--final-check".to_string());
        }
        return cmd_plan_dynamic_modifier_change(&dynamic_args);
    }
    let author_args = author_intent_workflow_author_args(
        args,
        game_root,
        &batch.output,
        Some(batch.text.as_str()),
    );
    run_author_intent_workflow_author_command(author_args, map)
}

pub(super) fn run_author_intent_workflow_event_cards_command(
    map: &ArgMap,
    game_root: &Path,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    let mod_root = normalize_path(&require_value(map, "mod-root")?)?;
    let input_dir = batch
        .output
        .parent()
        .map(|path| path.join("event_card_inputs"))
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("author_intent_event_cards")
        });
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let input = input_dir.join(format!("{}.txt", batch.id));
    fs::write(&input, &batch.text).map_err(|e| format!("write {}: {e}", input.display()))?;

    let mut event_args = vec![
        "--input".to_string(),
        input.display().to_string(),
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--tag".to_string(),
        value(map, "tag").unwrap_or("TAG").to_string(),
        "--prefix".to_string(),
        value(map, "prefix").unwrap_or("mod").to_string(),
        "--output".to_string(),
        batch.output.display().to_string(),
    ];
    event_args.push("--game-root".to_string());
    event_args.push(game_root.display().to_string());
    for mod_path in repeated_values(map, "mod-path") {
        event_args.push("--mod-path".to_string());
        event_args.push(mod_path.to_string());
    }
    if map.flags.contains("strict-code-index") {
        event_args.push("--strict-code-index".to_string());
    }
    if !map.flags.contains("final-check") {
        event_args.push("--final-check".to_string());
    }
    cmd_apply_event_cards(&event_args)
}

pub(super) fn run_author_intent_workflow_localisation_command(
    map: &ArgMap,
    batch: &AuthorIntentWorkflowBatch,
) -> Result<(), String> {
    let mod_root = normalize_path(&require_value(map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let tag = value(map, "tag").unwrap_or("TAG");
    let prefix = value(map, "prefix").unwrap_or("mod");
    let dependency_mods = dependency_mod_roots(map)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let placeholder_plan = author_placeholder_plan_json(&batch.text, &index);
    let mut errors = Vec::new();
    if !placeholder_plan.ok {
        errors.push("author placeholder plan blocked unresolved placeholders".to_string());
    }
    let entries = if errors.is_empty() {
        author_intent_workflow_localisation_entries(&batch.text, prefix, &index)?
    } else {
        BTreeMap::new()
    };
    if errors.is_empty() && entries.is_empty() {
        errors.push(
            "localisation batch requires `本地化：<key> = <text>` or visible text".to_string(),
        );
    }
    let loc_path = target_localisation_path(&mod_root, tag);
    let mut changed_files = Vec::new();
    if errors.is_empty() && append_localisation_entries(&loc_path, &entries)? {
        changed_files.push(relative_slash_path(&mod_root, &loc_path));
    }
    if errors.is_empty() {
        run_post_apply_checks(&mod_root, map, Some(&index), None)?;
    }
    let json = author_intent_workflow_localisation_report_json(
        &batch.text,
        prefix,
        tag,
        &loc_path,
        &entries,
        &changed_files,
        &placeholder_plan.json,
        &errors,
    );
    write_or_print(&json, Some(&batch.output.display().to_string()))?;
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

pub(super) fn author_intent_workflow_localisation_entries(
    text: &str,
    prefix: &str,
    index: &GameIndex,
) -> Result<BTreeMap<String, String>, String> {
    let mut entries = BTreeMap::new();
    let mut generated_idx = 1usize;
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(rest) = author_intent_workflow_localisation_rest(trimmed) else {
            continue;
        };
        let (key, value) =
            author_intent_workflow_localisation_key_value(rest, prefix, &mut generated_idx);
        let compiled = compile_author_localisation_placeholders_with_index(&value, index)?;
        entries.insert(key, compiled);
    }
    Ok(entries)
}

pub(super) fn author_intent_workflow_localisation_rest(line: &str) -> Option<&str> {
    for label in ["本地化", "localisation", "localization", "loc"] {
        for sep in ["：", ":"] {
            let needle = format!("{label}{sep}");
            if let Some((_, rest)) = line.split_once(&needle) {
                let rest = rest.trim();
                if !rest.is_empty() {
                    return Some(rest);
                }
            }
        }
    }
    None
}

pub(super) fn author_intent_workflow_localisation_key_value(
    rest: &str,
    prefix: &str,
    generated_idx: &mut usize,
) -> (String, String) {
    for sep in ["=", "＝"] {
        if let Some((key, value)) = rest.split_once(sep) {
            let key = key.trim().trim_matches('`');
            if author_intent_workflow_localisation_key_like(key) {
                return (key.to_string(), cleanup_request_value(value));
            }
        }
    }
    if let Some((key, value)) = split_field(rest) {
        let key = key.trim().trim_matches('`');
        if author_intent_workflow_localisation_key_like(key) {
            return (key.to_string(), cleanup_request_value(value));
        }
    }
    let key = format!(
        "{}_user_loc_{}",
        sanitize_identifier_part(prefix, "mod"),
        *generated_idx
    );
    *generated_idx += 1;
    (key, cleanup_request_value(rest))
}

pub(super) fn author_intent_workflow_localisation_key_like(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '-')
}

pub(super) fn author_intent_workflow_localisation_report_json(
    input: &str,
    prefix: &str,
    tag: &str,
    loc_path: &Path,
    entries: &BTreeMap<String, String>,
    changed_files: &[String],
    placeholder_plan_json: &str,
    errors: &[String],
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.author_intent_workflow_localisation_apply.v1\",\n  \"ok\": {},\n  \"input\": {},\n  \"prefix\": {},\n  \"tag\": {},\n  \"target\": {},\n  \"entry_count\": {},\n  \"entries\": {},\n  \"changed_files\": {},\n  \"placeholder_plan\": {},\n  \"errors\": {},\n  \"rule\": {}\n}}\n",
        json_bool(errors.is_empty()),
        json_str(input),
        json_str(prefix),
        json_str(tag),
        json_str(&loc_path.display().to_string()),
        entries.len(),
        json_object(entries),
        json_array(changed_files),
        placeholder_plan_json,
        json_array(errors),
        json_str("Standalone localisation may write only compiled_text after indexed placeholder checks; unresolved icons, tags, cosmetic aliases, or colours must block and ask.")
    )
}

pub(super) fn author_intent_workflow_author_args(
    args: &[String],
    game_root: &Path,
    author_output: &Path,
    override_text: Option<&str>,
) -> Vec<String> {
    let workflow_value_keys = [
        "output",
        "author-output",
        "evidence-output",
        "changed-output",
        "baseline-output",
        "game-root",
        "hoi4-path",
        "changed",
        "changed-file",
        "changed-list",
        "changed-files",
        "workflow-text-source",
        "repair-context-output",
        "repair-context-markdown-output",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let override_text_keys = ["text", "input", "intent"]
        .into_iter()
        .collect::<BTreeSet<_>>();
    let workflow_flag_keys = [
        "skip-audits",
        "refresh-validation-baseline",
        "write-validation-baseline",
        "require-ready",
        "no-repair-context",
        "skip-repair-context",
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(key) = arg.strip_prefix("--") {
            let has_value = i + 1 < args.len() && !args[i + 1].starts_with("--");
            if workflow_value_keys.contains(key) {
                i += if has_value { 2 } else { 1 };
                continue;
            }
            if override_text.is_some() && override_text_keys.contains(key) {
                i += if has_value { 2 } else { 1 };
                continue;
            }
            if workflow_flag_keys.contains(key) {
                i += if has_value { 2 } else { 1 };
                continue;
            }
            out.push(arg.clone());
            if has_value {
                out.push(args[i + 1].clone());
                i += 2;
            } else {
                i += 1;
            }
        } else {
            out.push(arg.clone());
            i += 1;
        }
    }
    if let Some(text) = override_text {
        out.push("--text".to_string());
        out.push(text.to_string());
    }
    out.push("--game-root".to_string());
    out.push(game_root.display().to_string());
    out.push("--output".to_string());
    out.push(author_output.display().to_string());
    out
}

pub(super) fn author_intent_workflow_batches(
    input_text: &str,
    mod_root: &Path,
    author_output: &Path,
) -> Vec<AuthorIntentWorkflowBatch> {
    let chunks = author_intent_workflow_parent_chunks(input_text);
    if chunks.len() <= 1
        && !chunks.first().is_some_and(|(system, _)| {
            matches!(system.as_str(), "dynamic_modifier" | "localisation")
                || (system == "event" && author_intent_workflow_event_cards_batch(input_text))
        })
    {
        return Vec::new();
    }
    let parent = author_output
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| mod_root.join(".hoi4skill"));
    let dir = parent.join("author_intent_workflow_author_parts");
    chunks
        .into_iter()
        .enumerate()
        .map(|(idx, (system, text))| {
            let id = format!("{:03}_{}", idx + 1, system);
            let text = normalize_author_intent_workflow_batch_text(&system, &text);
            AuthorIntentWorkflowBatch {
                output: dir.join(format!("{id}.json")),
                id,
                system,
                text,
            }
        })
        .collect()
}

pub(super) fn normalize_author_intent_workflow_batch_text(system: &str, text: &str) -> String {
    if system == "event" {
        return normalize_author_intent_workflow_event_cards_text(text);
    }
    if system != "focus" {
        return text.to_string();
    }
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some((key, value)) = split_field(line.trim()) {
            if key.trim() == "民族精神" && !value.trim().is_empty() {
                out.push("增加民族精神：".to_string());
                out.push(format!("{}：", value.trim()));
                continue;
            }
        }
        out.push(line.to_string());
    }
    out.join("\n")
}

pub(super) fn author_intent_workflow_event_cards_batch(text: &str) -> bool {
    if text.matches("事件：").count() + text.matches("事件:").count() > 1 {
        return true;
    }
    text.lines().any(|line| {
        let Some((key, value)) = split_field(line.trim()) else {
            return false;
        };
        let key = key.trim();
        let value = value.trim();
        key.contains("后续事件")
            || key.contains("随机后续事件")
            || key.contains("隐藏效果")
            || key.contains("收尾效果")
            || key.contains("收尾隐藏效果")
            || key.contains("选项A")
            || key.contains("效果A")
            || key.contains("延迟A")
            || key.contains("后续类型")
            || key.contains("后续作用域")
            || (key == "类型" && value.contains("新闻"))
    })
}

pub(super) fn normalize_author_intent_workflow_event_cards_text(text: &str) -> String {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((key, value)) = split_field(trimmed) {
            let key = key.trim();
            let value = value.trim();
            if key == "效果" && !value.is_empty() {
                out.push(format!("效果A：{value}"));
                continue;
            }
            if key == "选项" && !value.is_empty() {
                out.push(format!("选项A：{value}"));
                continue;
            }
            if key == "后续事件" && !value.is_empty() {
                out.push(format!("后续事件A：{value}"));
                continue;
            }
            if key == "延迟" && !value.is_empty() {
                out.push(format!("延迟A：{value}"));
                continue;
            }
            if key == "后续类型" && !value.is_empty() {
                out.push(format!("后续类型A：{value}"));
                continue;
            }
            if key == "后续作用域" && !value.is_empty() {
                out.push(format!("后续作用域A：{value}"));
                continue;
            }
        }
        out.push(line.to_string());
    }
    out.join("\n")
}

pub(super) fn author_intent_workflow_parent_chunks(input_text: &str) -> Vec<(String, String)> {
    let mut chunks: Vec<(String, Vec<String>)> = Vec::new();
    let mut current_system: Option<String> = None;
    let mut current_lines = Vec::new();
    for raw_line in input_text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        for part in line.split(['；', ';']) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(system) =
                author_intent_workflow_parent_system(part, current_system.as_deref())
            {
                let keep_event_chain_batch =
                    current_system.as_deref() == Some("event") && system == "event";
                if current_system.is_some() && !current_lines.is_empty() && !keep_event_chain_batch
                {
                    chunks.push((
                        current_system.take().unwrap(),
                        std::mem::take(&mut current_lines),
                    ));
                }
                if !keep_event_chain_batch {
                    current_system = Some(system);
                }
            }
            current_lines.push(part.to_string());
        }
    }
    if let Some(system) = current_system {
        if !current_lines.is_empty() {
            chunks.push((system, current_lines));
        }
    }
    chunks
        .into_iter()
        .map(|(system, lines)| (system, lines.join("\n")))
        .collect()
}

pub(super) fn author_intent_workflow_parent_system(
    line: &str,
    current_system: Option<&str>,
) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let key = split_field(line).map(|(key, _)| key.trim()).unwrap_or(line);
    let key_lower = key.to_ascii_lowercase();
    if key.contains("国策")
        || key.contains("焦点")
        || key_lower.contains("focus")
        || key_lower.contains("national focus")
    {
        return Some("focus".to_string());
    }
    if key.contains("事件")
        || key.contains("新闻")
        || key_lower.contains("event")
        || lower.starts_with("event:")
        || lower.starts_with("event：")
    {
        return Some("event".to_string());
    }
    if key.contains("决议") || key_lower.contains("decision") {
        return Some("decision".to_string());
    }
    if (key.contains("动态修正")
        || key_lower.contains("dynamic modifier")
        || key_lower.contains("dynamic_modifier"))
        && (current_system.is_none()
            || current_system == Some("dynamic_modifier")
            || author_intent_workflow_line_has_inline_numeric_effect(line))
    {
        return Some("dynamic_modifier".to_string());
    }
    if key.contains("本地化")
        || key_lower.contains("localisation")
        || key_lower.contains("localization")
    {
        return Some("localisation".to_string());
    }
    None
}

pub(super) fn author_intent_workflow_line_has_inline_numeric_effect(line: &str) -> bool {
    let Some((_, value)) = split_field(line) else {
        return false;
    };
    let value = value.trim();
    (value.contains('+') || value.contains('-') || value.contains('=') || value.contains('＝'))
        && value.chars().any(|ch| ch.is_ascii_digit())
}

pub(super) fn author_intent_workflow_batch_entry_json(
    batch: &AuthorIntentWorkflowBatch,
    error: Option<&str>,
) -> String {
    format!(
        "    {{\"id\": {}, \"system\": {}, \"text\": {}, \"report\": {}, \"ok\": {}, \"error\": {}}}",
        json_str(&batch.id),
        json_str(&batch.system),
        json_str(&batch.text),
        json_str(&batch.output.display().to_string()),
        json_bool(error.is_none()),
        json_optional_str(error),
    )
}

pub(super) fn author_intent_workflow_author_manifest_json(
    batches: &[AuthorIntentWorkflowBatch],
    entries: &[String],
    errors: &[String],
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.author_intent_workflow_author_batch.v1\",\n  \"ok\": {},\n  \"batch_count\": {},\n  \"error_count\": {},\n  \"errors\": {},\n  \"entries\": [\n{}\n  ]\n}}\n",
        json_bool(errors.is_empty()),
        batches.len(),
        errors.len(),
        json_array(errors),
        entries.join(",\n"),
    )
}

pub(super) fn author_intent_workflow_changed_files(
    author_output: &Path,
    mod_root: &Path,
) -> Result<Vec<String>, String> {
    let text = read_utf8_lossy(author_output)?;
    let mut changed = BTreeSet::new();
    for raw in parse_json_string_array_field(&text, "changed_files") {
        changed.insert(normalize_author_intent_workflow_changed_path(
            mod_root, &raw,
        )?);
    }
    Ok(changed.into_iter().collect())
}

pub(super) fn normalize_author_intent_workflow_changed_path(
    mod_root: &Path,
    raw: &str,
) -> Result<String, String> {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        Ok(relative_slash_path(mod_root, &path))
    } else {
        Ok(slash_path(&path))
    }
}

pub(super) fn write_author_intent_workflow_changed_file(
    changed_output: &Path,
    changed_files: &[String],
) -> Result<(), String> {
    if let Some(parent) = changed_output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(changed_output, changed_files.join("\n") + "\n")
        .map_err(|e| format!("write {}: {e}", changed_output.display()))
}

pub(super) fn append_author_intent_workflow_text_alignment_args(
    map: &ArgMap,
    request_text_source: Option<&Path>,
    args: &mut Vec<String>,
) {
    if production_refresh_has_explicit_text_alignment(map) {
        append_text_alignment_args(map, args);
    } else if let Some(path) = request_text_source {
        args.push("--text-source".to_string());
        args.push(path.display().to_string());
    }
}

pub(crate) fn run_author_intent_workflow_repair_context_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    baseline_output: &Path,
    changed_files: &[String],
    request_text_source: Option<&Path>,
    evidence_output: &Path,
    evidence_error: Option<&str>,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-context") || map.flags.contains("skip-repair-context") {
        return Ok(());
    }
    if changed_files.is_empty() {
        return Ok(());
    }
    let needs_repair_context = evidence_error.is_some()
        || read_utf8_lossy(evidence_output)
            .ok()
            .as_deref()
            .is_some_and(|text| {
                text.contains("\"id\": \"strict_validation\", \"ok\": false")
                    || !text.contains("\"id\": \"strict_validation\", \"ok\": true")
            });
    if !needs_repair_context {
        return Ok(());
    }
    let mut repair_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--baseline".to_string(),
        baseline_output.display().to_string(),
        "--output".to_string(),
        repair_context_output.display().to_string(),
        "--markdown-output".to_string(),
        repair_context_markdown.display().to_string(),
    ];
    append_validation_dependency_args(map, &mut repair_args);
    append_changed_only_args(changed_files, &mut repair_args);
    append_author_intent_workflow_text_alignment_args(map, request_text_source, &mut repair_args);
    append_author_intent_workflow_repair_tuning_args(map, &mut repair_args);
    cmd_validate_repair_context(&repair_args)
}

pub(crate) fn run_author_intent_workflow_repair_bundle_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    baseline_output: &Path,
    changed_output: &Path,
    changed_files: &[String],
    request_text_source: Option<&Path>,
    evidence_output: &Path,
    evidence_error: Option<&str>,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
    repair_bundle_output: &Path,
    repair_bundle_dir: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-bundle")
        || map.flags.contains("skip-repair-bundle")
        || map.flags.contains("no-repair-context")
        || map.flags.contains("skip-repair-context")
    {
        return Ok(());
    }
    if changed_files.is_empty() {
        return Ok(());
    }
    let needs_repair_bundle = evidence_error.is_some()
        || repair_context_output.exists()
        || repair_context_markdown.exists()
        || read_utf8_lossy(evidence_output)
            .ok()
            .as_deref()
            .is_some_and(|text| {
                text.contains("\"id\": \"strict_validation\", \"ok\": false")
                    || !text.contains("\"id\": \"strict_validation\", \"ok\": true")
            });
    if !needs_repair_bundle {
        return Ok(());
    }
    let mut bundle_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--baseline".to_string(),
        baseline_output.display().to_string(),
        "--changed-only".to_string(),
        "--changed-list".to_string(),
        changed_output.display().to_string(),
        "--output-dir".to_string(),
        repair_bundle_dir.display().to_string(),
        "--output".to_string(),
        repair_bundle_output.display().to_string(),
    ];
    if let Some(edit_context) = value(map, "edit-context").or_else(|| value(map, "context")) {
        bundle_args.push("--edit-context".to_string());
        bundle_args.push(edit_context.to_string());
    } else if let Some(input) = value(map, "input").or_else(|| value(map, "copy")) {
        bundle_args.push("--input".to_string());
        bundle_args.push(input.to_string());
    } else if let Some(source) = request_text_source {
        bundle_args.push("--input".to_string());
        bundle_args.push(source.display().to_string());
    } else if repair_context_markdown.exists() {
        bundle_args.push("--edit-context".to_string());
        bundle_args.push(repair_context_markdown.display().to_string());
    } else {
        return Err(
            "author-intent workflow cannot build repair bundle without --text, --input, or --edit-context"
                .to_string(),
        );
    }
    if !bundle_args.iter().any(|arg| arg == "--edit-context") {
        bundle_args.push("--tag".to_string());
        bundle_args.push(value(map, "tag").unwrap_or("TAG").to_string());
        bundle_args.push("--prefix".to_string());
        bundle_args.push(value(map, "prefix").unwrap_or("mod").to_string());
    }
    append_validation_dependency_args(map, &mut bundle_args);
    append_author_intent_workflow_text_alignment_args(map, request_text_source, &mut bundle_args);
    append_author_intent_workflow_repair_tuning_args(map, &mut bundle_args);
    if map.flags.contains("fast-repair-bundle")
        || map.flags.contains("fast-repair")
        || map.flags.contains("no-repair-code-examples")
    {
        bundle_args.push("--no-code-examples".to_string());
    }
    if let Some(request) = value(map, "request").or_else(|| value(map, "text")) {
        bundle_args.push("--request".to_string());
        bundle_args.push(request.to_string());
    }
    cmd_ai_repair_bundle(&bundle_args)
}

pub(super) fn append_author_intent_workflow_repair_tuning_args(
    map: &ArgMap,
    args: &mut Vec<String>,
) {
    if let Some(max_items) = value(map, "repair-max-items")
        .or_else(|| value(map, "max-repair-items"))
        .or_else(|| value(map, "max-repair-context-items"))
    {
        args.push("--max-items".to_string());
        args.push(max_items.to_string());
    }
    if let Some(max_examples) =
        value(map, "repair-max-examples").or_else(|| value(map, "max-repair-examples"))
    {
        args.push("--max-examples".to_string());
        args.push(max_examples.to_string());
    }
}

pub(super) fn run_author_intent_workflow_retrieved_context_if_needed(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    request_text_source: Option<&Path>,
    author_output: &Path,
    author_error: Option<&str>,
    retrieved_context_output: &Path,
    retrieved_context_markdown: &Path,
) -> Result<(), String> {
    if map.flags.contains("no-repair-context") || map.flags.contains("skip-repair-context") {
        return Ok(());
    }
    let Some(author_error) = author_error else {
        return Ok(());
    };
    let queries = author_intent_workflow_retrieval_queries(
        map,
        request_text_source,
        author_output,
        author_error,
    );
    if queries.is_empty() {
        return Ok(());
    }
    let package = WorkPackage {
        id: "author_intent_workflow".to_string(),
        kind: "workflow".to_string(),
        title: "Author Intent Workflow Repair".to_string(),
        allowed_paths: vec![
            "common/national_focus".to_string(),
            "common/ideas".to_string(),
            "common/decisions".to_string(),
            "common/dynamic_modifiers".to_string(),
            "common/scripted_effects".to_string(),
            "events".to_string(),
            "localisation".to_string(),
        ],
        deliverables: vec![
            "repair structured author-intent input".to_string(),
            "rerun Rust writer with final-check".to_string(),
        ],
        validation_steps: vec![
            "author-intent-workflow".to_string(),
            "validate --strict-code-index".to_string(),
        ],
    };
    let game_root_text = game_root.display().to_string();
    let context = build_work_package_run_retrieved_repair_context(
        &package,
        mod_root,
        Some(&game_root_text),
        &queries,
        map,
    );
    if let Some(parent) = retrieved_context_output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if let Some(parent) = retrieved_context_markdown.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(retrieved_context_output, context.json)
        .map_err(|e| format!("write {}: {e}", retrieved_context_output.display()))?;
    fs::write(retrieved_context_markdown, context.markdown)
        .map_err(|e| format!("write {}: {e}", retrieved_context_markdown.display()))
}

pub(super) fn author_intent_workflow_retrieval_queries(
    map: &ArgMap,
    request_text_source: Option<&Path>,
    author_output: &Path,
    author_error: &str,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, "author-intent workflow strict-code-index");
    push_work_package_repair_query(&mut queries, author_error);
    push_author_intent_workflow_backtick_queries(&mut queries, author_error);
    for query in ai_output_insurance_error_queries(author_error) {
        push_work_package_repair_query(&mut queries, &query);
    }
    if let Some(text) = value(map, "text") {
        for line in text.lines() {
            push_work_package_repair_query(&mut queries, line);
            for query in ai_output_insurance_error_queries(line) {
                push_work_package_repair_query(&mut queries, &query);
            }
        }
    }
    if let Some(input) = value(map, "input").and_then(|path| normalize_path(path).ok()) {
        if let Ok(text) = read_text_document(&input) {
            for line in text.lines() {
                push_work_package_repair_query(&mut queries, line);
            }
        }
    }
    if let Some(path) = request_text_source {
        if let Ok(text) = read_utf8_lossy(path) {
            for line in text.lines() {
                push_work_package_repair_query(&mut queries, line);
            }
        }
    }
    if let Ok(text) = read_utf8_lossy(author_output) {
        for line in text.lines() {
            push_author_intent_workflow_backtick_queries(&mut queries, line);
            push_work_package_repair_query(&mut queries, line);
            for query in ai_output_insurance_error_queries(line) {
                push_work_package_repair_query(&mut queries, &query);
            }
            for token in ai_output_insurance_code_tokens(line) {
                push_work_package_repair_query(&mut queries, &token);
            }
        }
    }
    queries.truncate(60);
    queries
}

pub(super) fn push_author_intent_workflow_backtick_queries(out: &mut Vec<String>, text: &str) {
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        let symbol = rest[..end].trim();
        if author_intent_workflow_code_symbol_like(symbol) {
            push_work_package_repair_query(out, symbol);
        }
        rest = &rest[end + 1..];
    }
}

pub(super) fn author_intent_workflow_code_symbol_like(symbol: &str) -> bool {
    let mut chars = symbol.chars();
    chars
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
        && (symbol.contains('_') || symbol.contains('.') || symbol.len() >= 4)
}

pub(super) fn author_intent_workflow_report(
    mod_root: &Path,
    game_root: &Path,
    baseline_output: &Path,
    author_output: &Path,
    evidence_output: &Path,
    changed_output: &Path,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
    repair_bundle_output: &Path,
    repair_bundle_dir: &Path,
    retrieved_context_output: &Path,
    retrieved_context_markdown: &Path,
    changed_files: &[String],
    baseline_error: Option<&str>,
    author_error: Option<&str>,
    evidence_error: Option<&str>,
    repair_context_error: Option<&str>,
    repair_bundle_error: Option<&str>,
    retrieved_context_error: Option<&str>,
) -> String {
    let evidence_text = read_utf8_lossy(evidence_output).ok();
    let evidence_status = evidence_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let evidence_failed_steps = evidence_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "failed_step_count"));
    let production_blocking_count = evidence_text
        .as_deref()
        .and_then(|text| status_json_usize_field(text, "production_blocking_count"));
    let strict_validation_ok = evidence_text
        .as_deref()
        .is_some_and(|text| text.contains("\"id\": \"strict_validation\", \"ok\": true"));
    let semiauto_ready = evidence_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let release_ready = evidence_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "release_ready", true));
    let repair_context_generated =
        repair_context_output.exists() || repair_context_markdown.exists();
    let repair_context_status = read_utf8_lossy(repair_context_output)
        .ok()
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let repair_bundle_generated = repair_bundle_output.exists() || repair_bundle_dir.exists();
    let repair_bundle_status = read_utf8_lossy(repair_bundle_output)
        .ok()
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let retrieved_context_generated =
        retrieved_context_output.exists() || retrieved_context_markdown.exists();
    let retrieved_context_status = read_utf8_lossy(retrieved_context_output)
        .ok()
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let status = if baseline_error.is_some() {
        "baseline_failed"
    } else if author_error.is_some() {
        "author_failed"
    } else if changed_files.is_empty() {
        "no_changed_files"
    } else if evidence_error.is_some() {
        "evidence_failed"
    } else if !strict_validation_ok {
        "strict_validation_failed"
    } else if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "written_validated"
    };
    let ok = matches!(
        status,
        "release_ready" | "semiauto_ready" | "written_validated"
    );
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-production-evidence-refresh --mod-root {} --game-root {} --changed-file {} --output {}",
            mod_root.display(),
            game_root.display(),
            changed_output.display(),
            evidence_output.display()
        ),
        format!(
            "hoi4skill validate {} --game-root {} --strict-code-index --changed-only --changed-list {} --baseline {}",
            mod_root.display(),
            game_root.display(),
            changed_output.display(),
            baseline_output.display()
        ),
        format!(
            "hoi4skill ai-repair-bundle {} --game-root {} --baseline {} --changed-only --changed-list {} --output-dir {} --output {}",
            mod_root.display(),
            game_root.display(),
            baseline_output.display(),
            changed_output.display(),
            repair_bundle_dir.display(),
            repair_bundle_output.display()
        ),
    ];
    let delivery_artifacts = author_intent_workflow_delivery_artifacts(
        baseline_output,
        author_output,
        evidence_output,
        changed_output,
        repair_context_output,
        repair_context_markdown,
        repair_bundle_output,
        repair_bundle_dir,
        retrieved_context_output,
        retrieved_context_markdown,
    );
    let supported_input_modes = vec![
        "plain_text".to_string(),
        "docx_word".to_string(),
        "xlsx_excel".to_string(),
        "csv_table".to_string(),
    ];
    let stop_conditions = vec![
        "If status is baseline_failed, fix existing validation baseline before AI writes.".to_string(),
        "If status is author_failed, inspect author_report and retrieved_code_context; the Rust writer rejected missing context or unsafe code.".to_string(),
        "If status is strict_validation_failed, use validation repair context and ai_repair_bundle before accepting generated code.".to_string(),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.author_intent_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"supported_input_modes\": {},\n  \"baseline_report\": {},\n  \"author_report\": {},\n  \"evidence_report\": {},\n  \"changed_file\": {},\n  \"repair_context_report\": {},\n  \"repair_context_markdown\": {},\n  \"repair_context_generated\": {},\n  \"repair_context_status\": {},\n  \"repair_bundle_report\": {},\n  \"repair_bundle_output_dir\": {},\n  \"repair_bundle_generated\": {},\n  \"repair_bundle_status\": {},\n  \"retrieved_code_context_report\": {},\n  \"retrieved_code_context_markdown\": {},\n  \"retrieved_code_context_generated\": {},\n  \"retrieved_code_context_status\": {},\n  \"delivery_artifacts\": {},\n  \"changed_count\": {},\n  \"changed_files\": {},\n  \"strict_validation_ok\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"evidence_status\": {},\n  \"evidence_failed_step_count\": {},\n  \"production_blocking_count\": {},\n  \"baseline_error\": {},\n  \"author_error\": {},\n  \"evidence_error\": {},\n  \"repair_context_error\": {},\n  \"repair_bundle_error\": {},\n  \"retrieved_code_context_error\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&supported_input_modes),
        json_str(&baseline_output.display().to_string()),
        json_str(&author_output.display().to_string()),
        json_str(&evidence_output.display().to_string()),
        json_str(&changed_output.display().to_string()),
        json_str(&repair_context_output.display().to_string()),
        json_str(&repair_context_markdown.display().to_string()),
        json_bool(repair_context_generated),
        json_optional_str(repair_context_status.as_deref()),
        json_str(&repair_bundle_output.display().to_string()),
        json_str(&repair_bundle_dir.display().to_string()),
        json_bool(repair_bundle_generated),
        json_optional_str(repair_bundle_status.as_deref()),
        json_str(&retrieved_context_output.display().to_string()),
        json_str(&retrieved_context_markdown.display().to_string()),
        json_bool(retrieved_context_generated),
        json_optional_str(retrieved_context_status.as_deref()),
        delivery_artifacts,
        changed_files.len(),
        json_array(changed_files),
        json_bool(strict_validation_ok),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_optional_str(evidence_status.as_deref()),
        evidence_failed_steps
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        production_blocking_count
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(baseline_error),
        json_optional_str(author_error),
        json_optional_str(evidence_error),
        json_optional_str(repair_context_error),
        json_optional_str(repair_bundle_error),
        json_optional_str(retrieved_context_error),
        json_array(&next_commands),
        json_array(&stop_conditions),
    )
}

pub(super) fn author_intent_workflow_delivery_artifacts(
    baseline_output: &Path,
    author_output: &Path,
    evidence_output: &Path,
    changed_output: &Path,
    repair_context_output: &Path,
    repair_context_markdown: &Path,
    repair_bundle_output: &Path,
    repair_bundle_dir: &Path,
    retrieved_context_output: &Path,
    retrieved_context_markdown: &Path,
) -> String {
    let artifacts = [
        ("validation_baseline", baseline_output),
        ("author_report", author_output),
        ("production_evidence", evidence_output),
        ("changed_list", changed_output),
        ("validation_repair_context", repair_context_output),
        ("validation_repair_markdown", repair_context_markdown),
        ("ai_repair_bundle", repair_bundle_output),
        ("ai_repair_bundle_dir", repair_bundle_dir),
        ("retrieved_code_context", retrieved_context_output),
        (
            "retrieved_code_context_markdown",
            retrieved_context_markdown,
        ),
    ];
    let entries = artifacts
        .iter()
        .map(|(name, path)| {
            format!(
                "{{\"name\": {}, \"path\": {}, \"exists\": {}}}",
                json_str(name),
                json_str(&path.display().to_string()),
                json_bool(path.exists())
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{entries}]")
}

pub(super) fn append_changed_only_args(changed_paths: &[String], args: &mut Vec<String>) {
    if changed_paths.is_empty() {
        return;
    }
    args.push("--changed-only".to_string());
    for changed in changed_paths {
        args.push("--changed".to_string());
        args.push(changed.clone());
    }
}

pub(super) fn production_refresh_has_explicit_text_alignment(map: &ArgMap) -> bool {
    [
        "text-source",
        "source-file",
        "input",
        "expect-title",
        "expect-text",
    ]
    .iter()
    .any(|key| !repeated_values(map, key).is_empty())
}

pub(super) fn append_text_alignment_args(map: &ArgMap, args: &mut Vec<String>) {
    for key in ["text-source", "source-file", "input"] {
        for value in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for key in ["expect-title", "expect-text"] {
        for value in repeated_values(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for key in ["sheet", "tag", "prefix"] {
        if let Some(value) = value(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
}

pub(super) fn write_empty_text_alignment_report(
    mod_root: &Path,
    output: &Path,
) -> Result<(), String> {
    let report = text_alignment_report(mod_root, Vec::new())?;
    fs::write(output, text_alignment_report_json(&report))
        .map_err(|e| format!("write {}: {e}", output.display()))
}

pub(super) fn collect_optional_production_validation_changed_paths(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Vec<String>, String> {
    let mut changed = BTreeSet::new();
    for raw in repeated_values(map, "changed") {
        changed.insert(normalize_production_validation_changed_path(mod_root, raw)?);
    }
    for raw in repeated_values(map, "changed-file") {
        let path = production_changed_list_path(mod_root, raw)?;
        if path.exists() && production_changed_file_arg_is_list(raw, &path) {
            for item in read_changed_paths_file(&path)? {
                changed.insert(normalize_production_validation_changed_path(
                    mod_root, &item,
                )?);
            }
        } else {
            changed.insert(normalize_production_validation_changed_path(mod_root, raw)?);
        }
    }
    for raw in repeated_values(map, "changed-list")
        .into_iter()
        .chain(repeated_values(map, "changed-files").into_iter())
    {
        let path = production_changed_list_path(mod_root, raw)?;
        for item in read_changed_paths_file(&path)? {
            changed.insert(normalize_production_validation_changed_path(
                mod_root, &item,
            )?);
        }
    }
    for report_path in production_author_report_paths(map, mod_root)? {
        for item in production_changed_paths_from_author_report(mod_root, &report_path)? {
            changed.insert(item);
        }
    }
    Ok(changed.into_iter().collect())
}

pub(super) fn production_author_report_paths(
    map: &ArgMap,
    mod_root: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for raw in repeated_values(map, "author-report")
        .into_iter()
        .chain(repeated_values(map, "author-output").into_iter())
    {
        paths.push(production_changed_list_path(mod_root, raw)?);
    }
    if !map.flags.contains("ignore-default-author-report")
        && !map.flags.contains("no-default-author-report")
    {
        let default = mod_root
            .join(".hoi4skill")
            .join("author_intent_workflow_author.json");
        if default.exists() {
            paths.push(default);
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(crate) fn production_changed_paths_from_author_report(
    mod_root: &Path,
    report_path: &Path,
) -> Result<Vec<String>, String> {
    let mut visited = BTreeSet::new();
    production_changed_paths_from_author_report_inner(mod_root, report_path, &mut visited)
}

pub(super) fn production_changed_paths_from_author_report_inner(
    mod_root: &Path,
    report_path: &Path,
    visited: &mut BTreeSet<PathBuf>,
) -> Result<Vec<String>, String> {
    if !report_path.exists() {
        return Err(format!(
            "author report does not exist: {}",
            report_path.display()
        ));
    }
    let canonical = report_path
        .canonicalize()
        .unwrap_or_else(|_| report_path.to_path_buf());
    if !visited.insert(canonical) {
        return Ok(Vec::new());
    }
    let text = read_utf8_lossy(report_path)?;
    let mut changed = BTreeSet::new();
    for raw in parse_json_string_array_field(&text, "changed_files") {
        changed.insert(normalize_production_validation_changed_path(
            mod_root, &raw,
        )?);
    }
    let parent = report_path.parent().unwrap_or(mod_root);
    for raw in status_json_string_field_values(&text, "report") {
        let nested = PathBuf::from(&raw);
        let nested = if nested.is_absolute() {
            nested
        } else {
            parent.join(nested)
        };
        if nested.exists() {
            for item in
                production_changed_paths_from_author_report_inner(mod_root, &nested, visited)?
            {
                changed.insert(item);
            }
        }
    }
    Ok(changed.into_iter().collect())
}

pub(super) fn production_changed_list_path(mod_root: &Path, raw: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        normalize_path(raw)
    } else {
        Ok(mod_root.join(path))
    }
}

pub(super) fn production_changed_file_arg_is_list(raw: &str, path: &Path) -> bool {
    let slash = raw.replace('\\', "/");
    slash.contains("/.hoi4skill/")
        || slash.starts_with(".hoi4skill/")
        || path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("changed_"))
}

pub(super) fn normalize_production_validation_changed_path(
    mod_root: &Path,
    raw: &str,
) -> Result<String, String> {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        Ok(relative_slash_path(mod_root, &path))
    } else {
        Ok(slash_path(&path))
    }
}

pub(super) fn large_mod_production_evidence_refresh_stop_conditions() -> Vec<String> {
    vec![
        "This command refreshes evidence; it does not mark failed audits as passed.".to_string(),
        "If production_gate remains blocked, follow the listed next_commands instead of claiming readiness.".to_string(),
        "Strict validation is only refreshed when --game-root is supplied; batch acceptance and AI context contracts still require their dedicated commands.".to_string(),
    ]
}

pub(super) fn large_mod_package_context_refresh_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let selected_package = value(map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        ));
    }
    let runs_dir = mod_root.join(".hoi4skill").join("work_package_runs");
    fs::create_dir_all(&runs_dir).map_err(|e| format!("create {}: {e}", runs_dir.display()))?;
    let mut generated_count = 0usize;
    let mut entries = Vec::new();
    for package in selected {
        let output_dir = runs_dir.join(&package.id).join("authoring");
        let result = write_work_package_authoring_pack(
            blueprint,
            package,
            packages,
            blueprint_path,
            Some(mod_root),
            &output_dir,
        );
        let context_path = output_dir.join("context.md");
        let manifest_path = output_dir.join("manifest.json");
        match result {
            Ok(_) => {
                generated_count += 1;
                entries.push(format!(
                    "    {{\"package\": {}, \"ok\": true, \"context\": {}, \"manifest\": {}, \"error\": null}}",
                    json_str(&package.id),
                    json_str(&context_path.display().to_string()),
                    json_str(&manifest_path.display().to_string()),
                ));
            }
            Err(error) => entries.push(format!(
                "    {{\"package\": {}, \"ok\": false, \"context\": {}, \"manifest\": {}, \"error\": {}}}",
                json_str(&package.id),
                json_str(&context_path.display().to_string()),
                json_str(&manifest_path.display().to_string()),
                json_str(&error),
            )),
        }
    }
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!("hoi4skill large-mod-package-context-refresh --mod-root {root} --output .hoi4skill/package_context_refresh.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_package_context_refresh.v1\",\n  \"status\": {},\n  \"context_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"selected_package_count\": {},\n  \"generated_count\": {},\n  \"entries\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(if generated_count == entries.len() {
            "context_ready"
        } else {
            "needs_review"
        }),
        json_bool(generated_count == entries.len()),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        entries.len(),
        generated_count,
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_package_context_refresh_stop_conditions()),
    ))
}

pub(super) fn large_mod_package_context_refresh_stop_conditions() -> Vec<String> {
    vec![
        "Package context refresh only writes .hoi4skill authoring evidence; it does not modify game content.".to_string(),
        "Do not use generated context as permission to write outside the listed allowed edit surface.".to_string(),
        "Production readiness still requires strict validation, content audits, text alignment, and production gate.".to_string(),
    ]
}

pub(super) fn large_mod_ai_context_contract_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    map: &ArgMap,
) -> Result<String, String> {
    let (package_context_ok, _item, package_context_blockers) =
        large_mod_production_gate_package_context_json(mod_root, blueprint_path, packages)?;
    let mut allowed_edit_surface = packages
        .iter()
        .flat_map(work_package_boundary_allowed_prefixes)
        .collect::<Vec<_>>();
    allowed_edit_surface.sort();
    allowed_edit_surface.dedup();
    if allowed_edit_surface.is_empty() {
        allowed_edit_surface.push(".hoi4skill/work_package_runs/".to_string());
    }
    let root = mod_root.display().to_string();
    let mut missing_evidence = Vec::new();
    let mut unknown_facts = Vec::new();
    let mut blocked_until_verified = Vec::new();
    if !package_context_ok {
        missing_evidence.push(
            "package_context_refresh must generate current authoring contexts for every package"
                .to_string(),
        );
        blocked_until_verified.extend(package_context_blockers.clone());
    }
    let game_root_valid = if let Some(game_root) = value(map, "game-root") {
        let game_root = normalize_path(game_root)?;
        game_root.join("common").is_dir() && game_root.join("localisation").is_dir()
    } else {
        false
    };
    let strict_code_index = game_root_valid
        || mod_root.join(".hoi4skill").join("validation.json").exists()
        || map.flags.contains("strict-code-index-ready");
    if !strict_code_index {
        unknown_facts
            .push("Valid HOI4 game root or strict validation evidence is not current".to_string());
        blocked_until_verified.push(
            "rerun with --game-root <HOI4 root> or validate --strict-code-index first".to_string(),
        );
    }
    let status = if package_context_ok && strict_code_index {
        "READY_FOR_NARROW_WRITE"
    } else if package_context_ok {
        "VERIFY_FIRST"
    } else {
        "BLOCKED"
    };
    let verification_steps = vec![
        format!("hoi4skill large-mod-package-context-refresh --mod-root {root} --output .hoi4skill/package_context_refresh.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill check-text-alignment --mod-root {root} --input <request-or-workbook> --output .hoi4skill/text_alignment.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    let write_gate = EditContextWriteGate {
        status,
        verified_evidence: Vec::new(),
        allowed_edit_surface,
        missing_evidence,
        verification_steps,
        stop_conditions: large_mod_ai_context_contract_stop_conditions(),
    };
    let tag = value(map, "tag").unwrap_or("PROJECT");
    let prefix_storage;
    let prefix = if let Some(prefix) = value(map, "prefix") {
        prefix
    } else {
        prefix_storage = slugify(&blueprint.acronym, "mod");
        &prefix_storage
    };
    Ok(edit_context_ai_context_contract_json(
        mod_root,
        tag,
        prefix,
        strict_code_index,
        &write_gate,
        &unknown_facts,
        &blocked_until_verified,
    ))
}

pub(super) fn large_mod_ai_context_contract_stop_conditions() -> Vec<String> {
    vec![
        "Do not write outside allowed_edit_surface.".to_string(),
        "If final_code_allowed_by_context is false, refresh package contexts and strict validation first.".to_string(),
        "After writing, run strict-code-index validation, text alignment, content audit, and production gate.".to_string(),
    ]
}

pub(super) fn large_mod_production_gate_repair_apply_json(
    hoi4skill_dir: &Path,
    expected_mod_root: &str,
    expected_blueprint: &str,
) -> Result<(bool, String, Vec<String>), String> {
    let report_path = hoi4skill_dir.join("repair_queue_apply.json");
    let pending_input_count =
        count_files_with_extension(&hoi4skill_dir.join("ai_repair_inputs"), "md")?;
    let repair_bundle_count = count_repair_bundle_reports(hoi4skill_dir)?;
    let required = pending_input_count > 0 || repair_bundle_count > 0;
    if !report_path.exists() {
        let ok = !required;
        let blockers = if ok {
            Vec::new()
        } else {
            vec!["repair_queue_apply:missing_report_for_repair_items".to_string()]
        };
        let item = format!(
            "{{\"ok\": {}, \"required\": {}, \"path\": {}, \"status\": {}, \"pending_input_count\": {}, \"repair_bundle_count\": {}, \"detail\": {}}}",
            json_bool(ok),
            json_bool(required),
            json_str(&report_path.display().to_string()),
            json_str("missing"),
            pending_input_count,
            repair_bundle_count,
            json_str(if ok { "no_repair_items" } else { "missing_report" }),
        );
        return Ok((ok, item, blockers));
    }
    let text = read_utf8_lossy(&report_path)?;
    let schema_ok = status_json_string_field(&text, "schema").as_deref()
        == Some("hoi4skill.large_mod_repair_queue_apply.v1");
    let status = status_json_string_field(&text, "status").unwrap_or_else(|| "missing".to_string());
    let status_ok = matches!(status.as_str(), "applied" | "no_repair_items");
    let counters_ok = [
        "failed_rerun_count",
        "missing_input_count",
        "missing_repair_bundle_count",
        "context_blocked_count",
        "error_count",
    ]
    .iter()
    .all(|field| status_json_i64_field(&text, field).unwrap_or(0) == 0);
    let mod_root_ok = status_json_string_field(&text, "mod_root")
        .as_deref()
        .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_mod_root));
    let blueprint_ok = status_json_string_field(&text, "blueprint")
        .as_deref()
        .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_blueprint));
    let ok = schema_ok && status_ok && counters_ok && mod_root_ok && blueprint_ok;
    let mut blockers = Vec::new();
    if !schema_ok {
        blockers.push("repair_queue_apply:schema_mismatch".to_string());
    }
    if !status_ok {
        blockers.push(format!("repair_queue_apply:status_{status}"));
    }
    if !counters_ok {
        blockers.push("repair_queue_apply:blocking_counters_nonzero".to_string());
    }
    if !mod_root_ok {
        blockers.push("repair_queue_apply:mod_root_scope_mismatch_or_missing".to_string());
    }
    if !blueprint_ok {
        blockers.push("repair_queue_apply:blueprint_scope_mismatch_or_missing".to_string());
    }
    let item = format!(
        "{{\"ok\": {}, \"required\": {}, \"path\": {}, \"status\": {}, \"schema_ok\": {}, \"counters_ok\": {}, \"mod_root_ok\": {}, \"blueprint_ok\": {}, \"pending_input_count\": {}, \"repair_bundle_count\": {}}}",
        json_bool(ok),
        json_bool(required),
        json_str(&report_path.display().to_string()),
        json_str(&status),
        json_bool(schema_ok),
        json_bool(counters_ok),
        json_bool(mod_root_ok),
        json_bool(blueprint_ok),
        pending_input_count,
        repair_bundle_count,
    );
    Ok((ok, item, blockers))
}

pub(super) fn large_mod_production_gate_package_context_json(
    mod_root: &Path,
    blueprint_path: &Path,
    packages: &[WorkPackage],
) -> Result<(bool, String, Vec<String>), String> {
    let mut items = Vec::new();
    let mut blockers = Vec::new();
    let runs_dir = mod_root.join(".hoi4skill").join("work_package_runs");
    let expected_mod_root = mod_root.display().to_string();
    let expected_blueprint = blueprint_path.display().to_string();
    for package in packages {
        let context_path = runs_dir
            .join(&package.id)
            .join("authoring")
            .join("context.md");
        let exists = context_path.is_file();
        let mut contains_package = false;
        let mut contains_boundary_rule = false;
        let mut contains_mod_root_scope = false;
        let mut contains_blueprint_scope = false;
        if exists {
            let text = read_utf8_lossy(&context_path)?;
            contains_package = text.contains(&package.id) || text.contains(&package.title);
            contains_boundary_rule = text.contains("Allowed Edit Surface")
                || text.contains("allowed edit surface")
                || text.contains("Do not write outside");
            contains_mod_root_scope = text.contains(&expected_mod_root);
            contains_blueprint_scope = text.contains(&expected_blueprint);
        }
        let ok = exists
            && contains_package
            && contains_boundary_rule
            && contains_mod_root_scope
            && contains_blueprint_scope;
        if !ok {
            let detail = if !exists {
                "missing_context"
            } else if !contains_package {
                "missing_package_identity"
            } else if !contains_boundary_rule {
                "missing_boundary_rule"
            } else if !contains_mod_root_scope {
                "missing_mod_root_scope"
            } else {
                "missing_blueprint_scope"
            };
            blockers.push(format!("package_context:{}:{detail}", package.id));
        }
        items.push(format!(
            "      {{\"package\": {}, \"ok\": {}, \"path\": {}, \"exists\": {}, \"contains_package_identity\": {}, \"contains_boundary_rule\": {}, \"contains_mod_root_scope\": {}, \"contains_blueprint_scope\": {}}}",
            json_str(&package.id),
            json_bool(ok),
            json_str(&context_path.display().to_string()),
            json_bool(exists),
            json_bool(contains_package),
            json_bool(contains_boundary_rule),
            json_bool(contains_mod_root_scope),
            json_bool(contains_blueprint_scope),
        ));
    }
    let ok = blockers.is_empty();
    let item = format!(
        "{{\"ok\": {}, \"expected_package_count\": {}, \"context_ready_count\": {}, \"packages\": [\n{}\n  ]}}",
        json_bool(ok),
        packages.len(),
        packages.len().saturating_sub(blockers.len()),
        items.join(",\n"),
    );
    Ok((ok, item, blockers))
}

pub(super) fn count_files_with_extension(dir: &Path, extension: &str) -> Result<usize, String> {
    if !dir.is_dir() {
        return Ok(0);
    }
    let mut count = 0usize;
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("read {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case(extension))
        {
            count += 1;
        }
    }
    Ok(count)
}

pub(super) fn count_repair_bundle_reports(hoi4skill_dir: &Path) -> Result<usize, String> {
    if !hoi4skill_dir.is_dir() {
        return Ok(0);
    }
    let mut count = 0usize;
    for entry in
        fs::read_dir(hoi4skill_dir).map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
        let path = entry.path();
        if path.is_dir()
            && path
                .file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.starts_with("repair_bundle_"))
            && path.join("repair_bundle.json").is_file()
        {
            count += 1;
        }
    }
    Ok(count)
}

pub(super) fn large_mod_production_gate_localisation_token_check_json(
    hoi4skill_dir: &Path,
) -> Result<(bool, String, Vec<String>), String> {
    let path = ["localisation_token_check.json", "loc_token_check.json"]
        .iter()
        .map(|name| hoi4skill_dir.join(name))
        .find(|path| path.is_file());
    let Some(path) = path else {
        return Ok((
            true,
            "{\"ok\": true, \"required\": false, \"path\": null, \"status\": \"not_present\"}"
                .to_string(),
            Vec::new(),
        ));
    };
    let text = read_utf8_lossy(&path)?;
    let schema_ok = status_json_string_field(&text, "schema").as_deref()
        == Some("hoi4skill.localisation_token_check.v1");
    let mismatch_count = status_json_i64_field(&text, "mismatch_count").unwrap_or(0);
    let missing_translation_count =
        status_json_i64_field(&text, "missing_translation_count").unwrap_or(0);
    let extra_translation_count =
        status_json_i64_field(&text, "extra_translation_count").unwrap_or(0);
    let ok = schema_ok
        && mismatch_count == 0
        && missing_translation_count == 0
        && extra_translation_count == 0;
    let mut blockers = Vec::new();
    if !schema_ok {
        blockers.push("localisation_token_check:schema_mismatch".to_string());
    }
    if mismatch_count != 0 {
        blockers.push(format!(
            "localisation_token_check:mismatch_count={mismatch_count}"
        ));
    }
    if missing_translation_count != 0 {
        blockers.push(format!(
            "localisation_token_check:missing_translation_count={missing_translation_count}"
        ));
    }
    if extra_translation_count != 0 {
        blockers.push(format!(
            "localisation_token_check:extra_translation_count={extra_translation_count}"
        ));
    }
    let item = format!(
        "{{\"ok\": {}, \"required\": true, \"path\": {}, \"schema_ok\": {}, \"mismatch_count\": {}, \"missing_translation_count\": {}, \"extra_translation_count\": {}}}",
        json_bool(ok),
        json_str(&path.display().to_string()),
        json_bool(schema_ok),
        mismatch_count,
        missing_translation_count,
        extra_translation_count,
    );
    Ok((ok, item, blockers))
}

pub(super) fn large_mod_production_gate_placeholder_plans_json(
    hoi4skill_dir: &Path,
) -> Result<(bool, String, Vec<String>), String> {
    let mut paths = if hoi4skill_dir.is_dir() {
        collect_files(hoi4skill_dir)?
            .into_iter()
            .filter(|path| large_mod_is_placeholder_plan_report(path))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    paths.sort();
    if paths.is_empty() {
        return Ok((
            true,
            "{\"ok\": true, \"required\": false, \"plan_count\": 0, \"plans\": []}".to_string(),
            Vec::new(),
        ));
    }
    let mut items = Vec::new();
    let mut blockers = Vec::new();
    let mut ok_count = 0usize;
    for path in &paths {
        let text = read_utf8_lossy(path)?;
        let schema_ok = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.author_placeholder_plan.v1");
        let status =
            status_json_string_field(&text, "status").unwrap_or_else(|| "missing".to_string());
        let ok_field = status_json_bool_field_has_value(&text, "ok", true);
        let question_count = status_json_i64_field(&text, "question_count").unwrap_or(0);
        let asset_question_count =
            status_json_i64_field(&text, "asset_question_count").unwrap_or(0);
        let country_question_count =
            status_json_i64_field(&text, "country_question_count").unwrap_or(0);
        let blocker_count = status_json_i64_field(&text, "blocker_count").unwrap_or(0);
        let plan_ok = schema_ok
            && ok_field
            && status == "ok"
            && question_count == 0
            && asset_question_count == 0
            && country_question_count == 0
            && blocker_count == 0;
        if plan_ok {
            ok_count += 1;
        } else {
            let path_text = path.display().to_string();
            if !schema_ok {
                blockers.push(format!("placeholder_plan:{}:schema_mismatch", path_text));
            }
            if !ok_field {
                blockers.push(format!("placeholder_plan:{}:ok_not_true", path_text));
            }
            if status != "ok" {
                blockers.push(format!("placeholder_plan:{}:status_{status}", path_text));
            }
            if question_count != 0 {
                blockers.push(format!(
                    "placeholder_plan:{}:question_count={question_count}",
                    path_text
                ));
            }
            if asset_question_count != 0 {
                blockers.push(format!(
                    "placeholder_plan:{}:asset_question_count={asset_question_count}",
                    path_text
                ));
            }
            if country_question_count != 0 {
                blockers.push(format!(
                    "placeholder_plan:{}:country_question_count={country_question_count}",
                    path_text
                ));
            }
            if blocker_count != 0 {
                blockers.push(format!(
                    "placeholder_plan:{}:blocker_count={blocker_count}",
                    path_text
                ));
            }
        }
        items.push(format!(
            "    {{\"path\": {}, \"ok\": {}, \"schema_ok\": {}, \"status\": {}, \"ok_field\": {}, \"question_count\": {}, \"asset_question_count\": {}, \"country_question_count\": {}, \"blocker_count\": {}}}",
            json_str(&path.display().to_string()),
            json_bool(plan_ok),
            json_bool(schema_ok),
            json_str(&status),
            json_bool(ok_field),
            question_count,
            asset_question_count,
            country_question_count,
            blocker_count,
        ));
    }
    let ok = blockers.is_empty();
    let item = format!(
        "{{\"ok\": {}, \"required\": true, \"plan_count\": {}, \"ok_count\": {}, \"plans\": [\n{}\n  ]}}",
        json_bool(ok),
        paths.len(),
        ok_count,
        items.join(",\n"),
    );
    Ok((ok, item, blockers))
}

pub(super) fn large_mod_is_placeholder_plan_report(path: &Path) -> bool {
    path.is_file()
        && path
            .file_name()
            .and_then(|value| value.to_str())
            .is_some_and(|name| {
                (name.starts_with("placeholder_plan")
                    || name.starts_with("author_placeholder_plan"))
                    && name.ends_with(".json")
            })
}

pub(super) fn large_mod_production_gate_lane_isolation_json(
    hoi4skill_dir: &Path,
    changed_scope: Option<&LargeModChangedScope>,
) -> Result<(bool, String, Vec<String>), String> {
    let mut paths = collect_large_mod_ingest_reports(hoi4skill_dir)?;
    if let Some(scope) = changed_scope {
        if scope.expected_package_count == 0 {
            return Ok((
                true,
                "{\"ok\": true, \"required\": false, \"status\": \"not_required_for_changed_scope\", \"report_count\": 0, \"reports\": []}".to_string(),
                Vec::new(),
            ));
        }
        let affected = scope
            .affected_packages
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        paths.retain(|path| {
            large_mod_ingest_report_package_id(path)
                .as_deref()
                .is_some_and(|package| affected.contains(package))
        });
    }
    paths.sort();
    paths.dedup();
    if paths.is_empty() {
        return Ok((
            true,
            "{\"ok\": true, \"required\": false, \"report_count\": 0, \"reports\": []}".to_string(),
            Vec::new(),
        ));
    }

    let mut items = Vec::new();
    let mut blockers = Vec::new();
    let mut ok_count = 0usize;
    for path in &paths {
        let text = read_utf8_lossy(path)?;
        let schema_ok = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.work_package_request_ingest.v1");
        let has_false_ok = status_json_bool_field_has_value(&text, "ok", false);
        let warning_count = status_json_i64_field_values(&text, "warning_count")
            .into_iter()
            .filter(|value| *value > 0)
            .max()
            .unwrap_or(0);
        let warnings_nonempty = status_json_array_has_items(&text, "warnings");
        let report_ok = schema_ok && !has_false_ok && warning_count == 0 && !warnings_nonempty;
        if report_ok {
            ok_count += 1;
        } else {
            let path_text = path.display().to_string();
            if !schema_ok {
                blockers.push(format!(
                    "ingest_lane_isolation:{}:schema_mismatch",
                    path_text
                ));
            }
            if has_false_ok {
                blockers.push(format!("ingest_lane_isolation:{}:ok_false", path_text));
            }
            if warning_count != 0 {
                blockers.push(format!(
                    "ingest_lane_isolation:{}:warning_count={warning_count}",
                    path_text
                ));
            }
            if warnings_nonempty {
                blockers.push(format!(
                    "ingest_lane_isolation:{}:warnings_nonempty",
                    path_text
                ));
            }
        }
        items.push(format!(
            "    {{\"path\": {}, \"ok\": {}, \"schema_ok\": {}, \"has_false_ok\": {}, \"warning_count\": {}, \"warnings_nonempty\": {}}}",
            json_str(&path.display().to_string()),
            json_bool(report_ok),
            json_bool(schema_ok),
            json_bool(has_false_ok),
            warning_count,
            json_bool(warnings_nonempty),
        ));
    }

    let ok = blockers.is_empty();
    let item = format!(
        "{{\"ok\": {}, \"required\": true, \"report_count\": {}, \"ok_count\": {}, \"reports\": [\n{}\n  ]}}",
        json_bool(ok),
        paths.len(),
        ok_count,
        items.join(",\n"),
    );
    Ok((ok, item, blockers))
}

pub(super) fn large_mod_ingest_report_package_id(path: &Path) -> Option<String> {
    if path.file_name().and_then(|value| value.to_str()) == Some("ingest_report.json") {
        return path
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|value| value.to_str())
            .map(str::to_string);
    }
    let name = path.file_name().and_then(|value| value.to_str())?;
    let package = name
        .strip_prefix("ingest_")
        .and_then(|rest| rest.strip_suffix(".json"))?;
    Some(package.to_string())
}

pub(super) fn collect_large_mod_ingest_reports(
    hoi4skill_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    if !hoi4skill_dir.is_dir() {
        return Ok(Vec::new());
    }
    Ok(collect_files(hoi4skill_dir)?
        .into_iter()
        .filter(|path| large_mod_is_ingest_report(path))
        .collect())
}

pub(super) fn large_mod_is_ingest_report(path: &Path) -> bool {
    if !path.is_file() || path.extension().and_then(|value| value.to_str()) != Some("json") {
        return false;
    }
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    if name.starts_with("ingest_") {
        return true;
    }
    if name != "ingest_report.json" {
        return false;
    }
    path.parent()
        .and_then(|parent| parent.parent())
        .and_then(|parent| parent.file_name())
        .and_then(|value| value.to_str())
        == Some("work_package_runs")
}

pub(super) fn large_mod_production_gate_coverage_json(
    hoi4skill_dir: &Path,
    expected_package_count: i64,
    expected_country_package_count: i64,
    changed_scope: Option<&LargeModChangedScope>,
) -> Result<(bool, Vec<String>, Vec<String>), String> {
    let checks = [
        (
            "capability_package_coverage",
            hoi4skill_dir.join("capability_audit.json"),
            expected_package_count,
            &["selected_package_count", "toolchain_ready_count"][..],
        ),
        (
            "content_package_coverage",
            hoi4skill_dir.join("content_audit.json"),
            expected_package_count,
            &["selected_package_count", "content_ready_count"][..],
        ),
        (
            "batch_country_package_coverage",
            hoi4skill_dir.join("batch_acceptance.json"),
            expected_country_package_count,
            &[
                "selected_package_count",
                "accepted_count",
                "content_ready_count",
                "execution_ok_count",
            ][..],
        ),
        (
            "readiness_package_coverage",
            hoi4skill_dir.join("readiness.json"),
            expected_package_count,
            &["package_count"][..],
        ),
        (
            "ownership_package_coverage",
            hoi4skill_dir.join("ownership_map.json"),
            expected_package_count,
            &["package_count"][..],
        ),
        (
            "dependency_package_coverage",
            hoi4skill_dir.join("dependency_graph.json"),
            expected_package_count,
            &["package_count"][..],
        ),
    ];
    let mut items = Vec::new();
    let mut blockers = Vec::new();
    for (id, path, expected, fields) in checks {
        let mut field_items = Vec::new();
        let mut ok = true;
        if changed_scope.is_some() {
            field_items.push(format!(
                "      {{\"field\": \"scope\", \"ok\": true, \"actual\": null, \"expected\": {}, \"detail\": \"not_required_for_changed_scope\"}}",
                expected
            ));
            items.push(format!(
                "    {{\"id\": {}, \"ok\": true, \"path\": {}, \"expected\": {}, \"fields\": [\n{}\n    ]}}",
                json_str(id),
                json_str(&path.display().to_string()),
                expected,
                field_items.join(",\n")
            ));
            continue;
        }
        let text = if path.exists() {
            Some(read_utf8_lossy(&path)?)
        } else {
            None
        };
        if expected == 0 {
            field_items.push(
                "      {\"field\": \"scope\", \"ok\": true, \"actual\": 0, \"expected\": 0}"
                    .to_string(),
            );
        } else if let Some(text) = text.as_deref() {
            for field in fields {
                let actual = status_json_i64_field(text, field);
                let field_ok = actual.is_some_and(|value| value >= expected);
                if !field_ok {
                    ok = false;
                    blockers.push(format!(
                        "{id}:{field}_coverage_below_expected({}/{expected})",
                        actual
                            .map(|value| value.to_string())
                            .unwrap_or_else(|| "missing".to_string())
                    ));
                }
                field_items.push(format!(
                    "      {{\"field\": {}, \"ok\": {}, \"actual\": {}, \"expected\": {}}}",
                    json_str(field),
                    json_bool(field_ok),
                    actual
                        .map(|value| value.to_string())
                        .unwrap_or_else(|| "null".to_string()),
                    expected
                ));
            }
        } else {
            ok = false;
            blockers.push(format!("{id}:missing_report"));
            for field in fields {
                field_items.push(format!(
                    "      {{\"field\": {}, \"ok\": false, \"actual\": null, \"expected\": {}}}",
                    json_str(field),
                    expected
                ));
            }
        }
        items.push(format!(
            "    {{\"id\": {}, \"ok\": {}, \"path\": {}, \"expected\": {}, \"fields\": [\n{}\n    ]}}",
            json_str(id),
            json_bool(ok),
            json_str(&path.display().to_string()),
            expected,
            field_items.join(",\n")
        ));
    }
    Ok((blockers.is_empty(), items, blockers))
}

pub(super) fn large_mod_production_gate_changed_scope(
    hoi4skill_dir: &Path,
    expected_mod_root: &str,
    expected_blueprint: &str,
) -> Result<Option<LargeModChangedScope>, String> {
    let validation_path = hoi4skill_dir.join("validation.json");
    if !validation_path.exists() {
        return Ok(None);
    }
    let validation = read_utf8_lossy(&validation_path)?;
    if parse_json_string_array_field(&validation, "changed_files").is_empty() {
        return Ok(None);
    }
    let path = hoi4skill_dir.join("changed_scope.json");
    if !path.exists() {
        return Ok(None);
    }
    let text = read_utf8_lossy(&path)?;
    if status_json_string_field(&text, "schema").as_deref()
        != Some("hoi4skill.large_mod_changed_scope.v1")
    {
        return Ok(None);
    }
    let mod_root = status_json_string_field(&text, "mod_root");
    let blueprint = status_json_string_field(&text, "blueprint");
    if !mod_root
        .as_deref()
        .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_mod_root))
        || !blueprint
            .as_deref()
            .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_blueprint))
    {
        return Ok(None);
    }
    Ok(Some(LargeModChangedScope {
        expected_package_count: status_json_i64_field(&text, "expected_package_count").unwrap_or(0),
        expected_country_package_count: status_json_i64_field(
            &text,
            "expected_country_package_count",
        )
        .unwrap_or(0),
        affected_packages: parse_json_string_array_field(&text, "affected_packages")
            .into_iter()
            .collect(),
        affected_country_packages: parse_json_string_array_field(
            &text,
            "affected_country_packages",
        )
        .into_iter()
        .collect(),
    }))
}

pub(super) fn large_mod_changed_scope_summary_json(scope: Option<&LargeModChangedScope>) -> String {
    if let Some(scope) = scope {
        format!(
            "{{\"active\": true, \"expected_package_count\": {}, \"expected_country_package_count\": {}, \"affected_packages\": {}, \"affected_country_packages\": {}}}",
            scope.expected_package_count,
            scope.expected_country_package_count,
            json_array(&scope.affected_packages),
            json_array(&scope.affected_country_packages),
        )
    } else {
        "{\"active\": false}".to_string()
    }
}

pub(super) fn large_mod_changed_scope_report_expectation<'a>(
    id: &str,
    default_expectation: &'a str,
    scope: Option<&LargeModChangedScope>,
) -> &'a str {
    if scope.is_none() {
        return default_expectation;
    }
    if matches!(
        id,
        "capability_audit"
            | "batch_acceptance"
            | "readiness"
            | "repair_queue"
            | "playtest_gate"
            | "release_gate"
    ) {
        return "not_required";
    }
    default_expectation
}

pub(super) fn large_mod_production_gate_scope_json(
    hoi4skill_dir: &Path,
    expected_mod_root: &str,
    expected_blueprint: &str,
    changed_scope: Option<&LargeModChangedScope>,
) -> Result<(bool, Vec<String>, Vec<String>), String> {
    let checks = [
        (
            "capability_scope",
            hoi4skill_dir.join("capability_audit.json"),
            true,
        ),
        (
            "content_scope",
            hoi4skill_dir.join("content_audit.json"),
            true,
        ),
        (
            "batch_acceptance_scope",
            hoi4skill_dir.join("batch_acceptance.json"),
            true,
        ),
        (
            "strict_validation_scope",
            hoi4skill_dir.join("validation.json"),
            false,
        ),
        (
            "ai_context_contract_scope",
            hoi4skill_dir.join("ai_context_contract.json"),
            false,
        ),
        (
            "ownership_map_scope",
            hoi4skill_dir.join("ownership_map.json"),
            true,
        ),
        (
            "dependency_graph_scope",
            hoi4skill_dir.join("dependency_graph.json"),
            true,
        ),
        (
            "text_alignment_scope",
            hoi4skill_dir.join("text_alignment.json"),
            false,
        ),
        (
            "localisation_audit_scope",
            hoi4skill_dir.join("loc_audit.json"),
            false,
        ),
        (
            "gfx_audit_scope",
            hoi4skill_dir.join("gfx_audit.json"),
            false,
        ),
        (
            "logic_audit_scope",
            hoi4skill_dir.join("logic_audit.json"),
            false,
        ),
        (
            "readiness_scope",
            hoi4skill_dir.join("readiness.json"),
            true,
        ),
        (
            "repair_queue_scope",
            hoi4skill_dir.join("input_repair_queue.json"),
            true,
        ),
        (
            "playtest_gate_scope",
            hoi4skill_dir.join("playtest_gate.json"),
            true,
        ),
        (
            "release_gate_scope",
            hoi4skill_dir.join("release_gate.json"),
            true,
        ),
    ];
    let mut items = Vec::new();
    let mut blockers = Vec::new();
    for (id, path, require_blueprint) in checks {
        if large_mod_changed_scope_skips_scope_report(id, changed_scope) {
            items.push(format!(
                "    {{\"id\": {}, \"ok\": true, \"path\": {}, \"mod_root\": null, \"mod_root_ok\": true, \"blueprint\": null, \"blueprint_ok\": true, \"requires_blueprint\": {}, \"detail\": \"not_required_for_changed_scope\"}}",
                json_str(id),
                json_str(&path.display().to_string()),
                json_bool(require_blueprint),
            ));
            continue;
        }
        let text = if path.exists() {
            Some(read_utf8_lossy(&path)?)
        } else {
            None
        };
        let mod_root = text
            .as_deref()
            .and_then(|text| status_json_string_field(text, "mod_root"));
        let blueprint = text
            .as_deref()
            .and_then(|text| status_json_string_field(text, "blueprint"));
        let mod_root_ok = mod_root
            .as_deref()
            .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_mod_root));
        let blueprint_ok = if require_blueprint {
            blueprint
                .as_deref()
                .is_some_and(|actual| large_mod_scope_value_matches(actual, expected_blueprint))
        } else {
            true
        };
        if !mod_root_ok {
            blockers.push(format!("{id}:mod_root_scope_mismatch_or_missing"));
        }
        if !blueprint_ok {
            blockers.push(format!("{id}:blueprint_scope_mismatch_or_missing"));
        }
        items.push(format!(
            "    {{\"id\": {}, \"ok\": {}, \"path\": {}, \"mod_root\": {}, \"mod_root_ok\": {}, \"blueprint\": {}, \"blueprint_ok\": {}, \"requires_blueprint\": {}}}",
            json_str(id),
            json_bool(mod_root_ok && blueprint_ok),
            json_str(&path.display().to_string()),
            json_optional_str(mod_root.as_deref()),
            json_bool(mod_root_ok),
            json_optional_str(blueprint.as_deref()),
            json_bool(blueprint_ok),
            json_bool(require_blueprint),
        ));
    }
    Ok((blockers.is_empty(), items, blockers))
}

pub(super) fn large_mod_changed_scope_skips_scope_report(
    id: &str,
    scope: Option<&LargeModChangedScope>,
) -> bool {
    if scope.is_none() {
        return false;
    }
    matches!(
        id,
        "capability_scope"
            | "batch_acceptance_scope"
            | "readiness_scope"
            | "repair_queue_scope"
            | "playtest_gate_scope"
            | "release_gate_scope"
    )
}

pub(super) fn large_mod_production_gate_sample_acceptance_json(
    hoi4skill_dir: &Path,
    changed_scope: Option<&LargeModChangedScope>,
) -> Result<(bool, String, Vec<String>), String> {
    let Some(scope) = changed_scope else {
        return Ok((
            true,
            "{\"ok\": true, \"required\": false, \"status\": \"not_required_without_changed_scope\", \"reports\": []}".to_string(),
            Vec::new(),
        ));
    };
    if scope.affected_country_packages.is_empty() {
        return Ok((
            true,
            "{\"ok\": true, \"required\": false, \"status\": \"not_required_no_country_package_changed\", \"reports\": []}".to_string(),
            Vec::new(),
        ));
    }
    let mut reports = Vec::new();
    let mut blockers = Vec::new();
    let mut accepted_count = 0usize;
    for package_id in &scope.affected_country_packages {
        let report_id = format!("sample_acceptance_{package_id}");
        let path = hoi4skill_dir.join(format!("sample_acceptance_{package_id}.json"));
        if !path.exists() {
            blockers.push(format!("sample_acceptance_{package_id}:missing_report"));
            reports.push(format!(
                "    {{\"id\": {}, \"package\": {}, \"ok\": false, \"path\": {}, \"accepted\": false, \"check_written\": false, \"six_content_families_ok\": false, \"status\": \"missing\"}}",
                json_str(&report_id),
                json_str(package_id),
                json_str(&path.display().to_string())
            ));
            continue;
        }
        let text = read_utf8_lossy(&path)?;
        let schema_ok = status_json_string_field(&text, "schema").as_deref()
            == Some("hoi4skill.large_mod_sample_acceptance.v1");
        let accepted = status_json_bool_field_has_value(&text, "accepted", true);
        let check_written = status_json_bool_field_has_value(&text, "check_written", true);
        let six_ok = status_json_bool_field_has_value(&text, "six_content_families_ok", true);
        let package_ok = status_json_string_field(&text, "package")
            .as_deref()
            .is_some_and(|actual| actual == package_id);
        let ok = schema_ok && accepted && check_written && six_ok && package_ok;
        if !ok {
            blockers.push(format!("sample_acceptance_{package_id}:not_accepted"));
        } else {
            accepted_count += 1;
        }
        reports.push(format!(
            "    {{\"id\": {}, \"package\": {}, \"ok\": {}, \"path\": {}, \"schema_ok\": {}, \"package_ok\": {}, \"accepted\": {}, \"check_written\": {}, \"six_content_families_ok\": {}, \"status\": {}}}",
            json_str(&report_id),
            json_str(package_id),
            json_bool(ok),
            json_str(&path.display().to_string()),
            json_bool(schema_ok),
            json_bool(package_ok),
            json_bool(accepted),
            json_bool(check_written),
            json_bool(six_ok),
            json_optional_str(status_json_string_field(&text, "status").as_deref())
        ));
    }
    let ok = blockers.is_empty();
    Ok((
        ok,
        format!(
            "{{\"ok\": {}, \"required\": true, \"status\": {}, \"expected_country_package_count\": {}, \"accepted_count\": {}, \"reports\": [\n{}\n  ]}}",
            json_bool(ok),
            json_str(if ok { "accepted" } else { "blocked" }),
            scope.affected_country_packages.len(),
            accepted_count,
            reports.join(",\n")
        ),
        blockers,
    ))
}

pub(super) fn large_mod_scope_value_matches(actual: &str, expected: &str) -> bool {
    fn normalise(value: &str) -> String {
        value
            .trim()
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_ascii_lowercase()
    }
    normalise(actual) == normalise(expected)
}

pub(super) fn large_mod_production_gate_report_ok(
    id: &str,
    path: &Path,
    expectation: &str,
    changed_scope: Option<&LargeModChangedScope>,
) -> Result<(bool, String), String> {
    if expectation == "not_required" {
        return Ok((true, "not_required_for_changed_scope".to_string()));
    }
    if !path.exists() {
        return Ok((false, "missing_report".to_string()));
    }
    let text = read_utf8_lossy(path)?;
    let ok = match expectation {
        "toolchain_ready" => status_json_bool_field_has_value(&text, "toolchain_ready", true),
        "content_ready" => status_json_bool_field_has_value(&text, "content_ready", true),
        "accepted" => status_json_bool_field_has_value(&text, "accepted", true),
        "ok" => {
            status_json_bool_field_has_value(&text, "ok", true)
                && status_json_bool_field_has_value(&text, "strict_code_index", true)
                && status_json_i64_field(&text, "effective_errors").unwrap_or(0) == 0
        }
        "ai_context_ready" => {
            status_json_string_field(&text, "schema").as_deref()
                == Some("hoi4skill.ai_context_contract.v1")
                && status_json_string_field(&text, "write_gate_status").as_deref()
                    == Some("READY_FOR_NARROW_WRITE")
                && status_json_bool_field_has_value(&text, "strict_code_index", true)
                && status_json_bool_field_has_value(&text, "final_code_allowed_by_context", true)
                && status_json_array_has_items(&text, "allowed_edit_surface")
                && status_json_array_has_items(&text, "verification_steps")
                && !status_json_array_has_items(&text, "unknown_facts")
                && !status_json_array_has_items(&text, "blocked_until_verified")
        }
        "ownership_ready" => {
            status_json_string_field(&text, "schema").as_deref()
                == Some("hoi4skill.large_mod_ownership_map.v1")
                && status_json_i64_field(&text, "package_count").unwrap_or(0) > 0
                && status_json_i64_field(&text, "path_count").unwrap_or(0) > 0
        }
        "dependency_ready" => {
            status_json_string_field(&text, "schema").as_deref()
                == Some("hoi4skill.large_mod_dependency_graph.v1")
                && status_json_i64_field(&text, "package_count").unwrap_or(0) > 0
                && status_json_i64_field(&text, "cycle_count").unwrap_or(1) == 0
        }
        "text_aligned" => {
            status_json_bool_field_has_value(&text, "ok", true)
                && status_json_i64_field(&text, "missing_count").unwrap_or(1) == 0
        }
        "loc_clean" if changed_scope.is_some() => {
            status_json_i64_field(&text, "missing_count").unwrap_or(1) == 0
                && status_json_i64_field(&text, "duplicate_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "token_issue_count").unwrap_or(0) == 0
        }
        "loc_clean" => {
            status_json_i64_field(&text, "missing_count").unwrap_or(1) == 0
                && status_json_i64_field(&text, "orphan_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "duplicate_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "token_issue_count").unwrap_or(0) == 0
        }
        "gfx_clean" if changed_scope.is_some() => {
            let missing_sprites_ok =
                status_json_i64_field(&text, "missing_sprites_count").unwrap_or(1) == 0
                    || large_mod_adjacent_strict_validation_ok(path);
            missing_sprites_ok
                && status_json_i64_field(&text, "missing_textures_count").unwrap_or(0) == 0
        }
        "gfx_clean" => {
            status_json_i64_field(&text, "missing_sprites_count").unwrap_or(1) == 0
                && status_json_i64_field(&text, "missing_textures_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "orphan_sprites_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "unregistered_images_count").unwrap_or(0) == 0
        }
        "logic_clean" if changed_scope.is_some() => {
            large_mod_changed_scope_logic_hard_errors_clear(&text)
        }
        "logic_clean" => status_json_i64_field(&text, "issue_count").unwrap_or(1) == 0,
        "ready" => {
            status_json_i64_field(&text, "blocked_count").unwrap_or(1) == 0
                && status_json_i64_field(&text, "missing_package_count").unwrap_or(1) == 0
        }
        "clear" => {
            status_json_string_field(&text, "status")
                .is_some_and(|status| matches!(status.as_str(), "ok" | "clear" | "empty"))
                || status_json_i64_field(&text, "blocking_count").unwrap_or(0) == 0
                    && status_json_i64_field(&text, "needs_context_evidence_count").unwrap_or(0)
                        == 0
        }
        "playtest_complete" => {
            status_json_bool_field_has_value(&text, "playtest_complete", true)
                && status_json_i64_field(&text, "missing_report_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "needs_review_count").unwrap_or(0) == 0
                && status_json_i64_field(&text, "blocked_package_count").unwrap_or(0) == 0
        }
        "releasable" => {
            status_json_bool_field_has_value(&text, "releasable", true)
                && status_json_i64_field(&text, "blocking_count").unwrap_or(0) == 0
        }
        _ => false,
    };
    let detail = if ok {
        "ok".to_string()
    } else {
        format!("{id}_{expectation}_not_satisfied")
    };
    Ok((ok, detail))
}

pub(super) fn large_mod_changed_scope_logic_hard_errors_clear(text: &str) -> bool {
    [
        "broken_focus_refs_count",
        "cross_tree_focus_refs_count",
        "asymmetric_mutual_exclusions_count",
        "empty_focus_trees_count",
        "broken_event_refs_count",
        "event_type_mismatches_count",
        "empty_event_options_count",
        "event_cycle_issues_count",
    ]
    .iter()
    .all(|field| status_json_i64_field(text, field).unwrap_or(0) == 0)
}

pub(super) fn large_mod_adjacent_strict_validation_ok(path: &Path) -> bool {
    path.parent()
        .map(|dir| dir.join("validation.json"))
        .and_then(|path| read_utf8_lossy(&path).ok())
        .is_some_and(|text| {
            status_json_bool_field_has_value(&text, "ok", true)
                && status_json_bool_field_has_value(&text, "strict_code_index", true)
                && status_json_i64_field(&text, "effective_errors").unwrap_or(0) == 0
        })
}

pub(super) fn large_mod_report_contains_all_families(text: &str, families: &[String]) -> bool {
    families
        .iter()
        .all(|family| text.contains(&format!("\"{family}\"")))
}

pub(super) fn large_mod_production_gate_stop_conditions() -> Vec<String> {
    vec![
        "semiauto_ready requires all six content families, accepted batch execution, verified AI edit context, ownership/dependency maps, strict-code-index validation, text alignment, localisation/GFX/logic audits, readiness, and an empty repair queue.".to_string(),
        "Capability, content, readiness, and batch-acceptance reports must cover the current blueprint package scope; a partial country/package report is blocking evidence, not readiness.".to_string(),
        "release_ready additionally requires playtest_gate and release_gate to pass; do not confuse semiauto generation readiness with release approval.".to_string(),
        "If any report is missing or ambiguous, rerun the listed command instead of claiming KXC/MDARD-scale readiness.".to_string(),
    ]
}

#[derive(Clone)]
pub(super) struct LargeModContentFamilyAudit {
    pub(super) id: &'static str,
    pub(super) ok: bool,
    pub(super) count: usize,
    pub(super) files: Vec<String>,
    pub(super) samples: Vec<String>,
    pub(super) blockers: Vec<String>,
}

pub(super) fn large_mod_content_audit_json(
    blueprint: &LargeModBlueprint,
    selected: &[&WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let localisation = collect_focus_localisation_map(mod_root)?;
    let focuses = import_focuses(mod_root, &localisation)?;
    let events = import_events(mod_root, &localisation)?;
    let ideas = import_ideas(mod_root, &localisation)?;
    let decisions = import_decisions(mod_root, &localisation)?;
    let event_chain_edges = scan_large_mod_event_chain_edges(mod_root)?;
    let dynamic_entries = scan_large_mod_dynamic_modifier_content(mod_root)?;
    let dynamic_tooltips = scan_large_mod_dynamic_modifier_tooltips(mod_root, &localisation)?;
    let localisation_entries = scan_large_mod_localisation_content(mod_root)?;
    let mut ready_packages = 0usize;
    let mut blocking_count = 0usize;
    let mut package_json = Vec::new();
    for package in selected {
        let audit = large_mod_package_content_audit_json(
            blueprint,
            package,
            &focuses,
            &events,
            &event_chain_edges,
            &ideas,
            &decisions,
            &dynamic_entries,
            &dynamic_tooltips,
            &localisation_entries,
        );
        if audit.content_ready {
            ready_packages += 1;
        }
        blocking_count += audit.blockers.len();
        package_json.push(audit.json);
    }
    let content_ready = ready_packages == selected.len();
    let status = if content_ready {
        "content_ready"
    } else {
        "needs_content"
    };
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!("hoi4skill large-mod-content-audit --mod-root {root} --output .hoi4skill/content_audit.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill large-mod-capability-audit --mod-root {root} --output .hoi4skill/capability_audit.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_content_audit.v1\",\n  \"status\": {},\n  \"content_ready\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"selected_package_count\": {},\n  \"content_ready_count\": {},\n  \"blocking_count\": {},\n  \"required_content_families\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(content_ready),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        selected.len(),
        ready_packages,
        blocking_count,
        json_array(&large_mod_content_family_ids()),
        package_json.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_content_audit_stop_conditions()),
    ))
}

pub(super) struct LargeModPackageContentAudit {
    pub(super) content_ready: bool,
    pub(super) blockers: Vec<String>,
    pub(super) json: String,
}

pub(super) fn large_mod_package_content_audit_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    focuses: &[ImportedFocus],
    events: &[ImportedEvent],
    event_chain_edges: &[LargeModScannedContentEntry],
    ideas: &[ImportedIdea],
    decisions: &[ImportedDecision],
    dynamic_entries: &[LargeModScannedContentEntry],
    dynamic_tooltips: &[LargeModScannedContentEntry],
    localisation_entries: &[LargeModScannedContentEntry],
) -> LargeModPackageContentAudit {
    let terms = work_package_identity_terms(package, blueprint);
    let family_audits = [
        audit_large_mod_focus_content(package, &terms, focuses),
        audit_large_mod_event_content(&terms, events, event_chain_edges),
        audit_large_mod_decision_content(&terms, decisions),
        audit_large_mod_national_spirit_content(&terms, ideas),
        audit_large_mod_dynamic_modifier_content(&terms, dynamic_entries, dynamic_tooltips),
        audit_large_mod_scanned_family("localisation", &terms, localisation_entries),
    ];
    let blockers = family_audits
        .iter()
        .filter(|audit| !audit.ok)
        .map(|audit| format!("missing_{}_{}", package.id, audit.id))
        .collect::<Vec<_>>();
    let content_ready = blockers.is_empty();
    let family_json = family_audits
        .iter()
        .map(large_mod_content_family_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let json = format!(
        "    {{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"content_ready\": {},\n      \"identity_terms\": {},\n      \"families\": [\n{}\n      ],\n      \"blockers\": {}\n    }}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_bool(content_ready),
        json_array(&terms),
        family_json,
        json_array(&blockers),
    );
    LargeModPackageContentAudit {
        content_ready,
        blockers,
        json,
    }
}

pub(super) fn audit_large_mod_focus_content(
    package: &WorkPackage,
    terms: &[String],
    focuses: &[ImportedFocus],
) -> LargeModContentFamilyAudit {
    let mut entries = Vec::new();
    for focus in focuses {
        let fields = [
            focus.file.as_str(),
            focus.tree_id.as_str(),
            focus.country_tag.as_str(),
            focus.id.as_str(),
            focus.title.as_deref().unwrap_or(""),
            focus.desc.as_deref().unwrap_or(""),
        ];
        let country_tag_match = package_tag(package)
            .as_deref()
            .is_some_and(|tag| tag != "<TAG>" && focus.country_tag.eq_ignore_ascii_case(tag));
        if country_tag_match || large_mod_content_matches_terms(&fields, terms) {
            entries.push(LargeModScannedContentEntry {
                file: focus.file.clone(),
                id: focus.id.clone(),
            });
        }
    }
    large_mod_scanned_entries_to_family("national_focus", entries)
}

pub(super) fn audit_large_mod_event_content(
    terms: &[String],
    events: &[ImportedEvent],
    event_chain_edges: &[LargeModScannedContentEntry],
) -> LargeModContentFamilyAudit {
    let mut entries = Vec::new();
    for event in events {
        let fields = [
            event.file.as_str(),
            event.event_type.as_str(),
            event.id.as_str(),
            event.namespace.as_deref().unwrap_or(""),
            event.title.as_deref().unwrap_or(""),
            event.desc.as_deref().unwrap_or(""),
        ];
        if large_mod_content_matches_terms(&fields, terms) {
            entries.push(LargeModScannedContentEntry {
                file: event.file.clone(),
                id: format!("{}:{}", event.event_type, event.id),
            });
        }
    }
    let edge_entries = event_chain_edges
        .iter()
        .filter(|entry| {
            large_mod_content_matches_terms(&[entry.file.as_str(), entry.id.as_str()], terms)
        })
        .cloned()
        .collect::<Vec<_>>();
    entries.extend(edge_entries.clone());
    let matching_event_count = events
        .iter()
        .filter(|event| {
            let fields = [
                event.file.as_str(),
                event.event_type.as_str(),
                event.id.as_str(),
                event.namespace.as_deref().unwrap_or(""),
                event.title.as_deref().unwrap_or(""),
                event.desc.as_deref().unwrap_or(""),
            ];
            large_mod_content_matches_terms(&fields, terms)
        })
        .count();
    let has_chain_shape = matching_event_count >= 2 || !edge_entries.is_empty();
    let mut audit = large_mod_scanned_entries_to_family("event_chain", entries);
    audit.ok = audit.ok && has_chain_shape;
    if !has_chain_shape {
        audit
            .blockers
            .push("no_matching_event_chain_edge_or_multi_event_content".to_string());
    }
    audit
}

pub(super) fn audit_large_mod_decision_content(
    terms: &[String],
    decisions: &[ImportedDecision],
) -> LargeModContentFamilyAudit {
    let mut entries = Vec::new();
    for decision in decisions {
        let fields = [
            decision.file.as_str(),
            decision.category.as_str(),
            decision.id.as_str(),
            decision.title.as_deref().unwrap_or(""),
            decision.desc.as_deref().unwrap_or(""),
        ];
        if large_mod_content_matches_terms(&fields, terms) {
            entries.push(LargeModScannedContentEntry {
                file: decision.file.clone(),
                id: decision.id.clone(),
            });
        }
    }
    large_mod_scanned_entries_to_family("decisions", entries)
}

pub(super) fn audit_large_mod_national_spirit_content(
    terms: &[String],
    ideas: &[ImportedIdea],
) -> LargeModContentFamilyAudit {
    let mut entries = Vec::new();
    let mut matched_count = 0usize;
    for idea in ideas {
        if !is_national_spirit_category(&idea.category) {
            continue;
        }
        let fields = [
            idea.file.as_str(),
            idea.category.as_str(),
            idea.id.as_str(),
            idea.title.as_deref().unwrap_or(""),
            idea.desc.as_deref().unwrap_or(""),
        ];
        if large_mod_content_matches_terms(&fields, terms) {
            matched_count += 1;
            if idea.title.is_some() {
                entries.push(LargeModScannedContentEntry {
                    file: idea.file.clone(),
                    id: format!("{}:localised", idea.id),
                });
            }
        }
    }
    let mut audit = large_mod_scanned_entries_to_family("national_spirits", entries);
    if matched_count > 0 && audit.count == 0 {
        audit
            .blockers
            .push("no_matching_national_spirit_localisation_content".to_string());
    }
    audit.ok = matched_count > 0 && audit.count > 0;
    audit
}

#[derive(Clone)]
pub(super) struct LargeModScannedContentEntry {
    pub(super) file: String,
    pub(super) id: String,
}

pub(super) fn scan_large_mod_dynamic_modifier_content(
    mod_root: &Path,
) -> Result<Vec<LargeModScannedContentEntry>, String> {
    let mut entries = Vec::new();
    for (rel_dir, kind) in [
        ("common/dynamic_modifiers", "dynamic_modifier"),
        ("common/scripted_effects", "scripted_effect_protocol"),
    ] {
        let dir = mod_root.join(rel_dir.replace('/', "\\"));
        if !dir.exists() {
            continue;
        }
        for file in collect_files(&dir)? {
            let ext = file
                .extension()
                .and_then(OsStr::to_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "txt" {
                continue;
            }
            let text = read_utf8_lossy(&file)?;
            let rel = relative_slash_path(mod_root, &file);
            if rel_dir == "common/dynamic_modifiers" {
                let mut ids = BTreeSet::new();
                collect_dynamic_modifier_definition_ids(&text, &mut ids);
                for id in ids {
                    entries.push(LargeModScannedContentEntry {
                        file: rel.clone(),
                        id: format!("{kind}:{id}"),
                    });
                }
            } else if large_mod_text_has_dynamic_modifier_protocol(&text) {
                for (id, _) in direct_child_blocks(&strip_comments(&text)) {
                    if is_identifier_like(&id) {
                        entries.push(LargeModScannedContentEntry {
                            file: rel.clone(),
                            id: format!("{kind}:{id}"),
                        });
                    }
                }
                if !entries.iter().any(|entry| entry.file == rel) {
                    entries.push(LargeModScannedContentEntry {
                        file: rel,
                        id: kind.to_string(),
                    });
                }
            }
        }
    }
    Ok(entries)
}

pub(super) fn scan_large_mod_event_chain_edges(
    mod_root: &Path,
) -> Result<Vec<LargeModScannedContentEntry>, String> {
    let events_dir = mod_root.join("events");
    if !events_dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for file in collect_files(&events_dir)? {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "txt" {
            continue;
        }
        let text = strip_comments(&read_utf8_lossy(&file)?);
        let rel = relative_slash_path(mod_root, &file);
        for event_type in ["country_event", "news_event", "state_event"] {
            for block in direct_blocks_named(&text, event_type) {
                let source =
                    block_assignment(&block, "id").unwrap_or_else(|| "<unknown>".to_string());
                for target_type in ["country_event", "news_event", "state_event"] {
                    for target in assignment_values_in_text(&block, target_type) {
                        if target == "{" || target.is_empty() {
                            continue;
                        }
                        entries.push(LargeModScannedContentEntry {
                            file: rel.clone(),
                            id: format!("event_chain_edge:{source}->{target_type}:{target}"),
                        });
                    }
                    for target_block in direct_blocks_named(&block, target_type) {
                        let Some(target) = block_assignment(&target_block, "id") else {
                            continue;
                        };
                        entries.push(LargeModScannedContentEntry {
                            file: rel.clone(),
                            id: format!("event_chain_edge:{source}->{target_type}:{target}"),
                        });
                    }
                }
            }
        }
    }
    Ok(entries)
}

pub(super) fn scan_large_mod_dynamic_modifier_tooltips(
    mod_root: &Path,
    localisation: &BTreeMap<String, String>,
) -> Result<Vec<LargeModScannedContentEntry>, String> {
    let dir = mod_root.join("common").join("scripted_effects");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for file in collect_files(&dir)? {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "txt" {
            continue;
        }
        let text = strip_comments(&read_utf8_lossy(&file)?);
        let rel = relative_slash_path(mod_root, &file);
        for tooltip in assignment_values_in_text(&text, "custom_effect_tooltip") {
            if tooltip == "{" || tooltip.is_empty() {
                continue;
            }
            if !localisation.contains_key(&tooltip) {
                continue;
            }
            entries.push(LargeModScannedContentEntry {
                file: rel.clone(),
                id: format!("dynamic_modifier_tooltip:{tooltip}"),
            });
        }
    }
    Ok(entries)
}

pub(super) fn large_mod_text_has_dynamic_modifier_protocol(text: &str) -> bool {
    let cleaned = strip_comments(text);
    cleaned.contains("custom_effect_tooltip")
        && (cleaned.contains("add_to_variable")
            || cleaned.contains("set_temp_variable")
            || cleaned.contains("add_dynamic_modifier")
            || cleaned.contains("remove_dynamic_modifier")
            || cleaned.contains("has_dynamic_modifier"))
}

pub(super) fn scan_large_mod_localisation_content(
    mod_root: &Path,
) -> Result<Vec<LargeModScannedContentEntry>, String> {
    let loc_root = mod_root.join("localisation");
    if !loc_root.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for file in collect_files(&loc_root)? {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "yml" | "yaml") {
            continue;
        }
        let text = read_utf8_lossy(&file)?;
        let rel = relative_slash_path(mod_root, &file);
        for line in text.lines() {
            if let Some((key, value)) = parse_localisation_line(line) {
                entries.push(LargeModScannedContentEntry {
                    file: rel.clone(),
                    id: format!("{key}={value}"),
                });
            }
        }
    }
    Ok(entries)
}

pub(super) fn audit_large_mod_scanned_family(
    id: &'static str,
    terms: &[String],
    entries: &[LargeModScannedContentEntry],
) -> LargeModContentFamilyAudit {
    let matched = entries
        .iter()
        .filter(|entry| {
            large_mod_content_matches_terms(&[entry.file.as_str(), entry.id.as_str()], terms)
        })
        .cloned()
        .collect::<Vec<_>>();
    large_mod_scanned_entries_to_family(id, matched)
}

pub(super) fn audit_large_mod_dynamic_modifier_content(
    terms: &[String],
    entries: &[LargeModScannedContentEntry],
    dynamic_tooltips: &[LargeModScannedContentEntry],
) -> LargeModContentFamilyAudit {
    let matched = entries
        .iter()
        .filter(|entry| {
            large_mod_content_matches_terms(&[entry.file.as_str(), entry.id.as_str()], terms)
        })
        .cloned()
        .collect::<Vec<_>>();
    let has_definition = matched
        .iter()
        .any(|entry| entry.id.starts_with("dynamic_modifier:"));
    let has_protocol = matched
        .iter()
        .any(|entry| entry.id.starts_with("scripted_effect_protocol:"));
    let matching_tooltips = dynamic_tooltips
        .iter()
        .filter(|entry| {
            large_mod_content_matches_terms(&[entry.file.as_str(), entry.id.as_str()], terms)
        })
        .cloned()
        .collect::<Vec<_>>();
    let has_tooltip = !matching_tooltips.is_empty();
    let mut matched = matched;
    matched.extend(matching_tooltips);
    let mut audit = large_mod_scanned_entries_to_family("dynamic_modifiers", matched);
    audit.ok = has_definition && has_protocol && has_tooltip;
    audit.blockers.clear();
    if !has_definition {
        audit
            .blockers
            .push("no_matching_dynamic_modifier_definition_content".to_string());
    }
    if !has_protocol {
        audit
            .blockers
            .push("no_matching_dynamic_modifier_protocol_content".to_string());
    }
    if !has_tooltip {
        audit
            .blockers
            .push("no_matching_dynamic_modifier_tooltip_localisation_key".to_string());
    }
    if !audit.ok {
        audit
            .blockers
            .push("no_matching_dynamic_modifiers_content".to_string());
    }
    audit
}

pub(super) fn large_mod_scanned_entries_to_family(
    id: &'static str,
    entries: Vec<LargeModScannedContentEntry>,
) -> LargeModContentFamilyAudit {
    let mut files = entries
        .iter()
        .map(|entry| entry.file.clone())
        .collect::<Vec<_>>();
    files.sort();
    files.dedup();
    let samples = entries
        .iter()
        .take(12)
        .map(|entry| entry.id.clone())
        .collect::<Vec<_>>();
    let ok = !entries.is_empty();
    LargeModContentFamilyAudit {
        id,
        ok,
        count: entries.len(),
        files,
        samples,
        blockers: if ok {
            Vec::new()
        } else {
            vec![format!("no_matching_{id}_content")]
        },
    }
}

pub(super) fn large_mod_content_matches_terms(fields: &[&str], terms: &[String]) -> bool {
    fields.iter().any(|field| {
        terms
            .iter()
            .any(|term| large_mod_content_field_matches_term(field, term))
    })
}

pub(super) fn large_mod_content_field_matches_term(field: &str, term: &str) -> bool {
    let term = term.trim();
    if term.is_empty() || term == "<TAG>" {
        return false;
    }
    let field = normalize_boundary_identity_text(&field.to_ascii_lowercase());
    let term = normalize_boundary_identity_text(&term.to_ascii_lowercase());
    field == term
        || field.split('_').any(|part| part == term)
        || field.contains(&format!("_{term}_"))
        || field.starts_with(&format!("{term}_"))
        || field.ends_with(&format!("_{term}"))
        || field.contains(&term)
}

pub(super) fn large_mod_content_family_json(audit: &LargeModContentFamilyAudit) -> String {
    format!(
        "        {{\"id\": {}, \"ok\": {}, \"count\": {}, \"files\": {}, \"samples\": {}, \"blockers\": {}}}",
        json_str(audit.id),
        json_bool(audit.ok),
        audit.count,
        json_array(&audit.files),
        json_array(&audit.samples),
        json_array(&audit.blockers),
    )
}

pub(super) fn large_mod_content_family_ids() -> Vec<String> {
    vec![
        "national_focus".to_string(),
        "event_chain".to_string(),
        "decisions".to_string(),
        "national_spirits".to_string(),
        "dynamic_modifiers".to_string(),
        "localisation".to_string(),
    ]
}

pub(super) fn large_mod_content_audit_stop_conditions() -> Vec<String> {
    vec![
        "content_ready only proves the package has matching final files for all six required content families; it does not replace strict-code-index validation.".to_string(),
        "Do not release if any package is missing national_focus, event_chain, decisions, national_spirits, dynamic_modifiers, or localisation content.".to_string(),
        "If dynamic modifier content is missing, regenerate through the dynamic_modifier_scripted_effect_protocol instead of converting it to a national spirit.".to_string(),
    ]
}

pub(super) fn write_large_mod_country_dry_run_inputs(
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
    output_dir: &Path,
) -> Result<(), String> {
    let input_dir = output_dir.join("inputs");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let tag = package_tag(package).unwrap_or_else(|| "TAG".to_string());
    let token = package_token(package);
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), token);
    let namespace = package_namespace(package, blueprint);
    let focus_id = format!("{prefix}_opening_congress");
    let split_id = format!("{prefix}_route_split");
    let reform_id = format!("{prefix}_confiscate_capital");
    let idea_id = format!("{prefix}_capitalist_resistance_idea");
    let old_idea_id = format!("{prefix}_party_unity_idea");
    let new_idea_id = format!("{prefix}_party_split_idea");
    let dynamic_id = format!("{prefix}_made_in_country");
    let decision_category = format!("{prefix}_reform_category");
    let decision_id = format!("{prefix}_confiscate_assets");

    fs::write(
        input_dir.join("focus_layout.txt"),
        format!(
            "# hoi4skill.work_package_input.focus_layout.v1\n# dry_run: complete country package sample\n开局党政会议 | id = {focus_id} | x = 0 | y = 0 | 奖励 = 政治点数 +50\n路线分歧 | id = {split_id} | x = -1 | y = 1 | 前置 = {focus_id} | 奖励 = 稳定度 +5%\n没收资本家 | id = {reform_id} | x = 1 | y = 1 | 前置 = {focus_id} | 奖励 = 政治点数 -25\n"
        ),
    )
    .map_err(|e| format!("write focus_layout.txt: {e}"))?;
    fs::write(
        input_dir.join("event_cards.txt"),
        format!(
            "# hoi4skill.work_package_input.event_cards.v1\n# dry_run: event chain with localisation and natural-language effects\n事件键：opening_congress\n事件ID或命名空间：{namespace}\n事件：开局党政会议\n类型：country_event\n标题：开局党政会议\n描述：各派代表已经抵达首都，围绕国家路线、产业政策与群众动员的争论终于摆上桌面。\n选项A：维持暂时妥协\n效果A：政治点数 +25\n后续事件A：capital_confiscation\n延迟A：1\n选项B：推动彻底改革\n效果B：稳定度 +3%\n后续事件B：reform_proclaimed\n延迟B：1\n\n事件键：capital_confiscation\n事件：没收资本家的余波\n类型：country_event\n标题：没收资本家的余波\n描述：旧有资本网络开始用停工、外逃与舆论反击新政，政府必须在秩序与改革之间作出选择。\n选项A：继续没收\n效果A：政治点数 -25\n\n事件键：reform_proclaimed\n事件：改革路线公布\n类型：news_event\n标题：改革路线公布\n描述：【红色：【本国国旗】【本国领导人】】宣布国家改革路线已经进入公开执行阶段。\n选项A：世界将会注视\n效果A：战争支持度 +3%\n"
        ),
    )
    .map_err(|e| format!("write event_cards.txt: {e}"))?;
    fs::write(
        input_dir.join("feature_cards.txt"),
        format!(
            "# hoi4skill.work_package_input.feature_cards.v1\n# dry_run: decisions and national spirits\n决议组：改革整顿\nID：{decision_category}\n描述：围绕改革路线的行政与社会斗争需要持续处理。\n\n决议：没收资本家\nID：{decision_id}\n描述：旧资本集团仍在转移资产，国家必须在他们恢复组织能力之前行动。\n花费：50\n效果：稳定度 -2%\n\n民族精神：资本家的反抗\nID：{idea_id}\n描述：被触动利益的资本网络正在以停工、逃资与地方关系进行反扑，改革的每一步都需要付出额外政治代价。\n\n民族精神：中国共产党的团结\nID：{old_idea_id}\n描述：党内各派暂时服从中央路线，使国家机器获得了重新整合的余地。\n\n民族精神：中国共产党的分裂\nID：{new_idea_id}\n描述：路线冲突撕开了组织纪律的表层，干部系统不再能以同一种语言解释国家未来。\n"
        ),
    )
    .map_err(|e| format!("write feature_cards.txt: {e}"))?;
    fs::write(
        input_dir.join("intent.txt"),
        "# hoi4skill.work_package_input.intent.v1\n# dry_run: natural-language intent compiled by Rust writers\n国策：没收资本家 效果：增加民族精神：资本家的反抗，稳定度 -10%\n逆转改革开放国策 效果：民族精神：中国共产党的团结 替换为 中国共产党的分裂，稳定度 -50%，政治点数 -1\n事件：开局党政会议 效果：政治点 +25\n决议：没收资本家 效果：稳定度 -2%\n动态修正：中国制造 建造速度 +10%，生产效率上限 +0.05\n",
    )
    .map_err(|e| format!("write intent.txt: {e}"))?;
    fs::write(
        input_dir.join("dynamic_modifier_intent.txt"),
        format!(
            "# hoi4skill.work_package_input.dynamic_modifier_intent.v1\n# dry_run: dynamic modifier protocol, not a national spirit\n{dynamic_id} 的效果 建造速度 +10%\n生产效率上限 +0.05\n调用协议：custom_effect_tooltip = {dynamic_id}_tt；set_temp_variable = {{ temp_{dynamic_id} = 0.10 }}；change_{dynamic_id} = yes\n"
        ),
    )
    .map_err(|e| format!("write dynamic_modifier_intent.txt: {e}"))?;
    fs::write(
        input_dir.join("localisation_placeholders.txt"),
        "# hoi4skill.work_package_input.localisation_placeholders.v1\n# dry_run: icons, flags, leaders, cosmetic aliases, and colour tokens must be resolved or asked about\n# Add user-specific icon/cosmetic placeholders here; unresolved placeholders block execution and must be answered.\n【红色：【本国国旗】【本国领导人】】宣布【本国国旗】国家改革路线今天正式开始。\n",
    )
    .map_err(|e| format!("write localisation_placeholders.txt: {e}"))?;
    Ok(())
}

pub(super) fn large_mod_country_dry_run_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    capability_path: &Path,
    game_root: Option<&str>,
    style_mods: &[String],
) -> String {
    let input_dir = output_dir.join("inputs");
    let input_files = [
        "style_context.md",
        "focus_layout.txt",
        "event_cards.txt",
        "feature_cards.txt",
        "intent.txt",
        "dynamic_modifier_intent.txt",
        "localisation_placeholders.txt",
        "translated_l_simp_chinese.yml",
    ]
    .iter()
    .map(|name| {
        let path = input_dir.join(name);
        format!(
            "{{\"name\": {}, \"path\": {}, \"exists\": {}}}",
            json_str(name),
            json_str(&path.display().to_string()),
            json_bool(path.exists())
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-capability-audit --mod-root {root} --package {} --output .hoi4skill/capability_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill large-mod-content-audit --mod-root {root} --package {} --output .hoi4skill/content_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill run-work-package --mod-root {root} --package {} --execute --game-root <HOI4 root> --output-dir {} --allow-failure",
            package.id,
            output_dir.display()
        ),
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {root}/.hoi4skill/repair_bundle_{} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
            package.id
        ),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_country_dry_run.v1\",\n  \"status\": \"sample_ready\",\n  \"dry_run\": true,\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"package\": {},\n  \"kind\": {},\n  \"output_dir\": {},\n  \"run_manifest\": {},\n  \"capability_audit\": {},\n  \"game_root\": {},\n  \"style_mods\": {},\n  \"content_lanes\": {},\n  \"input_files\": [{}],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&output_dir.display().to_string()),
        json_str(&output_dir.join("run.json").display().to_string()),
        json_str(&capability_path.display().to_string()),
        json_optional_str(game_root),
        json_array(style_mods),
        json_array(
            &large_mod_capability_requirements()
                .iter()
                .map(|requirement| requirement.id.to_string())
                .collect::<Vec<_>>()
        ),
        input_files,
        json_array(&next_commands),
        json_array(&large_mod_country_dry_run_stop_conditions()),
    )
}

pub(super) fn large_mod_country_dry_run_stop_conditions() -> Vec<String> {
    vec![
        "This dry-run writes work-package inputs and manifests only; final Clausewitz must still be emitted by Rust writers with --final-check.".to_string(),
        "Do not claim production readiness until large-mod-capability-audit, run-work-package --execute, validation, playtest, and release gates pass.".to_string(),
        "If placeholder, tag, icon, effect, trigger, dynamic modifier, or event picture evidence is missing, ask for evidence instead of inventing final code.".to_string(),
    ]
}

pub(super) fn large_mod_sample_acceptance_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    dry_run_path: &Path,
    execution_report: &Path,
    content_audit_path: &Path,
    execution_status: &str,
    content_ready: bool,
    six_content_families_ok: bool,
    content_family_matrix: &str,
    executed: bool,
    check_written: bool,
    execution_error: Option<&str>,
    game_root: Option<&str>,
) -> String {
    let accepted = ((executed && execution_status == "ok") || check_written)
        && content_ready
        && six_content_families_ok;
    let status = if accepted {
        if check_written && !executed {
            "written_content_accepted"
        } else {
            "accepted"
        }
    } else if check_written {
        "needs_content"
    } else if !executed {
        "sample_inputs_ready"
    } else if execution_status != "ok" {
        "needs_repair"
    } else {
        "needs_content"
    };
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!(
            "hoi4skill run-work-package --mod-root {root} --package {} --execute --game-root <HOI4 root> --output-dir {} --allow-failure",
            package.id,
            output_dir.display()
        ),
        format!(
            "hoi4skill large-mod-ai-output-insurance --mod-root {root} --package {} --input <failed_output.md> --game-root <HOI4 root> --output .hoi4skill/ai_output_insurance_{}.json --markdown-output .hoi4skill/ai_output_insurance_{}.md",
            package.id,
            package.id,
            package.id
        ),
        format!(
            "hoi4skill large-mod-content-audit --mod-root {root} --package {} --output .hoi4skill/content_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {root} --output .hoi4skill/repair_cycle.json"
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_sample_acceptance.v1\",\n  \"status\": {},\n  \"accepted\": {},\n  \"executed\": {},\n  \"check_written\": {},\n  \"execution_status\": {},\n  \"content_ready\": {},\n  \"six_content_families_ok\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"package\": {},\n  \"kind\": {},\n  \"output_dir\": {},\n  \"dry_run\": {},\n  \"execution_report\": {},\n  \"content_audit\": {},\n  \"execution_error\": {},\n  \"required_content_families\": {},\n  \"content_family_matrix\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(accepted),
        json_bool(executed),
        json_bool(check_written),
        json_str(execution_status),
        json_bool(content_ready),
        json_bool(six_content_families_ok),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_optional_str(game_root),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&output_dir.display().to_string()),
        json_str(&dry_run_path.display().to_string()),
        json_str(&execution_report.display().to_string()),
        json_str(&content_audit_path.display().to_string()),
        json_optional_str(execution_error),
        json_array(&large_mod_content_family_ids()),
        content_family_matrix,
        json_array(&next_commands),
        json_array(&large_mod_sample_acceptance_stop_conditions()),
    )
}

pub(super) fn large_mod_sample_content_families_ok(content_audit_text: &str) -> bool {
    large_mod_content_family_ids().iter().all(|required| {
        large_mod_sample_content_family_status(content_audit_text, required)
            .map(|status| status.ok)
            .unwrap_or(false)
    })
}

pub(super) fn large_mod_sample_content_family_matrix_json(content_audit_text: &str) -> String {
    let required = large_mod_content_family_ids();
    required
        .iter()
        .map(|family| {
            let status = large_mod_sample_content_family_status(content_audit_text, family)
                .unwrap_or_else(|| LargeModSampleContentFamilyStatus {
                    ok: false,
                    count: 0,
                    blocker: format!("missing_{family}_content"),
                });
            format!(
                "    {{\"id\": {}, \"ok\": {}, \"count\": {}, \"blocker\": {}}}",
                json_str(family),
                json_bool(status.ok),
                status.count,
                json_str(&status.blocker)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n")
}

pub(super) struct LargeModSampleContentFamilyStatus {
    pub(super) ok: bool,
    pub(super) count: i64,
    pub(super) blocker: String,
}

pub(super) fn large_mod_sample_content_family_status(
    content_audit_text: &str,
    family: &str,
) -> Option<LargeModSampleContentFamilyStatus> {
    let object = large_mod_content_family_object(content_audit_text, family)?;
    let ok = status_json_bool_field_has_value(&object, "ok", true);
    let count = status_json_i64_field(&object, "count").unwrap_or(0);
    let blocker = if ok {
        "none".to_string()
    } else {
        status_json_string_array_values(&object, "blockers")
            .into_iter()
            .next()
            .unwrap_or_else(|| format!("missing_{family}_content"))
    };
    Some(LargeModSampleContentFamilyStatus { ok, count, blocker })
}

pub(super) fn large_mod_content_family_object(
    content_audit_text: &str,
    family: &str,
) -> Option<String> {
    let marker = format!("\"id\": {}", json_str(family));
    let marker_idx = content_audit_text.find(&marker)?;
    let object_start = content_audit_text[..marker_idx].rfind('{')?;
    let object_end = large_mod_json_object_end(content_audit_text, object_start)?;
    Some(content_audit_text[object_start..object_end].to_string())
}

pub(super) fn large_mod_json_object_end(text: &str, object_start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.get(object_start) != Some(&b'{') {
        return None;
    }
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (idx, ch) in text[object_start..].char_indices() {
        let absolute = object_start + idx;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(absolute + ch.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn large_mod_sample_acceptance_stop_conditions() -> Vec<String> {
    vec![
        "accepted requires --execute, an ok execution_report, and content_ready=true for all six required content families.".to_string(),
        "sample_inputs_ready is not production readiness; run the writer chain with --game-root and strict final checks.".to_string(),
        "If execution fails, use ai-output-insurance, input repair prompts, and repair-cycle before rerunning the package.".to_string(),
        "After sample acceptance, still run strict-code-index validation, text alignment, playtest gate, and release gate before claiming a large mod milestone.".to_string(),
    ]
}

pub(super) fn large_mod_batch_acceptance_item_json(
    package: &WorkPackage,
    report_path: &Path,
    output_dir: &Path,
    accepted: bool,
    content_ready: bool,
    six_content_families_ok: bool,
    execution_status: &str,
    execution_error: Option<&str>,
) -> String {
    format!(
        "    {{\"package\": {}, \"kind\": {}, \"title\": {}, \"accepted\": {}, \"content_ready\": {}, \"six_content_families_ok\": {}, \"execution_status\": {}, \"sample_acceptance\": {}, \"output_dir\": {}, \"execution_report\": {}, \"execution_error\": {}}}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_bool(accepted),
        json_bool(content_ready),
        json_bool(six_content_families_ok),
        json_str(execution_status),
        json_str(&report_path.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&output_dir.join("execution_report.json").display().to_string()),
        json_optional_str(execution_error),
    )
}

pub(super) fn large_mod_batch_acceptance_json(
    blueprint: &LargeModBlueprint,
    blueprint_path: &Path,
    mod_root: &Path,
    game_root: Option<&str>,
    executed: bool,
    check_written: bool,
    status: &str,
    selected_count: usize,
    accepted_count: usize,
    content_ready_count: usize,
    six_content_families_ok_count: usize,
    execution_ok_count: usize,
    needs_repair_count: usize,
    execution_error_count: usize,
    items: &[String],
) -> String {
    let root = mod_root.display().to_string();
    let accepted = (executed || check_written)
        && selected_count > 0
        && accepted_count == selected_count
        && content_ready_count == selected_count
        && six_content_families_ok_count == selected_count
        && (check_written || execution_ok_count == selected_count)
        && needs_repair_count == 0
        && execution_error_count == 0;
    let next_commands = if accepted {
        vec![
            format!("hoi4skill large-mod-content-audit --mod-root {root} --output .hoi4skill/content_audit.json"),
            format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
            format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
            format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
        ]
    } else if executed {
        vec![
            format!("hoi4skill large-mod-repair-cycle --mod-root {root} --output .hoi4skill/repair_cycle.json"),
            format!("hoi4skill large-mod-input-repair-queue --mod-root {root} --output .hoi4skill/input_repair_queue.json"),
            format!("hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"),
        ]
    } else {
        vec![format!(
            "hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"
        )]
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_batch_acceptance.v1\",\n  \"status\": {},\n  \"accepted\": {},\n  \"executed\": {},\n  \"check_written\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"game_root\": {},\n  \"selected_package_count\": {},\n  \"accepted_count\": {},\n  \"content_ready_count\": {},\n  \"six_content_families_ok_count\": {},\n  \"execution_ok_count\": {},\n  \"needs_repair_count\": {},\n  \"execution_error_count\": {},\n  \"required_content_families\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(accepted),
        json_bool(executed),
        json_bool(check_written),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_optional_str(game_root),
        selected_count,
        accepted_count,
        content_ready_count,
        six_content_families_ok_count,
        execution_ok_count,
        needs_repair_count,
        execution_error_count,
        json_array(&large_mod_content_family_ids()),
        items.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_batch_acceptance_stop_conditions()),
    )
}

pub(super) fn large_mod_batch_acceptance_stop_conditions() -> Vec<String> {
    vec![
        "accepted=true requires every selected country package to have accepted=true from sample acceptance.".to_string(),
        "Batch acceptance proves package writer coverage; it does not replace final strict-code-index validation, playtest gate, or release gate.".to_string(),
        "If any package needs repair, use repair-cycle and input-repair-queue before rerunning batch acceptance.".to_string(),
    ]
}

pub(super) fn large_mod_run_summary_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let run_reports = collect_large_mod_run_summary_reports(mod_root)?;
    let mut ready_count = 0usize;
    let mut blocked_count = 0usize;
    let mut executed_count = 0usize;
    let mut failed_count = 0usize;
    let mut repair_count = 0usize;
    let mut needs_playtest_count = 0usize;
    let mut playtest_ok_count = 0usize;
    let package_json = packages
        .iter()
        .map(|package| {
            let start_state = work_package_start_state(package, packages, Some(mod_root));
            if start_state.blocked_by.is_empty() {
                ready_count += 1;
            } else {
                blocked_count += 1;
            }
            let run_dir = mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id);
            let execution_path = run_dir.join("execution_report.json");
            let (execution_status, execution_error) = if execution_path.exists() {
                let text = read_utf8_lossy(&execution_path)?;
                let status = status_json_string_field(&text, "status")
                    .unwrap_or_else(|| "unknown".to_string());
                if status == "ok" {
                    executed_count += 1;
                } else if status == "failed" {
                    failed_count += 1;
                }
                (status, status_json_string_field(&text, "error"))
            } else {
                ("missing".to_string(), None)
            };
            let repair_bundle = mod_root
                .join(".hoi4skill")
                .join(format!("repair_bundle_{}", package.id))
                .join("repair_bundle.json");
            let input_repair_prompt = repair_bundle
                .parent()
                .map(|dir| dir.join("input_repair_prompt.md"))
                .unwrap_or_else(|| {
                    mod_root
                        .join(".hoi4skill")
                        .join(format!("repair_bundle_{}", package.id))
                        .join("input_repair_prompt.md")
                });
            let repair_status = if repair_bundle.exists() {
                repair_count += 1;
                read_work_package_report_status(&repair_bundle)
                    .map(|report| report.status)
                    .unwrap_or_else(|_| "needs_review".to_string())
            } else {
                "missing".to_string()
            };
            let playtest_path = mod_root
                .join(".hoi4skill")
                .join(format!("playtest_{}.json", package.id));
            let playtest_status = if playtest_path.exists() {
                let status = read_work_package_report_status(&playtest_path)
                    .map(|report| report.status)
                    .unwrap_or_else(|_| "needs_review".to_string());
                if status == "needs_review" {
                    needs_playtest_count += 1;
                } else {
                    playtest_ok_count += 1;
                }
                status
            } else {
                "missing".to_string()
            };
            let next_commands = large_mod_run_summary_package_commands(
                package,
                mod_root,
                &start_state,
                &execution_status,
                &repair_status,
                &playtest_status,
            );
            let repair_apply_command = if repair_bundle.exists() || execution_status == "failed" {
                Some(format!(
                    "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
                    repair_bundle.display()
                ))
            } else {
                None
            };
            Ok(format!(
                "    {{\"id\": {}, \"kind\": {}, \"title\": {}, \"start_state\": {}, \"blocked_by\": {}, \"execution_report\": {}, \"execution_status\": {}, \"execution_error\": {}, \"repair_bundle\": {}, \"repair_status\": {}, \"input_repair_prompt\": {}, \"repair_apply_command\": {}, \"playtest_report\": {}, \"playtest_status\": {}, \"next_commands\": {}}}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_str(&start_state.state),
                json_array(&start_state.blocked_by),
                json_str(&execution_path.display().to_string()),
                json_str(&execution_status),
                json_optional_str(execution_error.as_deref()),
                json_str(&repair_bundle.display().to_string()),
                json_str(&repair_status),
                json_str(&input_repair_prompt.display().to_string()),
                json_optional_str(repair_apply_command.as_deref()),
                json_str(&playtest_path.display().to_string()),
                json_str(&playtest_status),
                json_array(&next_commands),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?
        .join(",\n");
    let report_json = run_reports
        .iter()
        .map(|path| {
            let status = read_work_package_report_status(path)
                .map(|report| report.status)
                .unwrap_or_else(|_| "needs_review".to_string());
            format!(
                "    {{\"path\": {}, \"status\": {}}}",
                json_str(&path.display().to_string()),
                json_str(&status)
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let status = if failed_count > 0 || repair_count > 0 || needs_playtest_count > 0 {
        "needs_review"
    } else if blocked_count > 0 {
        "blocked"
    } else {
        "ok"
    };
    let package_count = packages.len();
    let ready_percent = percentage(ready_count, package_count);
    let executed_percent = percentage(executed_count, package_count);
    let repair_clear_count = package_count.saturating_sub(failed_count + repair_count);
    let repair_clear_percent = percentage(repair_clear_count, package_count);
    let playtest_percent = percentage(playtest_ok_count, package_count);
    let overall_progress_percent =
        (ready_percent + executed_percent + repair_clear_percent + playtest_percent) / 4;
    let next_commands = vec![
        format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --max-packages 4 --output .hoi4skill/run_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-fix-queue --mod-root {} --output .hoi4skill/fix_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output .hoi4skill/repair_cycle.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-playtest-gate --mod-root {} --output .hoi4skill/playtest_gate.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-release-gate --mod-root {} --output .hoi4skill/release_gate.json",
            mod_root.display()
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_run_summary.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"ready_count\": {},\n  \"blocked_count\": {},\n  \"executed_count\": {},\n  \"failed_count\": {},\n  \"repair_bundle_count\": {},\n  \"needs_playtest_count\": {},\n  \"ready_percent\": {},\n  \"executed_percent\": {},\n  \"repair_clear_percent\": {},\n  \"playtest_percent\": {},\n  \"overall_progress_percent\": {},\n  \"reports\": [\n{}\n  ],\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        ready_count,
        blocked_count,
        executed_count,
        failed_count,
        repair_count,
        needs_playtest_count,
        ready_percent,
        executed_percent,
        repair_clear_percent,
        playtest_percent,
        overall_progress_percent,
        report_json,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_run_summary_stop_conditions()),
    ))
}

pub(super) fn collect_large_mod_run_summary_reports(
    mod_root: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    if !hoi4skill_dir.is_dir() {
        return Ok(paths);
    }
    for entry in fs::read_dir(&hoi4skill_dir)
        .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.is_file()
            && path.extension().and_then(|ext| ext.to_str()) == Some("json")
            && (name.starts_with("run_queue")
                || name == "playtest_gate.json"
                || name == "release_gate.json"
                || name == "fix_queue.json"
                || name == "repair_cycle.json")
        {
            paths.push(path);
        } else if path.is_dir() && name == "work_package_runs" {
            for package_entry in
                fs::read_dir(&path).map_err(|e| format!("read {}: {e}", path.display()))?
            {
                let package_entry =
                    package_entry.map_err(|e| format!("read {}: {e}", path.display()))?;
                let report = package_entry.path().join("execution_report.json");
                if report.exists() {
                    paths.push(report);
                }
            }
        } else if path.is_dir() && name.starts_with("repair_bundle") {
            let report = path.join("repair_bundle.json");
            if report.exists() {
                paths.push(report);
            }
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn large_mod_input_repair_queue_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let mut item_count = 0usize;
    let mut prompt_ready_count = 0usize;
    let mut missing_prompt_count = 0usize;
    let mut bundle_missing_count = 0usize;
    let mut retrieval_blocked_count = 0usize;
    let mut answers_recorded_count = 0usize;
    let mut context_verified_count = 0usize;
    let mut context_pending_count = 0usize;
    let verification_report = mod_root
        .join(".hoi4skill")
        .join("context_evidence_verification.json");
    let verification_text = read_utf8_lossy(&verification_report).ok();
    let mut entries = Vec::new();
    for package in packages {
        let run_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let execution_report = run_dir.join("execution_report.json");
        let execution_status = if execution_report.exists() {
            let text = read_utf8_lossy(&execution_report)?;
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        let repair_dir = mod_root
            .join(".hoi4skill")
            .join(format!("repair_bundle_{}", package.id));
        let repair_bundle = repair_dir.join("repair_bundle.json");
        if !repair_bundle.exists() && execution_status != "failed" {
            continue;
        }
        item_count += 1;
        if !repair_bundle.exists() {
            bundle_missing_count += 1;
        }
        let input_repair_prompt = repair_dir.join("input_repair_prompt.md");
        let prompt_exists = input_repair_prompt.exists();
        if prompt_exists {
            prompt_ready_count += 1;
        } else {
            missing_prompt_count += 1;
        }
        let repair_status = if repair_bundle.exists() {
            read_work_package_report_status(&repair_bundle)
                .map(|report| report.status)
                .unwrap_or_else(|_| "needs_review".to_string())
        } else {
            "missing".to_string()
        };
        let retrieval_status = if repair_bundle.exists() {
            read_utf8_lossy(&repair_bundle)
                .ok()
                .and_then(|text| status_json_string_field(&text, "retrieval_status"))
                .unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        let retrieval_blocked =
            repair_bundle.exists() && !matches!(retrieval_status.as_str(), "ok");
        if retrieval_blocked {
            retrieval_blocked_count += 1;
        }
        let answer_file = mod_root
            .join(".hoi4skill")
            .join(format!("context_evidence_answers_{}.md", package.id));
        let answers_recorded = answer_file.exists();
        let context_verified = retrieval_blocked
            && verification_text.as_deref().is_some_and(|text| {
                context_evidence_package_verified_current(text, &package.id, &answer_file)
            });
        let context_verification_fresh = retrieval_blocked
            && verification_text.as_deref().is_some_and(|text| {
                context_evidence_package_fingerprint_matches(text, &package.id, &answer_file)
            });
        if retrieval_blocked {
            if context_verified {
                context_verified_count += 1;
            } else {
                context_pending_count += 1;
                if answers_recorded {
                    answers_recorded_count += 1;
                }
            }
        }
        let evidence_questions = if retrieval_blocked && !context_verified {
            large_mod_repair_context_evidence_questions(
                package,
                &repair_dir,
                &run_dir,
                &retrieval_status,
            )
        } else {
            Vec::new()
        };
        let retrieved_code_context = repair_dir.join("retrieved_code_context.md");
        let apply_command = format!(
            "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
            repair_bundle.display()
        );
        let prompt_command = format!(
            "feed {} to the AI and save its fenced-block-only response as ai_repair_inputs_{}.md",
            input_repair_prompt.display(),
            package.id
        );
        entries.push(format!(
            "    {{\"package\": {}, \"title\": {}, \"execution_report\": {}, \"execution_status\": {}, \"repair_bundle\": {}, \"repair_status\": {}, \"repair_bundle_exists\": {}, \"retrieval_status\": {}, \"retrieval_blocked\": {}, \"context_verified\": {}, \"context_verification_fresh\": {}, \"answers_recorded\": {}, \"answer_file\": {}, \"verification_report\": {}, \"evidence_questions\": {}, \"input_repair_prompt\": {}, \"input_repair_prompt_exists\": {}, \"retrieved_code_context\": {}, \"apply_command\": {}, \"prompt_command\": {}, \"allowed_response_schema\": {}}}",
            json_str(&package.id),
            json_str(&package.title),
            json_str(&execution_report.display().to_string()),
            json_str(&execution_status),
            json_str(&repair_bundle.display().to_string()),
            json_str(&repair_status),
            json_bool(repair_bundle.exists()),
            json_str(&retrieval_status),
            json_bool(retrieval_blocked),
            json_bool(context_verified),
            json_bool(context_verification_fresh),
            json_bool(answers_recorded),
            json_str(&answer_file.display().to_string()),
            json_str(&verification_report.display().to_string()),
            json_array(&evidence_questions),
            json_str(&input_repair_prompt.display().to_string()),
            json_bool(prompt_exists),
            json_str(&retrieved_code_context.display().to_string()),
            json_str(&apply_command),
            json_str(&prompt_command),
            json_str("hoi4skill-input:<kind> fenced blocks only")
        ));
    }
    let status = if item_count == 0 {
        "ok"
    } else if missing_prompt_count > 0 || bundle_missing_count > 0 {
        "needs_repair_artifacts"
    } else if context_pending_count > 0 {
        if answers_recorded_count >= context_pending_count {
            "needs_context_verification"
        } else {
            "needs_context_evidence"
        }
    } else {
        "needs_input_repair"
    };
    let next_commands = if item_count == 0 {
        vec![format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --execute --game-root <HOI4 root> --max-packages 1",
            mod_root.display()
        )]
    } else {
        let mut commands = Vec::new();
        if context_pending_count > 0 {
            commands.push("Regenerate each blocked repair bundle with --game-root and dependency --mod-path evidence before asking the AI to repair inputs.".to_string());
            if answers_recorded_count < context_pending_count {
                commands.push("If retrieval_status remains no_matches, ask the user for the real symbol, icon, tag, dynamic-modifier helper, or source-mod reference instead of guessing.".to_string());
            } else {
                commands.push("Context evidence answers are recorded; regenerate repair bundles and rerun retrieval before asking the AI to repair inputs.".to_string());
            }
            commands.push(format!(
                "hoi4skill large-mod-context-evidence-verify --mod-root {} --game-root <HOI4 root> --output .hoi4skill/context_evidence_verification.json",
                mod_root.display()
            ));
            commands.push(format!(
                "hoi4skill large-mod-context-evidence-brief --mod-root {} --output .hoi4skill/context_evidence_brief.md",
                mod_root.display()
            ));
        }
        commands.extend([
            "For each item, feed input_repair_prompt to the AI and save fenced input blocks.".to_string(),
            "Run each apply_command; do not edit final HOI4 files by hand.".to_string(),
            format!(
                "hoi4skill large-mod-run-summary --mod-root {} --output .hoi4skill/run_summary.json",
                mod_root.display()
            ),
        ]);
        commands
    };
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_input_repair_queue.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"repair_item_count\": {},\n  \"prompt_ready_count\": {},\n  \"missing_prompt_count\": {},\n  \"missing_repair_bundle_count\": {},\n  \"retrieval_blocked_count\": {},\n  \"context_pending_count\": {},\n  \"context_verified_count\": {},\n  \"answers_recorded_count\": {},\n  \"context_evidence_verification\": {},\n  \"items\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        item_count,
        prompt_ready_count,
        missing_prompt_count,
        bundle_missing_count,
        retrieval_blocked_count,
        context_pending_count,
        context_verified_count,
        answers_recorded_count,
        json_str(&verification_report.display().to_string()),
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_input_repair_queue_stop_conditions()),
    ))
}

pub(super) fn large_mod_input_repair_queue_stop_conditions() -> Vec<String> {
    vec![
        "Do not feed final HOI4 files or diffs back as repair output; only accept hoi4skill-input fenced blocks.".to_string(),
        "Do not apply a repair item whose input_repair_prompt_exists is false; rerun the failed package to regenerate the repair bundle first.".to_string(),
        "Do not ask the AI to repair from a bundle whose retrieval_status is missing_game_root, unavailable, no_matches, or unknown; gather local evidence first.".to_string(),
        "Do not treat context evidence answers as verified until retrieval is regenerated and strict validation passes.".to_string(),
        "Do not mark a package repaired until apply-work-package-repair reruns the writer and the package leaves failed_repair_ready status.".to_string(),
    ]
}

pub(super) fn large_mod_repair_cycle_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    run_summary_path: &Path,
    repair_queue_path: &Path,
    run_summary: &str,
    repair_queue: &str,
) -> Result<String, String> {
    let run_status =
        status_json_string_field(run_summary, "status").unwrap_or_else(|| "unknown".to_string());
    let repair_status =
        status_json_string_field(repair_queue, "status").unwrap_or_else(|| "unknown".to_string());
    let mut context_count = 0usize;
    let mut ai_output_plan_count = 0usize;
    let mut ai_repair_count = 0usize;
    let mut apply_count = 0usize;
    let mut rerun_count = 0usize;
    let mut playtest_count = 0usize;
    let mut blocked_count = 0usize;
    let mut items = Vec::new();
    for package in packages {
        let item = large_mod_repair_cycle_item_json(
            package,
            packages,
            mod_root,
            &mut context_count,
            &mut ai_output_plan_count,
            &mut ai_repair_count,
            &mut apply_count,
            &mut rerun_count,
            &mut playtest_count,
            &mut blocked_count,
        )?;
        items.push(item);
    }
    let status = if context_count > 0 {
        "needs_context_evidence"
    } else if ai_output_plan_count > 0 {
        "needs_ai_output_repair_plan"
    } else if ai_repair_count > 0 {
        "needs_ai_input_repair"
    } else if apply_count > 0 {
        "needs_repair_apply"
    } else if rerun_count > 0 {
        "ready_to_rerun"
    } else if playtest_count > 0 {
        "needs_playtest_or_content_audit"
    } else if blocked_count > 0 {
        "blocked_by_dependencies"
    } else {
        "ready_for_next_batch"
    };
    let next_commands = large_mod_repair_cycle_next_commands(
        mod_root,
        status,
        context_count,
        ai_output_plan_count,
        ai_repair_count,
        apply_count,
        rerun_count,
        playtest_count,
    );
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_repair_cycle.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"run_summary\": {},\n  \"run_summary_status\": {},\n  \"input_repair_queue\": {},\n  \"input_repair_queue_status\": {},\n  \"package_count\": {},\n  \"needs_context_evidence_count\": {},\n  \"needs_ai_output_repair_plan_count\": {},\n  \"needs_ai_input_repair_count\": {},\n  \"needs_repair_apply_count\": {},\n  \"ready_to_rerun_count\": {},\n  \"needs_playtest_or_content_audit_count\": {},\n  \"blocked_by_dependencies_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        json_str(&run_summary_path.display().to_string()),
        json_str(&run_status),
        json_str(&repair_queue_path.display().to_string()),
        json_str(&repair_status),
        packages.len(),
        context_count,
        ai_output_plan_count,
        ai_repair_count,
        apply_count,
        rerun_count,
        playtest_count,
        blocked_count,
        items.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_repair_cycle_stop_conditions()),
    ))
}

pub(super) fn large_mod_repair_cycle_item_json(
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: &Path,
    context_count: &mut usize,
    ai_output_plan_count: &mut usize,
    ai_repair_count: &mut usize,
    apply_count: &mut usize,
    rerun_count: &mut usize,
    playtest_count: &mut usize,
    blocked_count: &mut usize,
) -> Result<String, String> {
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    let run_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join(&package.id);
    let execution_report = run_dir.join("execution_report.json");
    let execution_status = status_from_optional_report(&execution_report)?;
    let repair_dir = mod_root
        .join(".hoi4skill")
        .join(format!("repair_bundle_{}", package.id));
    let repair_bundle = repair_dir.join("repair_bundle.json");
    let repair_status = status_from_optional_report(&repair_bundle)?;
    let retrieval_status = if repair_bundle.exists() {
        read_utf8_lossy(&repair_bundle)
            .ok()
            .and_then(|text| status_json_string_field(&text, "retrieval_status"))
            .unwrap_or_else(|| "unknown".to_string())
    } else {
        "missing".to_string()
    };
    let input_repair_prompt = repair_dir.join("input_repair_prompt.md");
    let repair_apply = mod_root
        .join(".hoi4skill")
        .join(format!("repair_apply_{}.json", package.id));
    let repair_apply_status = status_from_optional_report(&repair_apply)?;
    let playtest_report = mod_root
        .join(".hoi4skill")
        .join(format!("playtest_{}.json", package.id));
    let playtest_status = status_from_optional_report(&playtest_report)?;
    let ai_insurance = large_mod_repair_cycle_ai_insurance(mod_root, &package.id)?;
    let (next_action, command) = if !start_state.blocked_by.is_empty()
        && execution_status == "missing"
    {
        *blocked_count += 1;
        (
            "wait_for_dependencies",
            format!(
                "hoi4skill work-package-readiness --mod-root {} --package {} --output .hoi4skill/readiness_{}.json",
                mod_root.display(),
                package.id,
                package.id
            ),
        )
    } else if repair_bundle.exists()
        && !matches!(retrieval_status.as_str(), "ok")
        && repair_apply_status != "ok"
    {
        *context_count += 1;
        (
            "gather_context_evidence",
            format!(
                "hoi4skill large-mod-context-evidence-brief --mod-root {} --output .hoi4skill/context_evidence_brief.md",
                mod_root.display()
            ),
        )
    } else if ai_insurance.blocking_count > 0
        && ai_insurance.retrieval_ok
        && repair_apply_status != "ok"
        && execution_status != "ok"
    {
        *ai_output_plan_count += 1;
        (
            "repair_ai_output_with_insurance_plan",
            format!(
                "feed {} and {} to AI, require hoi4skill-input fenced blocks, then run apply-work-package-repair",
                ai_insurance.json_path.display(),
                ai_insurance.markdown_path.display()
            ),
        )
    } else if repair_bundle.exists()
        && input_repair_prompt.exists()
        && repair_apply_status != "ok"
        && execution_status != "ok"
    {
        *ai_repair_count += 1;
        (
            "ask_ai_for_structured_input_repair",
            format!(
                "feed {} to AI, save fenced blocks, then run apply-work-package-repair",
                input_repair_prompt.display()
            ),
        )
    } else if repair_bundle.exists() && repair_apply_status != "ok" && execution_status != "ok" {
        *apply_count += 1;
        (
            "apply_existing_repair_inputs",
            format!(
                "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
                repair_bundle.display()
            ),
        )
    } else if repair_apply_status == "ok" && execution_status != "ok" {
        *rerun_count += 1;
        (
            "rerun_package_after_repair",
            format!(
                "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
                mod_root.display(),
                package.id
            ),
        )
    } else if execution_status == "ok" && playtest_status != "ok" {
        *playtest_count += 1;
        (
            "playtest_and_content_audit",
            format!(
                "hoi4skill large-mod-content-audit --mod-root {} --package {} --output .hoi4skill/content_{}.json",
                mod_root.display(),
                package.id,
                package.id
            ),
        )
    } else {
        (
            "run_or_continue_package",
            format!(
                "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
                mod_root.display(),
                package.id
            ),
        )
    };
    Ok(format!(
        "    {{\"package\": {}, \"kind\": {}, \"title\": {}, \"start_state\": {}, \"blocked_by\": {}, \"execution_status\": {}, \"repair_status\": {}, \"retrieval_status\": {}, \"input_repair_prompt_exists\": {}, \"repair_apply_status\": {}, \"playtest_status\": {}, \"ai_output_insurance\": {}, \"ai_output_insurance_exists\": {}, \"ai_output_insurance_status\": {}, \"ai_output_insurance_retrieval_ok\": {}, \"ai_output_insurance_blocking_count\": {}, \"ai_output_insurance_repair_plan_ids\": {}, \"next_action\": {}, \"command\": {}}}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&start_state.state),
        json_array(&start_state.blocked_by),
        json_str(&execution_status),
        json_str(&repair_status),
        json_str(&retrieval_status),
        json_bool(input_repair_prompt.exists()),
        json_str(&repair_apply_status),
        json_str(&playtest_status),
        json_str(&ai_insurance.json_path.display().to_string()),
        json_bool(ai_insurance.exists),
        json_str(&ai_insurance.status),
        json_bool(ai_insurance.retrieval_ok),
        ai_insurance.blocking_count,
        json_array(&ai_insurance.repair_plan_ids),
        json_str(next_action),
        json_str(&command),
    ))
}

pub(super) struct LargeModRepairCycleAiInsurance {
    pub(super) json_path: PathBuf,
    pub(super) markdown_path: PathBuf,
    pub(super) exists: bool,
    pub(super) status: String,
    pub(super) retrieval_ok: bool,
    pub(super) blocking_count: usize,
    pub(super) repair_plan_ids: Vec<String>,
}

pub(super) fn large_mod_repair_cycle_ai_insurance(
    mod_root: &Path,
    package_id: &str,
) -> Result<LargeModRepairCycleAiInsurance, String> {
    let json_path = mod_root
        .join(".hoi4skill")
        .join(format!("ai_output_insurance_{package_id}.json"));
    let markdown_path = mod_root
        .join(".hoi4skill")
        .join(format!("ai_output_insurance_{package_id}.md"));
    if !json_path.exists() {
        return Ok(LargeModRepairCycleAiInsurance {
            json_path,
            markdown_path,
            exists: false,
            status: "missing".to_string(),
            retrieval_ok: false,
            blocking_count: 0,
            repair_plan_ids: Vec::new(),
        });
    }
    let text = read_utf8_lossy(&json_path)?;
    let status = status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string());
    let retrieval_ok = status_json_bool_field_has_value(&text, "retrieval_ok", true);
    let blocking_count = status_json_usize_field(&text, "blocking_count").unwrap_or(0);
    let repair_plan_ids = large_mod_ai_output_insurance_repair_plan_ids(&text);
    Ok(LargeModRepairCycleAiInsurance {
        json_path,
        markdown_path,
        exists: true,
        status,
        retrieval_ok,
        blocking_count,
        repair_plan_ids,
    })
}

pub(super) fn large_mod_ai_output_insurance_repair_plan_ids(text: &str) -> Vec<String> {
    let known = [
        "direct_clausewitz_code",
        "dynamic_modifier_as_national_spirit",
        "suspicious_code_tokens",
        "localisation_placeholder_or_icon",
        "no_blocking_pattern_detected",
    ];
    let mut out = Vec::new();
    for id in status_json_string_field_values(text, "id") {
        if known.contains(&id.as_str()) && !out.iter().any(|existing| existing == &id) {
            out.push(id);
        }
    }
    out
}

pub(super) fn status_from_optional_report(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Ok("missing".to_string());
    }
    read_work_package_report_status(path).map(|report| report.status)
}

pub(super) fn top_status_from_optional_report(path: &Path) -> Result<String, String> {
    if !path.exists() {
        return Ok("missing".to_string());
    }
    let text = read_utf8_lossy(path)?;
    Ok(status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string()))
}

pub(super) fn large_mod_repair_cycle_next_commands(
    mod_root: &Path,
    status: &str,
    context_count: usize,
    ai_output_plan_count: usize,
    ai_repair_count: usize,
    apply_count: usize,
    rerun_count: usize,
    playtest_count: usize,
) -> Vec<String> {
    let root = mod_root.display().to_string();
    let mut commands = Vec::new();
    match status {
        "needs_context_evidence" if context_count > 0 => {
            commands.push(format!("hoi4skill large-mod-context-evidence-brief --mod-root {root} --output .hoi4skill/context_evidence_brief.md"));
            commands.push(format!("hoi4skill large-mod-context-evidence-verify --mod-root {root} --game-root <HOI4 root> --output .hoi4skill/context_evidence_verification.json"));
        }
        "needs_ai_output_repair_plan" if ai_output_plan_count > 0 => {
            commands.push("Feed each ai_output_insurance_<package>.json/md repair_plan to the AI and require hoi4skill-input fenced blocks only.".to_string());
            commands.push(format!("hoi4skill large-mod-apply-repair-queue --mod-root {root} --input-dir <ai_repair_inputs_dir> --execute --game-root <HOI4 root> --allow-failure --output .hoi4skill/repair_queue_apply.json"));
        }
        "needs_ai_input_repair" if ai_repair_count > 0 => {
            commands.push("Feed each input_repair_prompt.md to the AI and require hoi4skill-input fenced blocks only.".to_string());
            commands.push(format!("hoi4skill large-mod-input-repair-queue --mod-root {root} --output .hoi4skill/input_repair_queue.json"));
        }
        "needs_repair_apply" if apply_count > 0 => {
            commands
                .push("Run each package apply_command from input_repair_queue.json.".to_string());
        }
        "ready_to_rerun" if rerun_count > 0 => {
            commands.push(format!("hoi4skill run-work-packages --mod-root {root} --ready-only --execute --game-root <HOI4 root> --max-packages 4 --allow-failure --output .hoi4skill/run_queue.json"));
        }
        "needs_playtest_or_content_audit" if playtest_count > 0 => {
            commands.push(format!("hoi4skill large-mod-content-audit --mod-root {root} --output .hoi4skill/content_audit.json"));
            commands.push(format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"));
        }
        _ => {
            commands.push(format!("hoi4skill run-work-packages --mod-root {root} --ready-only --execute --game-root <HOI4 root> --max-packages 4 --allow-failure --output .hoi4skill/run_queue.json"));
        }
    }
    commands.push(format!(
        "hoi4skill large-mod-repair-cycle --mod-root {root} --output .hoi4skill/repair_cycle.json"
    ));
    commands
}

pub(super) fn large_mod_repair_cycle_stop_conditions() -> Vec<String> {
    vec![
        "Do not run the next package batch while any package needs context evidence or AI input repair.".to_string(),
        "Do not feed final HOI4 files back to the AI; repair cycle items require structured hoi4skill-input blocks only.".to_string(),
        "When ai_output_insurance has a repair_plan, do not bypass it with raw Clausewitz or guessed symbols; use the listed writer route and strict-code-index commands.".to_string(),
        "Do not rerun a repaired package until apply-work-package-repair has produced an ok repair_apply report.".to_string(),
        "After any ok execution, run content-audit, strict validation, and playtest gates before release.".to_string(),
    ]
}

pub(super) fn large_mod_context_evidence_brief_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let mut blocked = Vec::new();
    for package in packages {
        let repair_dir = mod_root
            .join(".hoi4skill")
            .join(format!("repair_bundle_{}", package.id));
        let repair_bundle = repair_dir.join("repair_bundle.json");
        let run_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let execution_report = run_dir.join("execution_report.json");
        let execution_status = if execution_report.exists() {
            let text = read_utf8_lossy(&execution_report)?;
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        if !repair_bundle.exists() && execution_status != "failed" {
            continue;
        }
        let retrieval_status = if repair_bundle.exists() {
            read_utf8_lossy(&repair_bundle)
                .ok()
                .and_then(|text| status_json_string_field(&text, "retrieval_status"))
                .unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        if matches!(retrieval_status.as_str(), "ok") {
            continue;
        }
        let questions = large_mod_repair_context_evidence_questions(
            package,
            &repair_dir,
            &run_dir,
            &retrieval_status,
        );
        blocked.push((
            package.id.clone(),
            package.title.clone(),
            retrieval_status,
            repair_bundle,
            repair_dir.join("retrieved_code_context.md"),
            mod_root
                .join(".hoi4skill")
                .join(format!("context_evidence_answers_{}.md", package.id)),
            questions,
        ));
    }

    let mut out = String::new();
    out.push_str(&format!("# Context Evidence Brief: {}\n\n", blueprint.name));
    out.push_str("- schema: `hoi4skill.large_mod_context_evidence_brief.v1`\n");
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!(
        "- status: `{}`\n",
        if blocked.is_empty() {
            "ok"
        } else if blocked
            .iter()
            .all(|(_, _, _, _, _, answer_file, _)| answer_file.exists())
        {
            "needs_context_verification"
        } else {
            "needs_context_evidence"
        }
    ));
    out.push_str(&format!("- blocked_package_count: `{}`\n\n", blocked.len()));

    out.push_str("## How To Answer\n\n");
    out.push_str("Reply with package-scoped evidence only. Provide exact local symbols, source files, spriteType names, texture paths, country/cosmetic tags, or dynamic modifier helper names. If the requested thing does not exist, say it does not exist and whether a new asset/system is authorized.\n\n");
    out.push_str("Record the answer with:\n\n");
    out.push_str(&markdown_fence(
        "powershell",
        &format!(
            "hoi4skill large-mod-context-evidence-answers --mod-root \"{}\" --input \"context_answers.md\" --output .hoi4skill/context_evidence_answers.json",
            mod_root.display()
        ),
    ));
    out.push('\n');

    if blocked.is_empty() {
        out.push_str("## Evidence Questions\n\n- No context-evidence blockers found.\n");
    } else {
        out.push_str("## Evidence Questions\n\n");
        for (package, title, status, repair_bundle, retrieved_context, answer_file, questions) in
            blocked
        {
            out.push_str(&format!("### `{package}` - {title}\n\n"));
            out.push_str(&format!("- retrieval_status: `{status}`\n"));
            out.push_str(&format!("- repair_bundle: `{}`\n", repair_bundle.display()));
            out.push_str(&format!(
                "- answers_recorded: `{}`\n",
                if answer_file.exists() { "yes" } else { "no" }
            ));
            out.push_str(&format!("- answer_file: `{}`\n", answer_file.display()));
            out.push_str(&format!(
                "- retrieved_context: `{}`\n\n",
                retrieved_context.display()
            ));
            for question in questions {
                out.push_str(&format!("- [ ] {}\n", question));
            }
            out.push('\n');
        }
    }

    out.push_str("## Stop Conditions\n\n");
    out.push_str("- Do not ask the AI to repair inputs for a package until its evidence questions are answered or the unsupported request is removed.\n");
    out.push_str("- Do not invent HOI4 effects, triggers, sprites, country tags, cosmetic tags, localisation tokens, or dynamic modifier helpers.\n");
    out.push_str("- Recording answers is not proof that a code symbol exists; regenerate context and rerun strict validation before repair.\n");
    out.push_str("- After evidence is added, regenerate the repair bundle and run `large-mod-input-repair-queue` again.\n");
    Ok(out)
}

pub(super) fn large_mod_context_evidence_answers_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    mod_root: &Path,
    answer_text: &str,
) -> Result<String, String> {
    let parsed = parse_context_evidence_answer_sections(answer_text, packages)?;
    if parsed.is_empty() {
        return Err("no package-scoped context evidence answers found".to_string());
    }
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let mut entries = Vec::new();
    for (package, text) in parsed {
        let path = hoi4skill_dir.join(format!("context_evidence_answers_{package}.md"));
        let markdown = context_evidence_answer_markdown(&package, &text);
        fs::write(&path, markdown).map_err(|e| format!("write {}: {e}", path.display()))?;
        entries.push(format!(
            "    {{\"package\": {}, \"answer_file\": {}, \"answer_length\": {}, \"status\": {}}}",
            json_str(&package),
            json_str(&path.display().to_string()),
            text.chars().count(),
            json_str("recorded_not_verified")
        ));
    }
    let next_commands = vec![
        format!(
            "Regenerate blocked repair bundles with --game-root and dependency --mod-path evidence for {}",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-input-repair-queue --mod-root {} --output .hoi4skill/input_repair_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-context-evidence-brief --mod-root {} --output .hoi4skill/context_evidence_brief.md",
            mod_root.display()
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_context_evidence_answers.v1\",\n  \"status\": \"recorded_not_verified\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"package_answer_count\": {},\n  \"answers\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        entries.len(),
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_context_evidence_answers_stop_conditions()),
    ))
}

pub(super) fn parse_context_evidence_answer_sections(
    text: &str,
    packages: &[WorkPackage],
) -> Result<Vec<(String, String)>, String> {
    let package_ids = packages
        .iter()
        .map(|package| package.id.as_str())
        .collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut current_package: Option<String> = None;
    let mut current_text = String::new();
    for line in text.lines() {
        if let Some(package) = parse_context_evidence_answer_heading(line, &package_ids) {
            push_context_evidence_answer_section(&mut out, &mut current_package, &mut current_text);
            current_package = Some(package);
            continue;
        }
        if current_package.is_some() {
            current_text.push_str(line);
            current_text.push('\n');
        }
    }
    push_context_evidence_answer_section(&mut out, &mut current_package, &mut current_text);
    Ok(out)
}

pub(super) fn parse_context_evidence_answer_heading(
    line: &str,
    package_ids: &[&str],
) -> Option<String> {
    let trimmed = line.trim();
    let candidate = parse_author_work_packages_heading(trimmed)
        .or_else(|| parse_author_work_packages_package_line(trimmed))
        .or_else(|| {
            package_ids
                .iter()
                .find(|package| trimmed.contains(**package))
                .map(|package| (*package).to_string())
        })?;
    package_ids
        .iter()
        .any(|package| *package == candidate)
        .then_some(candidate)
}

pub(super) fn push_context_evidence_answer_section(
    out: &mut Vec<(String, String)>,
    current_package: &mut Option<String>,
    current_text: &mut String,
) {
    let Some(package) = current_package.take() else {
        return;
    };
    let text = current_text.trim().to_string();
    current_text.clear();
    if !text.is_empty() {
        out.push((package, text));
    }
}

pub(super) fn context_evidence_answer_markdown(package: &str, answer: &str) -> String {
    let mut out = String::new();
    out.push_str("# Context Evidence Answers\n\n");
    out.push_str("- schema: `hoi4skill.context_evidence_answer.v1`\n");
    out.push_str(&format!("- package: `{package}`\n"));
    out.push_str("- status: `recorded_not_verified`\n");
    out.push_str("- rule: user-provided answers are evidence hints, not proof that HOI4 code symbols exist.\n\n");
    out.push_str("## Answer\n\n");
    out.push_str(answer.trim());
    out.push_str("\n\n## Required Follow-Up\n\n");
    out.push_str("- Regenerate repair context with local game/dependency paths.\n");
    out.push_str("- Rerun strict-code-index validation before accepting repaired inputs.\n");
    out
}

pub(super) fn large_mod_context_evidence_answers_stop_conditions() -> Vec<String> {
    vec![
        "Do not treat recorded answers as verified code-index evidence.".to_string(),
        "Do not create a new icon, tag, helper, or system unless the answer explicitly authorizes creation.".to_string(),
        "Regenerate repair bundles and rerun large-mod-input-repair-queue before applying AI repair inputs.".to_string(),
    ]
}

pub(super) fn large_mod_context_evidence_verification_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    mod_root: &Path,
    game_root: &Path,
    mod_paths: &[PathBuf],
    index: &GameIndex,
) -> Result<String, String> {
    let mut package_entries = Vec::new();
    let mut checked_count = 0usize;
    let mut verified_count = 0usize;
    let mut missing_count = 0usize;
    let mut answer_count = 0usize;
    for package in packages {
        let answer_file = mod_root
            .join(".hoi4skill")
            .join(format!("context_evidence_answers_{}.md", package.id));
        if !answer_file.exists() {
            continue;
        }
        answer_count += 1;
        let answer = read_utf8_lossy(&answer_file)?;
        let answer_fingerprint = stable_text_fingerprint(&answer);
        let answer_body = context_evidence_answer_body(&answer);
        let tokens = extract_context_evidence_verification_tokens(&answer_body);
        let mut token_entries = Vec::new();
        let mut package_missing = 0usize;
        let mut package_verified = 0usize;
        for token in tokens {
            checked_count += 1;
            let kind = context_evidence_token_kind(&token);
            let (_symbol_json, ok) = check_code_symbol_json(index, &token, kind);
            if ok {
                verified_count += 1;
                package_verified += 1;
            } else {
                missing_count += 1;
                package_missing += 1;
            }
            token_entries.push(format!(
                "        {{\"token\": {}, \"requested_kind\": {}, \"verified\": {}, \"message\": {}}}",
                json_str(&token),
                json_optional_str(kind),
                json_bool(ok),
                json_str(if ok {
                    "indexed local evidence found"
                } else {
                    "missing from local HOI4/dependency code index; do not use until created or replaced"
                })
            ));
        }
        let status = if token_entries.is_empty() {
            "no_code_tokens"
        } else if package_missing == 0 {
            "verified"
        } else {
            "needs_evidence"
        };
        package_entries.push(format!(
            "    {{\n      \"package\": {},\n      \"answer_file\": {},\n      \"answer_fingerprint\": {},\n      \"status\": {},\n      \"checked_count\": {},\n      \"verified_count\": {},\n      \"missing_count\": {},\n      \"tokens\": [\n{}\n      ]\n    }}",
            json_str(&package.id),
            json_str(&answer_file.display().to_string()),
            json_str(&answer_fingerprint),
            json_str(status),
            token_entries.len(),
            package_verified,
            package_missing,
            token_entries.join(",\n"),
        ));
    }
    let status = if answer_count == 0 {
        "missing_answers"
    } else if missing_count == 0 {
        "verified"
    } else {
        "needs_evidence"
    };
    let mod_path_strings = mod_paths
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-context-evidence-brief --mod-root {} --output .hoi4skill/context_evidence_brief.md",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-input-repair-queue --mod-root {} --output .hoi4skill/input_repair_queue.json",
            mod_root.display()
        ),
        format!(
            "Regenerate repair bundles with --game-root {} and the same --mod-path values before applying AI repair inputs.",
            game_root.display()
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_context_evidence_verification.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"mod_paths\": {},\n  \"answer_count\": {},\n  \"checked_count\": {},\n  \"verified_count\": {},\n  \"missing_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_array(&mod_path_strings),
        answer_count,
        checked_count,
        verified_count,
        missing_count,
        package_entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_context_evidence_verification_stop_conditions()),
    ))
}

pub(super) fn extract_context_evidence_verification_tokens(text: &str) -> Vec<String> {
    let verification_text = context_evidence_verification_relevant_text(text);
    let mut tokens = extract_limited_code_like_tokens(&verification_text, 80);
    for raw in verification_text.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_') {
        let token = raw.trim();
        if token.len() == 3
            && token.chars().all(|ch| ch.is_ascii_uppercase())
            && !tokens.iter().any(|existing| existing == token)
        {
            tokens.push(token.to_string());
        }
    }
    tokens
}

pub(super) fn context_evidence_verification_relevant_text(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.contains("不存在") && !trimmed.contains("授权创建") {
            if let Some((_, replacement)) = trimmed
                .split_once("改用")
                .or_else(|| trimmed.split_once("使用"))
            {
                out.push_str(replacement);
                out.push('\n');
            }
            continue;
        }
        out.push_str(trimmed);
        out.push('\n');
    }
    out
}

pub(super) fn context_evidence_token_kind(token: &str) -> Option<&'static str> {
    if token.starts_with("GFX_") {
        Some("resource_id")
    } else if token.starts_with("add_")
        || token.starts_with("set_")
        || token.starts_with("remove_")
        || token.starts_with("swap_")
        || token.starts_with("change_")
    {
        Some("effect")
    } else if token.contains("dynamic_modifier") {
        Some("dynamic_modifier")
    } else {
        None
    }
}

pub(super) fn context_evidence_answer_body(text: &str) -> String {
    if let Some((_, rest)) = text.split_once("## Answer") {
        if let Some((answer, _)) = rest.split_once("## Required Follow-Up") {
            return answer.trim().to_string();
        }
        return rest.trim().to_string();
    }
    text.to_string()
}

pub(super) fn large_mod_context_evidence_verification_stop_conditions() -> Vec<String> {
    vec![
        "Do not apply AI repair inputs while status is missing_answers or needs_evidence.".to_string(),
        "Do not treat user answers as verified when any referenced token is missing from the local game/dependency index.".to_string(),
        "If a missing sprite, tag, helper, or effect is intentionally new, create/register it through the proper writer and rerun verification.".to_string(),
    ]
}

pub(super) fn context_evidence_package_verified_current(
    text: &str,
    package_id: &str,
    answer_file: &Path,
) -> bool {
    let Some(slice) = context_evidence_package_json_slice(text, package_id) else {
        return false;
    };
    status_json_string_field(slice, "status").as_deref() == Some("verified")
        && context_evidence_package_fingerprint_matches(text, package_id, answer_file)
}

pub(super) fn context_evidence_package_fingerprint_matches(
    text: &str,
    package_id: &str,
    answer_file: &Path,
) -> bool {
    let Some(slice) = context_evidence_package_json_slice(text, package_id) else {
        return false;
    };
    let Some(recorded) = status_json_string_field(slice, "answer_fingerprint") else {
        return false;
    };
    let Ok(answer) = read_utf8_lossy(answer_file) else {
        return false;
    };
    recorded == stable_text_fingerprint(&answer)
}

pub(super) fn context_evidence_package_json_slice<'a>(
    text: &'a str,
    package_id: &str,
) -> Option<&'a str> {
    let marker = format!("\"package\": {}", json_str(package_id));
    let start = text.find(&marker)?;
    let rest = &text[start + marker.len()..];
    let end = rest
        .find("\"package\"")
        .map(|idx| start + marker.len() + idx)
        .unwrap_or(text.len());
    Some(&text[start..end])
}

pub(super) fn stable_text_fingerprint(text: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub(super) fn large_mod_repair_context_evidence_questions(
    package: &WorkPackage,
    repair_dir: &Path,
    run_dir: &Path,
    retrieval_status: &str,
) -> Vec<String> {
    let mut questions = Vec::new();
    match retrieval_status {
        "missing_game_root" => questions.push(
            "Provide the Hearts of Iron IV game root and any dependency --mod-path values before repair; no local syntax evidence was indexed.".to_string(),
        ),
        "unavailable" | "unknown" | "missing" => questions.push(
            "Regenerate the repair bundle with a valid --game-root and dependency --mod-path evidence; current retrieval status cannot prove code symbols.".to_string(),
        ),
        "no_matches" => questions.push(
            "Provide a source file, local code example, or exact HOI4/dependency symbol for this package; retrieval found no matching local evidence.".to_string(),
        ),
        _ => {}
    }

    let input_dir = run_dir.join("inputs");
    let dynamic_text =
        read_utf8_lossy(&input_dir.join("dynamic_modifier_intent.txt")).unwrap_or_default();
    if !dynamic_text.trim().is_empty() {
        questions.push("Dynamic modifier evidence needed: provide the existing scripted_effect/scripted_modifier helper or authorize plan-dynamic-modifier-change; do not route this as a national spirit.".to_string());
    }

    let mut combined_inputs = String::new();
    for name in [
        "intent.txt",
        "focus_layout.txt",
        "event_cards.txt",
        "feature_cards.txt",
        "dynamic_modifier_intent.txt",
        "localisation_placeholders.txt",
        "translated_localisation.txt",
    ] {
        if let Ok(text) = read_utf8_lossy(&input_dir.join(name)) {
            combined_inputs.push_str(&text);
            combined_inputs.push('\n');
        }
    }

    for symbol in extract_limited_code_like_tokens(&combined_inputs, 8) {
        if symbol.starts_with("GFX_") {
            questions.push(format!(
                "Sprite evidence needed for `{symbol}`: provide an existing spriteType/texture path from the game or dependency mod, or confirm the icon must be created."
            ));
        } else {
            questions.push(format!(
                "Code symbol evidence needed for `{symbol}`: verify it exists in the local HOI4/dependency index before AI repair can use it."
            ));
        }
    }
    if combined_inputs.contains("图标") && !combined_inputs.contains("GFX_") {
        questions.push("Icon placeholder evidence needed: map the requested Chinese icon name to an existing GFX sprite, or ask the user whether a new icon asset exists.".to_string());
    }
    if combined_inputs.contains("国旗")
        || combined_inputs.contains("领导人")
        || combined_inputs.contains("cosmetic")
    {
        questions.push("Country/cosmetic tag evidence needed: verify the intended country or cosmetic tag alias from localisation before resolving flag, leader, or country-name placeholders.".to_string());
    }

    if let Ok(context) = read_utf8_lossy(&repair_dir.join("retrieved_code_context.json")) {
        if let Some(reason) = status_json_string_field(&context, "retrieval_error") {
            questions.push(format!(
                "Retrieval error evidence needed for `{}`: {}",
                package.id,
                truncate_chars(&reason, 180)
            ));
        }
        for query in parse_json_string_array_field(&context, "queries")
            .into_iter()
            .take(3)
        {
            questions.push(format!(
                "Provide local evidence for repair query `{}` or remove that unsupported request from the package input.",
                truncate_chars(&query, 120)
            ));
        }
    }

    if questions.is_empty() {
        questions.push(format!(
            "Provide local HOI4/dependency evidence for package `{}` before asking AI to repair inputs.",
            package.id
        ));
    }
    dedup_keep_order(questions).into_iter().take(12).collect()
}

pub(super) fn extract_limited_code_like_tokens(text: &str, limit: usize) -> Vec<String> {
    let mut out = Vec::new();
    for raw in
        text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == ':'))
    {
        let token = raw
            .trim_matches([':', '.', ',', ';', '"', '\''])
            .trim()
            .to_string();
        if !is_repair_evidence_token(&token) {
            continue;
        }
        if !out.iter().any(|existing| existing == &token) {
            out.push(token);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

pub(super) fn is_repair_evidence_token(token: &str) -> bool {
    if token.len() < 4 {
        return false;
    }
    if token.starts_with("GFX_") {
        return true;
    }
    if token.starts_with("add_")
        || token.starts_with("set_")
        || token.starts_with("has_")
        || token.starts_with("remove_")
        || token.starts_with("swap_")
        || token.starts_with("change_")
    {
        return true;
    }
    token.contains('_')
        && token.chars().any(|ch| ch.is_ascii_alphabetic())
        && !matches!(
            token,
            "hoi4skill_input"
                | "dynamic_modifier_intent"
                | "localisation_placeholders"
                | "translated_localisation"
                | "focus_layout"
                | "event_cards"
                | "feature_cards"
                | "scripted_effect"
                | "scripted_effects"
                | "scripted_trigger"
                | "scripted_triggers"
                | "sprite_type"
                | "spriteType"
                | "texturefile"
        )
}

pub(super) fn dedup_keep_order(values: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for value in values {
        if !out.iter().any(|existing| existing == &value) {
            out.push(value);
        }
    }
    out
}

pub(super) fn large_mod_run_summary_package_commands(
    package: &WorkPackage,
    mod_root: &Path,
    start_state: &WorkPackageStartState,
    execution_status: &str,
    repair_status: &str,
    playtest_status: &str,
) -> Vec<String> {
    let root = mod_root.display().to_string();
    if !start_state.blocked_by.is_empty() {
        return vec![format!(
            "hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"
        )];
    }
    if repair_status != "missing" || execution_status == "failed" {
        let repair_bundle = mod_root
            .join(".hoi4skill")
            .join(format!("repair_bundle_{}", package.id))
            .join("repair_bundle.json");
        return vec![
            format!(
                "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
                repair_bundle.display()
            ),
            format!(
                "hoi4skill run-work-package --mod-root {root} --package {} --execute --game-root <HOI4 root>",
                package.id
            ),
        ];
    }
    if execution_status == "missing" {
        return vec![format!(
            "hoi4skill run-work-package --mod-root {root} --package {} --output-dir .hoi4skill/work_package_runs/{}",
            package.id, package.id
        )];
    }
    if playtest_status == "needs_review" || playtest_status == "missing" {
        return vec![format!(
            "hoi4skill work-package-playtest-report --mod-root {root} --package {} --result passed --validation-report .hoi4skill/validation_{}.json --error-log-report .hoi4skill/error_log_{}.json --output .hoi4skill/playtest_{}.json",
            package.id, package.id, package.id, package.id
        )];
    }
    vec![format!(
        "hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"
    )]
}

pub(super) fn large_mod_run_summary_stop_conditions() -> Vec<String> {
    vec![
        "Do not mark the project release-ready while failed_count, repair_bundle_count, or needs_playtest_count is nonzero.".to_string(),
        "Resolve package repair bundles before rerunning batch execution.".to_string(),
        "Replace auto-generated needs_review playtest skeletons with real in-game passed reports before release.".to_string(),
    ]
}

pub(super) fn work_package_start_brief_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let package_token = package_token(package);
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let start_state = work_package_start_state(package, packages, mod_root);
    let preflight_commands =
        work_package_preflight_commands(package, &root, tag.as_deref(), &namespace);
    let generator_commands = work_package_recommended_generators(package, tag.as_deref());
    let planned_files = work_package_planned_files(package, &root, tag.as_deref(), &package_token);

    let mut out = String::new();
    out.push_str(&format!(
        "# Work Package Start Brief: {}\n\n",
        package.title
    ));
    out.push_str("- schema: `hoi4skill.work_package_start_brief.v1`\n");
    out.push_str(&format!("- state: `{}`\n", start_state.state));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- kind: `{}`\n", package.kind));
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- token: `{}`\n", package_token));
    out.push_str(&format!("- tag: `{}`\n", tag.as_deref().unwrap_or("none")));
    out.push_str(&format!("- namespace: `{}`\n", namespace));

    out.push_str("\n## Dependency Gate\n\n");
    if start_state.dependencies.is_empty() {
        out.push_str("- No package dependencies.\n");
    } else {
        out.push_str(&format!(
            "- depends_on: `{}`\n",
            start_state.dependencies.join("`, `")
        ));
    }
    if start_state.blocked_by.is_empty() {
        out.push_str("- dependency_state: `clear`\n");
    } else {
        out.push_str(&format!(
            "- dependency_state: `blocked` by `{}`\n",
            start_state.blocked_by.join("`, `")
        ));
    }

    out.push_str("\n## Allowed Edit Surface\n\n");
    for path in work_package_boundary_allowed_prefixes(package) {
        out.push_str(&format!("- `{path}`\n"));
    }

    out.push_str("\n## Identity Terms\n\n");
    for term in work_package_identity_terms(package, blueprint) {
        out.push_str(&format!("- `{term}`\n"));
    }

    out.push_str("\n## Deliverables\n\n");
    for item in &package.deliverables {
        out.push_str(&format!("- {item}\n"));
    }

    out.push_str("\n## Planned Files\n\n");
    for path in planned_files {
        out.push_str(&format!("- `{path}`\n"));
    }

    out.push_str("\n## Preflight Commands\n\n");
    for command in preflight_commands {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Generator Commands\n\n");
    for command in generator_commands {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Code Authoring Contract\n\n");
    out.push_str("- AI outputs intent, structured layouts/cards, and player-visible text only.\n");
    out.push_str("- Rust `hoi4skill` writers emit final Clausewitz script.\n");
    out.push_str("- Run `hoi4skill code-catalog --game-root <HOI4 root> [--mod-path <dependency>]` before accepting generated code symbols.\n");
    out.push_str("- Use `hoi4skill compile-intent --kind auto --game-root <HOI4 root> --strict-code-index` for shorthand effects before writing.\n");
    out.push_str("- Stop if `safety.final_code_allowed` is false, `safety.blockers` is non-empty, a code-index category is empty, or `check-code-symbol` returns `ok=false`.\n");

    out.push_str("\n## Package Commands\n\n");
    for command in large_mod_execution_queue_package_commands(package, &root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not start while `state` is `blocked_by_dependencies`.\n");
    out.push_str(
        "- Do not write outside the allowed edit surface without updating boundary evidence.\n",
    );
    out.push_str("- Do not create country tags, country history, state history, initial units, characters, English localisation, GUI, technologies, or map data unless the literal user request authorizes them.\n");
    out.push_str("- Before final script output, run changed-only validation and keep strict-code-index clean.\n");
    out
}

pub(super) struct WorkPackageStartState {
    pub(super) state: String,
    pub(super) dependencies: Vec<String>,
    pub(super) blocked_by: Vec<String>,
}

pub(super) fn work_package_start_state(
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: Option<&Path>,
) -> WorkPackageStartState {
    let dependencies = work_package_dependency_ids(package, packages);
    let blocked_by = dependencies
        .iter()
        .filter(|dependency| {
            packages
                .iter()
                .find(|candidate| &candidate.id == *dependency)
                .map(|dependency_package| {
                    let summary = work_package_readiness_summary(dependency_package, mod_root);
                    !work_package_completion_ready(&summary)
                })
                .unwrap_or(true)
        })
        .cloned()
        .collect::<Vec<_>>();
    let summary = work_package_readiness_summary(package, mod_root);
    let state = if !blocked_by.is_empty() {
        "blocked_by_dependencies"
    } else if work_package_completion_ready(&summary) {
        "already_handed_off"
    } else if !summary.blocking.is_empty() {
        "needs_review"
    } else {
        "ready_to_start"
    };
    WorkPackageStartState {
        state: state.to_string(),
        dependencies,
        blocked_by,
    }
}

pub(super) fn write_work_package_start_briefs(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    output_dir: &Path,
    ready_only: bool,
) -> Result<String, String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let mut ordered = packages.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| {
        work_package_layer(&left.kind)
            .cmp(&work_package_layer(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });
    let mut entries = Vec::new();
    let mut generated_count = 0usize;
    let mut skipped_count = 0usize;
    for package in ordered {
        let start_state = work_package_start_state(package, packages, mod_root);
        let generated = !ready_only || start_state.state == "ready_to_start";
        let path = output_dir.join(format!("start_{}.md", package.id));
        if generated {
            let markdown = work_package_start_brief_markdown(
                blueprint,
                package,
                packages,
                blueprint_path,
                mod_root,
            );
            fs::write(&path, markdown).map_err(|e| format!("write {}: {e}", path.display()))?;
            generated_count += 1;
        } else {
            skipped_count += 1;
        }
        entries.push(format!(
            "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"state\": {},\n      \"generated\": {},\n      \"path\": {},\n      \"blocked_by\": {}\n    }}",
            json_str(&package.id),
            json_str(&package.kind),
            json_str(&package.title),
            json_str(&start_state.state),
            json_bool(generated),
            json_str(&path.display().to_string()),
            json_array(&start_state.blocked_by),
        ));
    }
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_start_briefs.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"blueprint\": {},\n  \"output_dir\": {},\n  \"ready_only\": {},\n  \"package_count\": {},\n  \"generated_count\": {},\n  \"skipped_count\": {},\n  \"briefs\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&blueprint_path.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_bool(ready_only),
        packages.len(),
        generated_count,
        skipped_count,
        entries.join(",\n"),
        json_array(&work_package_start_briefs_stop_conditions()),
    );
    let manifest_path = output_dir.join("manifest.json");
    fs::write(&manifest_path, &manifest)
        .map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    Ok(manifest)
}

pub(super) fn work_package_start_briefs_stop_conditions() -> Vec<String> {
    vec![
        "Do not dispatch skipped packages while --ready-only filtering is active.".to_string(),
        "Do not start packages whose generated brief reports blocked_by_dependencies.".to_string(),
        "Treat generated briefs as task boundaries, not permission to write outside package ownership.".to_string(),
    ]
}

pub(super) fn write_work_package_authoring_pack(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    output_dir: &Path,
) -> Result<String, String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let start_path = output_dir.join("start.md");
    let plan_path = output_dir.join("plan.json");
    let assets_path = output_dir.join("assets.md");
    let context_path = output_dir.join("context.md");
    let manifest_path = output_dir.join("manifest.json");

    fs::write(
        &start_path,
        work_package_start_brief_markdown(blueprint, package, packages, blueprint_path, mod_root),
    )
    .map_err(|e| format!("write {}: {e}", start_path.display()))?;
    fs::write(
        &plan_path,
        work_package_plan_json(blueprint, package, blueprint_path, mod_root),
    )
    .map_err(|e| format!("write {}: {e}", plan_path.display()))?;
    fs::write(
        &assets_path,
        asset_pack_plan_markdown(blueprint, package, blueprint_path, mod_root),
    )
    .map_err(|e| format!("write {}: {e}", assets_path.display()))?;
    fs::write(
        &context_path,
        work_package_authoring_context_markdown(
            blueprint,
            package,
            packages,
            blueprint_path,
            mod_root,
            output_dir,
        ),
    )
    .map_err(|e| format!("write {}: {e}", context_path.display()))?;

    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let start_state = work_package_start_state(package, packages, mod_root);
    let files = [
        ("start_brief", &start_path),
        ("generation_plan", &plan_path),
        ("asset_plan", &assets_path),
        ("authoring_context", &context_path),
    ]
    .iter()
    .map(|(kind, path)| {
        format!(
            "{{\"kind\": {}, \"path\": {}}}",
            json_str(kind),
            json_str(&path.display().to_string())
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    let commands = vec![
        format!("hoi4skill work-package-authoring-pack --mod-root {root} --package {} --output-dir {}", package.id, output_dir.display()),
        format!("hoi4skill check-work-package-boundary --mod-root {root} --package {} --changed-file .hoi4skill/changed_{}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{}.json", package.id, package.id, package.id),
        format!("hoi4skill work-package-status --mod-root {root} --package {} --output .hoi4skill/status_{}.json", package.id, package.id),
        format!("hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md", package.id, package.id),
    ];
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_authoring_pack.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"output_dir\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {},\n    \"state\": {},\n    \"blocked_by\": {}\n  }},\n  \"files\": [{}],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&start_state.state),
        json_array(&start_state.blocked_by),
        files,
        json_array(&commands),
        json_array(&work_package_authoring_pack_stop_conditions()),
    );
    fs::write(&manifest_path, &manifest)
        .map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    Ok(manifest)
}

pub(super) fn work_package_authoring_context_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    output_dir: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let start_state = work_package_start_state(package, packages, mod_root);
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let mut out = String::new();
    out.push_str(&format!(
        "# Work Package Authoring Context: {}\n\n",
        package.id
    ));
    out.push_str("- schema: `hoi4skill.work_package_authoring_context.v1`\n");
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- output_dir: `{}`\n", output_dir.display()));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- kind: `{}`\n", package.kind));
    out.push_str(&format!("- state: `{}`\n", start_state.state));
    out.push_str(&format!("- namespace: `{}`\n", namespace));
    if let Some(tag) = &tag {
        out.push_str(&format!("- tag: `{tag}`\n"));
    }

    out.push_str("\n## Allowed Edit Surface\n\n");
    for path in work_package_boundary_allowed_prefixes(package) {
        out.push_str(&format!("- `{path}`\n"));
    }

    out.push_str("\n## Identity Terms\n\n");
    for term in work_package_identity_terms(package, blueprint) {
        out.push_str(&format!("- `{term}`\n"));
    }

    out.push_str("\n## Dependencies\n\n");
    if start_state.dependencies.is_empty() {
        out.push_str("- No package dependencies.\n");
    } else {
        for dependency in &start_state.dependencies {
            let state = if start_state.blocked_by.contains(dependency) {
                "blocking"
            } else {
                "ready"
            };
            out.push_str(&format!("- `{dependency}`: `{state}`\n"));
        }
    }

    out.push_str("\n## Authoring Files\n\n");
    for file in [
        "start.md",
        "plan.json",
        "assets.md",
        "context.md",
        "manifest.json",
    ] {
        out.push_str(&format!("- `{}`\n", output_dir.join(file).display()));
    }

    out.push_str("\n## Style Context\n\n");
    out.push_str(&format!(
        "- style_context: `{}`\n",
        output_dir.join("inputs").join("style_context.md").display()
    ));
    out.push_str("- rule: Generate it with `hoi4skill work-package-style-context --style-mod <local style mod>` when the user wants a specific mod prose style.\n");
    out.push_str("- rule: Use style context for density, cadence, structure, and event template choice only; never copy source prose or worldbuilding.\n");

    out.push_str("\n## Suggested Commands\n\n");
    for command in work_package_preflight_commands(package, &root, tag.as_deref(), &namespace) {
        out.push_str(&format!("- `{command}`\n"));
    }
    out.push_str(&format!(
        "- `hoi4skill check-work-package-boundary --mod-root {root} --package {} --changed-file .hoi4skill/changed_{}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{}.json`\n",
        package.id, package.id, package.id
    ));
    out.push_str(&format!(
        "- `hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md`\n",
        package.id, package.id
    ));

    out.push_str("\n## Stop Conditions\n\n");
    for condition in work_package_authoring_pack_stop_conditions() {
        out.push_str(&format!("- {condition}\n"));
    }
    out
}

pub(super) fn work_package_authoring_pack_stop_conditions() -> Vec<String> {
    vec![
        "Do not write outside the allowed edit surface listed in context.md.".to_string(),
        "Do not start authoring while the manifest package state is blocked_by_dependencies."
            .to_string(),
        "Do not treat authoring pack generation as gameplay validation or handoff approval."
            .to_string(),
        "Run boundary, status, handoff, and final validation gates after changing package files."
            .to_string(),
    ]
}

pub(super) struct WorkPackageRunInputTemplate {
    pub(super) kind: &'static str,
    pub(super) path: PathBuf,
    pub(super) required: bool,
    pub(super) writer: &'static str,
}

impl WorkPackageRunInputTemplate {
    pub(super) fn to_json(&self) -> String {
        format!(
            "{{\"kind\": {}, \"path\": {}, \"required\": {}, \"writer\": {}}}",
            json_str(self.kind),
            json_str(&self.path.display().to_string()),
            json_bool(self.required),
            json_str(self.writer)
        )
    }
}

pub(super) fn work_package_placeholder_preflight_input(
    input_templates: &[WorkPackageRunInputTemplate],
) -> Result<String, String> {
    let mut chunks = Vec::new();
    for template in input_templates {
        if !template.path.exists() {
            continue;
        }
        let text = read_text_document(&template.path)?;
        if text.contains('【') || text.contains('】') {
            chunks.push(format!(
                "# source: {}\n{}",
                template.path.display(),
                text.trim_end()
            ));
        }
    }
    Ok(chunks.join("\n\n"))
}

pub(super) fn large_mod_request_text_from_args(map: &ArgMap) -> Result<String, String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    Err("ingest-work-package-request requires --text, --request, or --input".to_string())
}

pub(super) fn ingest_work_package_request(
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
    request: &str,
    output_dir: &Path,
    replace: bool,
) -> Result<String, String> {
    let inputs = output_dir.join("inputs");
    fs::create_dir_all(&inputs).map_err(|e| format!("create {}: {e}", inputs.display()))?;
    let tag = package_tag(package).unwrap_or_else(|| "TAG".to_string());
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), package_token(package));
    let lanes = classify_work_package_request_lanes(request);
    let mut files = Vec::new();
    let mut questions = Vec::new();
    if lanes.focus {
        let path = inputs.join("focus_layout.txt");
        let snippet = focus_layout_from_user_request(request, &prefix);
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("national_focus", path));
    }
    if lanes.event {
        let path = inputs.join("event_cards.txt");
        let lane_request =
            filter_work_package_request_lanes(request, &[AuthorWorkPackageLane::Event]);
        let snippet = event_cards_from_user_request(&lane_request, &prefix);
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("event_chain", path));
    }
    if lanes.feature {
        let path = inputs.join("feature_cards.txt");
        let snippet = feature_cards_from_user_request(request);
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("decisions_or_national_spirits", path));
    }
    if lanes.intent {
        let path = inputs.join("intent.txt");
        let intent_text = intent_text_from_user_request(request);
        let snippet = format!(
            "\n# Ingested user request: intent\n{}\n",
            intent_text.trim()
        );
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("intent", path));
    }
    if lanes.dynamic_modifier {
        let path = inputs.join("dynamic_modifier_intent.txt");
        let dynamic_intent = dynamic_modifier_intent_from_user_request(request);
        let snippet = format!(
            "\n# Ingested user request: dynamic modifier\n{}\n",
            dynamic_intent.trim()
        );
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("dynamic_modifiers", path));
    }
    if lanes.localisation {
        let path = inputs.join("localisation_placeholders.txt");
        let localisation_text = localisation_placeholders_from_user_request(request);
        let snippet = format!(
            "\n# Ingested user request: localisation placeholders\n{}\n",
            localisation_text.trim()
        );
        write_ingested_input(&path, &snippet, replace)?;
        files.push(("localisation", path));
    }
    let (placeholder_preflight_json, placeholder_preflight_questions) = if lanes.localisation {
        let localisation_text = localisation_placeholders_from_user_request(request);
        work_package_localisation_placeholder_preflight_json(&localisation_text)
    } else {
        ("null".to_string(), Vec::new())
    };
    if lanes.localisation && request.contains('【') && request.contains('】') {
        questions.push("Run author-placeholder-plan with --game-root before final localisation; ask the user about unresolved icons, flags, leaders, cosmetic tags, or color tokens.".to_string());
    }
    questions.extend(placeholder_preflight_questions);
    if lanes.dynamic_modifier {
        questions.push("Dynamic modifier text must stay on plan-dynamic-modifier-change/scripted_effect protocol and must not be routed as a national spirit.".to_string());
    }
    questions = dedup_keep_order(questions);
    let file_json = files
        .iter()
        .map(|(lane, path)| {
            format!(
                "    {{\"lane\": {}, \"path\": {}}}",
                json_str(lane),
                json_str(&path.display().to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let lane_isolation = work_package_ingest_lane_isolation_json(&files)?;
    let next_commands = vec![
        format!(
            "hoi4skill run-work-package --mod-root <mod-root> --package {} --output-dir {}",
            package.id,
            output_dir.display()
        ),
        format!(
            "hoi4skill author-placeholder-plan --input {} --game-root <HOI4 root>",
            inputs.join("localisation_placeholders.txt").display()
        ),
        format!(
            "hoi4skill compile-intent --input {} --kind auto --game-root <HOI4 root> --strict-code-index",
            inputs.join("intent.txt").display()
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_request_ingest.v1\",\n  \"mod\": {},\n  \"package\": {},\n  \"request\": {},\n  \"lanes\": {{\"national_focus\": {}, \"event_chain\": {}, \"decisions_or_national_spirits\": {}, \"intent\": {}, \"dynamic_modifiers\": {}, \"localisation\": {}}},\n  \"files\": [\n{}\n  ],\n  \"lane_isolation\": {},\n  \"placeholder_preflight\": {},\n  \"questions\": {},\n  \"next_commands\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&package.id),
        json_str(request),
        json_bool(lanes.focus),
        json_bool(lanes.event),
        json_bool(lanes.feature),
        json_bool(lanes.intent),
        json_bool(lanes.dynamic_modifier),
        json_bool(lanes.localisation),
        file_json,
        lane_isolation,
        placeholder_preflight_json,
        json_array(&questions),
        json_array(&next_commands),
    ))
}

pub(super) fn work_package_ingest_lane_isolation_json(
    files: &[(&str, PathBuf)],
) -> Result<String, String> {
    let mut entries = Vec::new();
    let mut warning_count = 0usize;
    for (lane, path) in files {
        let text = read_utf8_lossy(path)?;
        let warnings = work_package_ingest_lane_warnings(lane, &text);
        warning_count += warnings.len();
        entries.push(format!(
            "    {{\"lane\": {}, \"ok\": {}, \"warning_count\": {}, \"warnings\": {}, \"line_count\": {}}}",
            json_str(lane),
            json_bool(warnings.is_empty()),
            warnings.len(),
            json_array(&warnings),
            text.lines().filter(|line| !line.trim().is_empty()).count()
        ));
    }
    Ok(format!(
        "{{\"ok\": {}, \"warning_count\": {}, \"entries\": [\n{}\n  ], \"anti_hallucination_rule\": {}}}",
        json_bool(warning_count == 0),
        warning_count,
        entries.join(",\n"),
        json_str("If lane_isolation is not ok, repair the structured input lane before asking a weak model to write or repair HOI4 content.")
    ))
}

pub(crate) fn cmd_lane_isolation_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = large_mod_request_text_from_args(&map)
        .map_err(|_| "lane-isolation-audit requires --text, --request, or --input".to_string())?;
    let report = lane_isolation_audit_json(&text);
    let ok = status_json_top_level_bool_field_has_value(&report, "ok", true);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(
            "lane isolation audit failed; fix blockers before ingesting weak-AI output".to_string(),
        );
    }
    Ok(())
}

pub(super) fn lane_isolation_audit_json(request: &str) -> String {
    let normalized = normalise_work_package_request_lane_lines(request);
    let mut current_lane: Option<AuthorWorkPackageLane> = None;
    let mut blocks = Vec::new();
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    let mut focus_lines = Vec::new();
    let mut event_lines = Vec::new();
    let mut feature_lines = Vec::new();
    let mut dynamic_lines = Vec::new();
    let mut localisation_lines = Vec::new();
    let mut intent_lines = Vec::new();
    let mut lanes_present = BTreeSet::new();
    let mut line_count = 0usize;

    for (idx, raw_line) in normalized.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        line_count += 1;
        let mut reason = "inherited";
        let lane = if let Some(explicit) = explicit_work_package_request_line_lane(line) {
            current_lane = Some(explicit);
            reason = "explicit_lane";
            Some(explicit)
        } else if let Some(contextual) =
            contextual_work_package_request_line_lane(line, current_lane)
        {
            if explicit_contextual_lane_starter(line, contextual) {
                current_lane = Some(contextual);
                reason = "contextual_starter";
            } else {
                reason = "contextual_field";
            }
            Some(contextual)
        } else {
            current_lane
        };
        let line_no = idx + 1;
        let mut line_warnings = Vec::new();
        if let Some(lane) = lane {
            lanes_present.insert(lane.audit_key().to_string());
            push_lane_line(
                lane,
                line,
                &mut focus_lines,
                &mut event_lines,
                &mut feature_lines,
                &mut dynamic_lines,
                &mut localisation_lines,
                &mut intent_lines,
            );
            line_warnings.extend(lane_isolation_line_warnings(lane, line));
        } else {
            line_warnings.push("unassigned_line".to_string());
        }
        for warning in &line_warnings {
            let item = format!("line {line_no}: {warning}");
            if lane_isolation_warning_is_blocking(warning) {
                blockers.push(item);
            } else {
                warnings.push(item);
            }
        }
        blocks.push(format!(
            "    {{\"line\": {}, \"lane\": {}, \"reason\": {}, \"warnings\": {}, \"text\": {}}}",
            line_no,
            json_optional_str(lane.map(|value| value.audit_key())),
            json_str(reason),
            json_array(&line_warnings),
            json_str(line)
        ));
    }

    let lane_text_items = [
        format!("    \"focus\": {}", json_str(&focus_lines.join("\n"))),
        format!("    \"event_chain\": {}", json_str(&event_lines.join("\n"))),
        format!(
            "    \"decisions_or_national_spirits\": {}",
            json_str(&feature_lines.join("\n"))
        ),
        format!(
            "    \"dynamic_modifiers\": {}",
            json_str(&dynamic_lines.join("\n"))
        ),
        format!(
            "    \"localisation\": {}",
            json_str(&localisation_lines.join("\n"))
        ),
        format!("    \"intent\": {}", json_str(&intent_lines.join("\n"))),
    ];
    let lanes_present_vec = lanes_present.into_iter().collect::<Vec<_>>();
    let ok = blockers.is_empty();
    format!(
        "{{\n  \"schema\": \"hoi4skill.lane_isolation_audit.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"line_count\": {},\n  \"lane_count\": {},\n  \"blocker_count\": {},\n  \"warning_count\": {},\n  \"lanes_present\": {},\n  \"blocks\": [\n{}\n  ],\n  \"lane_text\": {{\n{}\n  }},\n  \"blockers\": {},\n  \"warnings\": {},\n  \"anti_hallucination_rule\": {},\n  \"next_commands\": {}\n}}\n",
        json_bool(ok),
        json_str(if ok { "passed" } else { "blocked" }),
        line_count,
        lanes_present_vec.len(),
        blockers.len(),
        warnings.len(),
        json_array(&lanes_present_vec),
        blocks.join(",\n"),
        lane_text_items.join(",\n"),
        json_array(&blockers),
        json_array(&warnings),
        json_str("Each gameplay writer must consume only its lane_text field; unresolved or cross-lane lines must be repaired before weak-AI output is accepted."),
        json_array(&[
            "hoi4skill lane-isolation-audit --input <request> --require-passed".to_string(),
            "hoi4skill ingest-work-package-request --input <request> --mod-root <mod-root> --package <package>".to_string(),
        ])
    )
}

pub(super) fn push_lane_line(
    lane: AuthorWorkPackageLane,
    line: &str,
    focus_lines: &mut Vec<String>,
    event_lines: &mut Vec<String>,
    feature_lines: &mut Vec<String>,
    dynamic_lines: &mut Vec<String>,
    localisation_lines: &mut Vec<String>,
    intent_lines: &mut Vec<String>,
) {
    match lane {
        AuthorWorkPackageLane::Focus => focus_lines.push(line.to_string()),
        AuthorWorkPackageLane::Event => event_lines.push(line.to_string()),
        AuthorWorkPackageLane::Decision | AuthorWorkPackageLane::NationalSpirit => {
            feature_lines.push(line.to_string())
        }
        AuthorWorkPackageLane::DynamicModifier => dynamic_lines.push(line.to_string()),
        AuthorWorkPackageLane::Localisation => localisation_lines.push(line.to_string()),
        AuthorWorkPackageLane::Intent => intent_lines.push(line.to_string()),
    }
}

pub(super) fn lane_isolation_line_warnings(lane: AuthorWorkPackageLane, line: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let mut warnings = work_package_ingest_lane_warnings(lane.audit_key(), line);
    match lane {
        AuthorWorkPackageLane::Focus => {
            if request_line_is_event_text(line, &lower) {
                warnings.push("focus_contains_event_text".to_string());
            }
            if request_line_is_dynamic_modifier_start(line, &lower) {
                warnings.push("focus_contains_dynamic_modifier_text".to_string());
            }
            if request_line_is_localisation_text(line, &lower) || line.contains('【') {
                warnings.push("focus_contains_localisation_text".to_string());
            }
        }
        AuthorWorkPackageLane::Decision | AuthorWorkPackageLane::NationalSpirit => {
            if request_line_is_dynamic_modifier_start(line, &lower) {
                warnings.push("feature_contains_dynamic_modifier_text".to_string());
            }
        }
        _ => {}
    }
    warnings.sort();
    warnings.dedup();
    warnings
}

pub(super) fn lane_isolation_warning_is_blocking(warning: &str) -> bool {
    !matches!(
        warning,
        "focus_contains_event_text"
            | "focus_contains_localisation_text"
            | "focus_contains_dynamic_modifier_text"
    )
}

pub(crate) fn work_package_ingest_lane_warnings(lane: &str, text: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    let normalized_dynamic_intent = model_normalized_intent(text)
        .is_some_and(|normalized| normalized.intent_type == "dynamic_modifier_change");
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let lower = line.to_ascii_lowercase();
        let warning = match lane {
            "event_chain" if request_line_is_feature_text(line, &lower) => {
                Some("event_chain_contains_feature_text")
            }
            "event_chain" if request_line_is_dynamic_modifier_start(line, &lower) => {
                Some("event_chain_contains_dynamic_modifier_text")
            }
            "decisions_or_national_spirits" if request_line_is_event_text(line, &lower) => {
                Some("feature_contains_event_text")
            }
            "decisions_or_national_spirits"
                if line.contains('【') || request_line_is_dynamic_modifier_start(line, &lower) =>
            {
                Some("feature_contains_localisation_or_dynamic_text")
            }
            "intent" if request_line_is_localisation_text(line, &lower) || line.contains('【') => {
                Some("intent_contains_localisation_text")
            }
            "intent"
                if !normalized_dynamic_intent
                    && request_line_is_dynamic_modifier_start(line, &lower) =>
            {
                Some("intent_contains_dynamic_modifier_text")
            }
            "dynamic_modifiers" if request_line_is_feature_text(line, &lower) => {
                Some("dynamic_modifier_contains_feature_text")
            }
            "dynamic_modifiers" if dynamic_modifier_line_uses_idea_syntax(line, &lower) => {
                Some("dynamic_modifier_uses_national_spirit_syntax")
            }
            "dynamic_modifiers"
                if request_line_is_event_text(line, &lower) || line.contains('【') =>
            {
                Some("dynamic_modifier_contains_event_or_localisation_text")
            }
            "localisation" if request_line_is_feature_text(line, &lower) => {
                Some("localisation_contains_feature_text")
            }
            "localisation" if request_line_is_dynamic_modifier_start(line, &lower) => {
                Some("localisation_contains_dynamic_modifier_text")
            }
            _ => None,
        };
        if let Some(warning) = warning {
            if !warnings.iter().any(|existing| existing == warning) {
                warnings.push(warning.to_string());
            }
        }
    }
    warnings
}

pub(super) fn dynamic_modifier_line_uses_idea_syntax(line: &str, lower: &str) -> bool {
    line.contains("民族精神")
        || lower.contains("add_ideas")
        || lower.contains("remove_ideas")
        || lower.contains("swap_ideas")
        || lower.contains("has_idea")
        || lower.contains("national spirit")
        || lower.contains("national idea")
}

pub(super) struct WorkPackageRequestLanes {
    pub(super) focus: bool,
    pub(super) event: bool,
    pub(super) feature: bool,
    pub(super) intent: bool,
    pub(super) dynamic_modifier: bool,
    pub(super) localisation: bool,
}

pub(super) fn classify_work_package_request_lanes(text: &str) -> WorkPackageRequestLanes {
    let lower = text.to_ascii_lowercase();
    let normalized = model_normalized_intent(text);
    let normalized_dynamic = normalized
        .as_ref()
        .is_some_and(|intent| intent.intent_type == "dynamic_modifier_change");
    let normalized_spirit = normalized.as_ref().is_some_and(|intent| {
        matches!(
            intent.intent_type.as_str(),
            "add_national_spirit"
                | "add_idea"
                | "replace_national_spirit"
                | "replace_idea"
                | "swap_ideas"
        )
    });
    let focus = text.contains("国策") || lower.contains("focus");
    let event = text.contains("事件") || lower.contains("event");
    let decision = request_mentions_decision(text, &lower);
    let idea = normalized_spirit
        || request_mentions_national_spirit(text, &lower)
        || lower.contains("idea");
    let dynamic_modifier =
        normalized_dynamic || request_text_mentions_dynamic_modifier(text, &lower);
    let localisation = text.contains("本地化")
        || text.contains("文案")
        || text.contains('【')
        || lower.contains("localisation")
        || lower.contains("localization");
    let intent = dynamic_modifier
        || idea
        || text.contains("效果")
        || text.contains('+')
        || text.contains('-')
        || text.contains('=')
        || lower.contains("effect");
    WorkPackageRequestLanes {
        focus,
        event,
        feature: decision || idea,
        intent,
        dynamic_modifier,
        localisation,
    }
}

pub(super) fn request_mentions_decision(text: &str, lower: &str) -> bool {
    text.contains("决议") || lower.contains("decision")
}

pub(super) fn request_mentions_national_spirit(text: &str, lower: &str) -> bool {
    text.contains("民族精神")
        || lower.contains("national spirit")
        || lower.contains("national idea")
        || lower.contains("add spirit")
        || lower.contains("add idea")
        || lower.contains("spirit:")
        || lower.contains("idea:")
        || lower.contains("spirit：")
        || lower.contains("idea：")
}

pub(super) fn request_text_mentions_dynamic_modifier(text: &str, lower: &str) -> bool {
    if text.contains("动态修正")
        || text.contains("动态修饰")
        || lower.contains("dynamic modifier")
        || lower.contains("dynamic_mod")
        || lower.contains("change_")
    {
        return true;
    }
    text.lines().any(|line| {
        let trimmed = line.trim();
        let lower_line = trimmed.to_ascii_lowercase();
        !request_line_mentions_non_dynamic_parent(trimmed, &lower_line)
            && (trimmed.contains("的效果") || lower_line.contains("effect"))
            && request_line_mentions_dynamic_modifier_value(trimmed, &lower_line)
    })
}

pub(super) fn request_line_mentions_non_dynamic_parent(line: &str, lower: &str) -> bool {
    line.contains("民族精神")
        || line.contains("决议")
        || line.contains("国策")
        || line.contains("事件")
        || lower.contains("national spirit")
        || lower.contains("idea")
        || lower.contains("decision")
        || lower.contains("focus")
        || lower.contains("event")
}

pub(super) fn request_line_mentions_dynamic_modifier_value(line: &str, lower: &str) -> bool {
    line.contains("建造速度")
        || line.contains("生产效率")
        || line.contains("工厂效率")
        || line.contains("工业产能")
        || lower.contains("factory")
        || lower.contains("efficiency")
        || lower.contains("production")
}

pub(super) fn normalise_work_package_request_lane_lines(request: &str) -> String {
    let mut out = String::new();
    for raw_line in request.lines() {
        let mut line = raw_line.trim().to_string();
        for separator in ['；', ';'] {
            let needle = separator.to_string();
            line = line.replace(&needle, "\n");
        }
        if !request_line_starts_with_effect_lane(&line) {
            for label in work_package_request_lane_boundary_labels() {
                for sep in ["：", ":"] {
                    let needle = format!("{label}{sep}");
                    let replacement = format!("\n{label}{sep}");
                    line = line.replace(&needle, &replacement);
                }
            }
        }
        for part in line.lines() {
            let part = part.trim();
            if !part.is_empty() {
                out.push_str(part);
                out.push('\n');
            }
        }
    }
    out.trim().to_string()
}

pub(super) fn filter_work_package_request_lanes(
    request: &str,
    allowed: &[AuthorWorkPackageLane],
) -> String {
    let normalized = normalise_work_package_request_lane_lines(request);
    let mut current_lane: Option<AuthorWorkPackageLane> = None;
    let mut out = Vec::new();
    for raw_line in normalized.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(lane) = explicit_work_package_request_line_lane(line) {
            current_lane = Some(lane);
            if allowed.contains(&lane) {
                out.push(line.to_string());
            }
            continue;
        }
        if let Some(lane) = contextual_work_package_request_line_lane(line, current_lane) {
            if explicit_contextual_lane_starter(line, lane) {
                current_lane = Some(lane);
            }
            if allowed.contains(&lane) {
                out.push(line.to_string());
            }
            continue;
        }
        if let Some(lane) = current_lane {
            if allowed.contains(&lane) {
                out.push(line.to_string());
            }
        }
    }
    out.join("\n")
}

pub(super) fn explicit_work_package_request_line_lane(line: &str) -> Option<AuthorWorkPackageLane> {
    let trimmed = line.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    let starts = |labels: &[&str]| {
        labels.iter().any(|label| {
            trimmed.starts_with(&format!("{label}："))
                || trimmed.starts_with(&format!("{label}:"))
                || lower.starts_with(&format!("{}:", label.to_ascii_lowercase()))
        })
    };
    if starts(&["国策", "focus", "national_focus", "national focus"]) {
        return Some(AuthorWorkPackageLane::Focus);
    }
    if starts(&[
        "事件",
        "事件链",
        "事件文案",
        "event",
        "event chain",
        "event text",
    ]) {
        return Some(AuthorWorkPackageLane::Event);
    }
    if starts(&["决议", "decision"]) {
        return Some(AuthorWorkPackageLane::Decision);
    }
    if starts(&[
        "民族精神",
        "national_spirit",
        "national spirit",
        "national idea",
        "idea",
    ]) {
        return Some(AuthorWorkPackageLane::NationalSpirit);
    }
    if starts(&[
        "动态修正",
        "动态修饰",
        "dynamic_modifier",
        "dynamic modifier",
    ]) {
        return Some(AuthorWorkPackageLane::DynamicModifier);
    }
    if starts(&["本地化", "localisation", "localization", "loc"]) {
        return Some(AuthorWorkPackageLane::Localisation);
    }
    if starts(&["intent"]) {
        return Some(AuthorWorkPackageLane::Intent);
    }
    None
}

pub(super) fn contextual_work_package_request_line_lane(
    line: &str,
    current_lane: Option<AuthorWorkPackageLane>,
) -> Option<AuthorWorkPackageLane> {
    let trimmed = line.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    if starts_any_label(
        trimmed,
        &lower,
        &[
            "事件键",
            "事件ID或命名空间",
            "命名空间",
            "类型",
            "图片",
            "触发",
            "立即效果",
            "收尾效果",
            "收尾隐藏效果",
            "选项",
            "选项条件",
            "提示",
            "效果预览",
            "隐藏效果",
            "AI权重",
            "后续事件",
            "延迟",
            "event_key",
            "namespace",
            "picture",
            "trigger",
            "option",
            "next_event",
            "delay",
        ],
    ) {
        return Some(AuthorWorkPackageLane::Event);
    }
    if current_lane == Some(AuthorWorkPackageLane::Event)
        && starts_any_label(
            trimmed,
            &lower,
            &["标题", "描述", "效果", "title", "description", "effect"],
        )
    {
        return Some(AuthorWorkPackageLane::Event);
    }
    if starts_any_label(
        trimmed,
        &lower,
        &["决议组", "分类", "category", "decision_category"],
    ) {
        return Some(AuthorWorkPackageLane::Decision);
    }
    if matches!(
        current_lane,
        Some(AuthorWorkPackageLane::Decision | AuthorWorkPackageLane::NationalSpirit)
    ) && starts_any_label(
        trimmed,
        &lower,
        &[
            "ID",
            "目标",
            "描述",
            "花费",
            "可见",
            "可用",
            "冷却",
            "移除",
            "效果",
            "id",
            "target",
            "description",
            "cost",
            "visible",
            "available",
            "cooldown",
            "remove",
            "effect",
        ],
    ) {
        return current_lane;
    }
    if current_lane == Some(AuthorWorkPackageLane::DynamicModifier)
        && starts_any_label(
            trimmed,
            &lower,
            &[
                "效果",
                "效果提示key",
                "变量",
                "临时变量",
                "调用效果",
                "scripted_effect",
                "effect",
                "variable",
            ],
        )
    {
        return Some(AuthorWorkPackageLane::DynamicModifier);
    }
    if current_lane == Some(AuthorWorkPackageLane::Localisation)
        && starts_any_label(
            trimmed,
            &lower,
            &["key", "value", "language", "context", "文本", "语言"],
        )
    {
        return Some(AuthorWorkPackageLane::Localisation);
    }
    if current_lane == Some(AuthorWorkPackageLane::Intent)
        && starts_any_label(trimmed, &lower, &["效果", "effect"])
    {
        return Some(AuthorWorkPackageLane::Intent);
    }
    None
}

pub(super) fn explicit_contextual_lane_starter(line: &str, lane: AuthorWorkPackageLane) -> bool {
    let trimmed = line.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    match lane {
        AuthorWorkPackageLane::Event => starts_any_label(
            trimmed,
            &lower,
            &[
                "事件键",
                "事件ID或命名空间",
                "命名空间",
                "event_key",
                "namespace",
            ],
        ),
        AuthorWorkPackageLane::Decision => starts_any_label(
            trimmed,
            &lower,
            &["决议组", "分类", "category", "decision_category"],
        ),
        _ => false,
    }
}

pub(super) fn starts_any_label(trimmed: &str, lower: &str, labels: &[&str]) -> bool {
    labels.iter().any(|label| {
        trimmed.starts_with(&format!("{label}："))
            || trimmed.starts_with(&format!("{label}:"))
            || lower.starts_with(&format!("{}:", label.to_ascii_lowercase()))
    })
}

pub(super) fn request_line_starts_with_effect_lane(line: &str) -> bool {
    let trimmed = line.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    ["效果", "奖励", "收益", "隐藏效果", "效果预览"]
        .iter()
        .any(|label| {
            trimmed.starts_with(&format!("{label}：")) || trimmed.starts_with(&format!("{label}:"))
        })
        || [
            "effect:",
            "effects:",
            "reward:",
            "hidden_effect:",
            "effect_preview:",
        ]
        .iter()
        .any(|label| lower.starts_with(label))
}

pub(super) fn work_package_request_lane_boundary_labels() -> Vec<&'static str> {
    vec![
        "国策",
        "事件链",
        "事件文案",
        "决议",
        "民族精神",
        "动态修正",
        "动态修饰",
        "本地化",
        "localisation",
        "localization",
        "focus",
        "event chain",
        "event text",
        "decision",
        "national spirit",
        "national idea",
        "dynamic modifier",
    ]
}

pub(super) fn dynamic_modifier_intent_from_user_request(request: &str) -> String {
    if let Some(normalized) = model_normalized_intent(request) {
        if normalized.intent_type == "dynamic_modifier_change" {
            return model_normalized_dynamic_modifier_intent_text(&normalized);
        }
    }
    let mut lines = Vec::new();
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if request_line_is_dynamic_modifier_intent(trimmed, &lower) {
            lines.push(trimmed.to_string());
        }
    }
    if lines.is_empty() {
        request.trim().to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn model_normalized_dynamic_modifier_intent_text(
    normalized: &ModelNormalizedIntent,
) -> String {
    let mut lines = Vec::new();
    lines.push("hoi4skill_intent:".to_string());
    lines.push("type: dynamic_modifier_change".to_string());
    if let Some(dynamic_modifier) = normalized.dynamic_modifier.as_deref() {
        lines.push(format!("dynamic_modifier: {dynamic_modifier}"));
    }
    if let Some(effects) = normalized.effects.as_deref() {
        lines.push(format!("effects: {effects}"));
    }
    lines.join("\n")
}

pub(super) fn request_line_is_dynamic_modifier_intent(line: &str, lower: &str) -> bool {
    if line.contains("动态修正")
        || line.contains("动态修饰")
        || line.contains("调用协议")
        || lower.contains("dynamic modifier")
        || lower.contains("dynamic_mod")
        || lower.contains("custom_effect_tooltip")
        || lower.contains("set_temp_variable")
        || lower.contains("add_to_variable")
        || lower.contains("add_dynamic_modifier")
        || lower.contains("remove_dynamic_modifier")
        || lower.contains("has_dynamic_modifier")
        || lower.contains("change_")
    {
        return true;
    }
    !request_line_mentions_non_dynamic_parent(line, lower)
        && request_line_mentions_dynamic_modifier_value(line, lower)
        && (line.contains("的效果")
            || lower.contains("effect")
            || line.contains('+')
            || line.contains('-')
            || line.contains('='))
}

pub(super) fn localisation_placeholders_from_user_request(request: &str) -> String {
    let mut lines = Vec::new();
    let mut include_next_plain_line = false;
    let mut localisation_context = false;
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            include_next_plain_line = false;
            localisation_context = false;
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let explicit_localisation = request_line_is_localisation_text(trimmed, &lower);
        if localisation_context && request_line_is_localisation_metadata(trimmed, &lower) {
            lines.push(trimmed.to_string());
            continue;
        }
        if explicit_localisation || include_next_plain_line {
            lines.push(trimmed.to_string());
            include_next_plain_line =
                explicit_localisation && localisation_label_expects_continuation(trimmed);
            localisation_context = true;
            continue;
        }
        if trimmed.contains('【') && trimmed.contains('】') {
            lines.push(trimmed.to_string());
            localisation_context = true;
        }
    }
    if lines.is_empty() {
        request.trim().to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn request_line_is_localisation_metadata(line: &str, lower: &str) -> bool {
    line.starts_with("语言：")
        || line.starts_with("语言:")
        || line.starts_with("上下文：")
        || line.starts_with("上下文:")
        || line.starts_with("用途：")
        || line.starts_with("用途:")
        || lower.starts_with("language:")
        || lower.starts_with("lang:")
        || lower.starts_with("context:")
        || lower.starts_with("usage:")
}

pub(super) fn request_line_is_localisation_text(line: &str, lower: &str) -> bool {
    line.contains("文案")
        || line.contains("本地化")
        || lower.contains("localisation")
        || lower.contains("localization")
        || lower.contains("loc:")
        || lower.contains("loc：")
        || lower.contains("text:")
        || lower.contains("text：")
}

pub(super) fn localisation_label_expects_continuation(line: &str) -> bool {
    for label in [
        "事件文案",
        "文案",
        "本地化",
        "localisation",
        "localization",
        "loc",
        "text",
    ] {
        for sep in ["：", ":"] {
            let needle = format!("{label}{sep}");
            if let Some((_, rest)) = line.split_once(&needle) {
                return rest.trim().is_empty();
            }
        }
    }
    false
}

pub(crate) fn work_package_localisation_placeholder_preflight_json(
    text: &str,
) -> (String, Vec<String>) {
    let placeholders = collect_author_placeholders(text);
    let mut entries = Vec::new();
    let mut questions = Vec::new();
    let mut icon_count = 0usize;
    let mut country_count = 0usize;
    let mut unknown_count = 0usize;
    for placeholder in placeholders {
        let name = placeholder.name.trim();
        let (kind, question) = if author_color_placeholder(name).is_some() {
            ("color", None)
        } else if author_localisation_placeholder_replacement(name).is_some() {
            ("builtin_scope", None)
        } else if let Some(icon_name) = author_placeholder_icon_name(name) {
            icon_count += 1;
            (
                "icon",
                Some(format!(
                    "{} needs indexed icon evidence for `{}`; ask for an existing GFX sprite or icon asset authorization before final localisation.",
                    placeholder.text, icon_name
                )),
            )
        } else if author_placeholder_country_accessor(name).is_some() {
            let country_name = author_placeholder_country_name(name);
            country_count += 1;
            (
                "country_or_cosmetic_alias",
                Some(format!(
                    "{} needs country/cosmetic tag evidence for `{}` before compiling GetName/GetLeader/GetFlag.",
                    placeholder.text, country_name
                )),
            )
        } else {
            unknown_count += 1;
            (
                "unknown",
                Some(format!(
                    "{} is not a built-in placeholder; ask the user for an exact HOI4 scripted localisation token, icon, tag, or authorised new asset.",
                    placeholder.text
                )),
            )
        };
        if let Some(question) = question {
            questions.push(question);
        }
        entries.push(format!(
            "    {{\"placeholder\": {}, \"name\": {}, \"kind\": {}}}",
            json_str(&placeholder.text),
            json_str(name),
            json_str(kind)
        ));
    }
    questions = dedup_keep_order(questions);
    let json = format!(
        "{{\"placeholder_count\": {}, \"icon_count\": {}, \"country_or_cosmetic_count\": {}, \"unknown_count\": {}, \"requires_author_placeholder_plan\": {}, \"entries\": [\n{}\n  ], \"questions\": {}}}",
        entries.len(),
        icon_count,
        country_count,
        unknown_count,
        json_bool(!entries.is_empty()),
        entries.join(",\n"),
        json_array(&questions)
    );
    (json, questions)
}

pub(super) fn write_ingested_input(
    path: &Path,
    snippet: &str,
    replace: bool,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if replace {
        fs::write(path, snippet).map_err(|e| format!("write {}: {e}", path.display()))
    } else {
        let mut text = if path.exists() {
            read_utf8_lossy(path)?
        } else {
            String::new()
        };
        if !text.ends_with('\n') && !text.is_empty() {
            text.push('\n');
        }
        text.push_str(snippet);
        fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
    }
}

pub(super) fn feature_cards_from_user_request(request: &str) -> String {
    if let Some(normalized) = model_normalized_intent(request) {
        if let Some(cards) = model_normalized_feature_cards_from_user_request(&normalized, request)
        {
            return cards;
        }
    }
    let mut out = String::new();
    let normalized_request = normalise_work_package_request_lane_lines(request);
    if let Some(structured) = structured_feature_cards_from_user_request(&normalized_request) {
        return structured;
    }
    let lower = normalized_request.to_ascii_lowercase();
    let feature_text = feature_text_from_user_request(&normalized_request);
    let compact_feature_text = compact_request_line(&feature_text);
    if request_mentions_decision(&normalized_request, &lower) {
        let decision_line = request_labeled_line(&normalized_request, &["决议", "decision"]);
        let decision_source = decision_line.as_deref().unwrap_or(&normalized_request);
        let title = extract_labeled_value(&normalized_request, &["决议", "decision"])
            .unwrap_or_else(|| "用户需求决议".to_string());
        let decision_effect = parent_line_effect_text(decision_source)
            .unwrap_or_else(|| compact_feature_text.clone());
        let cost = request_cost_value(decision_source).unwrap_or(25);
        out.push_str(&format!(
            "\n# Ingested user request: decision\n决议：{}\n描述：{}\n花费：{}\n效果：{}\n",
            title,
            cleanup_request_value(decision_source),
            cost,
            decision_effect
        ));
    }
    if request_mentions_national_spirit(&normalized_request, &lower) {
        if let Some(replacement) = extract_national_spirit_replacement_request(&normalized_request)
        {
            out.push_str(&format!(
                "\n# Ingested user request: national spirit replacement\n# swap_ideas belongs in intent/compile-intent; feature_cards defines the new national spirit.\n旧民族精神：{}\n新民族精神：{}\n民族精神：{}\n描述：{}\n效果：{}\n",
                replacement.old_name,
                replacement.new_name,
                replacement.new_name,
                compact_feature_text,
                replacement
                    .effect_text
                    .as_deref()
                    .unwrap_or_else(|| normalized_request.trim())
            ));
        } else {
            let spirit_line = request_labeled_line(
                &normalized_request,
                &[
                    "增加民族精神",
                    "新增民族精神",
                    "民族精神",
                    "national spirit",
                    "national idea",
                    "add spirit",
                    "add idea",
                    "spirit",
                    "idea",
                ],
            );
            let spirit_source = spirit_line.as_deref().unwrap_or(&normalized_request);
            let title = extract_labeled_value(
                spirit_source,
                &[
                    "增加民族精神",
                    "新增民族精神",
                    "民族精神",
                    "national spirit",
                    "national idea",
                    "add spirit",
                    "add idea",
                    "spirit",
                    "idea",
                ],
            )
            .unwrap_or_else(|| "用户需求民族精神".to_string());
            let effect = national_spirit_effect_text(&normalized_request, spirit_source, &title)
                .unwrap_or_else(|| compact_feature_text.clone());
            out.push_str(&format!(
                "\n# Ingested user request: national spirit\n民族精神：{}\n描述：{}\n效果：{}\n",
                title,
                cleanup_request_value(spirit_source),
                effect
            ));
        }
    }
    if out.is_empty() {
        out.push_str(&format!(
            "\n# Ingested user request: feature\n决议：用户需求决议\n描述：{}\n效果：{}\n",
            compact_feature_text, compact_feature_text
        ));
    }
    out
}

pub(super) fn structured_feature_cards_from_user_request(request: &str) -> Option<String> {
    let mut lines = Vec::new();
    let mut feature_context = false;
    let mut saw_feature_header = false;
    let mut saw_structured_field = false;
    for line in request
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let lower = line.to_ascii_lowercase();
        if request_line_is_feature_text(line, &lower) {
            lines.push(line.to_string());
            feature_context = true;
            saw_feature_header = true;
            continue;
        }
        if !feature_context {
            continue;
        }
        if request_line_is_focus_text(line, &lower)
            || request_line_is_event_text(line, &lower)
            || request_line_is_dynamic_modifier_start(line, &lower)
            || request_line_is_localisation_text(line, &lower)
        {
            feature_context = false;
            continue;
        }
        if request_line_is_feature_card_field(line, &lower) {
            lines.push(line.to_string());
            saw_structured_field = true;
        }
    }
    if saw_feature_header && saw_structured_field && !lines.is_empty() {
        Some(format!(
            "\n# Ingested user request: structured feature cards\n{}\n",
            lines.join("\n")
        ))
    } else {
        None
    }
}

pub(super) fn request_line_is_feature_card_field(line: &str, lower: &str) -> bool {
    [
        "ID：",
        "ID:",
        "id：",
        "id:",
        "目标：",
        "目标:",
        "国家：",
        "国家:",
        "分类：",
        "分类:",
        "决议组：",
        "决议组:",
        "描述：",
        "描述:",
        "花费：",
        "花费:",
        "冷却：",
        "冷却:",
        "持续：",
        "持续:",
        "可见：",
        "可见:",
        "显示条件：",
        "显示条件:",
        "可用：",
        "可用:",
        "条件：",
        "条件:",
        "效果：",
        "效果:",
        "llm：",
        "llm:",
        "图标：",
        "图标:",
        "图片：",
        "图片:",
        "移除：",
        "移除:",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
        || lower.starts_with("target:")
        || lower.starts_with("country:")
        || lower.starts_with("category:")
        || lower.starts_with("cost:")
        || lower.starts_with("cooldown:")
        || lower.starts_with("duration:")
        || lower.starts_with("visible:")
        || lower.starts_with("available:")
        || lower.starts_with("effect:")
        || lower.starts_with("llm:")
        || lower.starts_with("icon:")
        || lower.starts_with("picture:")
        || lower.starts_with("remove:")
}

pub(super) fn model_normalized_feature_cards_from_user_request(
    normalized: &ModelNormalizedIntent,
    request: &str,
) -> Option<String> {
    match normalized.intent_type.as_str() {
        "add_national_spirit" | "add_idea" => {
            let title = normalized.idea_name.as_deref()?;
            let effect = normalized.effects.as_deref().unwrap_or(request.trim());
            Some(format!(
                "\n# Ingested model-normalized request: national spirit\n民族精神：{}\n描述：{}\n效果：{}\n",
                title,
                cleanup_request_value(title),
                cleanup_request_value(effect)
            ))
        }
        "replace_national_spirit" | "replace_idea" | "swap_ideas" => {
            let old_name = normalized.old_idea.as_deref()?;
            let new_name = normalized.new_idea.as_deref()?;
            let effect = normalized.effects.as_deref().unwrap_or(request.trim());
            Some(format!(
                "\n# Ingested model-normalized request: national spirit replacement\n# swap_ideas belongs in intent/compile-intent; feature_cards defines the new national spirit.\n旧民族精神：{}\n新民族精神：{}\n民族精神：{}\n描述：{}\n效果：{}\n",
                old_name,
                new_name,
                new_name,
                cleanup_request_value(new_name),
                cleanup_request_value(effect)
            ))
        }
        _ => None,
    }
}

pub(super) fn request_labeled_line(text: &str, labels: &[&str]) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| {
            let lower = line.to_ascii_lowercase();
            labels
                .iter()
                .any(|label| line.contains(label) || lower.contains(&label.to_ascii_lowercase()))
        })
        .map(str::to_string)
}

pub(super) fn request_cost_value(text: &str) -> Option<i32> {
    let lower = text.to_ascii_lowercase();
    if !(text.contains("花费") || text.contains("政治点") || lower.contains("cost")) {
        return None;
    }
    first_i32_in_text(text)
}

pub(super) fn first_i32_in_text(text: &str) -> Option<i32> {
    let mut digits = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() {
            break;
        }
    }
    digits.parse::<i32>().ok()
}

pub(super) fn national_spirit_effect_from_request_line(line: &str, title: &str) -> Option<String> {
    let markers = [
        format!("民族精神：{title}："),
        format!("民族精神:{title}:"),
        format!("增加民族精神：{title}："),
        format!("新增民族精神：{title}："),
        format!("national spirit:{title}:"),
        format!("add spirit:{title}:"),
    ];
    for marker in markers {
        if let Some((_, rest)) = line.split_once(&marker) {
            let effect = cleanup_request_value(rest);
            if !effect.is_empty() {
                return Some(effect);
            }
        }
    }
    parent_line_effect_text(line)
}

pub(super) fn national_spirit_effect_text(
    request: &str,
    source_line: &str,
    title: &str,
) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(effect) = national_spirit_effect_from_request_line(source_line, title) {
        parts.push(effect);
    }
    let mut in_target = false;
    for line in request.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if in_target {
                break;
            }
            continue;
        }
        if trimmed == source_line.trim() {
            in_target = true;
            continue;
        }
        if !in_target {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if request_line_is_localisation_text(trimmed, &lower)
            || request_line_is_event_text(trimmed, &lower)
            || request_line_is_focus_text(trimmed, &lower)
            || request_mentions_decision(trimmed, &lower)
            || request_line_is_dynamic_modifier_start(trimmed, &lower)
            || request_line_is_national_spirit_label(trimmed, &lower)
        {
            break;
        }
        if request_line_is_feature_effect_continuation(trimmed, &lower)
            || request_line_mentions_dynamic_modifier_value(trimmed, &lower)
        {
            parts.push(trimmed.to_string());
            continue;
        }
        break;
    }
    if parts.is_empty() {
        None
    } else {
        Some(compact_request_line(&parts.join("\n")))
    }
}

pub(super) fn plain_localisation_entries_from_request(
    request: &str,
    prefix: &str,
) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    let mut idx = 1usize;
    for line in normalise_work_package_request_lane_lines(request).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.contains('【') || trimmed.contains('】') {
            continue;
        }
        let Some(value) = plain_localisation_line_value(trimmed) else {
            continue;
        };
        let value = cleanup_request_value(&value);
        if !is_alignment_text_candidate(&value) {
            continue;
        }
        let key = format!(
            "{}_user_loc_{}",
            sanitize_identifier_part(prefix, "mod"),
            idx
        );
        entries.insert(key, value);
        idx += 1;
    }
    entries
}

pub(super) fn plain_localisation_line_value(line: &str) -> Option<String> {
    for label in ["本地化", "localisation", "localization", "loc"] {
        for sep in ["：", ":"] {
            let needle = format!("{label}{sep}");
            if let Some((_, rest)) = line.split_once(&needle) {
                let value = cleanup_request_value(rest);
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
    }
    None
}

pub(super) fn feature_text_from_user_request(request: &str) -> String {
    let mut lines = Vec::new();
    let mut feature_context = false;
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            feature_context = false;
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if request_line_is_feature_text(trimmed, &lower) {
            lines.push(trimmed.to_string());
            feature_context = true;
            continue;
        }
        if feature_context
            && !request_line_is_dynamic_modifier_start(trimmed, &lower)
            && request_line_is_feature_effect_continuation(trimmed, &lower)
        {
            lines.push(trimmed.to_string());
            continue;
        }
        if request_line_is_dynamic_modifier_intent(trimmed, &lower)
            && !request_line_is_feature_text(trimmed, &lower)
        {
            feature_context = false;
            continue;
        }
        if request_line_is_localisation_text(trimmed, &lower)
            || request_line_is_event_text(trimmed, &lower)
            || request_line_is_focus_text(trimmed, &lower)
        {
            feature_context = false;
            continue;
        }
    }
    if lines.is_empty() {
        request.trim().to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn request_line_is_feature_text(line: &str, lower: &str) -> bool {
    line.contains("决议")
        || line.contains("民族精神")
        || line.contains("增加民族精神")
        || lower.contains("decision")
        || lower.contains("national spirit")
        || lower.contains("national idea")
        || lower.contains("add spirit")
        || lower.contains("add idea")
        || lower.contains("spirit:")
        || lower.contains("idea:")
        || lower.contains("spirit：")
        || lower.contains("idea：")
}

pub(super) fn request_line_is_feature_effect_continuation(line: &str, lower: &str) -> bool {
    !request_line_is_localisation_text(line, lower)
        && !request_line_is_event_text(line, lower)
        && !request_line_is_focus_text(line, lower)
        && (line.contains("效果")
            || line.contains("稳定")
            || line.contains("政治点")
            || line.contains("战争支持")
            || line.contains("建造速度")
            || line.contains("生产效率")
            || lower.contains("effect")
            || lower.contains("stability")
            || lower.contains("political power")
            || lower.contains("war support")
            || line.contains('+')
            || line.contains('-')
            || line.contains('='))
}

pub(super) fn request_line_is_dynamic_modifier_start(line: &str, lower: &str) -> bool {
    line.contains("动态修正")
        || line.contains("动态修饰")
        || lower.contains("dynamic modifier")
        || lower.contains("dynamic_mod")
        || lower.contains("change_")
        || (!request_line_mentions_non_dynamic_parent(line, lower)
            && request_line_mentions_dynamic_modifier_value(line, lower)
            && (line.contains("的效果") || lower.contains("effect")))
}

pub(super) fn focus_layout_from_user_request(request: &str, prefix: &str) -> String {
    let normalized = normalise_work_package_request_lane_lines(request);
    let mut layout_lines = Vec::new();
    for line in normalized
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let lower = line.to_ascii_lowercase();
        if !request_line_is_focus_text(line, &lower) {
            continue;
        }
        let body = strip_work_package_lane_prefix(line, &["国策", "focus", "Focus"])
            .unwrap_or_else(|| line.to_string());
        if body.contains('|')
            && (body.contains("id =")
                || body.contains("x =")
                || body.contains("y =")
                || body.contains("icon =")
                || body.contains("奖励 =")
                || body.contains("前置 =")
                || body.contains("relative_position_id ="))
        {
            layout_lines.push(body);
        }
    }
    if !layout_lines.is_empty() {
        return format!(
            "\n# Ingested user request: focus\n{}\n",
            layout_lines.join("\n")
        );
    }
    let title = extract_labeled_value(&normalized, &["国策", "focus", "Focus"])
        .unwrap_or_else(|| "用户需求国策".to_string());
    let focus_reward = focus_reward_from_user_request(request);
    format!(
        "\n# Ingested user request: focus\n{} | id = {}_{} | x = 0 | y = 0 | 奖励 = {}\n",
        title,
        prefix,
        ascii_slug(&title),
        compact_request_line(&focus_reward)
    )
}

pub(super) fn strip_work_package_lane_prefix(line: &str, labels: &[&str]) -> Option<String> {
    let trimmed = line.trim();
    let lower = trimmed.to_ascii_lowercase();
    for label in labels {
        for sep in ["：", ":"] {
            let needle = format!("{label}{sep}");
            let lower_needle = needle.to_ascii_lowercase();
            if lower.starts_with(&lower_needle) {
                return trimmed
                    .get(needle.len()..)
                    .map(cleanup_request_value)
                    .filter(|value| !value.is_empty());
            }
        }
    }
    None
}

pub(super) fn focus_reward_from_user_request(request: &str) -> String {
    let mut lines = Vec::new();
    let mut focus_context = false;
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            focus_context = false;
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if request_line_is_focus_text(trimmed, &lower) {
            if let Some(effect) = parent_line_effect_text(trimmed) {
                if !effect_is_incomplete_add_marker(&effect) && !effect.contains("民族精神") {
                    lines.push(effect);
                }
            }
            focus_context = true;
            continue;
        }
        if focus_context && request_line_is_focus_reward_continuation(trimmed, &lower) {
            lines.push(trimmed.to_string());
            continue;
        }
        if request_line_is_localisation_text(trimmed, &lower)
            || request_line_is_event_text(trimmed, &lower)
            || request_line_is_feature_text(trimmed, &lower)
            || request_line_is_dynamic_modifier_start(trimmed, &lower)
        {
            focus_context = false;
        }
    }
    if lines.is_empty() {
        "add_political_power = 50".to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn intent_text_from_user_request(request: &str) -> String {
    if model_normalized_intent(request).is_some() {
        return request.trim().to_string();
    }
    let mut lines = Vec::new();
    let mut skip_next_localisation_line = false;
    let mut dynamic_context = false;
    let mut pending_add_national_spirit = false;
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            skip_next_localisation_line = false;
            dynamic_context = false;
            pending_add_national_spirit = false;
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if skip_next_localisation_line {
            skip_next_localisation_line = false;
            continue;
        }
        if dynamic_context && request_line_is_dynamic_modifier_continuation(trimmed, &lower) {
            continue;
        }
        if pending_add_national_spirit && request_line_is_national_spirit_label(trimmed, &lower) {
            lines.push(format!("增加{}", trimmed));
            pending_add_national_spirit = false;
            dynamic_context = false;
            continue;
        }
        pending_add_national_spirit = false;
        if request_line_is_localisation_text(trimmed, &lower) || trimmed.contains('【') {
            skip_next_localisation_line = localisation_label_expects_continuation(trimmed);
            dynamic_context = false;
            continue;
        }
        if request_line_is_dynamic_modifier_start(trimmed, &lower) {
            dynamic_context = true;
            continue;
        }
        if request_line_is_focus_text(trimmed, &lower) || request_mentions_decision(trimmed, &lower)
        {
            if let Some(effect) = parent_line_effect_text(trimmed) {
                if effect_is_incomplete_add_marker(&effect) {
                    pending_add_national_spirit = true;
                } else if !effect.trim().is_empty() {
                    lines.push(effect);
                }
            }
            continue;
        }
        if request_line_is_intent_effect_text(trimmed, &lower) {
            dynamic_context = false;
            lines.push(trimmed.to_string());
        }
    }
    if lines.is_empty() {
        request.trim().to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn request_line_is_intent_effect_text(line: &str, lower: &str) -> bool {
    line.contains("效果")
        || line.contains("奖励")
        || line.contains("替换")
        || line.contains("换为")
        || line.contains("增加")
        || line.contains("移除")
        || line.contains("稳定")
        || line.contains("政治点")
        || line.contains("战争支持")
        || lower.contains("effect")
        || lower.contains("reward")
        || lower.contains("replace")
        || lower.contains("swap")
        || lower.contains("stability")
        || lower.contains("political power")
        || lower.contains("war support")
        || line.contains('+')
        || line.contains('-')
        || line.contains('=')
}

pub(super) fn parent_line_effect_text(line: &str) -> Option<String> {
    for marker in [
        "效果：",
        "效果:",
        "效果为",
        "效果",
        "reward:",
        "reward：",
        "effect:",
        "effect：",
    ] {
        if let Some((_, rest)) = line.split_once(marker) {
            let effect = cleanup_request_value(rest);
            if !effect.is_empty() {
                return Some(effect);
            }
        }
    }
    None
}

pub(super) fn effect_is_incomplete_add_marker(effect: &str) -> bool {
    matches!(
        effect.trim(),
        "增加" | "新增" | "添加" | "获得" | "add" | "Add"
    )
}

pub(super) fn request_line_is_national_spirit_label(line: &str, lower: &str) -> bool {
    line.contains("民族精神")
        || lower.contains("national spirit")
        || lower.contains("national idea")
}

pub(super) fn request_line_is_dynamic_modifier_continuation(line: &str, lower: &str) -> bool {
    request_line_mentions_dynamic_modifier_value(line, lower)
        || lower.contains("custom_effect_tooltip")
        || lower.contains("set_temp_variable")
        || lower.contains("add_to_variable")
        || lower.contains("add_dynamic_modifier")
        || lower.contains("remove_dynamic_modifier")
        || lower.contains("has_dynamic_modifier")
        || lower.contains("change_")
        || line.contains("调用协议")
}

pub(super) fn request_line_is_focus_reward_continuation(line: &str, lower: &str) -> bool {
    !request_line_is_localisation_text(line, lower)
        && !request_line_is_event_text(line, lower)
        && !request_line_is_dynamic_modifier_start(line, lower)
        && (line.contains("效果")
            || line.contains("奖励")
            || line.contains("增加")
            || line.contains("移除")
            || line.contains("替换")
            || lower.contains("effect")
            || lower.contains("reward")
            || lower.contains("add ")
            || lower.contains("remove ")
            || line.contains('+')
            || line.contains('-')
            || line.contains('='))
}

pub(super) fn request_line_is_event_text(line: &str, lower: &str) -> bool {
    line.contains("事件") || lower.contains("event")
}

pub(super) fn request_line_is_event_title_text(line: &str, lower: &str) -> bool {
    line.contains("事件：")
        || line.contains("事件:")
        || line.contains("事件链：")
        || line.contains("事件链:")
        || lower.contains("event:")
        || lower.contains("event chain:")
}

pub(super) fn request_line_is_focus_text(line: &str, lower: &str) -> bool {
    line.contains("国策") || lower.contains("focus")
}

#[derive(Clone, Debug)]
pub(super) struct UserEventOptionDirective {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) effect: Option<String>,
    pub(super) condition: Option<String>,
    pub(super) tooltip: Option<String>,
    pub(super) effect_preview: Option<String>,
    pub(super) hidden_effect: Option<String>,
    pub(super) ai_chance: Option<String>,
    pub(super) follow_up: Option<String>,
    pub(super) delay: Option<String>,
}

impl UserEventOptionDirective {
    pub(super) fn new(key: &str) -> Self {
        Self {
            key: key.to_string(),
            title: "继续".to_string(),
            effect: None,
            condition: None,
            tooltip: None,
            effect_preview: None,
            hidden_effect: None,
            ai_chance: None,
            follow_up: None,
            delay: None,
        }
    }
}

pub(crate) fn event_cards_from_user_request(request: &str, namespace: &str) -> String {
    let normalized_request = normalise_work_package_request_lane_lines(request);
    let mut titles = extract_event_chain_titles(&normalized_request);
    if titles.len() == 1 {
        let follow_up = if titles[0] == "用户需求事件" {
            "用户需求后续事件".to_string()
        } else {
            format!("{}后续", titles[0])
        };
        push_unique_clean_title(&mut titles, &follow_up);
    }
    let description = event_description_from_user_request(&normalized_request);
    let event_type = event_labeled_value(&normalized_request, &["类型", "type"])
        .unwrap_or_else(|| "country_event".to_string());
    let picture = event_labeled_value(&normalized_request, &["图片", "picture"]);
    let trigger = event_labeled_value(&normalized_request, &["触发", "trigger"]);
    let explicit_event_key = event_labeled_value(&normalized_request, &["事件键", "event_key"]);
    let effective_namespace = event_labeled_value(&normalized_request, &["命名空间", "namespace"])
        .unwrap_or_else(|| namespace.to_string());
    let mut option_directives = event_option_directives_from_user_request(&normalized_request);
    if option_directives.is_empty() {
        option_directives.push(UserEventOptionDirective {
            key: "A".to_string(),
            title: "继续".to_string(),
            effect: None,
            condition: None,
            tooltip: None,
            effect_preview: None,
            hidden_effect: None,
            ai_chance: None,
            follow_up: None,
            delay: None,
        });
    }
    let mut out = String::from("\n# Ingested user request: event chain\n");
    for (idx, title) in titles.iter().enumerate() {
        let event_key = if idx == 0 {
            explicit_event_key
                .as_deref()
                .map(cleanup_request_value)
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| ascii_slug(title))
        } else {
            ascii_slug(title)
        };
        out.push_str(&format!(
            "事件键：{}\n事件：{}\n类型：{}\n命名空间：{}\n标题：{}\n描述：{}\n",
            event_key,
            title,
            event_type,
            effective_namespace.as_str(),
            title,
            if idx == 0 {
                description.as_str()
            } else {
                title.as_str()
            }
        ));
        if let Some(picture) = picture.as_deref() {
            out.push_str(&format!("图片：{}\n", picture));
        }
        if let Some(trigger) = trigger.as_deref() {
            out.push_str(&format!("触发：{}\n", trigger));
        }
        if idx == 0 {
            if let Some(value) = event_labeled_value(
                &normalized_request,
                &["立即效果", "事件立即效果", "immediate"],
            ) {
                out.push_str(&format!(
                    "立即效果：{}\n",
                    event_effect_from_user_text(&value)
                ));
            }
            if let Some(value) =
                event_labeled_value(&normalized_request, &["收尾效果", "after_effect"])
            {
                out.push_str(&format!(
                    "收尾效果：{}\n",
                    event_effect_from_user_text(&value)
                ));
            }
            if let Some(value) = event_labeled_value(
                &normalized_request,
                &["收尾隐藏效果", "事件后隐藏效果", "after_hidden_effect"],
            ) {
                out.push_str(&format!(
                    "收尾隐藏效果：{}\n",
                    event_effect_from_user_text(&value)
                ));
            }
        }
        if idx == 0 {
            for option in &option_directives {
                out.push_str(&format!("选项{}：{}\n", option.key, option.title));
                if let Some(condition) = option.condition.as_deref() {
                    out.push_str(&format!("选项{}条件：{}\n", option.key, condition));
                }
                if let Some(tooltip) = option.tooltip.as_deref() {
                    out.push_str(&format!("提示{}：{}\n", option.key, tooltip));
                }
                if let Some(effect_preview) = option.effect_preview.as_deref() {
                    out.push_str(&format!(
                        "效果预览{}：{}\n",
                        option.key,
                        event_effect_from_user_text(effect_preview)
                    ));
                }
                if let Some(effect) = option.effect.as_deref() {
                    out.push_str(&format!("效果{}：{}\n", option.key, effect));
                }
                if let Some(hidden_effect) = option.hidden_effect.as_deref() {
                    out.push_str(&format!(
                        "隐藏效果{}：{}\n",
                        option.key,
                        event_effect_from_user_text(hidden_effect)
                    ));
                }
                if let Some(ai_chance) = option.ai_chance.as_deref() {
                    out.push_str(&format!("AI权重{}：{}\n", option.key, ai_chance));
                }
                if let Some(follow_up) = option
                    .follow_up
                    .as_deref()
                    .or_else(|| titles.get(1).map(String::as_str))
                {
                    out.push_str(&format!("后续事件{}：{}\n", option.key, follow_up));
                    out.push_str(&format!(
                        "延迟{}：{}\n",
                        option.key,
                        option.delay.as_deref().unwrap_or("1")
                    ));
                }
            }
        } else {
            out.push_str("选项A：继续\n");
            if let Some(next_title) = titles.get(idx + 1) {
                out.push_str(&format!("后续事件A：{}\n延迟A：1\n", next_title));
            }
        }
        out.push('\n');
    }
    out
}

pub(super) fn event_option_directives_from_user_request(
    request: &str,
) -> Vec<UserEventOptionDirective> {
    let mut options: BTreeMap<String, UserEventOptionDirective> = BTreeMap::new();
    for line in request
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        if let Some((key, title)) = split_lettered_labeled_value(line, "选项", "option") {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective {
                    key: key.clone(),
                    title: "继续".to_string(),
                    effect: None,
                    condition: None,
                    tooltip: None,
                    effect_preview: None,
                    hidden_effect: None,
                    ai_chance: None,
                    follow_up: None,
                    delay: None,
                });
            entry.title = cleanup_request_value(&title);
            continue;
        }
        if let Some((key, effect)) = split_lettered_labeled_value(line, "效果", "effect") {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective {
                    key: key.clone(),
                    title: "继续".to_string(),
                    effect: None,
                    condition: None,
                    tooltip: None,
                    effect_preview: None,
                    hidden_effect: None,
                    ai_chance: None,
                    follow_up: None,
                    delay: None,
                });
            entry.effect = Some(event_effect_from_user_text(&effect));
            continue;
        }
        if let Some((key, condition)) =
            split_chinese_option_middle_labeled_value(line, &["条件", "触发条件", "可见条件"])
                .or_else(|| split_lettered_labeled_value(line, "选项条件", "option condition"))
                .or_else(|| split_lettered_labeled_value(line, "选项触发条件", "option trigger"))
                .or_else(|| split_lettered_labeled_value(line, "条件", "condition"))
        {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective::new(&key));
            entry.condition = Some(cleanup_request_value(&condition));
            continue;
        }
        if let Some((key, tooltip)) = split_lettered_labeled_value(line, "提示", "tooltip") {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective::new(&key));
            entry.tooltip = Some(cleanup_request_value(&tooltip));
            continue;
        }
        if let Some((key, preview)) =
            split_lettered_labeled_value(line, "效果预览", "effect preview")
                .or_else(|| split_lettered_labeled_value(line, "效果提示", "effect tooltip"))
        {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective::new(&key));
            entry.effect_preview = Some(cleanup_request_value(&preview));
            continue;
        }
        if let Some((key, hidden)) = split_lettered_labeled_value(line, "隐藏效果", "hidden effect")
        {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective::new(&key));
            entry.hidden_effect = Some(cleanup_request_value(&hidden));
            continue;
        }
        if let Some((key, ai_chance)) = split_lettered_labeled_value(line, "AI权重", "ai chance")
            .or_else(|| split_lettered_labeled_value(line, "ai权重", "ai"))
        {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective::new(&key));
            entry.ai_chance = Some(cleanup_request_value(&ai_chance));
            continue;
        }
        if let Some((key, follow_up)) = split_lettered_labeled_value(line, "后续事件", "next event")
        {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective {
                    key: key.clone(),
                    title: "继续".to_string(),
                    effect: None,
                    condition: None,
                    tooltip: None,
                    effect_preview: None,
                    hidden_effect: None,
                    ai_chance: None,
                    follow_up: None,
                    delay: None,
                });
            entry.follow_up = Some(cleanup_request_value(&follow_up));
            continue;
        }
        if let Some((key, delay)) = split_lettered_labeled_value(line, "延迟", "delay") {
            let entry = options
                .entry(key.clone())
                .or_insert_with(|| UserEventOptionDirective {
                    key: key.clone(),
                    title: "继续".to_string(),
                    effect: None,
                    condition: None,
                    tooltip: None,
                    effect_preview: None,
                    hidden_effect: None,
                    ai_chance: None,
                    follow_up: None,
                    delay: None,
                });
            entry.delay = Some(cleanup_request_value(&delay));
        }
    }
    options.into_values().collect()
}

pub(super) fn split_lettered_labeled_value(
    line: &str,
    chinese_label: &str,
    english_label: &str,
) -> Option<(String, String)> {
    for sep in ["：", ":"] {
        let marker = format!("{chinese_label}{sep}");
        if let Some(rest) = line.trim_start().strip_prefix(&marker) {
            return Some(("A".to_string(), rest.trim().to_string()));
        }
    }
    let after_chinese = line.strip_prefix(chinese_label).or_else(|| {
        let lower = line.to_ascii_lowercase();
        lower
            .strip_prefix(english_label)
            .and_then(|_| line.get(english_label.len()..))
    })?;
    let after_chinese = after_chinese.trim_start();
    let mut chars = after_chinese.chars();
    let key_ch = chars.next()?;
    if !key_ch.is_ascii_alphanumeric() {
        return None;
    }
    let rest = chars.as_str().trim_start();
    let rest = rest
        .strip_prefix('：')
        .or_else(|| rest.strip_prefix(':'))?
        .trim();
    Some((key_ch.to_ascii_uppercase().to_string(), rest.to_string()))
}

pub(super) fn split_chinese_option_middle_labeled_value(
    line: &str,
    tails: &[&str],
) -> Option<(String, String)> {
    let rest = line.trim_start().strip_prefix("选项")?;
    let mut chars = rest.chars();
    let key_ch = chars.next()?;
    if !key_ch.is_ascii_alphanumeric() {
        return None;
    }
    let rest = chars.as_str();
    for tail in tails {
        for sep in ["：", ":"] {
            let marker = format!("{tail}{sep}");
            if let Some(value) = rest.strip_prefix(&marker) {
                return Some((
                    key_ch.to_ascii_uppercase().to_string(),
                    value.trim().to_string(),
                ));
            }
        }
    }
    None
}

pub(super) fn event_labeled_value(text: &str, labels: &[&str]) -> Option<String> {
    text.lines()
        .find_map(|line| split_labeled_value(line.trim(), labels))
        .map(cleanup_request_value)
        .filter(|value| !value.is_empty())
}

pub(super) fn event_effect_from_user_text(text: &str) -> String {
    let cleaned = cleanup_request_value(text);
    if cleaned.contains('=') {
        return cleaned;
    }
    let lower = cleaned.to_ascii_lowercase();
    if cleaned.contains("政治点")
        || cleaned.contains("政治力量")
        || lower.contains("political power")
    {
        if let Some(value) = signed_number_text(&cleaned) {
            return format!("add_political_power = {value}");
        }
    }
    if cleaned.contains("稳定") || lower.contains("stability") {
        if let Some(value) = signed_percent_or_decimal_text(&cleaned) {
            return format!("add_stability = {value}");
        }
    }
    if cleaned.contains("战争支持") || cleaned.contains("战争支援") || lower.contains("war support")
    {
        if let Some(value) = signed_percent_or_decimal_text(&cleaned) {
            return format!("add_war_support = {value}");
        }
    }
    cleaned
}

pub(super) fn signed_number_text(text: &str) -> Option<String> {
    let mut sign = "";
    let mut digits = String::new();
    for ch in text.chars() {
        if (ch == '+' || ch == '-') && digits.is_empty() {
            sign = if ch == '-' { "-" } else { "" };
            continue;
        }
        if ch.is_ascii_digit() {
            digits.push(ch);
            continue;
        }
        if !digits.is_empty() {
            break;
        }
    }
    (!digits.is_empty()).then(|| format!("{sign}{digits}"))
}

pub(super) fn signed_percent_or_decimal_text(text: &str) -> Option<String> {
    let sign = if text.contains('-') { -1.0 } else { 1.0 };
    let mut number = String::new();
    let mut seen_digit = false;
    for ch in text.chars() {
        if ch.is_ascii_digit() || (ch == '.' && seen_digit && !number.contains('.')) {
            seen_digit = true;
            number.push(ch);
            continue;
        }
        if seen_digit {
            break;
        }
    }
    let mut value = number.parse::<f64>().ok()? * sign;
    if text.contains('%') || text.contains('％') {
        value /= 100.0;
    }
    Some(
        format!("{value:.4}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string(),
    )
}

pub(super) fn event_description_from_user_request(request: &str) -> String {
    let mut include_next_plain_line = false;
    let mut collected = Vec::new();
    let mut collecting_description = false;
    let normalized = normalise_work_package_request_lane_lines(request);
    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if collecting_description {
                break;
            }
            include_next_plain_line = false;
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if collecting_description {
            if event_description_continuation_stopper(trimmed, &lower) {
                break;
            }
            collected.push(trimmed.to_string());
            continue;
        }
        if include_next_plain_line {
            if !event_description_continuation_stopper(trimmed, &lower) {
                collected.push(trimmed.to_string());
                collecting_description = true;
                continue;
            }
            include_next_plain_line = false;
        }
        if let Some(value) = event_description_line_value(trimmed) {
            if value.is_empty() {
                include_next_plain_line = true;
            } else {
                collected.push(value.trim().to_string());
                collecting_description = true;
            }
        }
    }
    if !collected.is_empty() {
        return collected.join("\n");
    }
    request.trim().to_string()
}

pub(super) fn event_description_continuation_stopper(line: &str, lower: &str) -> bool {
    request_line_is_feature_text(line, lower)
        || request_line_is_focus_text(line, lower)
        || request_line_is_dynamic_modifier_start(line, lower)
        || request_line_is_event_title_text(line, lower)
        || event_description_field_label(
            line,
            &[
                "事件键",
                "event_key",
                "类型",
                "type",
                "命名空间",
                "namespace",
                "标题",
                "title",
                "图片",
                "picture",
                "触发",
                "trigger",
                "选项",
                "option",
                "效果",
                "effect",
                "后续事件",
                "next_event",
                "延迟",
                "delay",
                "立即效果",
                "immediate",
                "收尾效果",
                "after_effect",
                "收尾隐藏效果",
                "after_hidden_effect",
                "提示",
                "tooltip",
                "AI权重",
                "ai_chance",
            ],
        )
}

pub(super) fn event_description_field_label(line: &str, labels: &[&str]) -> bool {
    let lower = line.to_ascii_lowercase();
    labels.iter().any(|label| {
        let label = label.to_ascii_lowercase();
        if ["：", ":"]
            .iter()
            .any(|sep| lower.starts_with(&format!("{label}{sep}")))
        {
            return true;
        }
        let Some(rest) = lower.strip_prefix(&label) else {
            return false;
        };
        let Some(sep_idx) = rest.find(['：', ':']) else {
            return false;
        };
        let suffix = &rest[..sep_idx];
        !suffix.is_empty()
            && suffix.len() <= 16
            && suffix
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | ' '))
    })
}

pub(super) fn event_description_line_value(line: &str) -> Option<String> {
    for label in [
        "事件文案",
        "文案",
        "描述",
        "event text",
        "event desc",
        "desc",
    ] {
        for sep in ["：", ":"] {
            let needle = format!("{label}{sep}");
            if let Some((_, rest)) = line.split_once(&needle) {
                return Some(rest.trim().to_string());
            }
        }
    }
    None
}

pub(super) fn extract_event_chain_titles(request: &str) -> Vec<String> {
    let mut titles = Vec::new();
    for line in request.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = split_event_chain_line(trimmed) {
            for title in split_event_chain_titles(rest) {
                push_unique_clean_title(&mut titles, &title);
            }
            continue;
        }
        if let Some(title) = split_numbered_event_title(trimmed) {
            push_unique_clean_title(&mut titles, title);
            continue;
        }
        if let Some(title) = split_labeled_value(trimmed, &["事件", "后续事件", "后续事件A"])
        {
            push_unique_clean_title(&mut titles, title);
        }
    }
    if titles.is_empty() {
        titles.push(
            extract_labeled_value(request, &["事件"]).unwrap_or_else(|| "用户需求事件".to_string()),
        );
    }
    titles
}

pub(super) fn split_event_chain_line(line: &str) -> Option<&str> {
    line.split_once("事件链：")
        .or_else(|| line.split_once("事件链:"))
        .map(|(_, rest)| rest.trim())
}

pub(super) fn split_event_chain_titles(rest: &str) -> Vec<String> {
    let normalized = rest.replace("->", "→").replace("=>", "→");
    normalized
        .split(&['→', '>', '、', ',', '，', ';', '；'][..])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

pub(super) fn split_numbered_event_title(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches("事件");
    if trimmed == line {
        return None;
    }
    let trimmed = trimmed.trim_start_matches(|ch: char| {
        ch.is_ascii_digit()
            || matches!(
                ch,
                '一' | '二' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十'
            )
    });
    trimmed
        .strip_prefix('：')
        .or_else(|| trimmed.strip_prefix(':'))
        .map(str::trim)
}

pub(super) fn split_labeled_value<'a>(line: &'a str, labels: &[&str]) -> Option<&'a str> {
    labels.iter().find_map(|label| {
        line.split_once(&format!("{label}："))
            .or_else(|| line.split_once(&format!("{label}:")))
            .map(|(_, rest)| rest.trim())
    })
}

pub(super) fn push_unique_clean_title(titles: &mut Vec<String>, title: &str) {
    let title = cleanup_request_value(title);
    if title.is_empty() || title.contains("文案") {
        return;
    }
    if !titles.iter().any(|existing| existing == &title) {
        titles.push(title);
    }
}

pub(super) struct NationalSpiritReplacementRequest {
    pub(super) old_name: String,
    pub(super) new_name: String,
    pub(super) effect_text: Option<String>,
}

pub(super) fn extract_national_spirit_replacement_request(
    text: &str,
) -> Option<NationalSpiritReplacementRequest> {
    let explicit_old = extract_labeled_value(text, &["旧民族精神", "原民族精神", "旧idea"]);
    let explicit_new = extract_labeled_value(text, &["新民族精神", "目标民族精神", "新idea"]);
    if let (Some(old_name), Some(new_name)) = (explicit_old, explicit_new) {
        return Some(NationalSpiritReplacementRequest {
            old_name,
            new_name,
            effect_text: extract_replacement_effect_text(text),
        });
    }

    let after_label = text
        .split_once("民族精神：")
        .or_else(|| text.split_once("民族精神:"))
        .map(|(_, rest)| rest.trim())?;
    let (old_name, rest) = after_label
        .split_once("替换为")
        .or_else(|| after_label.split_once("换为"))?;
    let old_name = cleanup_request_value(old_name);
    let (new_name, effect_text) = split_replacement_target_and_effect(rest);
    if old_name.is_empty() || new_name.is_empty() {
        return None;
    }
    Some(NationalSpiritReplacementRequest {
        old_name,
        new_name,
        effect_text,
    })
}

pub(super) fn split_replacement_target_and_effect(rest: &str) -> (String, Option<String>) {
    for marker in ["效果为", "效果：", "效果:", "效果"] {
        if let Some((name, effect)) = rest.split_once(marker) {
            let name = cleanup_request_value(name);
            let effect = cleanup_request_value(effect);
            return (name, (!effect.is_empty()).then_some(effect));
        }
    }
    (cleanup_request_value(rest), None)
}

pub(super) fn extract_replacement_effect_text(text: &str) -> Option<String> {
    for marker in ["效果为", "效果：", "效果:", "效果"] {
        if let Some((_, effect)) = text.split_once(marker) {
            let effect = cleanup_request_value(effect);
            if !effect.is_empty() {
                return Some(effect);
            }
        }
    }
    None
}

pub(super) fn cleanup_request_value(value: &str) -> String {
    value
        .trim()
        .trim_matches(['，', ',', '。', ';', '；', ':', '：'])
        .trim()
        .to_string()
}

pub(super) fn extract_labeled_value(text: &str, labels: &[&str]) -> Option<String> {
    for label in labels {
        for sep in ["：", ":"] {
            if let Some(rest) = split_once_labeled_rest(text, label, sep) {
                let value = rest
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split(['，', ',', '。', ';', '；', '：', ':'])
                    .next()
                    .unwrap_or("")
                    .trim();
                let value = cleanup_labeled_value(value);
                if !value.is_empty() {
                    return Some(value);
                }
            }
        }
    }
    None
}

pub(super) fn split_once_labeled_rest<'a>(
    text: &'a str,
    label: &str,
    sep: &str,
) -> Option<&'a str> {
    let needle = format!("{label}{sep}");
    if let Some((_, rest)) = text.split_once(&needle) {
        return Some(rest);
    }
    let lower_text = text.to_ascii_lowercase();
    let lower_needle = needle.to_ascii_lowercase();
    lower_text
        .find(&lower_needle)
        .and_then(|idx| text.get(idx + needle.len()..))
}

pub(super) fn cleanup_labeled_value(value: &str) -> String {
    let value = cleanup_request_value(value);
    let lower = value.to_ascii_lowercase();
    for marker in [
        " 花费",
        "花费",
        " cost",
        " costs",
        "cost",
        "costs",
        " 的效果为",
        " 的效果",
        " 效果为",
        " 效果",
        " 奖励",
        "效果为",
        "效果",
        "奖励",
        " effects",
        " effect",
        " reward",
        "effects",
        "effect",
        "reward",
    ] {
        if let Some(idx) = lower.find(marker) {
            return cleanup_request_value(&value[..idx]);
        }
    }
    value
}
