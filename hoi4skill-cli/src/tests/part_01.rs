#[allow(unused_imports)]
use super::*;

pub(super) fn unique_temp_dir(name: &str) -> PathBuf {
    env::temp_dir().join(format!(
        "hoi4skill-{name}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

pub(super) fn clean_error_log_report_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.error_log_report.v1\",\n  \"diagnostics_effective\": 0,\n  \"diagnostics\": []\n}\n"
}

pub(super) fn clean_large_mod_merge_gate_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.large_mod_merge_gate.v1\",\n  \"mergeable\": true,\n  \"blocking_count\": 0,\n  \"blocked_count\": 0\n}\n"
}

pub(super) fn clean_strict_validation_report_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": true,\n  \"status\": \"ok\",\n  \"mod_root\": \"M:/hoi4skill/generated/test-mod\",\n  \"game_root\": \"C:/Games/Hearts of Iron IV\",\n  \"dependency_mods\": [],\n  \"strict_code_index\": true,\n  \"effective_errors\": 0,\n  \"effective_warnings\": 0,\n  \"errors\": [],\n  \"warnings\": []\n}\n"
}

pub(super) fn clean_ai_context_contract_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.ai_context_contract.v1\",\n  \"mod_root\": \"M:/hoi4skill/generated/test-mod\",\n  \"tag\": \"CHI\",\n  \"prefix\": \"chi_demo\",\n  \"write_gate_status\": \"READY_FOR_NARROW_WRITE\",\n  \"strict_code_index\": true,\n  \"final_code_allowed_by_context\": true,\n  \"required_next_action\": \"write_only_inside_allowed_edit_surface_then_validate\",\n  \"allowed_edit_surface\": [\"events/\", \"common/\"],\n  \"missing_evidence\": [\"No missing evidence detected in dry-run context.\"],\n  \"verification_steps\": [\"run final strict-code-index validation after writing\"],\n  \"unknown_facts\": [],\n  \"blocked_until_verified\": [],\n  \"ai_rules\": [\"Write only inside allowed_edit_surface and preserve all unrelated files.\"]\n}\n"
}

pub(super) fn clean_capability_audit_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.large_mod_capability_audit.v1\",\n  \"status\": \"production_ready\",\n  \"toolchain_ready\": true,\n  \"production_ready\": true,\n  \"blocking_count\": 0,\n  \"selected_package_count\": 1,\n  \"toolchain_ready_count\": 1,\n  \"production_ready_count\": 1,\n  \"required_content_lanes\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]\n}\n"
}

pub(super) fn clean_content_audit_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.large_mod_content_audit.v1\",\n  \"status\": \"content_ready\",\n  \"content_ready\": true,\n  \"blocking_count\": 0,\n  \"selected_package_count\": 1,\n  \"content_ready_count\": 1,\n  \"required_content_families\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]\n}\n"
}

pub(super) fn clean_text_alignment_json() -> &'static str {
    "{\n  \"schema\": \"hoi4skill.text_alignment.v1\",\n  \"mod_root\": \"M:/hoi4skill/generated/test-mod\",\n  \"ok\": true,\n  \"expected_count\": 1,\n  \"matched_count\": 1,\n  \"missing_count\": 0,\n  \"expected\": [{\"text\": \"测试用户文案\", \"source\": \"request.txt\", \"matched\": true, \"matches\": [\"localisation/simp_chinese/test_l_simp_chinese.yml\"]}],\n  \"missing\": []\n}\n"
}

pub(super) fn write_test_skill(path: &Path, name: &str) {
    fs::create_dir_all(path).unwrap();
    fs::write(
        path.join("SKILL.md"),
        format!("---\nname: {name}\ndescription: test\n---\n"),
    )
    .unwrap();
}

#[test]
fn large_mod_blueprint_round_trips_generated_yaml() {
    let source = "name: New Order Rising\ncountries: RUS, GER\nregions: east asia, europe\nsystems: black monday, faction congress";
    let blueprint = plan_large_mod_blueprint(source, "New Order Rising", "NOR", "simp_chinese");
    let yaml = blueprint.to_yaml();
    let parsed = parse_large_mod_blueprint(&yaml).unwrap();

    assert_eq!(parsed.name, "New Order Rising");
    assert_eq!(parsed.acronym, "NOR");
    assert_eq!(parsed.default_language, "simp_chinese");
    assert_eq!(parsed.countries.len(), 2);
    assert_eq!(parsed.countries[0].id, "rus");
    assert_eq!(parsed.regions[0].id, "east_asia");
    assert_eq!(parsed.systems[0].id, "black_monday");
    assert!(yaml.contains("hoi4skill.large_mod_blueprint.v1"));
}

#[test]
fn large_mod_commands_create_project_and_work_packages() {
    let root = unique_temp_dir("large-mod-project");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let packages = root.join("packages");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: political crisis".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_split_work_packages(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        packages.to_string_lossy().to_string(),
    ])
    .unwrap();

    assert!(mod_root.join("descriptor.mod").exists());
    assert!(mod_root.join(".hoi4skill/large_mod_blueprint.yml").exists());
    assert!(mod_root.join(".hoi4skill/project.json").exists());
    assert!(mod_root.join("common/national_focus").is_dir());
    assert!(mod_root.join("localisation/simp_chinese").is_dir());
    assert!(packages.join("country_rus.md").exists());
    assert!(packages.join("region_europe.md").exists());
    assert!(packages.join("system_political_crisis.md").exists());

    let manifest = read_utf8_lossy(&packages.join("manifest.json")).unwrap();
    assert!(manifest.contains("\"schema\": \"hoi4skill.large_mod_work_packages.v1\""));
    assert!(manifest.contains("\"package_count\": 4"));
}

#[test]
fn large_mod_production_gate_splits_semiauto_and_release_readiness() {
    let root = unique_temp_dir("large-mod-production-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("production_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    let mod_root_s = mod_root.display().to_string();
    let blueprint_s = mod_root
        .join(".hoi4skill")
        .join("large_mod_blueprint.yml")
        .display()
        .to_string();
    for package_id in [
        "country_rus",
        "country_ger",
        "region_europe",
        "system_black_monday",
    ] {
        let context_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(package_id)
            .join("authoring");
        fs::create_dir_all(&context_dir).unwrap();
        fs::write(
            context_dir.join("context.md"),
            format!(
                "# Work Package Context\n\n- mod_root: `{mod_root_s}`\n- blueprint: `{blueprint_s}`\n- package: `{package_id}`\n\n## Allowed Edit Surface\n\nDo not write outside the package-owned files.\n"
            ),
        )
        .unwrap();
    }
    for (name, text) in vec![
        (
            "capability_audit.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_capability_audit.v1",
                "status": "production_ready",
                "toolchain_ready": true,
                "production_ready": true,
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "blocking_count": 0,
                "selected_package_count": 4,
                "toolchain_ready_count": 4,
                "production_ready_count": 4,
                "required_content_lanes": [
                    "national_focus",
                    "event_chain",
                    "decisions",
                    "national_spirits",
                    "dynamic_modifiers",
                    "localisation"
                ]
            })),
        ),
        (
            "content_audit.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_content_audit.v1",
                "status": "content_ready",
                "content_ready": true,
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "blocking_count": 0,
                "selected_package_count": 4,
                "content_ready_count": 4,
                "required_content_families": [
                    "national_focus",
                    "event_chain",
                    "decisions",
                    "national_spirits",
                    "dynamic_modifiers",
                    "localisation"
                ]
            })),
        ),
        (
            "batch_acceptance.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_batch_acceptance.v1",
                "accepted": true,
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "selected_package_count": 2,
                "accepted_count": 2,
                "content_ready_count": 2,
                "execution_ok_count": 2
            })),
        ),
        (
            "validation.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.validation_report.v1",
                "ok": true,
                "status": "ok",
                "mod_root": mod_root_s,
                "game_root": "C:/Games/Hearts of Iron IV",
                "dependency_mods": [],
                "strict_code_index": true,
                "effective_errors": 0,
                "effective_warnings": 0,
                "errors": [],
                "warnings": []
            })),
        ),
        (
            "ai_context_contract.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.ai_context_contract.v1",
                "mod_root": mod_root_s,
                "tag": "RUS",
                "prefix": "rus_demo",
                "write_gate_status": "READY_FOR_NARROW_WRITE",
                "strict_code_index": true,
                "final_code_allowed_by_context": true,
                "required_next_action": "write_only_inside_allowed_edit_surface_then_validate",
                "allowed_edit_surface": ["events/", "common/"],
                "verification_steps": [
                    "run final strict-code-index validation after writing"
                ],
                "unknown_facts": [],
                "blocked_until_verified": []
            })),
        ),
        (
            "ownership_map.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_ownership_map.v1",
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "package_count": 4,
                "path_count": 12,
                "shared_path_count": 2
            })),
        ),
        (
            "dependency_graph.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_dependency_graph.v1",
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "package_count": 4,
                "edge_count": 3,
                "cycle_count": 0
            })),
        ),
        (
            "text_alignment.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.text_alignment.v1",
                "mod_root": mod_root_s,
                "ok": true,
                "expected_count": 1,
                "matched_count": 1,
                "missing_count": 0,
                "expected": [
                    {
                        "text": "测试用户文案",
                        "source": "request.txt",
                        "matched": true,
                        "matches": ["localisation/simp_chinese/test_l_simp_chinese.yml"]
                    }
                ],
                "missing": []
            })),
        ),
        (
            "loc_audit.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.loc_audit.v1",
                "mod_root": mod_root_s,
                "missing_count": 0,
                "orphan_count": 0,
                "duplicate_count": 0,
                "token_issue_count": 0
            })),
        ),
        (
            "gfx_audit.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.gfx_audit.v1",
                "mod_root": mod_root_s,
                "missing_sprites_count": 0,
                "missing_textures_count": 0,
                "orphan_sprites_count": 0,
                "unregistered_images_count": 0
            })),
        ),
        (
            "logic_audit.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.logic_audit.v1",
                "mod_root": mod_root_s,
                "issue_count": 0
            })),
        ),
        (
            "readiness.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.work_package_readiness.v1",
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "package_count": 4,
                "ready_count": 4,
                "blocked_count": 0,
                "missing_package_count": 0
            })),
        ),
        (
            "input_repair_queue.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_input_repair_queue.v1",
                "status": "ok",
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "blocking_count": 0,
                "needs_context_evidence_count": 0
            })),
        ),
        (
            "playtest_gate.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_playtest_gate.v1",
                "playtest_complete": true,
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "missing_report_count": 0,
                "needs_review_count": 0,
                "blocked_package_count": 0
            })),
        ),
        (
            "release_gate.json".to_string(),
            fixture_report(serde_json::json!({
                "schema": "hoi4skill.large_mod_release_gate.v1",
                "releasable": true,
                "mod_root": mod_root_s,
                "blueprint": blueprint_s,
                "blocking_count": 0
            })),
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--require-release-ready".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let ready = read_utf8_lossy(&output).unwrap();
    assert!(ready.contains("\"schema\": \"hoi4skill.large_mod_production_gate.v1\""));
    assert!(ready.contains("\"status\": \"release_ready\""));
    assert!(ready.contains("\"semiauto_ready\": true"));
    assert!(ready.contains("\"release_ready\": true"));
    assert!(ready.contains("\"six_content_lane_matrix_ok\": true"));
    assert!(ready.contains("\"coverage_ok\": true"));
    assert!(ready.contains("\"scope_ok\": true"));
    assert!(ready.contains("\"package_context_ok\": true"));
    assert!(ready.contains("\"repair_apply_ok\": true"));
    assert!(ready.contains("\"expected_package_count\": 4"));
    assert!(ready.contains("\"expected_country_package_count\": 2"));
    assert!(ready.contains("\"id\": \"batch_acceptance\""));
    assert!(ready.contains("\"id\": \"ai_context_contract\""));
    assert!(ready.contains("\"id\": \"ownership_map\""));
    assert!(ready.contains("\"id\": \"dependency_graph\""));
    assert!(ready.contains("\"id\": \"text_alignment\""));
    assert!(ready.contains("\"id\": \"localisation_audit\""));
    assert!(ready.contains("\"id\": \"gfx_audit\""));
    assert!(ready.contains("\"id\": \"logic_audit\""));
    assert!(ready.contains("\"localisation_token_check_ok\": true"));
    assert!(ready.contains("\"placeholder_plan_ok\": true"));
    assert!(ready.contains("\"lane_isolation_ok\": true"));
    assert!(ready.contains("\"lane_isolation\": {\"ok\": true, \"required\": false"));

    fs::write(
        mod_root.join(".hoi4skill").join("ingest_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_request_ingest.v1\",\n  \"package\": \"country_rus\",\n  \"lane_isolation\": {\"ok\": false, \"warning_count\": 1, \"entries\": [{\"lane\": \"dynamic_modifiers\", \"ok\": false, \"warning_count\": 1, \"warnings\": [\"dynamic_modifier_contains_feature_text\"]}]}\n}\n",
    )
    .unwrap();
    let bad_ingest_output = root.join("production_gate_bad_ingest_lane_isolation.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_ingest_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_ingest = read_utf8_lossy(&bad_ingest_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_ingest.contains("\"lane_isolation_ok\": false"));
    assert!(bad_ingest.contains("ingest_country_rus.json"));
    assert!(bad_ingest.contains("ingest_lane_isolation:"));
    assert!(bad_ingest.contains("ok_false"));
    assert!(bad_ingest.contains("warning_count=1"));
    assert!(bad_ingest.contains("warnings_nonempty"));
    fs::remove_file(mod_root.join(".hoi4skill").join("ingest_country_rus.json")).unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("batch_acceptance.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_batch_acceptance.v1",
            "accepted": true,
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "selected_package_count": 1,
            "accepted_count": 1,
            "content_ready_count": 1,
            "execution_ok_count": 1
        })),
    )
    .unwrap();
    let undercovered_output = root.join("production_gate_undercovered.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        undercovered_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let undercovered = read_utf8_lossy(&undercovered_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(undercovered.contains("\"coverage_ok\": false"));
    assert!(undercovered.contains("batch_country_package_coverage"));
    assert!(undercovered.contains("selected_package_count_coverage_below_expected"));

    fs::write(
        mod_root.join(".hoi4skill").join("batch_acceptance.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_batch_acceptance.v1",
            "accepted": true,
            "mod_root": mod_root_s,
            "blueprint": "M:/old/blueprint.yml",
            "selected_package_count": 2,
            "accepted_count": 2,
            "content_ready_count": 2,
            "execution_ok_count": 2
        })),
    )
    .unwrap();
    let stale_scope_output = root.join("production_gate_stale_scope.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        stale_scope_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let stale_scope = read_utf8_lossy(&stale_scope_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(stale_scope.contains("\"scope_ok\": false"));
    assert!(stale_scope.contains("batch_acceptance_scope"));
    assert!(stale_scope.contains("blueprint_scope_mismatch_or_missing"));

    fs::write(
        mod_root.join(".hoi4skill").join("batch_acceptance.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_batch_acceptance.v1",
            "accepted": true,
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "selected_package_count": 2,
            "accepted_count": 2,
            "content_ready_count": 2,
            "execution_ok_count": 2
        })),
    )
    .unwrap();

    let missing_context_path = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_ger")
        .join("authoring")
        .join("context.md");
    fs::remove_file(&missing_context_path).unwrap();
    let missing_context_output = root.join("production_gate_missing_package_context.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        missing_context_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing_context = read_utf8_lossy(&missing_context_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(missing_context.contains("\"package_context_ok\": false"));
    assert!(missing_context.contains("package_context:country_ger:missing_context"));
    fs::write(
        &missing_context_path,
        format!(
            "# Work Package Context\n\n- mod_root: `{mod_root_s}`\n- blueprint: `{blueprint_s}`\n- package: `country_ger`\n\n## Allowed Edit Surface\n\nDo not write outside the package-owned files.\n"
        ),
    )
    .unwrap();

    fs::write(
        &missing_context_path,
        format!(
            "# Work Package Context\n\n- mod_root: `{mod_root_s}`\n- blueprint: `M:/old/large_mod_blueprint.yml`\n- package: `country_ger`\n\n## Allowed Edit Surface\n\nDo not write outside the package-owned files.\n"
        ),
    )
    .unwrap();
    let stale_context_output = root.join("production_gate_stale_package_context.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        stale_context_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let stale_context = read_utf8_lossy(&stale_context_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(stale_context.contains("\"package_context_ok\": false"));
    assert!(stale_context.contains("\"contains_mod_root_scope\": true"));
    assert!(stale_context.contains("\"contains_blueprint_scope\": false"));
    assert!(stale_context.contains("package_context:country_ger:missing_blueprint_scope"));
    fs::write(
        &missing_context_path,
        format!(
            "# Work Package Context\n\n- mod_root: `{mod_root_s}`\n- blueprint: `{blueprint_s}`\n- package: `country_ger`\n\n## Allowed Edit Surface\n\nDo not write outside the package-owned files.\n"
        ),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("ai_context_contract.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_context_contract.v1",
            "mod_root": mod_root_s,
            "write_gate_status": "BLOCKED",
            "strict_code_index": true,
            "final_code_allowed_by_context": false,
            "allowed_edit_surface": [],
            "verification_steps": [],
            "unknown_facts": ["missing dependency root"],
            "blocked_until_verified": ["missing dependency root"]
        })),
    )
    .unwrap();
    let bad_context_output = root.join("production_gate_bad_context.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_context_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_context = read_utf8_lossy(&bad_context_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_context.contains("\"id\": \"ai_context_contract\""));
    assert!(bad_context.contains("ai_context_contract_ai_context_ready_not_satisfied"));
    assert!(bad_context.contains("prepare-edit-context"));

    fs::write(
        mod_root.join(".hoi4skill").join("ai_context_contract.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_context_contract.v1",
            "mod_root": mod_root_s,
            "tag": "RUS",
            "prefix": "rus_demo",
            "write_gate_status": "READY_FOR_NARROW_WRITE",
            "strict_code_index": true,
            "final_code_allowed_by_context": true,
            "required_next_action": "write_only_inside_allowed_edit_surface_then_validate",
            "allowed_edit_surface": ["events/", "common/"],
            "verification_steps": [
                "run final strict-code-index validation after writing"
            ],
            "unknown_facts": [],
            "blocked_until_verified": []
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("ownership_map.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_ownership_map.v1",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "package_count": 1,
            "path_count": 3,
            "shared_path_count": 0
        })),
    )
    .unwrap();
    let undercovered_ownership_output = root.join("production_gate_undercovered_ownership.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        undercovered_ownership_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let undercovered_ownership = read_utf8_lossy(&undercovered_ownership_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(undercovered_ownership.contains("ownership_package_coverage"));
    assert!(undercovered_ownership.contains("package_count_coverage_below_expected"));

    fs::write(
        mod_root.join(".hoi4skill").join("ownership_map.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_ownership_map.v1",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "package_count": 4,
            "path_count": 12,
            "shared_path_count": 2
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("dependency_graph.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_dependency_graph.v1",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "package_count": 4,
            "edge_count": 4,
            "cycle_count": 1
        })),
    )
    .unwrap();
    let bad_dependency_output = root.join("production_gate_bad_dependency.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_dependency_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_dependency = read_utf8_lossy(&bad_dependency_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_dependency.contains("\"id\": \"dependency_graph\""));
    assert!(bad_dependency.contains("dependency_graph_dependency_ready_not_satisfied"));
    assert!(bad_dependency.contains("large-mod-dependency-graph"));

    fs::write(
        mod_root.join(".hoi4skill").join("dependency_graph.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_dependency_graph.v1",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "package_count": 4,
            "edge_count": 3,
            "cycle_count": 0
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("text_alignment.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.text_alignment.v1",
            "mod_root": mod_root_s,
            "ok": false,
            "expected_count": 1,
            "matched_count": 0,
            "missing_count": 1,
            "expected": [
                {
                    "text": "测试用户文案",
                    "source": "request.txt",
                    "matched": false,
                    "matches": []
                }
            ],
            "missing": ["测试用户文案"]
        })),
    )
    .unwrap();
    let missing_text_output = root.join("production_gate_missing_text.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        missing_text_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing_text = read_utf8_lossy(&missing_text_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(missing_text.contains("\"id\": \"text_alignment\""));
    assert!(missing_text.contains("text_alignment_text_aligned_not_satisfied"));
    assert!(missing_text.contains("check-text-alignment"));

    fs::write(
        mod_root.join(".hoi4skill").join("text_alignment.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.text_alignment.v1",
            "mod_root": mod_root_s,
            "ok": true,
            "expected_count": 1,
            "matched_count": 1,
            "missing_count": 0,
            "expected": [
                {
                    "text": "测试用户文案",
                    "source": "request.txt",
                    "matched": true,
                    "matches": ["localisation/simp_chinese/test_l_simp_chinese.yml"]
                }
            ],
            "missing": []
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("loc_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.loc_audit.v1",
            "mod_root": mod_root_s,
            "missing_count": 0,
            "orphan_count": 0,
            "duplicate_count": 0,
            "token_issue_count": 1
        })),
    )
    .unwrap();
    let bad_loc_output = root.join("production_gate_bad_loc.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_loc_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_loc = read_utf8_lossy(&bad_loc_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_loc.contains("\"id\": \"localisation_audit\""));
    assert!(bad_loc.contains("localisation_audit_loc_clean_not_satisfied"));
    assert!(bad_loc.contains("loc-audit"));

    fs::write(
        mod_root.join(".hoi4skill").join("loc_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.loc_audit.v1",
            "mod_root": mod_root_s,
            "missing_count": 0,
            "orphan_count": 0,
            "duplicate_count": 0,
            "token_issue_count": 0
        })),
    )
    .unwrap();

    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("localisation_token_check.json"),
        "{\n  \"schema\": \"hoi4skill.localisation_token_check.v1\",\n  \"mismatch_count\": 1,\n  \"missing_translation_count\": 0,\n  \"extra_translation_count\": 0\n}\n",
    )
    .unwrap();
    let bad_token_output = root.join("production_gate_bad_token_check.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_token_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_token = read_utf8_lossy(&bad_token_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_token.contains("\"localisation_token_check_ok\": false"));
    assert!(bad_token.contains("localisation_token_check:mismatch_count=1"));

    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("localisation_token_check.json"),
        "{\n  \"schema\": \"hoi4skill.localisation_token_check.v1\",\n  \"mismatch_count\": 0,\n  \"missing_translation_count\": 0,\n  \"extra_translation_count\": 0\n}\n",
    )
    .unwrap();

    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("placeholder_plan_country_ger.json"),
        "{\n  \"schema\": \"hoi4skill.author_placeholder_plan.v1\",\n  \"ok\": false,\n  \"status\": \"questions_required\",\n  \"question_count\": 1,\n  \"asset_question_count\": 1,\n  \"country_question_count\": 0,\n  \"blocker_count\": 1,\n  \"questions\": [\"请提供 GFX sprite 名\"],\n  \"asset_questions\": [\"请提供 GFX sprite 名\"]\n}\n",
    )
    .unwrap();
    let bad_placeholder_output = root.join("production_gate_bad_placeholder_plan.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_placeholder_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_placeholder = read_utf8_lossy(&bad_placeholder_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_placeholder.contains("\"placeholder_plan_ok\": false"));
    assert!(bad_placeholder.contains("placeholder_plan:"));
    assert!(bad_placeholder.contains("question_count=1"));
    assert!(bad_placeholder.contains("asset_question_count=1"));
    fs::remove_file(
        mod_root
            .join(".hoi4skill")
            .join("placeholder_plan_country_ger.json"),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("gfx_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gfx_audit.v1",
            "mod_root": mod_root_s,
            "missing_sprites_count": 1,
            "missing_textures_count": 0,
            "orphan_sprites_count": 0,
            "unregistered_images_count": 0
        })),
    )
    .unwrap();
    let bad_gfx_output = root.join("production_gate_bad_gfx.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_gfx_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_gfx = read_utf8_lossy(&bad_gfx_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_gfx.contains("\"id\": \"gfx_audit\""));
    assert!(bad_gfx.contains("gfx_audit_gfx_clean_not_satisfied"));
    assert!(bad_gfx.contains("gfx-audit"));

    fs::write(
        mod_root.join(".hoi4skill").join("gfx_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.gfx_audit.v1",
            "mod_root": mod_root_s,
            "missing_sprites_count": 0,
            "missing_textures_count": 0,
            "orphan_sprites_count": 0,
            "unregistered_images_count": 0
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("logic_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.logic_audit.v1",
            "mod_root": mod_root_s,
            "issue_count": 1
        })),
    )
    .unwrap();
    let bad_logic_output = root.join("production_gate_bad_logic.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        bad_logic_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_logic = read_utf8_lossy(&bad_logic_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(bad_logic.contains("\"id\": \"logic_audit\""));
    assert!(bad_logic.contains("logic_audit_logic_clean_not_satisfied"));
    assert!(bad_logic.contains("logic-audit"));

    fs::write(
        mod_root.join(".hoi4skill").join("logic_audit.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.logic_audit.v1",
            "mod_root": mod_root_s,
            "issue_count": 0
        })),
    )
    .unwrap();

    let repair_bundle_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_rus");
    fs::create_dir_all(&repair_bundle_dir).unwrap();
    fs::write(
        repair_bundle_dir.join("repair_bundle.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_repair_bundle.v1",
            "status": "repair_prompt_ready",
            "mod_root": mod_root_s,
            "package": "country_rus",
            "retrieval_status": "ok"
        })),
    )
    .unwrap();
    let unapplied_repair_output = root.join("production_gate_unapplied_repair.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        unapplied_repair_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let unapplied_repair = read_utf8_lossy(&unapplied_repair_output).unwrap();
    assert!(err.contains("semiauto_ready=false"));
    assert!(unapplied_repair.contains("\"repair_apply_ok\": false"));
    assert!(unapplied_repair.contains("repair_queue_apply:missing_report_for_repair_items"));
    assert!(unapplied_repair.contains("large-mod-apply-repair-queue"));

    fs::write(
        mod_root.join(".hoi4skill").join("repair_queue_apply.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_repair_queue_apply.v1",
            "status": "applied",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "selected_package_count": 1,
            "applied_count": 1,
            "failed_rerun_count": 0,
            "missing_input_count": 0,
            "missing_repair_bundle_count": 0,
            "context_blocked_count": 0,
            "error_count": 0
        })),
    )
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("input_repair_queue.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.large_mod_input_repair_queue.v1",
            "status": "needs_context_evidence",
            "mod_root": mod_root_s,
            "blueprint": blueprint_s,
            "blocking_count": 1,
            "needs_context_evidence_count": 1
        })),
    )
    .unwrap();
    let blocked_output = root.join("production_gate_blocked.json");
    let err = cmd_large_mod_production_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-semiauto-ready".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("semiauto_ready=false"));
    assert!(blocked.contains("\"status\": \"blocked\""));
    assert!(blocked.contains("\"semiauto_ready\": false"));
    assert!(blocked.contains("repair_queue"));
    assert!(blocked.contains("large-mod-input-repair-queue"));
}

#[test]
fn adopt_large_mod_bootstraps_existing_mod_authoring_artifacts() {
    let root = unique_temp_dir("adopt-existing-large-mod");
    let mod_root = root.join("existing_mod");
    fs::create_dir_all(mod_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("decisions")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("ideas")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("dynamic_modifiers")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join("localisation")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"KXC Scale Existing Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\nCPC = \"countries/Communist China.txt\"\nGER = \"countries/Germany.txt\"\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("sample_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n sample:0 \"样例\"\n",
    )
    .unwrap();

    let output = root.join("adopt.json");
    cmd_adopt_large_mod(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--max-countries".to_string(),
        "2".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let blueprint_path = mod_root.join(".hoi4skill").join("large_mod_blueprint.yml");
    let manifest_path = mod_root
        .join(".hoi4skill")
        .join("work_packages")
        .join("manifest.json");
    let request_template = mod_root.join(".hoi4skill").join("package_requests.md");
    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_adopt_existing.v1\""));
    assert!(report.contains("\"status\": \"adopted\""));
    assert!(report.contains("\"country_count\": 2"));
    assert!(blueprint_path.is_file());
    assert!(manifest_path.is_file());
    assert!(request_template.is_file());
    let blueprint = read_utf8_lossy(&blueprint_path).unwrap();
    assert!(blueprint.contains("name: \"KXC Scale Existing Mod\""));
    assert!(blueprint.contains("id: \"chi\""));
    assert!(blueprint.contains("id: \"cpc\""));
    assert!(!blueprint.contains("id: \"ger\""));
    assert!(blueprint.contains("dynamic_modifier_content"));

    let gate_output = root.join("authoring_gate.json");
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate = read_utf8_lossy(&gate_output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(gate.contains("\"schema\": \"hoi4skill.large_mod_authoring_gate.v1\""));
    assert!(gate.contains("\"mod\": \"KXC Scale Existing Mod\""));
    assert!(gate.contains("missing author-work-packages manifest"));
    assert!(gate.contains("author-work-packages"));
}

#[test]
fn large_mod_ownership_map_marks_shared_edit_surfaces() {
    let root = unique_temp_dir("large-mod-ownership-map");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("ownership_map.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_ownership_map(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_ownership_map.v1\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"shared_path_count\""));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"identity_terms\": [\"RUS\", \"country_rus\", \"rus\", \"tgc_rus\"]"));
    assert!(json.contains("\"path\": \"events\""));
    assert!(json.contains("\"owner_count\": 3"));
    assert!(json.contains("\"path\": \"localisation/simp_chinese\""));
    assert!(json.contains("\"owner_count\": 4"));
    assert!(json.contains("\"requires_identity_terms\": true"));
    assert!(json.contains("split-changed-work-packages"));
    assert!(json.contains("Do not assign shared paths by directory prefix alone"));
}

#[test]
fn large_mod_dependency_graph_orders_system_country_region_packages() {
    let root = unique_temp_dir("large-mod-dependency-graph");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("dependency_graph.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_dependency_graph(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_dependency_graph.v1\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"cycle_count\": 0"));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"layer\": 1"));
    assert!(json.contains("\"name\": \"system_contracts\""));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"depends_on\": \"system_black_monday\""));
    assert!(json.contains("\"package\": \"region_europe\""));
    assert!(json.contains("\"depends_on\": \"country_rus\""));
    assert!(json.contains("\"name\": \"country_content\""));
    assert!(json.contains("\"name\": \"regional_integration\""));
    assert!(json.contains("large-mod-ci-plan"));
    assert!(json.contains("Do not schedule a package before its dependency layer"));
}

#[test]
fn large_mod_milestone_plan_groups_packages_by_production_phase() {
    let root = unique_temp_dir("large-mod-milestone-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("milestone_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_milestone_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_milestone_plan.v1\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"milestone_count\": 5"));
    assert!(json.contains("\"phase\": \"system_contracts\""));
    assert!(json.contains("\"packages\": [\"system_black_monday\"]"));
    assert!(json.contains("\"phase\": \"country_content\""));
    assert!(json.contains("\"packages\": [\"country_rus\", \"country_ger\"]"));
    assert!(json.contains("\"phase\": \"regional_integration\""));
    assert!(json.contains("\"packages\": [\"region_europe\"]"));
    assert!(json.contains("\"required_reports\": [\"ownership_map.json\", \"dependency_graph.json\", \"ci_plan.json\"]"));
    assert!(json.contains("large-mod-dependency-graph"));
    assert!(json.contains("large-mod-release-gate"));
    assert!(json.contains("Do not advance a milestone while any listed required report is missing"));
}

#[test]
fn large_mod_execution_queue_respects_dependency_handoffs() {
    let root = unique_temp_dir("large-mod-execution-queue");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("execution_queue.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("changed_system_black_monday.txt", "common/scripted_effects/tgc_black_monday.txt\n"),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_execution_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_execution_queue.v1\""));
    assert!(json.contains("\"package_count\": 3"));
    assert!(json.contains("\"completed_count\": 1"));
    assert!(json.contains("\"ready_to_start_count\": 1"));
    assert!(json.contains("\"blocked_count\": 1"));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"status\": \"completed\""));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"status\": \"ready_to_start\""));
    assert!(json.contains("\"depends_on\": [\"system_black_monday\"]"));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"status\": \"blocked_by_dependencies\""));
    assert!(json.contains("\"blocked_by\": [\"country_rus\"]"));
    assert!(json.contains("work-package-claim --mod-root"));
    assert!(json.contains("work-package-start-brief --mod-root"));
    assert!(json.contains("work-package-start-briefs --mod-root"));
    assert!(json.contains("work-package-claims --mod-root"));
    assert!(json.contains("work-package-dispatch-board --mod-root"));
    assert!(json.contains("--ready-only"));
    assert!(json.contains("generate-work-package --mod-root"));
    assert!(json.contains("Do not start a package while status is blocked_by_dependencies"));
}

#[test]
fn work_package_start_brief_summarizes_ready_package_boundaries() {
    let root = unique_temp_dir("work-package-start-brief");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("start_country_rus.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("changed_system_black_monday.txt", "common/scripted_effects/tgc_black_monday.txt\n"),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_start_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Work Package Start Brief: RUS Country Content"));
    assert!(markdown.contains("`hoi4skill.work_package_start_brief.v1`"));
    assert!(markdown.contains("- state: `ready_to_start`"));
    assert!(markdown.contains("- package: `country_rus`"));
    assert!(markdown.contains("- tag: `RUS`"));
    assert!(markdown.contains("- namespace: `tgc_rus`"));
    assert!(markdown.contains("- depends_on: `system_black_monday`"));
    assert!(markdown.contains("- dependency_state: `clear`"));
    assert!(markdown.contains("- `common/national_focus`"));
    assert!(markdown.contains("- `tgc_rus`"));
    assert!(markdown.contains("feature-context"));
    assert!(markdown.contains("apply-focus-layout"));
    assert!(markdown.contains("generate-work-package --mod-root"));
    assert!(markdown.contains("work-package-handoff --mod-root"));
    assert!(markdown.contains("## Code Authoring Contract"));
    assert!(markdown.contains("AI outputs intent"));
    assert!(markdown.contains("hoi4skill code-catalog"));
    assert!(markdown.contains("hoi4skill compile-intent"));
    assert!(markdown.contains("safety.final_code_allowed"));
    assert!(markdown.contains("Do not start while `state` is `blocked_by_dependencies`"));
}

#[test]
fn work_package_start_briefs_ready_only_writes_dispatch_manifest() {
    let root = unique_temp_dir("work-package-start-briefs");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("start_briefs");
    let output = root.join("start_briefs_manifest.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_start_briefs(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--ready-only".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest = read_utf8_lossy(&output).unwrap();
    assert!(manifest.contains("\"schema\": \"hoi4skill.work_package_start_briefs.v1\""));
    assert!(manifest.contains("\"ready_only\": true"));
    assert!(manifest.contains("\"package_count\": 3"));
    assert!(manifest.contains("\"generated_count\": 1"));
    assert!(manifest.contains("\"skipped_count\": 2"));
    assert!(manifest.contains("\"id\": \"country_rus\""));
    assert!(manifest.contains("\"state\": \"ready_to_start\""));
    assert!(manifest.contains("\"generated\": true"));
    assert!(manifest.contains("\"id\": \"system_black_monday\""));
    assert!(manifest.contains("\"state\": \"already_handed_off\""));
    assert!(manifest.contains("\"generated\": false"));
    assert!(manifest.contains("\"id\": \"region_europe\""));
    assert!(manifest.contains("\"state\": \"blocked_by_dependencies\""));
    assert!(manifest.contains("\"blocked_by\": [\"country_rus\"]"));
    assert!(manifest.contains("Do not dispatch skipped packages"));
    assert!(output_dir.join("start_country_rus.md").exists());
    assert!(!output_dir.join("start_system_black_monday.md").exists());
    assert!(!output_dir.join("start_region_europe.md").exists());
    assert!(output_dir.join("manifest.json").exists());
}

#[test]
fn work_package_authoring_pack_writes_start_plan_assets_context() {
    let root = unique_temp_dir("work-package-authoring-pack");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("authoring_country_rus");
    let manifest_output = root.join("authoring_manifest.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_work_package_authoring_pack(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    assert!(output_dir.join("start.md").exists());
    assert!(output_dir.join("plan.json").exists());
    assert!(output_dir.join("assets.md").exists());
    assert!(output_dir.join("context.md").exists());
    assert!(output_dir.join("manifest.json").exists());

    let manifest = read_utf8_lossy(&manifest_output).unwrap();
    assert!(manifest.contains("\"schema\": \"hoi4skill.work_package_authoring_pack.v1\""));
    assert!(manifest.contains("\"state\": \"blocked_by_dependencies\""));
    assert!(manifest.contains("\"blocked_by\": [\"system_political_paths\""));
    assert!(manifest.contains("\"kind\": \"authoring_context\""));
    assert!(manifest.contains("check-work-package-boundary --mod-root"));
    assert!(manifest.contains("Do not write outside the allowed edit surface"));

    let context = read_utf8_lossy(&output_dir.join("context.md")).unwrap();
    assert!(context.contains("`hoi4skill.work_package_authoring_context.v1`"));
    assert!(context.contains("## Allowed Edit Surface"));
    assert!(context.contains("common/national_focus"));
    assert!(context.contains("## Identity Terms"));
    assert!(context.contains("`RUS`"));
    assert!(context.contains("work-package-handoff --mod-root"));
}

#[test]
fn work_package_claim_records_assignee_and_blocks_dependency_violations() {
    let root = unique_temp_dir("work-package-claim");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let claim_output = root.join("claim_country_rus.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
        "--output".to_string(),
        claim_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let claim = read_utf8_lossy(&claim_output).unwrap();
    assert!(claim.contains("\"schema\": \"hoi4skill.work_package_claim.v1\""));
    assert!(claim.contains("\"assignee\": \"codex-a\""));
    assert!(claim.contains("\"can_start\": true"));
    assert!(claim.contains("\"state\": \"ready_to_start\""));
    assert!(claim.contains("\"id\": \"country_rus\""));
    assert!(claim.contains("\"depends_on\": [\"system_black_monday\"]"));
    assert!(claim.contains("work-package-start-brief --mod-root"));
    assert!(claim.contains("Do not overwrite another active claim"));

    let duplicate = cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-b".to_string(),
        "--output".to_string(),
        claim_output.to_string_lossy().to_string(),
    ]);
    assert!(duplicate.is_err());
    assert!(duplicate
        .unwrap_err()
        .to_string()
        .contains("claim already exists"));

    let blocked = cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "region_europe".to_string(),
        "--assignee".to_string(),
        "codex-region".to_string(),
        "--output".to_string(),
        root.join("claim_region_europe.json")
            .to_string_lossy()
            .to_string(),
    ]);
    assert!(blocked.is_err());
    assert!(blocked
        .unwrap_err()
        .to_string()
        .contains("blocked by dependencies: country_rus"));
}

#[test]
fn work_package_release_claim_archives_active_claim_and_reopens_package() {
    let root = unique_temp_dir("work-package-release-claim");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let release_output = root.join("release_country_rus.json");
    let claims_output = root.join("claims_after_release.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();
    let active_claim = mod_root
        .join(".hoi4skill")
        .join("claims")
        .join("claim_country_rus.json");
    assert!(active_claim.exists());

    let missing_reason = cmd_work_package_release_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--released-by".to_string(),
        "codex-a".to_string(),
    ]);
    assert!(missing_reason.is_err());
    assert!(missing_reason
        .unwrap_err()
        .to_string()
        .contains("missing --reason"));

    let release_args = [
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--released-by".to_string(),
        "codex-a".to_string(),
        "--reason".to_string(),
        "handoff reassigned".to_string(),
        "--output".to_string(),
        release_output.to_string_lossy().to_string(),
    ];
    let original = fs::read(&active_claim).unwrap();
    let mut claim: serde_json::Value = serde_json::from_slice(&original).unwrap();
    claim["package"]["id"] = serde_json::json!("different_package");
    claim["evidence"] = serde_json::json!({"id":"country_rus"});
    fs::write(&active_claim, json::report_json(&claim)).unwrap();
    let mismatch = cmd_work_package_release_claim(&release_args)
        .unwrap_err()
        .to_string();
    assert!(mismatch.contains("does not belong to package"));
    assert!(active_claim.exists() && !release_output.exists());
    claim["package"]["id"] = serde_json::json!("country_rus");
    fs::write(&active_claim, serde_json::to_vec(&claim).unwrap()).unwrap();
    cmd_work_package_release_claim(&release_args).unwrap();

    assert!(!active_claim.exists());
    let release = read_utf8_lossy(&release_output).unwrap();
    assert!(release.contains("\"schema\": \"hoi4skill.work_package_claim_release.v1\""));
    assert!(release.contains("\"previous_assignee\": \"codex-a\""));
    assert!(release.contains("\"previous_state\": \"ready_to_start\""));
    assert!(release.contains("\"released_by\": \"codex-a\""));
    assert!(release.contains("\"reason\": \"handoff reassigned\""));
    assert!(release.contains("work-package-dispatch-board --mod-root"));
    assert!(release.contains("Do not treat release as package completion"));

    cmd_work_package_claims(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        claims_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let claims = read_utf8_lossy(&claims_output).unwrap();
    assert!(claims.contains("\"claimed_count\": 0"));
    assert!(claims.contains("\"unclaimed_count\": 3"));
    assert!(claims.contains("\"id\": \"country_rus\""));
    assert!(claims.contains("\"claim_status\": \"unclaimed\""));
    assert!(claims.contains("\"current_state\": \"ready_to_start\""));
}

#[test]
fn work_package_claims_summarizes_claimed_and_unclaimed_packages() {
    let root = unique_temp_dir("work-package-claims");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let claims_output = root.join("claims.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();

    cmd_work_package_claims(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        claims_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&claims_output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_claims.v1\""));
    assert!(json.contains("\"package_count\": 3"));
    assert!(json.contains("\"claimed_count\": 1"));
    assert!(json.contains("\"unclaimed_count\": 2"));
    assert!(json.contains("\"stale_or_blocked_count\": 0"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"claim_status\": \"claimed\""));
    assert!(json.contains("\"assignee\": \"codex-a\""));
    assert!(json.contains("\"current_state\": \"ready_to_start\""));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"claim_status\": \"unclaimed\""));
    assert!(json.contains("\"current_state\": \"blocked_by_dependencies\""));
    assert!(json.contains("work-package-start-briefs --mod-root"));
    assert!(json.contains("Do not dispatch unclaimed packages"));
}

#[test]
fn work_package_dispatch_board_renders_claims_for_human_coordination() {
    let root = unique_temp_dir("work-package-dispatch-board");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let board_output = root.join("dispatch_board.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();

    cmd_work_package_dispatch_board(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        board_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&board_output).unwrap();
    assert!(markdown.contains("# Work Package Dispatch Board: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.work_package_dispatch_board.v1`"));
    assert!(markdown.contains(
        "- packages: `1` claimed, `3` unclaimed, `0` blocked/stale, `1` ready-unclaimed"
    ));
    assert!(
        markdown.contains("| `country_rus` | `country` | codex-a | `claimed` | `ready_to_start` |")
    );
    assert!(markdown
        .contains("| `country_ger` | `country` | unassigned | `unclaimed` | `ready_to_start` |"));
    assert!(markdown.contains("| `region_europe` | `region` | unassigned | `unclaimed` | `blocked_by_dependencies` | country_rus, country_ger |"));
    assert!(markdown.contains("## Ready To Claim"));
    assert!(markdown.contains("work-package-claim --mod-root"));
    assert!(markdown.contains("work-package-dispatch-board --mod-root"));
    assert!(markdown
        .contains("Do not assign a package whose current state is `blocked_by_dependencies`"));
}

#[test]
fn large_mod_dispatch_gate_blocks_unclaimed_blocked_and_stale_claims() {
    let root = unique_temp_dir("large-mod-dispatch-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("dispatch_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "system_black_monday".to_string(),
        "--assignee".to_string(),
        "codex-system".to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "region_europe".to_string(),
        "--assignee".to_string(),
        "codex-region".to_string(),
        "--allow-blocked".to_string(),
    ])
    .unwrap();

    cmd_large_mod_dispatch_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_dispatch_gate.v1\""));
    assert!(json.contains("\"dispatchable\": false"));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"claim_count\": 3"));
    assert!(json.contains("\"ready_unclaimed_count\": 1"));
    assert!(json.contains("\"blocked_claim_count\": 1"));
    assert!(json.contains("\"stale_claim_count\": 1"));
    assert!(json.contains("\"blocking_count\": 3"));
    assert!(json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("\"dispatch_status\": \"ready_unclaimed\""));
    assert!(json.contains("\"ready_package_unclaimed\""));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"dispatch_status\": \"blocked_claim\""));
    assert!(json.contains("\"claimed_package_is_not_ready\""));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"dispatch_status\": \"stale_claim\""));
    assert!(json.contains("\"claim_exists_after_handoff\""));
    assert!(json.contains("work-package-dispatch-board --mod-root"));
    assert!(json.contains("work-package-release-claim --mod-root"));
    assert!(json.contains("Do not dispatch ready packages"));
}

#[test]
fn large_mod_evidence_pack_lists_release_and_package_artifacts() {
    let root = unique_temp_dir("large-mod-evidence-pack");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("evidence_pack.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
        (
            "changed_country_rus.txt",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
        ),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_country_rus.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_evidence_pack(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_evidence_pack.v1\""));
    assert!(json.contains("\"complete\": false"));
    assert!(json.contains("\"missing_count\": 28"));
    assert!(json.contains("\"needs_review_count\": 0"));
    assert!(json.contains("\"kind\": \"required_report\""));
    assert!(json.contains("\"path\": "));
    assert!(json.contains("ownership_map.json"));
    assert!(json.contains("\"kind\": \"package_changed\""));
    assert!(json.contains("\"kind\": \"package_handoff\""));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"package\": \"region_core_region\""));
    assert!(json.contains("\"status\": \"missing\""));
    assert!(json.contains("large-mod-evidence-pack --mod-root"));
    assert!(json.contains("large-mod-review-brief --mod-root"));
}

#[test]
fn large_mod_review_brief_summarizes_blockers_for_human_review() {
    let root = unique_temp_dir("large-mod-review-brief");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("review_brief.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
        ("changed_country_rus.txt", "events/rus_events.txt\n"),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_country_rus.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_review_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Large Mod Review Brief: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.large_mod_review_brief.v1`"));
    assert!(markdown.contains("- decision: `blocked`"));
    assert!(markdown.contains("- reports: `0` missing required, `0` needs review"));
    assert!(markdown.contains("Package `region_europe` blocked"));
    assert!(markdown.contains("| `mod_index.json` | `ok` |"));
    assert!(markdown.contains("| `country_rus` | RUS Country Content | `ready` |"));
    assert!(markdown.contains("| `region_europe` | europe Regional Integration | `blocked` |"));
    assert!(markdown.contains("large-mod-evidence-pack --mod-root"));
    assert!(markdown.contains("Do not approve while the decision is `blocked`"));
}

#[test]
fn large_mod_release_bundle_and_brief_collect_candidate_artifacts() {
    let root = unique_temp_dir("large-mod-release-bundle");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_bundle.json");
    let brief_output = root.join("release_brief.md");
    let bad_ci_output = root.join("release_bundle_bad_ci_schema.json");
    let bad_plan_output = root.join("release_bundle_bad_plan_schema.json");
    let context_contract_output = root.join("release_bundle_context_contract.json");
    let context_contract_brief_output = root.join("release_brief_context_contract.md");
    let repair_bundle_output = root.join("release_bundle_repair_bundle.json");
    let repair_bundle_brief_output = root.join("release_brief_repair_bundle.md");
    let custom_repair_bundle_output = root.join("release_bundle_custom_repair_bundle.json");
    let placeholder_plan_output = root.join("release_bundle_placeholder_plan.json");
    let placeholder_plan_brief_output = root.join("release_brief_placeholder_plan.md");
    let gfx_registration_output = root.join("release_bundle_gfx_registration.json");
    let gfx_registration_brief_output = root.join("release_brief_gfx_registration.md");
    let repair_context_output = root.join("release_bundle_repair_context.json");
    let repair_context_brief_output = root.join("release_brief_repair_context.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let packages = [
        "country_rus",
        "region_core_region",
        "system_political_paths",
        "system_economic_system",
        "system_regional_crisis",
    ];

    fs::create_dir_all(mod_root.join(".hoi4skill").join("merge_gates")).unwrap();
    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
        (
            "ci_plan.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ci_plan.v1\"\n}\n",
        ),
        (
            "dispatch_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dispatch_gate.v1\",\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "merge_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_merge_gate.v1\",\n  \"mergeable\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "review_queue.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_review_queue.v1\",\n  \"blocked_count\": 0\n}\n",
        ),
        (
            "risk_register.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_risk_register.v1\"\n}\n",
        ),
        (
            "evidence_pack.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_evidence_pack.v1\",\n  \"missing_count\": 0,\n  \"needs_review_count\": 0\n}\n",
        ),
        (
            "release_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_release_gate.v1\",\n  \"releasable\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "regression_plan.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_plan.v1\",\n  \"affected_packages\": [],\n  \"unassigned_count\": 0\n}\n",
        ),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "next_actions.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_next_actions.v1\"\n}\n",
        ),
        (
            "production_snapshot.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_production_snapshot.v1\",\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_plan.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_plan.v1\"\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("review_brief.md", "# Large Mod Review Brief\n"),
        ("production_brief.md", "# Large Mod Production Brief\n"),
        ("playtest_brief.md", "# Large Mod Playtest Brief\n"),
        ("regression_brief.md", "# Large Mod Regression Brief\n"),
        ("release_notes.md", "# Release Notes Draft\n"),
        ("dashboard.md", "# Large Mod Dashboard\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/merge_gates/manifest.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_merge_gates.v1\",\n  \"blocked_count\": 0\n}\n",
    )
    .unwrap();

    for package in packages {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            "events/rus_events.txt\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
    }

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_release_bundle.v1\""));
    assert!(json.contains("\"release_candidate\": true"));
    assert!(json.contains(&format!("\"package_count\": {}", packages.len())));
    assert!(json.contains("\"missing_required_count\": 0"));
    assert!(json.contains("\"needs_review_count\": 0"));
    assert!(json.contains("\"kind\": \"release_report\""));
    assert!(json.contains("\"kind\": \"package_merge_gates\""));
    assert!(json.contains("\"kind\": \"playtest_gate\""));
    assert!(json.contains("\"kind\": \"regression_gate\""));
    assert!(json.contains("\"kind\": \"regression_brief\""));
    assert!(json.contains("\"kind\": \"production_snapshot\""));
    assert!(json.contains("\"kind\": \"production_brief\""));
    assert!(json.contains("\"kind\": \"release_notes\""));
    assert!(json.contains("\"kind\": \"package_handoff\""));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"package\": \"region_core_region\""));
    assert!(json.contains("large-mod-release-bundle --mod-root"));
    assert!(json.contains("large-mod-release-brief --mod-root"));
    assert!(json.contains("Regenerate the release bundle after changing any package artifact"));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&brief_output).unwrap();
    assert!(markdown.contains("# Large Mod Release Brief: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.large_mod_release_brief.v1`"));
    assert!(markdown.contains("- decision: `release_candidate`"));
    assert!(markdown.contains("| `package_handoff` |"));
    assert!(markdown.contains("| `playtest_gate` |"));
    assert!(markdown.contains("| `regression_gate` |"));
    assert!(markdown.contains("| `production_snapshot` |"));
    assert!(markdown.contains("| `release_report` |"));
    assert!(markdown.contains("| `package_handoff` | `country_rus` | `present` |"));
    assert!(markdown.contains("large-mod-release-bundle --mod-root"));
    assert!(markdown.contains("Do not publish while the decision is `blocked`"));

    fs::write(
        mod_root.join(".hoi4skill/ci_plan.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_playtest_plan.v1\"\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        bad_ci_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let bad_ci_json = read_utf8_lossy(&bad_ci_output).unwrap();
    assert!(bad_ci_json.contains("\"release_candidate\": false"));
    assert!(bad_ci_json.contains("\"needs_review_count\": 1"));
    assert!(bad_ci_json.contains("ci_plan.json"));
    assert!(bad_ci_json.contains("\"schema=hoi4skill.large_mod_playtest_plan.v1\""));
    assert!(bad_ci_json.contains("\"schema_mismatch=expected:hoi4skill.large_mod_ci_plan.v1\""));

    fs::write(
        mod_root.join(".hoi4skill/ci_plan.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ci_plan.v1\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ci_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        bad_plan_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let bad_plan_json = read_utf8_lossy(&bad_plan_output).unwrap();
    assert!(bad_plan_json.contains("\"release_candidate\": false"));
    assert!(bad_plan_json.contains("\"needs_review_count\": 1"));
    assert!(bad_plan_json.contains("plan_country_rus.json"));
    assert!(bad_plan_json.contains("\"schema=hoi4skill.large_mod_ci_plan.v1\""));
    assert!(bad_plan_json
        .contains("\"schema_mismatch=expected:hoi4skill.generate_work_package_plan.v1\""));

    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.ai_context_contract.v1\",\n  \"write_gate_status\": \"BLOCKED\",\n  \"final_code_allowed_by_context\": false,\n  \"blocked_until_verified\": [\"missing dependency roots\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        context_contract_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context_contract_json = read_utf8_lossy(&context_contract_output).unwrap();
    assert!(context_contract_json.contains("\"release_candidate\": false"));
    assert!(context_contract_json.contains("\"needs_review_count\": 1"));
    assert!(context_contract_json.contains("ai_context_contract.json"));
    assert!(context_contract_json.contains("\"kind\": \"release_report\""));
    assert!(context_contract_json.contains("\"required\": true"));
    assert!(context_contract_json.contains("\"schema=hoi4skill.ai_context_contract.v1\""));
    assert!(context_contract_json.contains("\"final_code_allowed_by_context=false\""));
    assert!(context_contract_json.contains("\"blocked_until_verified=nonempty\""));
    assert!(context_contract_json.contains("\"review_required\""));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        context_contract_brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context_contract_brief = read_utf8_lossy(&context_contract_brief_output).unwrap();
    assert!(context_contract_brief.contains("- decision: `blocked`"));
    assert!(context_contract_brief.contains("Artifact needs review"));
    assert!(context_contract_brief.contains("ai_context_contract.json"));
    assert!(context_contract_brief.contains("final_code_allowed_by_context=false"));

    fs::remove_file(mod_root.join(".hoi4skill/ai_context_contract.json")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill/repair_bundle")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/repair_bundle/repair_bundle.json"),
        "{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": \"repair_prompt_ready\",\n  \"validation_ok\": false,\n  \"artifacts\": []\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_bundle_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_bundle_json = read_utf8_lossy(&repair_bundle_output).unwrap();
    assert!(repair_bundle_json.contains("\"release_candidate\": false"));
    assert!(repair_bundle_json.contains("\"needs_review_count\": 1"));
    assert!(repair_bundle_json.contains("repair_bundle.json"));
    assert!(repair_bundle_json.contains("\"schema=hoi4skill.ai_repair_bundle.v1\""));
    assert!(repair_bundle_json.contains("\"status=repair_prompt_ready\""));
    assert!(repair_bundle_json.contains("\"validation_ok=false\""));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_bundle_brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_bundle_brief = read_utf8_lossy(&repair_bundle_brief_output).unwrap();
    assert!(repair_bundle_brief.contains("- decision: `blocked`"));
    assert!(repair_bundle_brief.contains("repair_bundle.json"));
    assert!(repair_bundle_brief.contains("validation_ok=false"));

    fs::remove_dir_all(mod_root.join(".hoi4skill/repair_bundle")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill/repair_bundle_custom")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/repair_bundle_custom/repair_bundle.json"),
        "{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": \"repair_prompt_ready\",\n  \"validation_ok\": false,\n  \"artifacts\": []\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        custom_repair_bundle_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let custom_repair_bundle_json = read_utf8_lossy(&custom_repair_bundle_output).unwrap();
    assert!(custom_repair_bundle_json.contains("\"release_candidate\": false"));
    assert!(custom_repair_bundle_json.contains("\"needs_review_count\": 1"));
    assert!(custom_repair_bundle_json.contains("repair_bundle_custom"));
    assert!(custom_repair_bundle_json.contains("repair_bundle.json"));
    assert!(custom_repair_bundle_json.contains("\"status=repair_prompt_ready\""));
    assert!(custom_repair_bundle_json.contains("\"validation_ok=false\""));

    fs::remove_dir_all(mod_root.join(".hoi4skill/repair_bundle_custom")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/placeholder_plan.json"),
        "{\n  \"schema\": \"hoi4skill.author_placeholder_plan.v1\",\n  \"ok\": false,\n  \"status\": \"questions_required\",\n  \"question_count\": 1,\n  \"questions\": [\"请提供 GFX sprite 名\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        placeholder_plan_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let placeholder_plan_json = read_utf8_lossy(&placeholder_plan_output).unwrap();
    assert!(placeholder_plan_json.contains("\"release_candidate\": false"));
    assert!(placeholder_plan_json.contains("\"needs_review_count\": 1"));
    assert!(placeholder_plan_json.contains("placeholder_plan.json"));
    assert!(placeholder_plan_json.contains("\"schema=hoi4skill.author_placeholder_plan.v1\""));
    assert!(placeholder_plan_json.contains("\"status=questions_required\""));
    assert!(placeholder_plan_json.contains("\"question_count=1\""));
    assert!(placeholder_plan_json.contains("\"questions=nonempty\""));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        placeholder_plan_brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let placeholder_plan_brief = read_utf8_lossy(&placeholder_plan_brief_output).unwrap();
    assert!(placeholder_plan_brief.contains("- decision: `blocked`"));
    assert!(placeholder_plan_brief.contains("placeholder_plan.json"));
    assert!(placeholder_plan_brief.contains("questions=nonempty"));

    fs::remove_file(mod_root.join(".hoi4skill/placeholder_plan.json")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/gfx_registration_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.gfx_registration.v1\",\n  \"assets_skipped\": 1,\n  \"skipped_assets\": [{\"texturefile\": \"gfx/interface/goals/未命名图标.dds\", \"reason\": \"cannot translate image filename\", \"required_action\": \"ask user for semantic English filename or verified sprite\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gfx_registration_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let gfx_registration_json = read_utf8_lossy(&gfx_registration_output).unwrap();
    assert!(gfx_registration_json.contains("\"release_candidate\": false"));
    assert!(gfx_registration_json.contains("\"needs_review_count\": 1"));
    assert!(gfx_registration_json.contains("gfx_registration_country_rus.json"));
    assert!(gfx_registration_json.contains("\"schema=hoi4skill.gfx_registration.v1\""));
    assert!(gfx_registration_json.contains("\"assets_skipped=1\""));
    assert!(gfx_registration_json.contains("\"skipped_assets=nonempty\""));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gfx_registration_brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let gfx_registration_brief = read_utf8_lossy(&gfx_registration_brief_output).unwrap();
    assert!(gfx_registration_brief.contains("- decision: `blocked`"));
    assert!(gfx_registration_brief.contains("gfx_registration_country_rus.json"));
    assert!(gfx_registration_brief.contains("assets_skipped=1"));
    assert!(gfx_registration_brief.contains("skipped_assets=nonempty"));

    fs::remove_file(mod_root.join(".hoi4skill/gfx_registration_country_rus.json")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.validation_repair_context.v1\",\n  \"ok\": false,\n  \"status\": \"needs_repair\",\n  \"effective_errors\": 1,\n  \"repair_items\": [{\"category\": \"dynamic_modifier_misuse\", \"symbol\": \"CHI_made_in_china\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_bundle(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_context_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_context_json = read_utf8_lossy(&repair_context_output).unwrap();
    assert!(repair_context_json.contains("\"release_candidate\": false"));
    assert!(repair_context_json.contains("\"needs_review_count\": 1"));
    assert!(repair_context_json.contains("ai_repair_context.json"));
    assert!(repair_context_json.contains("\"schema=hoi4skill.validation_repair_context.v1\""));
    assert!(repair_context_json.contains("\"status=needs_repair\""));
    assert!(repair_context_json.contains("\"ok=false\""));
    assert!(repair_context_json.contains("\"effective_errors=1\""));
    assert!(repair_context_json.contains("\"repair_items=nonempty\""));

    cmd_large_mod_release_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_context_brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_context_brief = read_utf8_lossy(&repair_context_brief_output).unwrap();
    assert!(repair_context_brief.contains("- decision: `blocked`"));
    assert!(repair_context_brief.contains("ai_repair_context.json"));
    assert!(repair_context_brief.contains("status=needs_repair"));
}

#[test]
fn large_mod_playtest_plan_prioritizes_ready_handoff_packages() {
    let root = unique_temp_dir("large-mod-playtest-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("playtest_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("changed_country_rus.txt", "events/rus_events.txt\n"),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_country_rus.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_playtest_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_playtest_plan.v1\""));
    assert!(json.contains("\"package_count\": 3"));
    assert!(json.contains("\"ready_for_playtest_count\": 1"));
    assert!(json.contains("\"blocked_count\": 2"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"status\": \"ready_for_playtest\""));
    assert!(json.contains("\"country_selection_smoke\""));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"regional_integration_smoke\""));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"system_regression_smoke\""));
    assert!(json.contains("analyze-error-log --input <error.log>"));
    assert!(json.contains("large-mod-release-brief --mod-root"));
    assert!(json.contains("Do not schedule blocked packages for playtest"));
}

#[test]
fn large_mod_playtest_gate_blocks_missing_and_failing_reports() {
    let root = unique_temp_dir("large-mod-playtest-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("playtest_gate.json");
    let brief_output = root.join("playtest_brief.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for package in ["country_rus", "region_europe", "system_black_monday"] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            "events/test_events.txt\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/playtest_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": true,\n  \"validation_report\": \".hoi4skill/validation_country_rus.json\",\n  \"error_log_report\": \".hoi4skill/error_log_country_rus.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/playtest_system_black_monday.json"),
        "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": false,\n  \"error_count\": 1\n}\n",
    )
    .unwrap();

    cmd_large_mod_playtest_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_playtest_gate.v1\""));
    assert!(json.contains("\"playtest_complete\": false"));
    assert!(json.contains("\"passed_count\": 1"));
    assert!(json.contains("\"missing_report_count\": 1"));
    assert!(json.contains("\"needs_review_count\": 1"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"gate_status\": \"passed\""));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"missing_playtest_report\""));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"playtest_needs_review\""));
    assert!(json.contains("large-mod-playtest-plan --mod-root"));
    assert!(json.contains("Do not accept missing playtest reports"));

    cmd_large_mod_playtest_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&brief_output).unwrap();
    assert!(markdown.contains("# Large Mod Playtest Brief: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.large_mod_playtest_brief.v1`"));
    assert!(markdown.contains("- decision: `blocked`"));
    assert!(markdown.contains("region_europe: missing_playtest_report"));
    assert!(markdown.contains("system_black_monday: playtest_needs_review"));
    assert!(markdown.contains("| `country_rus` | `country` | `passed` |"));
    assert!(markdown.contains("large-mod-playtest-gate --mod-root"));
    assert!(markdown.contains("Do not approve playtest while the decision is `blocked`"));
}

#[test]
fn work_package_playtest_report_writes_gate_compatible_json() {
    let root = unique_temp_dir("work-package-playtest-report");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let gate_output = root.join("playtest_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for package in ["country_rus", "region_europe", "system_black_monday"] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            "events/test_events.txt\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
        cmd_work_package_playtest_report(&[
            "--mod-root".to_string(),
            mod_root.to_string_lossy().to_string(),
            "--package".to_string(),
            package.to_string(),
            "--result".to_string(),
            "passed".to_string(),
            "--summary".to_string(),
            format!("{package} smoke test passed"),
            "--tester".to_string(),
            "qa-a".to_string(),
            "--evidence".to_string(),
            format!("saves/{package}.hoi4"),
            "--validation-report".to_string(),
            format!(".hoi4skill/validation_{package}.json"),
            "--error-log-report".to_string(),
            format!(".hoi4skill/error_log_{package}.json"),
        ])
        .unwrap();
    }

    let report = read_utf8_lossy(&mod_root.join(".hoi4skill/playtest_country_rus.json")).unwrap();
    assert!(report.contains("\"schema\": \"hoi4skill.playtest_report.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"status\": \"ok\""));
    assert!(report.contains("\"finding_count\": 0"));
    assert!(report.contains("\"tester\": \"qa-a\""));
    assert!(report.contains("\"validation_report\": \".hoi4skill/validation_country_rus.json\""));
    assert!(report.contains("\"error_log_report\": \".hoi4skill/error_log_country_rus.json\""));
    assert!(report.contains("country_rus smoke test passed"));

    let contradictory = cmd_work_package_playtest_report(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--result".to_string(),
        "passed".to_string(),
        "--finding".to_string(),
        "unresolved issue".to_string(),
    ]);
    assert!(contradictory.is_err());
    assert!(contradictory
        .unwrap_err()
        .to_string()
        .contains("--finding requires --result needs_review"));

    cmd_large_mod_playtest_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let gate = read_utf8_lossy(&gate_output).unwrap();
    assert!(gate.contains("\"playtest_complete\": true"));
    assert!(gate.contains("\"passed_count\": 3"));
    assert!(gate.contains("\"missing_report_count\": 0"));
    assert!(gate.contains("\"needs_review_count\": 0"));
}

#[test]
fn large_mod_release_notes_draft_uses_package_evidence_only() {
    let root = unique_temp_dir("large-mod-release-notes");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_notes.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("changed_country_rus.txt", "events/rus_events.txt\n"),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_country_rus.md", "# Work Package Handoff\n"),
        (
            "playtest_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": true,\n  \"summary\": [\"country smoke passed\"]\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_release_notes(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Release Notes Draft: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.large_mod_release_notes.v1`"));
    assert!(markdown.contains("- status: `draft_requires_human_review`"));
    assert!(markdown.contains("This draft is generated from package metadata"));
    assert!(markdown.contains("## Country Packages"));
    assert!(markdown.contains("`country_rus`: RUS Country Content"));
    assert!(markdown.contains("playtest: `ok`"));
    assert!(markdown.contains("schema=hoi4skill.playtest_report.v1"));
    assert!(markdown.contains("Do not describe unimplemented gameplay"));
    assert!(markdown.contains("large-mod-release-notes --mod-root"));
}

#[test]
fn generate_work_package_dry_run_outputs_safe_execution_plan() {
    let root = unique_temp_dir("generate-work-package");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("package_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, German Empire\nregions: europe\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    let blocked = cmd_generate_work_package(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
    ]);
    assert!(blocked.is_err());
    assert!(blocked
        .unwrap_err()
        .to_string()
        .contains("generate-work-package is dry-run only"));

    cmd_generate_work_package(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dry-run".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.generate_work_package_plan.v1\""));
    assert!(json.contains("\"dry_run\": true"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"tag\": \"RUS\""));
    assert!(json.contains("\"namespace\": \"tgc_rus\""));
    assert!(json.contains("hoi4skill build-mod-index"));
    assert!(json.contains("hoi4skill feature-context"));
    assert!(json.contains("hoi4skill reserve-id"));
    assert!(json.contains("hoi4skill loc-audit"));
    assert!(json.contains("hoi4skill gfx-audit"));
    assert!(json.contains("\"code_authoring_contract\""));
    assert!(json.contains("\"schema\": \"hoi4skill.code_authoring_contract.v1\""));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("hoi4skill code-catalog"));
    assert!(json.contains("hoi4skill compile-intent"));
    assert!(json.contains("raw Clausewitz blocks not produced by Rust writers"));
    assert!(json.contains("code index category"));
    assert!(json.contains("hoi4skill apply-focus-layout"));
    assert!(json.contains("hoi4skill apply-feature-cards"));
    assert!(json.contains("hoi4skill apply-event-cards"));
    assert!(json.contains("country tags, country history, state history"));
    assert!(json.contains("strict-code-index"));
}

#[test]
fn run_work_package_writes_guarded_authoring_run_manifest() {
    let root = unique_temp_dir("run-work-package");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run");
    let output = root.join("run_manifest.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--request".to_string(),
        "写俄国国策、事件链、决议、民族精神、动态修正和本地化".to_string(),
        "--game-root".to_string(),
        "C:\\Games\\Hearts of Iron IV".to_string(),
        "--changed-file".to_string(),
        ".hoi4skill/changed_country_rus.txt".to_string(),
        "--style-mod".to_string(),
        "M:\\style_mod".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_run.v1\""));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"can_author\": false"));
    assert!(json.contains("\"state\": \"blocked_by_dependencies\""));
    assert!(json.contains("\"system_political_paths\""));
    assert!(json.contains("\"style_mods\": [\"M:\\\\style_mod\"]"));
    assert!(json.contains("\"input_templates\""));
    assert!(json.contains("style_context.md"));
    assert!(json.contains("focus_layout.txt"));
    assert!(json.contains("event_cards.txt"));
    assert!(json.contains("feature_cards.txt"));
    assert!(json.contains("intent.txt"));
    assert!(json.contains("dynamic_modifier_intent.txt"));
    assert!(json.contains("localisation_placeholders.txt"));
    assert!(json.contains("translated_l_simp_chinese.yml"));
    assert!(json.contains("\"final_code_allowed\": false"));
    assert!(json.contains("\"requires_strict_code_index\": true"));
    assert!(json.contains("\"style_context\""));
    assert!(json.contains("\"national_focus\""));
    assert!(json.contains("\"event_chain\""));
    assert!(json.contains("\"decisions\""));
    assert!(json.contains("\"national_spirits\""));
    assert!(json.contains("\"dynamic_modifiers\""));
    assert!(json.contains("\"localisation\""));
    assert!(json.contains("apply-focus-layout"));
    assert!(json.contains("apply-event-cards"));
    assert!(json.contains("apply-feature-cards"));
    assert!(json.contains("compile-intent"));
    assert!(json.contains("author-intent"));
    assert!(json.contains("author-intent --input"));
    assert!(json.contains("work-package-style-context"));
    assert!(json.contains("--style-mod M:\\\\style_mod"));
    assert!(json.contains("plan-dynamic-modifier-change"));
    assert!(json.contains("author-placeholder-plan"));
    assert!(json.contains("translate-localisation"));
    assert!(json.contains("--input"));
    assert!(json.contains("--translated-input"));
    assert!(json.contains("check-text-alignment"));
    assert!(json.contains("large-mod-capability-audit"));
    assert!(json.contains("large-mod-release-gate"));
    assert!(json.contains("/.hoi4skill/author_intent_country_rus.json"));
    assert!(json.contains("/.hoi4skill/apply_focus_country_rus.json"));
    assert!(json.contains("/.hoi4skill/apply_events_country_rus.json"));
    assert!(json.contains("/.hoi4skill/apply_features_country_rus.json"));
    assert!(json.contains("/.hoi4skill/release_gate.json"));
    assert!(!json.contains("--output .hoi4skill/"));
    assert!(!json.contains("--report .hoi4skill/"));
    assert!(!json.contains("--markdown-output .hoi4skill/"));
    assert!(json.contains("\"kind\": \"style_context\""));
    assert!(json.contains("dynamic modifier intent is routed"));
    assert!(json.contains("ask the user instead of inventing it"));
    assert!(json.contains("\"writer\": \"author-intent\""));
    assert!(json.contains("\"writer\": \"work-package-style-context\""));
    assert!(output_dir.join("authoring").join("start.md").exists());
    assert!(output_dir.join("authoring").join("plan.json").exists());
    assert!(output_dir.join("authoring").join("context.md").exists());
    assert!(output_dir.join("authoring").join("manifest.json").exists());
    assert!(output_dir.join("inputs").join("style_context.md").exists());
    assert!(output_dir.join("inputs").join("focus_layout.txt").exists());
    assert!(output_dir.join("inputs").join("event_cards.txt").exists());
    assert!(output_dir.join("inputs").join("feature_cards.txt").exists());
    assert!(output_dir.join("inputs").join("intent.txt").exists());
    assert!(output_dir
        .join("inputs")
        .join("dynamic_modifier_intent.txt")
        .exists());
    assert!(output_dir
        .join("inputs")
        .join("localisation_placeholders.txt")
        .exists());
    let feature_template =
        read_utf8_lossy(&output_dir.join("inputs").join("feature_cards.txt")).unwrap();
    let authoring_context =
        read_utf8_lossy(&output_dir.join("authoring").join("context.md")).unwrap();
    assert!(feature_template.contains("决议："));
    assert!(feature_template.contains("民族精神："));
    assert!(authoring_context.contains("## Style Context"));
    assert!(authoring_context.contains("work-package-style-context --style-mod"));
}

#[test]
fn run_work_package_execute_writes_repair_bundle_when_blocked() {
    let root = unique_temp_dir("run-work-package-execute-blocked");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run");
    let game_root = root.join("Hearts of Iron IV");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::create_dir_all(game_root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(game_root.join("events")).unwrap();
    fs::create_dir_all(game_root.join("common").join("ideas")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("national_focus").join("tst.txt"),
        "focus_tree = {\n id = tst_tree\n country = { factor = 0 modifier = { add = 10 tag = TST } }\n focus = {\n  id = TST_repair_focus\n  icon = GFX_goal_generic_political_pressure\n  x = 0\n  y = 0\n  cost = 10\n  completion_reward = { add_stability = 0.05 }\n }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("events").join("tst_events.txt"),
        "add_namespace = tst\ncountry_event = {\n id = tst.1\n title = tst.1.t\n desc = tst.1.d\n is_triggered_only = yes\n option = { name = tst.1.a add_stability = 0.05 }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("ideas").join("tst_ideas.txt"),
        "ideas = {\n country = {\n  TST_repair_spirit = {\n   picture = generic_political_reform\n   modifier = { stability_factor = 0.05 }\n  }\n }\n}\n",
    )
    .unwrap();

    let result = cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--request".to_string(),
        "写俄国国策、事件链、决议、民族精神、动态修正和本地化".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--execute".to_string(),
    ]);
    let err = result.unwrap_err().to_string();
    assert!(err.contains("work package run failed"));
    assert!(err.contains("repair_bundle_country_rus"));

    let execution_report = read_utf8_lossy(&output_dir.join("execution_report.json")).unwrap();
    assert!(execution_report.contains("\"schema\": \"hoi4skill.work_package_run_execution.v1\""));
    assert!(execution_report.contains("\"status\": \"failed\""));
    assert!(execution_report.contains("dependency_gate"));
    assert!(execution_report.contains("blocked"));
    assert!(execution_report.contains("system_political_paths"));

    let repair_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_rus");
    let repair_bundle = read_utf8_lossy(&repair_dir.join("repair_bundle.json")).unwrap();
    assert!(repair_bundle.contains("\"schema\": \"hoi4skill.ai_repair_bundle.v1\""));
    assert!(repair_bundle.contains("\"status\": \"repair_prompt_ready\""));
    assert!(repair_bundle.contains("\"validation_ok\": false"));
    assert!(repair_bundle.contains("\"source\": \"run-work-package\""));
    assert!(repair_bundle.contains("\"retrieval_status\": \"ok\""));
    assert!(repair_bundle.contains("retrieved_code_context.md"));
    assert!(repair_bundle.contains("retrieved_code_context.json"));
    assert!(repair_bundle.contains("input_repair_prompt.md"));
    let retrieved_markdown =
        read_utf8_lossy(&repair_dir.join("retrieved_code_context.md")).unwrap();
    assert!(retrieved_markdown.contains("hoi4skill.work_package_retrieved_repair_context.v1"));
    assert!(retrieved_markdown.contains("add_stability"));
    assert!(retrieved_markdown.contains("Related Indexed Symbols"));
    assert!(retrieved_markdown
        .contains("if no matching symbol or example exists, stop and ask for evidence"));
    let retrieved_json = read_utf8_lossy(&repair_dir.join("retrieved_code_context.json")).unwrap();
    assert!(retrieved_json.contains("\"status\": \"ok\""));
    assert!(retrieved_json.contains("\"related_symbols\""));
    assert!(retrieved_json.contains("\"examples\""));
    let failed_output = read_utf8_lossy(&repair_dir.join("failed_output.md")).unwrap();
    assert!(failed_output.contains("hoi4skill.work_package_run_failed_output.v1"));
    assert!(failed_output.contains("package is blocked by dependency package"));
    let repair_prompt = read_utf8_lossy(&repair_dir.join("repair_prompt.md")).unwrap();
    assert!(repair_prompt.contains("hoi4skill.ai_repair_prompt.v1"));
    assert!(repair_prompt.contains("hoi4skill.work_package_run_failed_output.v1"));
    assert!(repair_prompt.contains("hoi4skill.work_package_retrieved_repair_context.v1"));
    let input_repair_prompt = read_utf8_lossy(&repair_dir.join("input_repair_prompt.md")).unwrap();
    assert!(input_repair_prompt.contains("hoi4skill.work_package_input_repair_prompt.v1"));
    assert!(input_repair_prompt.contains("hoi4skill-input:focus_layout"));
    assert!(input_repair_prompt.contains("hoi4skill-input:event_cards"));
    assert!(input_repair_prompt.contains("hoi4skill-input:dynamic_modifier_intent"));
    assert!(input_repair_prompt.contains("apply-work-package-repair"));
    assert!(input_repair_prompt.contains("Do not output diffs, final Clausewitz files"));
}

#[test]
fn run_work_package_execute_routes_author_intent_before_legacy_writers() {
    let root = unique_temp_dir("run-work-package-author-intent-step");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run");
    let game_root = root.join("Hearts of Iron IV");
    let style_mod = root.join("style_mod");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## country_event\n",
    )
    .unwrap();
    fs::create_dir_all(style_mod.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(style_mod.join("common").join("ideas")).unwrap();
    fs::create_dir_all(style_mod.join("events")).unwrap();
    fs::create_dir_all(style_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        style_mod
            .join("common")
            .join("national_focus")
            .join("style_focus.txt"),
        "focus_tree = { id = style_tree focus = { id = STY_opening } }\n",
    )
    .unwrap();
    fs::write(
        style_mod
            .join("common")
            .join("ideas")
            .join("style_ideas.txt"),
        "ideas = { country = { STY_unrest_idea = { picture = generic_political_reform modifier = { stability_factor = -0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        style_mod.join("events").join("style_events.txt"),
        "add_namespace = sty\ncountry_event = { id = sty.1 title = sty.1.t desc = sty.1.d is_triggered_only = yes option = { name = sty.1.a } }\n",
    )
    .unwrap();
    fs::write(
        style_mod
            .join("localisation")
            .join("simp_chinese")
            .join("style_l_simp_chinese.yml"),
        "l_simp_chinese:\n STY_opening:0 \"整顿旧秩序\"\n STY_opening_desc:0 \"旧制度留下的裂缝已经扩展到国家机器的每一个角落，新的会议必须先把路线、纪律与基层组织重新拧紧。\"\n STY_unrest_idea:0 \"旧秩序的裂缝\"\n STY_unrest_idea_desc:0 \"地方网络仍在暗处牵制中央命令，改革的每一步都要穿过旧关系的回声。\"\n sty.1.t:0 \"来自地方的报告\"\n sty.1.d:0 \"会议桌上的电报一封接一封送来，干部们第一次意识到，整顿并不是口号，而是决定国家能否继续运转的现实问题。\"\n sty.1.a:0 \"继续会议\"\n",
    )
    .unwrap();

    cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style_mod.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--allow-blocked".to_string(),
        "--allow-failure".to_string(),
    ])
    .unwrap();

    let execution_report = read_utf8_lossy(&output_dir.join("execution_report.json")).unwrap();
    let author_report =
        read_utf8_lossy(&output_dir.join("execution").join("author_intent.json")).unwrap();
    let input_repair_prompt = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("repair_bundle_country_rus")
            .join("input_repair_prompt.md"),
    )
    .unwrap();
    let repair_bundle = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("repair_bundle_country_rus")
            .join("repair_bundle.json"),
    )
    .unwrap();

    assert!(execution_report.contains("\"name\": \"author_intent\""));
    assert!(execution_report.contains("\"name\": \"style_context\""));
    assert!(execution_report.contains("\"command\": \"hoi4skill work-package-style-context"));
    assert!(execution_report.contains("\"command\": \"hoi4skill author-intent"));
    assert!(execution_report.contains("\"status\": \"failed\""));
    let style_context =
        read_utf8_lossy(&output_dir.join("inputs").join("style_context.md")).unwrap();
    assert!(style_context.contains("hoi4skill.work_package_style_context.v1"));
    assert!(style_context.contains("matched_focuses: `1`"));
    assert!(style_context.contains("matched_ideas: `1`"));
    assert!(style_context.contains("matched_events: `1`"));
    assert!(!style_context.contains("旧制度留下的裂缝已经扩展"));
    assert!(input_repair_prompt.contains("## Style Context"));
    assert!(input_repair_prompt.contains("hoi4skill.work_package_style_context.v1"));
    assert!(input_repair_prompt.contains("matched_focuses: `1`"));
    assert!(input_repair_prompt.contains("Do not copy source prose"));
    assert!(!input_repair_prompt.contains("旧制度留下的裂缝已经扩展"));
    assert!(author_report.contains("\"schema\": \"hoi4skill.author_intent_plan.v1\""));
    assert!(author_report.contains("\"ready_to_execute\": false"));
    assert!(repair_bundle.contains("\"schema\": \"hoi4skill.ai_repair_bundle.v1\""));
    assert!(repair_bundle.contains("\"source\": \"run-work-package\""));
}

#[test]
fn large_mod_capability_audit_verifies_six_lanes_and_style_context() {
    let root = unique_temp_dir("large-mod-capability-audit");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let style_mod = root.join("style_mod");
    let audit_output = root.join("capability_audit.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n",
    )
    .unwrap();
    fs::create_dir_all(style_mod.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(style_mod.join("common").join("ideas")).unwrap();
    fs::create_dir_all(style_mod.join("events")).unwrap();
    fs::create_dir_all(style_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        style_mod
            .join("common")
            .join("national_focus")
            .join("style_focus.txt"),
        "focus_tree = { id = style_tree focus = { id = STY_opening } }\n",
    )
    .unwrap();
    fs::write(
        style_mod.join("common").join("ideas").join("style_ideas.txt"),
        "ideas = { country = { STY_unrest_idea = { picture = generic_political_reform modifier = { stability_factor = -0.05 } } } }\n",
    )
    .unwrap();
    fs::write(
        style_mod.join("events").join("style_events.txt"),
        "add_namespace = sty\ncountry_event = { id = sty.1 title = sty.1.t desc = sty.1.d is_triggered_only = yes option = { name = sty.1.a } }\n",
    )
    .unwrap();
    fs::write(
        style_mod
            .join("localisation")
            .join("simp_chinese")
            .join("style_l_simp_chinese.yml"),
        "l_simp_chinese:\n STY_opening:0 \"整顿旧秩序\"\n STY_opening_desc:0 \"旧制度留下的裂缝已经扩展到国家机器的每一个角落，新的会议必须先把路线、纪律与基层组织重新拧紧。\"\n STY_unrest_idea:0 \"旧秩序的裂缝\"\n STY_unrest_idea_desc:0 \"地方网络仍在暗处牵制中央命令，改革的每一步都要穿过旧关系的回声。\"\n sty.1.t:0 \"来自地方的报告\"\n sty.1.d:0 \"清晨的会场外已经聚满代表，电报、报告与口号交织在一起，所有人都明白这场会议将改变国家的方向。\"\n sty.1.a:0 \"继续会议\"\n",
    )
    .unwrap();

    cmd_run_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style_mod.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--allow-blocked".to_string(),
        "--allow-failure".to_string(),
    ])
    .unwrap();
    cmd_large_mod_capability_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--require-style-context".to_string(),
        "--output".to_string(),
        audit_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let audit = read_utf8_lossy(&audit_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(audit.contains("\"schema\": \"hoi4skill.large_mod_capability_audit.v1\""));
    assert!(audit.contains("\"status\": \"toolchain_ready\""));
    assert!(audit.contains("\"toolchain_ready\": true"));
    assert!(audit.contains("\"production_ready\": false"));
    assert!(audit.contains("\"required_content_lanes\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]"));
    assert!(audit.contains("\"id\": \"national_focus\""));
    assert!(audit.contains("\"id\": \"event_chain\""));
    assert!(audit.contains("\"id\": \"decisions\""));
    assert!(audit.contains("\"id\": \"national_spirits\""));
    assert!(audit.contains("\"id\": \"dynamic_modifiers\""));
    assert!(audit.contains("\"id\": \"localisation\""));
    assert!(audit.contains("\"capability_ok_count\": 6"));
    assert!(audit.contains("\"kind\": \"generated_profile\""));
    assert!(audit.contains("blocked_by_dependency:system_political_paths"));
    assert!(audit.contains("run-work-package"));
    assert!(audit.contains("work-package-playtest-report"));
}

#[test]
fn core_capability_audit_reports_p0_phase_baseline() {
    let root = unique_temp_dir("core-capability-audit");
    let report = root.join("phase_report.json");
    let markdown = root.join("phase_report.md");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P0".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.core_capability_audit.v1\""));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"phase_filter\": \"P0\""));
    assert!(json.contains("\"command\": \"core-capability-audit\""));
    assert!(json.contains("\"command\": \"validate --strict-code-index\""));
    assert!(md.contains("HOI4Skill Core Capability Phase Report"));
    assert!(md.contains("ready_for_next_phase: `yes`"));
}

#[test]
fn p61_overall_core_audit_reports_system_matrix_and_phase_registration() {
    let root = unique_temp_dir("overall-core-audit");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    for dir in [
        "common/national_focus",
        "common/ideas",
        "common/decisions",
        "common/scripted_guis",
        "events",
        "localisation",
        "interface",
        "gfx",
        "history/states",
    ] {
        fs::create_dir_all(target.join(dir)).unwrap();
    }
    fs::create_dir_all(game.join("common")).unwrap();
    fs::create_dir_all(parent.join("common/on_actions")).unwrap();
    let report = root.join("overall_core.json");
    let markdown = root.join("overall_core.md");
    let p61 = root.join("p61.json");

    cmd_overall_core_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P61".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p61.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    let p61_json = read_utf8_lossy(&p61).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.overall_core_audit.v1\""));
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"system\": \"author_compiler\""));
    assert!(json.contains("\"system\": \"weak_ai_regression\""));
    assert!(json.contains("\"partial_systems\""));
    assert!(json.contains("target_has:common/national_focus"));
    assert!(md.contains("HOI4Skill Overall Core Audit"));
    assert!(md.contains("author_compiler"));
    assert!(p61_json.contains("\"phase_filter\": \"P61\""));
    assert!(p61_json.contains("\"command\": \"overall-core-audit\""));
}

#[test]
fn p62_author_compiler_plan_splits_mixed_request_into_lanes() {
    let root = unique_temp_dir("author-compiler-plan");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common")).unwrap();
    fs::create_dir_all(target.join("common/national_focus")).unwrap();
    fs::create_dir_all(parent.join("common")).unwrap();
    let report = root.join("author_compiler.json");
    let p62 = root.join("p62.json");
    let text = "中国国策：没收资本家\n效果：增加民族精神：资本家的反抗：稳定度 -10%\n事件文案：【红色：【中共旗子】中华人民共和国】宣布成立\nGUI：添加成立按钮\n开局：王明在台上，红军部署江西省份";

    cmd_author_compiler_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--text".to_string(),
        text.to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P62".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p62.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p62_json = read_utf8_lossy(&p62).unwrap();
    let blocked = cmd_author_compiler_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--text".to_string(),
        "completion_reward = { add_political_power = 50 }".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.author_compiler_plan.v1\""));
    assert!(json.contains("\"direct_write\": false"));
    assert!(json.contains("\"lane\": \"focus\""));
    assert!(json.contains("\"lane\": \"idea\""));
    assert!(json.contains("\"lane\": \"event\""));
    assert!(json.contains("\"lane\": \"gui\""));
    assert!(json.contains("\"lane\": \"history\""));
    assert!(json.contains("\"lane\": \"oob\""));
    assert!(json.contains("\"lane\": \"map\""));
    assert!(json.contains("\"lane\": \"asset\""));
    assert!(json.contains("\"lane\": \"localisation\""));
    assert!(json.contains("Resolve bracket placeholders"));
    assert!(json.contains("common/national_focus/generated_focus.txt"));
    assert!(blocked.contains("raw Clausewitz block"));
    assert!(p62_json.contains("\"phase_filter\": \"P62\""));
    assert!(p62_json.contains("\"command\": \"author-compiler-plan\""));
}

#[test]
fn p101_author_compiler_plan_accepts_multi_source_text_and_image_assets() {
    let root = unique_temp_dir("p101-author-compiler-multi-source");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common")).unwrap();
    fs::create_dir_all(target.join("common/national_focus")).unwrap();
    fs::create_dir_all(parent.join("common")).unwrap();
    let image = root.join("flag.png");
    fs::write(&image, b"not-a-real-image-plan-only").unwrap();
    let report = root.join("author_compiler_p101.json");
    let phase = root.join("p101.json");

    cmd_author_compiler_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策效果：添加民族精神 伟大的中国共产党 效果：政治点数+5%".to_string(),
        "--image".to_string(),
        image.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P101".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"p101_contract\": \"unified_author_compiler_entry\""));
    assert!(json.contains("\"source_items\""));
    assert!(json.contains("\"kind\": \"plain_text\""));
    assert!(json.contains("\"kind\": \"image_asset\""));
    assert!(json.contains("\"lane_hint\": \"asset\""));
    assert!(json.contains("\"lane\": \"focus\""));
    assert!(json.contains("\"lane\": \"idea\""));
    assert!(json.contains("\"lane\": \"asset\""));
    assert!(json.contains("\"transaction_graph\""));
    assert!(json.contains("AI may only provide structured intent"));
    assert!(phase_json.contains("\"phase_filter\": \"P101\""));
    assert!(phase_json.contains("\"command\": \"author-compiler-plan\""));
}

#[test]
fn p63_stale_plan_gate_blocks_changed_knowledge_and_missing_changed_files() {
    let root = unique_temp_dir("stale-plan-gate");
    let plan = root.join("transaction.json");
    let clean_kb = root.join("kb_clean.json");
    let stale_kb = root.join("kb_stale.json");
    let report = root.join("stale_gate.json");
    let p63 = root.join("p63.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.mod_transaction_plan.v1\",\n  \"changed_files\": [\"events/generated_events.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &clean_kb,
        "{\n  \"schema\": \"hoi4skill.knowledge_base_refresh.v1\",\n  \"files\": [{\"cache_key\": \"target_mod:events/a.txt\", \"hash\": \"a\", \"change\": \"unchanged\"}]\n}\n",
    )
    .unwrap();
    fs::write(
        &stale_kb,
        "{\n  \"schema\": \"hoi4skill.knowledge_base_refresh.v1\",\n  \"files\": [{\"cache_key\": \"dependency_mod:events/a.txt\", \"hash\": \"b\", \"change\": \"changed\"}]\n}\n",
    )
    .unwrap();

    cmd_stale_plan_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--knowledge".to_string(),
        clean_kb.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let stale_err = cmd_stale_plan_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--knowledge".to_string(),
        stale_kb.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let no_files = root.join("no_files.json");
    fs::write(&no_files, "{\"schema\":\"x\"}").unwrap();
    let no_files_err = cmd_stale_plan_gate(&[
        "--input".to_string(),
        no_files.to_string_lossy().to_string(),
        "--knowledge".to_string(),
        clean_kb.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P63".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p63.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p63_json = read_utf8_lossy(&p63).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.stale_plan_gate.v1\""));
    assert!(json.contains("\"status\": \"plan_fresh\""));
    assert!(json.contains("events/generated_events.txt"));
    assert!(stale_err.contains("changed/stale source evidence"));
    assert!(no_files_err.contains("no changed_files"));
    assert!(p63_json.contains("\"phase_filter\": \"P63\""));
    assert!(p63_json.contains("\"command\": \"stale-plan-gate\""));
    assert!(p63_json.contains("\"command\": \"knowledge-delta-refresh\""));
}

#[test]
fn p64_scope_container_contract_reports_containers_and_typo_sample() {
    let root = unique_temp_dir("scope-container-contract");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game.join("documentation/modifiers_documentation.md"),
        "## political_power_gain\n## stability_factor\n## state_resource_oil\n## mio_cost_reduction\n## equipment_bonus_factor\n## research_speed_factor\n",
    )
    .unwrap();
    let report = root.join("scope_contract.json");
    let p64 = root.join("p64.json");

    cmd_scope_container_contract(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P64".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p64.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p64_json = read_utf8_lossy(&p64).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.scope_container_contract.v1\""));
    assert!(json.contains("\"container\": \"national_spirit\""));
    assert!(json.contains("\"container\": \"mio\""));
    assert!(json.contains("\"container\": \"map_history\""));
    assert!(json.contains("\"unregistered_typo_samples\": [\"political_p_gain\"]"));
    assert!(json.contains("\"modifier_count\": 6"));
    assert!(p64_json.contains("\"phase_filter\": \"P64\""));
    assert!(p64_json.contains("\"command\": \"scope-container-contract\""));
}

#[test]
fn p103_scope_contract_publishes_iterator_and_wrong_container_insurance() {
    let root = unique_temp_dir("p103-scope-container-contract");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game.join("documentation/modifiers_documentation.md"),
        "## political_power_gain\n## stability_factor\n## state_resource_oil\n## mio_cost_reduction\n## equipment_bonus_factor\n",
    )
    .unwrap();
    let report = root.join("scope_contract_p103.json");
    let phase = root.join("p103.json");

    cmd_scope_container_contract(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P103".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"scope_stack_model\""));
    assert!(json.contains("\"token\": \"ROOT\""));
    assert!(json.contains("\"token\": \"PREV\""));
    assert!(json.contains("\"token\": \"FROM\""));
    assert!(json.contains("\"conditional_effect_contract\""));
    assert!(json.contains("iterator = { limit = { triggers } scoped_effects }"));
    assert!(json.contains("\"wrong_container_samples\""));
    assert!(json.contains("\"symbol\": \"mio_cost_reduction\""));
    assert!(json.contains("\"symbol\": \"state_resource_oil\""));
    assert!(json.contains("\"error\": \"unknown_modifier\""));
    assert!(json.contains("unregistered modifiers, effects, triggers"));
    assert!(phase_json.contains("\"phase_filter\": \"P103\""));
    assert!(phase_json.contains("\"command\": \"scope-container-contract\""));
}

#[test]
fn p65_writer_readiness_gate_requires_registered_writer_policy_and_apply_flags() {
    let root = unique_temp_dir("writer-readiness-gate");
    fs::create_dir_all(&root).unwrap();
    let direct_plan = root.join("direct_plan.json");
    let review_plan = root.join("review_plan.json");
    let report = root.join("writer_gate.json");
    let p65 = root.join("p65.json");
    fs::write(
        &direct_plan,
        "{\n  \"schema\": \"hoi4skill.author_compiler_plan.v1\",\n  \"changed_files\": [\"common/national_focus/generated_focus.txt\", \"events/generated_events.txt\"],\n  \"operations\": [{\"system\": \"focus\"}, {\"system\": \"event\"}]\n}\n",
    )
    .unwrap();
    fs::write(
        &review_plan,
        "{\n  \"schema\": \"hoi4skill.author_compiler_plan.v1\",\n  \"changed_files\": [\"history/units/generated_oob.txt\"],\n  \"operations\": [{\"system\": \"oob\"}]\n}\n",
    )
    .unwrap();

    cmd_writer_readiness_gate(&[
        "--input".to_string(),
        direct_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let blocked = cmd_writer_readiness_gate(&[
        "--input".to_string(),
        review_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_writer_readiness_gate(&[
        "--input".to_string(),
        review_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--allow-review-pack".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P65".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p65.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p65_json = read_utf8_lossy(&p65).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.writer_readiness_gate.v1\""));
    assert!(json.contains("\"status\": \"writer_ready\""));
    assert!(json.contains("\"system\": \"focus\""));
    assert!(json.contains("\"system\": \"event\""));
    assert!(json.contains("validate --strict-code-index"));
    assert!(blocked.contains("review_pack_writer"));
    assert!(p65_json.contains("\"phase_filter\": \"P65\""));
    assert!(p65_json.contains("\"command\": \"writer-readiness-gate\""));
}

#[test]
fn p66_history_startdate_gate_requires_transaction_and_unit_taxonomy() {
    let root = unique_temp_dir("history-startdate-gate");
    fs::create_dir_all(&root).unwrap();
    let plan = root.join("history_transaction.json");
    let taxonomy = root.join("unit_taxonomy.json");
    let report = root.join("history_startdate_gate.json");
    let p66 = root.join("p66.json");
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.history_transaction_plan.v1\",\n  \"ok\": true,\n  \"tag\": \"PRC\",\n  \"enemy_tag\": \"CHI\",\n  \"technology_year\": 1936,\n  \"state\": {\"id\": 601},\n  \"leader_matches\": [{\"id\": \"PRC_wang_ming\"}],\n  \"oob\": {\"id\": \"PRC_1936\"},\n  \"war_template\": \"history/diplomacy/war.txt\",\n  \"technologies\": [\"infantry_weapons\"],\n  \"components\": [{\"component\": \"country_history\", \"status\": \"ready\"}, {\"component\": \"state_history\", \"status\": \"ready\"}, {\"component\": \"oob\", \"status\": \"ready\"}, {\"component\": \"diplomacy\", \"status\": \"ready\"}],\n  \"planned_files\": [\"history/countries/PRC.txt\", \"history/states/601.txt\", \"history/units/PRC_1936.txt\", \"history/diplomacy/prc_chi.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &taxonomy,
        "{\n  \"schema\": \"hoi4skill.unit_taxonomy.v1\",\n  \"entries\": [{\"id\": \"infantry\", \"class\": \"line_battalion\"}]\n}\n",
    )
    .unwrap();

    cmd_history_startdate_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--taxonomy".to_string(),
        taxonomy.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_taxonomy = cmd_history_startdate_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P66".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p66.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p66_json = read_utf8_lossy(&p66).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.history_startdate_gate.v1\""));
    assert!(json.contains("\"status\": \"history_startdate_ready\""));
    assert!(json.contains("history/countries/PRC.txt"));
    assert!(missing_taxonomy.contains("missing --taxonomy"));
    assert!(p66_json.contains("\"phase_filter\": \"P66\""));
    assert!(p66_json.contains("\"command\": \"history-startdate-gate\""));
}

#[test]
fn common_coverage_audit_reports_actual_common_dirs_and_blocks_uncovered_target_dirs() {
    let root = unique_temp_dir("common-coverage-audit");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    for dir in [
        "national_focus",
        "ideas",
        "decisions",
        "scripted_effects",
        "scripted_triggers",
        "scripted_guis",
        "dynamic_modifiers",
        "technologies",
        "bookmarks",
        "achievements",
    ] {
        fs::create_dir_all(game.join("common").join(dir)).unwrap();
    }
    fs::create_dir_all(target.join("common").join("achievements")).unwrap();
    fs::create_dir_all(parent.join("common").join("on_actions")).unwrap();
    let report = root.join("common_coverage.json");

    cmd_common_coverage_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let failed = cmd_common_coverage_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let p16 = root.join("p16.json");
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P16".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p16.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p16_json = read_utf8_lossy(&p16).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.common_coverage_audit.v1\""));
    assert!(json.contains("\"status\": \"common_coverage_blocked\""));
    assert!(json.contains("\"dir\": \"national_focus\""));
    assert!(json.contains("\"coverage_level\": \"writer\""));
    assert!(json.contains("\"dir\": \"achievements\""));
    assert!(json.contains("\"coverage_level\": \"none\""));
    assert!(json.contains("\"target_has\": true"));
    assert!(json.contains("\"parent_has\": true"));
    assert!(failed.contains("common/achievements"));
    assert!(p16_json.contains("\"phase_filter\": \"P16\""));
    assert!(p16_json.contains("\"command\": \"common-coverage-audit\""));
}

#[test]
fn p22_common_release_gate_summarizes_used_common_dirs_and_repair_entries() {
    let root = unique_temp_dir("common-release-gate");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    for dir in [
        "national_focus",
        "profile_backgrounds",
        "achievements",
        "scripted_guis",
    ] {
        fs::create_dir_all(game.join("common").join(dir)).unwrap();
    }
    fs::create_dir_all(target.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(target.join("common").join("profile_backgrounds")).unwrap();
    fs::create_dir_all(target.join("common").join("achievements")).unwrap();
    fs::create_dir_all(parent.join("common").join("achievements")).unwrap();
    let report = root.join("common_release_gate.json");
    let p22 = root.join("p22.json");

    cmd_common_release_gate(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P22".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p22.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let p22_json = read_utf8_lossy(&p22).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.common_release_gate.v1\""));
    assert!(json.contains("\"status\": \"common_release_gate_passed\""));
    assert!(json.contains("\"dir\": \"national_focus\""));
    assert!(json.contains("\"severity\": \"ok\""));
    assert!(json.contains("\"dir\": \"achievements\""));
    assert!(json.contains("\"severity\": \"warning\""));
    assert!(json.contains("\"dir\": \"profile_backgrounds\""));
    assert!(json.contains("\"severity\": \"cosmetic_risk\""));
    assert!(json.contains("parent_mod_uses_same_common_dir_review_override_risk"));
    assert!(json.contains("validate"));
    assert!(json.contains("runtime-error-regression"));
    assert!(json.contains("playable-acceptance-gate"));
    assert!(json.contains("prepare-edit-context --path common/achievements"));
    assert!(p22_json.contains("\"phase_filter\": \"P22\""));
    assert!(p22_json.contains("\"command\": \"common-release-gate\""));
}

#[test]
fn on_action_insert_plan_requires_registered_on_action_and_event() {
    let root = unique_temp_dir("on-action-insert-plan");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("common").join("on_actions")).unwrap();
    fs::create_dir_all(target.join("events")).unwrap();
    fs::write(
        game.join("common")
            .join("on_actions")
            .join("00_on_actions.txt"),
        "on_actions = {\n\ton_startup = {\n\t\teffect = { }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("events").join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = {\n\tid = chi.1\n\ttitle = chi.1.t\n}\n",
    )
    .unwrap();
    let report = root.join("on_action_insert.json");

    cmd_on_action_insert_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--on-action".to_string(),
        "on_startup".to_string(),
        "--event".to_string(),
        "chi.1".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let failed = cmd_on_action_insert_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--on-action".to_string(),
        "on_startup".to_string(),
        "--event".to_string(),
        "chi.404".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&report).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.on_action_insert_plan.v1\""));
    assert!(json.contains("\"status\": \"on_action_insert_plan_ready\""));
    assert!(json.contains("country_event = { id = chi.1 }"));
    assert!(json.contains("common/on_actions/00_on_actions.txt"));
    assert!(json.contains("\"event_matches\""));
    assert!(failed.contains("event `chi.404` is not registered"));
}

#[test]
fn common_definition_plan_blocks_duplicates_and_plans_new_common_symbols() {
    let root = unique_temp_dir("common-definition-plan");
    let target = root.join("target_mod");
    fs::create_dir_all(target.join("common").join("opinion_modifiers")).unwrap();
    fs::write(
        target
            .join("common")
            .join("opinion_modifiers")
            .join("chi_opinion.txt"),
        "CHI_old_friend = {\n\tvalue = 25\n}\n",
    )
    .unwrap();
    let ready = root.join("ready.json");
    let p17 = root.join("p17.json");

    cmd_opinion_modifier_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--modifier".to_string(),
        "CHI_new_friend".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        ready.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P17".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p17.to_string_lossy().to_string(),
    ])
    .unwrap();
    let failed = cmd_opinion_modifier_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--modifier".to_string(),
        "CHI_old_friend".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let json = read_utf8_lossy(&ready).unwrap();
    let p17_json = read_utf8_lossy(&p17).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.common_definition_plan.v1\""));
    assert!(json.contains("\"command\": \"opinion-modifier-plan\""));
    assert!(json.contains("\"status\": \"common_definition_plan_ready\""));
    assert!(json.contains("common/opinion_modifiers/chi_new_friend_opinion_modifiers.txt"));
    assert!(p17_json.contains("\"phase_filter\": \"P17\""));
    assert!(p17_json.contains("\"command\": \"on-action-insert-plan\""));
    assert!(p17_json.contains("\"command\": \"opinion-modifier-plan\""));
    assert!(failed.contains("opinion_modifiers `CHI_old_friend` already exists"));
}

#[test]
fn p73_common_writer_plan_and_apply_gate_wrap_high_value_common_systems() {
    let root = unique_temp_dir("p73-common-writer");
    let target = root.join("target_mod");
    fs::create_dir_all(target.join("common").join("opinion_modifiers")).unwrap();
    let plan = root.join("common_writer.json");
    let apply = root.join("common_writer_apply.json");
    let phase = root.join("p73.json");
    cmd_common_writer_plan(&[
        "--system".to_string(),
        "opinion_modifiers".to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--id".to_string(),
        "CHI_new_friend".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_common_writer_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        root.join("apply").to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P73".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.common_definition_plan.v1\""));
    assert!(plan_json.contains("\"changed_files\""));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.common_writer_apply.v1\""));
    assert!(apply_json.contains("\"status\": \"common_writer_review_pack_ready\""));
    assert!(apply_json.contains("\"atomic\": true"));
    assert!(phase_json.contains("\"phase_filter\": \"P73\""));
    assert!(phase_json.contains("\"command\": \"common-writer-plan\""));
    assert!(phase_json.contains("\"command\": \"common-writer-apply\""));
}

#[test]
fn p74_to_p80_phase_audit_and_weak_ai_suite_are_registered() {
    let root = unique_temp_dir("p74-p80-phase-audit");
    let target = root.join("target_mod");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let weak = root.join("weak_ai.json");
    cmd_weak_ai_regression_suite(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        weak.to_string_lossy().to_string(),
    ])
    .unwrap();
    let mut phase_jsons = Vec::new();
    for phase_id in ["P74", "P75", "P76", "P77", "P78", "P79", "P80"] {
        let phase = root.join(format!("{phase_id}.json"));
        cmd_core_capability_audit(&[
            "--phase".to_string(),
            phase_id.to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            phase.to_string_lossy().to_string(),
        ])
        .unwrap();
        phase_jsons.push(read_utf8_lossy(&phase).unwrap());
    }
    let weak_json = read_utf8_lossy(&weak).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(weak_json.contains("\"schema\": \"hoi4skill.weak_ai_regression_suite.v1\""));
    assert!(weak_json.contains("\"case_count\": 10"));
    assert!(weak_json.contains("unknown_modifier_typo"));
    assert!(phase_jsons
        .iter()
        .any(|json| json.contains("\"phase_filter\": \"P74\"")));
    assert!(phase_jsons
        .iter()
        .any(|json| json.contains("map-release-gate")));
    assert!(phase_jsons
        .iter()
        .any(|json| json.contains("\"phase_filter\": \"P80\"")));
    assert!(phase_jsons
        .iter()
        .any(|json| json.contains("weak-ai-regression-suite")));
}

#[test]
fn p81_core_ir_contract_registers_shared_ir_boundary() {
    let root = unique_temp_dir("p81-core-ir-contract");
    fs::create_dir_all(&root).unwrap();
    let contract = root.join("core_ir_contract.json");
    let phase = root.join("p81.json");

    cmd_core_ir_contract(&[
        "--output".to_string(),
        contract.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P81".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let contract_json = read_utf8_lossy(&contract).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(contract_json.contains("\"schema\": \"hoi4skill.core_ir_contract.v1\""));
    assert!(contract_json.contains("\"status\": \"core_ir_contract_ready\""));
    assert!(contract_json.contains("\"name\": \"AuthorIntent\""));
    assert!(contract_json.contains("\"name\": \"ModTransaction\""));
    assert!(contract_json.contains("\"name\": \"Operation\""));
    assert!(contract_json.contains("\"name\": \"ScopeContract\""));
    assert!(contract_json.contains("\"name\": \"RuntimeEvidence\""));
    assert!(contract_json.contains("\"name\": \"ReleaseManifest\""));
    assert!(contract_json.contains("\"operation_id\""));
    assert!(contract_json.contains("\"rollback_record\""));
    assert!(contract_json.contains("\"prewrite_evidence_ready\""));
    assert!(contract_json.contains("\"playable_ready\""));
    assert!(contract_json.contains("prewrite_evidence_ready must not be treated as playable_ready"));
    assert!(phase_json.contains("\"phase_filter\": \"P81\""));
    assert!(phase_json.contains("\"command\": \"core-ir-contract\""));
    assert!(phase_json.contains("\"evidence\": \"hoi4skill-cli/src/core_ir.rs\""));
}

#[test]
fn p82_evidence_db_audit_tracks_local_layers_hashes_and_changed_entries() {
    let root = unique_temp_dir("p82-evidence-db-audit");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common/national_focus")).unwrap();
    fs::create_dir_all(target.join("common/ideas")).unwrap();
    fs::create_dir_all(target.join("map")).unwrap();
    fs::create_dir_all(parent.join("events")).unwrap();
    fs::write(
        game.join("common/national_focus/test_focus.txt"),
        "focus_tree = { id = test_tree focus = { id = TEST_focus } }\n",
    )
    .unwrap();
    fs::write(
        target.join("common/ideas/test_ideas.txt"),
        "ideas = { country = { TEST_idea = { modifier = { stability_factor = 0.1 } } } }\n",
    )
    .unwrap();
    fs::write(target.join("map/definition.csv"), "1;1;2;3;land;false\n").unwrap();
    fs::write(
        parent.join("events/test_events.txt"),
        "add_namespace = test\ncountry_event = { id = test.1 }\n",
    )
    .unwrap();
    let previous = root.join("kb.json");
    let audit = root.join("evidence_db.json");
    let phase = root.join("p82.json");

    cmd_knowledge_base_refresh(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--output".to_string(),
        previous.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        target.join("common/ideas/test_ideas.txt"),
        "ideas = { country = { TEST_idea = { modifier = { stability_factor = 0.2 } } } }\n",
    )
    .unwrap();
    cmd_evidence_db_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--previous".to_string(),
        previous.to_string_lossy().to_string(),
        "--output".to_string(),
        audit.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P82".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let audit_json = read_utf8_lossy(&audit).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(audit_json.contains("\"schema\": \"hoi4skill.evidence_db_audit.v1\""));
    assert!(audit_json.contains("\"status\": \"evidence_db_ready\""));
    assert!(audit_json.contains("\"local_evidence_only\": true"));
    assert!(audit_json.contains("\"stores_source_code\": false"));
    assert!(audit_json.contains("\"layer\": \"game\""));
    assert!(audit_json.contains("\"layer\": \"target_mod\""));
    assert!(audit_json.contains("\"layer\": \"dependency_mod\""));
    assert!(audit_json.contains("\"changed_count\": 1"));
    assert!(audit_json.contains("target_mod:common/ideas/test_ideas.txt"));
    assert!(audit_json.contains("\"id\": \"focus\""));
    assert!(audit_json.contains("\"id\": \"event\""));
    assert!(audit_json.contains("\"id\": \"idea\""));
    assert!(audit_json.contains("\"id\": \"province\""));
    assert!(audit_json.contains("\"id\": \"national_focus\""));
    assert!(audit_json.contains("\"id\": \"event_chain\""));
    assert!(audit_json.contains("\"id\": \"national_spirit\""));
    assert!(audit_json.contains("do not store or ship source code snippets"));
    assert!(phase_json.contains("\"phase_filter\": \"P82\""));
    assert!(phase_json.contains("\"command\": \"evidence-db-audit\""));
    assert!(phase_json.contains("\"command\": \"knowledge-delta-refresh + stale-plan-gate\""));
}

#[test]
fn p102_knowledge_compatibility_plan_uses_incremental_changed_lanes() {
    let root = unique_temp_dir("p102-knowledge-compatibility-plan");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common/national_focus")).unwrap();
    fs::create_dir_all(target.join("common/ideas")).unwrap();
    fs::create_dir_all(parent.join("events")).unwrap();
    fs::write(
        game.join("common/national_focus/test_focus.txt"),
        "focus_tree = { id = test_tree focus = { id = TEST_focus } }\n",
    )
    .unwrap();
    fs::write(
        target.join("common/ideas/test_ideas.txt"),
        "ideas = { country = { TEST_idea = { modifier = { stability_factor = 0.1 } } } }\n",
    )
    .unwrap();
    fs::write(
        parent.join("events/test_events.txt"),
        "add_namespace = test\ncountry_event = { id = test.1 }\n",
    )
    .unwrap();
    let manifest = root.join("appmanifest_394360.acf");
    fs::write(&manifest, "\"appid\" \"394360\"\n\"StateFlags\" \"4\"\n").unwrap();
    let previous = root.join("kb.json");
    let report = root.join("compatibility_plan.json");
    let phase = root.join("p102.json");

    cmd_knowledge_base_refresh(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--output".to_string(),
        previous.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        parent.join("events/test_events.txt"),
        "add_namespace = test\ncountry_event = { id = test.2 }\n",
    )
    .unwrap();
    cmd_knowledge_compatibility_plan(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--previous".to_string(),
        previous.to_string_lossy().to_string(),
        "--manifest".to_string(),
        manifest.to_string_lossy().to_string(),
        "--steamdb-game-updated-at".to_string(),
        "2026-07-02T00:00:00Z".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P102".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.knowledge_compatibility_plan.v1\""));
    assert!(json.contains("\"status\": \"incremental_refresh_required\""));
    assert!(json.contains("\"refresh_mode\": \"incremental\""));
    assert!(json.contains("\"full_rebuild_required\": false"));
    assert!(json.contains("dependency_mod:events/test_events.txt"));
    assert!(json.contains("\"affected_lanes\": [\"event\"]"));
    assert!(json.contains("\"manifest_count\": 1"));
    assert!(json.contains("\"external_update_hints\""));
    assert!(json.contains("do not rebuild unchanged cache_key entries"));
    assert!(phase_json.contains("\"phase_filter\": \"P102\""));
    assert!(phase_json.contains("\"command\": \"knowledge-compatibility-plan\""));
}

#[test]
fn p91_common_writer_registry_catalogs_long_tail_contracts_and_plan_routes() {
    let root = unique_temp_dir("p91-common-writer-registry");
    let game = root.join("game");
    let target = root.join("target_mod");
    let parent = root.join("parent_mod");
    fs::create_dir_all(game.join("common/scripted_effects")).unwrap();
    fs::create_dir_all(parent.join("common/military_industrial_organization/organizations"))
        .unwrap();
    fs::create_dir_all(target.join("common/characters")).unwrap();
    fs::write(
        game.join("common/scripted_effects/demo_effects.txt"),
        "demo_effect = { set_variable = { x = 1 } }\n",
    )
    .unwrap();
    fs::write(
        parent
            .join("common/military_industrial_organization/organizations")
            .join("demo_mio.txt"),
        "demo_mio = { }\n",
    )
    .unwrap();
    fs::write(
        target.join("common/characters/demo_character.txt"),
        "characters = { demo_character = { } }\n",
    )
    .unwrap();
    let registry = root.join("common_writer_registry.json");
    let mio_plan = root.join("mio_plan.json");
    let phase = root.join("p91.json");

    cmd_common_writer_registry(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        registry.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_common_writer_plan(&[
        "--system".to_string(),
        "mio".to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--mio".to_string(),
        "new_mio".to_string(),
        "--output".to_string(),
        mio_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P91".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let registry_json = read_utf8_lossy(&registry).unwrap();
    let mio_json = read_utf8_lossy(&mio_plan).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(registry_json.contains("\"schema\": \"hoi4skill.common_writer_registry.v1\""));
    assert!(registry_json.contains("\"status\": \"common_writer_registry_ready\""));
    assert!(registry_json.contains("\"system\": \"scripted_effects\""));
    assert!(registry_json.contains("\"system\": \"military_industrial_organization\""));
    assert!(registry_json
        .contains("\"allowed_containers\": [\"common/military_industrial_organization\"]"));
    assert!(registry_json.contains("\"required_scope\": \"mio\""));
    assert!(registry_json
        .contains("\"symbol_kinds\": [\"mio\", \"mio_policy\", \"mio_trait\", \"modifier\"]"));
    assert!(registry_json.contains("parent:1_txt_files"));
    assert!(registry_json.contains("target:1_txt_files"));
    assert!(registry_json.contains("registry stores writer contracts and source-layer observations, not game or parent-mod source code"));
    assert!(mio_json.contains("\"schema\": \"hoi4skill.common_definition_plan.v1\""));
    assert!(mio_json.contains("\"common_dir\": \"military_industrial_organization\""));
    assert!(mio_json.contains("MIO content must stay in MIO containers"));
    assert!(phase_json.contains("\"phase_filter\": \"P91\""));
    assert!(phase_json.contains("\"command\": \"common-writer-registry\""));
    assert!(phase_json.contains("\"command\": \"common-writer-plan\""));
}

#[test]
fn p98_semantic_repair_search_classifies_unknown_modifier_from_local_index() {
    let root = unique_temp_dir("p98-semantic-repair-search");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game.join("documentation/modifiers_documentation.md"),
        "# Modifiers\n\n## political_power_gain\n\n## stability_factor\n",
    )
    .unwrap();
    let report = root.join("semantic_repair.json");
    let phase = root.join("p98.json");

    cmd_semantic_repair_search(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--kind".to_string(),
        "modifier".to_string(),
        "--symbol".to_string(),
        "political_p_gain".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P98".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.semantic_repair_search.v1\""));
    assert!(json.contains("\"status\": \"semantic_repair_candidates_ready\""));
    assert!(json.contains("\"error_type\": \"unknown_modifier\""));
    assert!(json.contains("\"symbol\": \"political_p_gain\""));
    assert!(json.contains("\"symbol\": \"political_power_gain\""));
    assert!(json.contains("\"source\": \"local_code_index\""));
    assert!(json.contains("\"local_index_only\": true"));
    assert!(json.contains("\"stores_source_code\": false"));
    assert!(json.contains("AI must choose from candidates or structured CLI plans"));
    assert!(phase_json.contains("\"phase_filter\": \"P98\""));
    assert!(phase_json.contains("\"command\": \"semantic-repair-search\""));
    assert!(
        phase_json.contains("\"command\": \"weak-ai-regression-suite + validate-repair-context\"")
    );
}

#[test]
fn p92_scenario_compiler_phase_registers_history_transaction_entrypoint() {
    let root = unique_temp_dir("p92-scenario-compiler-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p92.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P92".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P92\""));
    assert!(phase_json.contains("\"command\": \"scenario-compiler-plan\""));
    assert!(phase_json.contains("\"command\": \"history-startdate-gate\""));
    assert!(phase_json.contains("tag/state/leader/OOB/technology/diplomacy"));
}

#[test]
fn p18_system_pack_plan_outputs_graph_and_apply_writes_transactional_skeletons() {
    let root = unique_temp_dir("p18-system-pack");
    let target = root.join("target_mod");
    let game = root.join("game");
    fs::create_dir_all(target.join("common").join("ai_strategy")).unwrap();
    fs::create_dir_all(game.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(game.join("common").join("technologies")).unwrap();
    fs::write(
        target.join("common").join("ai_strategy").join("chi_ai.txt"),
        "ai_strategy = { type = declare_war id = CHI value = 100 }\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("national_focus")
            .join("chi_focus.txt"),
        "focus_tree = { id = chi_tree focus = { id = CHI_unify_china } }\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("technologies")
            .join("infantry.txt"),
        "technologies = { infantry_weapons = { } }\n",
    )
    .unwrap();
    let plan = root.join("ai_pack.json");
    let apply = root.join("ai_pack_apply.json");
    let applied = root.join("ai_pack_applied.json");
    let p18 = root.join("p18.json");

    cmd_ai_behavior_system_pack_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--prefix".to_string(),
        "CHI_ai".to_string(),
        "--focus".to_string(),
        "CHI_unify_china".to_string(),
        "--technology".to_string(),
        "infantry_weapons".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_ref = cmd_ai_behavior_system_pack_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--focus".to_string(),
        "CHI_missing_focus".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let apply_gate_err = cmd_system_pack_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_system_pack_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        applied.to_string_lossy().to_string(),
    ])
    .unwrap();
    let collision = cmd_system_pack_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P18".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p18.to_string_lossy().to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let applied_json = read_utf8_lossy(&applied).unwrap();
    let p18_json = read_utf8_lossy(&p18).unwrap();
    let skeleton = read_utf8_lossy(
        &target
            .join("common")
            .join("ai_focuses")
            .join("chi_ai_ai_focuses.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"schema\": \"hoi4skill.system_pack_plan.v1\""));
    assert!(plan_json.contains("\"pack\": \"ai_behavior\""));
    assert!(plan_json.contains("\"dependency_graph\""));
    assert!(plan_json.contains("ai focuses -> focus ids"));
    assert!(plan_json.contains("\"template_evidence\""));
    assert!(plan_json.contains("\"runtime_checks\""));
    assert!(missing_ref.contains("unindexed package references: focus:CHI_missing_focus"));
    assert!(apply_gate_err.contains("system-pack-apply requires --execute"));
    assert!(apply_gate_err.contains("system-pack-apply requires --final-check"));
    assert!(apply_json.contains("\"transaction\": \"not_started_no_files_changed\""));
    assert!(applied_json.contains("\"status\": \"system_pack_applied\""));
    assert!(applied_json.contains("\"transaction\": \"committed_schema_skeleton_files\""));
    assert!(applied_json.contains("chi_ai_ai_focuses.txt"));
    assert!(skeleton.contains("pack = ai_behavior"));
    assert!(skeleton.contains("role = focus preference"));
    assert!(collision.contains("transaction target already exists and will not be overwritten"));
    assert!(p18_json.contains("\"phase_filter\": \"P18\""));
    assert!(p18_json.contains("\"status\": \"ready\""));
    assert!(p18_json.contains("\"command\": \"system-pack-plan\""));
    assert!(p18_json.contains("\"command\": \"system-pack-apply\""));
}

#[test]
fn p19_country_setup_plan_requires_explicit_authorization_and_checks_collisions() {
    let root = unique_temp_dir("p19-country-setup");
    let target = root.join("target_mod");
    let game = root.join("game");
    fs::create_dir_all(target.join("gfx").join("flags").join("medium")).unwrap();
    fs::create_dir_all(target.join("gfx").join("flags").join("small")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game.join("common").join("countries")).unwrap();
    fs::create_dir_all(game.join("history").join("countries")).unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("countries")
            .join("CHI - China.txt"),
        "color = { 1 2 3 }\n",
    )
    .unwrap();
    fs::write(
        game.join("history")
            .join("countries")
            .join("CHI - China.txt"),
        "capital = 9843\n",
    )
    .unwrap();
    for relative in [
        "gfx/flags/ABC.tga",
        "gfx/flags/medium/ABC.tga",
        "gfx/flags/small/ABC.tga",
    ] {
        fs::write(target.join(relative), b"fake").unwrap();
    }
    let new_plan = root.join("abc_country.json");
    let reuse_plan = root.join("chi_reuse.json");
    let apply = root.join("abc_country_apply.json");
    let p19 = root.join("p19.json");

    let no_auth = cmd_country_setup_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--tag".to_string(),
        "ABC".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_country_setup_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "ABC".to_string(),
        "--create-new-tag".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        new_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_country_setup_apply(&[
        "--input".to_string(),
        new_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--capital".to_string(),
        "123".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let apply_collision = cmd_country_setup_apply(&[
        "--input".to_string(),
        new_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--capital".to_string(),
        "123".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_country_setup_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--reuse-existing".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        reuse_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let reuse_apply = cmd_country_setup_apply(&[
        "--input".to_string(),
        reuse_plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let collision = cmd_country_setup_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--create-new-tag".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P19".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p19.to_string_lossy().to_string(),
    ])
    .unwrap();

    let new_json = read_utf8_lossy(&new_plan).unwrap();
    let reuse_json = read_utf8_lossy(&reuse_plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let p19_json = read_utf8_lossy(&p19).unwrap();
    let tag_file = read_utf8_lossy(
        &target
            .join("common")
            .join("country_tags")
            .join("zzz_hoi4skill_ABC.txt"),
    )
    .unwrap();
    let history_file = read_utf8_lossy(
        &target
            .join("history")
            .join("countries")
            .join("ABC - Generated.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(no_auth.contains("explicit --create-new-tag or --reuse-existing"));
    assert!(new_json.contains("\"schema\": \"hoi4skill.country_setup_plan.v1\""));
    assert!(new_json.contains("\"status\": \"country_setup_plan_ready\""));
    assert!(new_json.contains("create common/country_tags entry"));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.country_setup_apply.v1\""));
    assert!(apply_json.contains("\"status\": \"country_setup_applied\""));
    assert!(apply_json.contains("\"transaction\": \"committed_country_skeleton_files\""));
    assert!(tag_file.contains("ABC = \"countries/ABC - Generated.txt\""));
    assert!(history_file.contains("capital = 123"));
    assert!(reuse_json.contains("forbid writes to common/country_tags"));
    assert!(reuse_apply.contains("reuse-existing plans must not write"));
    assert!(
        apply_collision.contains("transaction target already exists and will not be overwritten")
    );
    assert!(collision.contains("tag `CHI` already exists"));
    assert!(p19_json.contains("\"phase_filter\": \"P19\""));
    assert!(p19_json.contains("\"status\": \"ready\""));
    assert!(p19_json.contains("\"command\": \"country-setup-plan\""));
    assert!(p19_json.contains("\"command\": \"country-setup-apply\""));
}

#[test]
fn p20_ai_behavior_audit_validates_refs_routes_and_ai_chance() {
    let root = unique_temp_dir("p20-ai-behavior");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(game.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game.join("common").join("units").join("equipment")).unwrap();
    fs::create_dir_all(game.join("common").join("wargoals")).unwrap();
    fs::create_dir_all(game.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(target.join("events")).unwrap();
    fs::write(
        game.join("common")
            .join("national_focus")
            .join("chi_focus.txt"),
        "focus_tree = { id = chi_tree focus = { id = CHI_a } focus = { id = CHI_b } focus = { id = CHI_unify_china } }\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("technologies")
            .join("infantry.txt"),
        "technologies = { infantry_weapons = { } }\n",
    )
    .unwrap();
    fs::write(
        game.join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = { infantry_equipment = { type = infantry } }\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("wargoals").join("00_wargoals.txt"),
        "wargoal_types = { annex_everything = { } }\n",
    )
    .unwrap();
    fs::write(
        game.join("common").join("country_tags").join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        target.join("events").join("chi_events.txt"),
        "country_event = { id = chi.1 option = { name = chi.1.a ai_chance = 75 } }\n",
    )
    .unwrap();
    let report = root.join("ai_behavior.json");
    let apply = root.join("ai_behavior_apply.json");
    let p20 = root.join("p20.json");

    cmd_ai_behavior_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--focus".to_string(),
        "CHI_unify_china".to_string(),
        "--technology".to_string(),
        "infantry_weapons".to_string(),
        "--equipment".to_string(),
        "infantry_equipment".to_string(),
        "--wargoal-type".to_string(),
        "annex_everything".to_string(),
        "--target-tag".to_string(),
        "CHI".to_string(),
        "--target-filter".to_string(),
        "is_chinese_tag".to_string(),
        "--strategy-type".to_string(),
        "declare_war".to_string(),
        "--player-route".to_string(),
        "CHI_a".to_string(),
        "--ai-route".to_string(),
        "CHI_b".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ai_behavior_apply(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--prefix".to_string(),
        "CHI_ai".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let apply_collision = cmd_ai_behavior_apply(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--prefix".to_string(),
        "CHI_ai".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing = cmd_ai_behavior_audit(&[
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--focus".to_string(),
        "CHI_missing".to_string(),
        "--target-tag".to_string(),
        "CHI".to_string(),
        "--player-route".to_string(),
        "CHI_a".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P20".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p20.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let p20_json = read_utf8_lossy(&p20).unwrap();
    let ai_focuses = read_utf8_lossy(
        &target
            .join("common")
            .join("ai_focuses")
            .join("chi_ai_ai_focuses.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.ai_behavior_audit.v1\""));
    assert!(json.contains("\"status\": \"ai_behavior_audit_ready\""));
    assert!(json.contains("player_only:CHI_a"));
    assert!(json.contains("ai_only:CHI_b"));
    assert!(json.contains("\"ai_chance_count\": 1"));
    assert!(json.contains("route-blocker-audit"));
    assert!(json.contains("runtime-error-regression"));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.ai_behavior_apply.v1\""));
    assert!(apply_json.contains("\"status\": \"ai_behavior_applied\""));
    assert!(apply_json.contains("\"transaction\": \"committed_ai_behavior_skeleton_files\""));
    assert!(ai_focuses.contains("indexed_focuses = CHI_unify_china"));
    assert!(
        apply_collision.contains("transaction target already exists and will not be overwritten")
    );
    assert!(missing.contains("focus `CHI_missing` is not indexed"));
    assert!(missing.contains("do not hard-code a fixed tag shortcut"));
    assert!(p20_json.contains("\"phase_filter\": \"P20\""));
    assert!(p20_json.contains("\"status\": \"ready\""));
    assert!(p20_json.contains("\"command\": \"ai-behavior-audit\""));
    assert!(p20_json.contains("\"command\": \"ai-behavior-apply\""));
}

#[test]
fn p21_ui_cosmetic_common_plan_checks_assets_sprites_and_template_todos() {
    let root = unique_temp_dir("p21-ui-cosmetic");
    let game = root.join("game");
    let target = root.join("target_mod");
    fs::create_dir_all(game.join("common").join("profile_backgrounds")).unwrap();
    fs::create_dir_all(game.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface").join("profile")).unwrap();
    fs::write(
        game.join("common")
            .join("profile_backgrounds")
            .join("00_backgrounds.txt"),
        "profile_background = { id = bg_sample sprite = GFX_bg_china }\n",
    )
    .unwrap();
    fs::write(
        game.join("interface").join("profile_assets.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_bg_china\" texturefile = \"gfx/interface/profile/bg_china.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("profile")
            .join("bg_china.dds"),
        b"fake-dds",
    )
    .unwrap();
    let report = root.join("ui_cosmetic.json");
    let apply = root.join("ui_cosmetic_apply.json");
    let p21 = root.join("p21.json");

    cmd_ui_cosmetic_common_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--common-dir".to_string(),
        "profile_backgrounds".to_string(),
        "--id".to_string(),
        "bg_china".to_string(),
        "--asset".to_string(),
        "gfx/interface/profile/bg_china.dds".to_string(),
        "--sprite".to_string(),
        "GFX_bg_china".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ui_cosmetic_common_apply(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let apply_collision = cmd_ui_cosmetic_common_apply(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let missing = cmd_ui_cosmetic_common_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--common-dir".to_string(),
        "profile_backgrounds".to_string(),
        "--asset".to_string(),
        "gfx/interface/profile/missing.dds".to_string(),
        "--sprite".to_string(),
        "GFX_missing_bg".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let no_template = root.join("no_template.json");
    cmd_ui_cosmetic_common_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--common-dir".to_string(),
        "ribbons".to_string(),
        "--output".to_string(),
        no_template.to_string_lossy().to_string(),
    ])
    .unwrap();
    let no_template_apply = cmd_ui_cosmetic_common_apply(&[
        "--input".to_string(),
        no_template.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P21".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        p21.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let no_template_json = read_utf8_lossy(&no_template).unwrap();
    let p21_json = read_utf8_lossy(&p21).unwrap();
    let skeleton = read_utf8_lossy(
        &target
            .join("common")
            .join("profile_backgrounds")
            .join("hoi4skill_bg_china_profile_backgrounds.txt"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.ui_cosmetic_common_plan.v1\""));
    assert!(json.contains("\"status\": \"ui_cosmetic_plan_ready\""));
    assert!(json.contains("\"sprite_registered\": true"));
    assert!(json.contains("gui-visual-smoke"));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.ui_cosmetic_common_apply.v1\""));
    assert!(apply_json.contains("\"status\": \"ui_cosmetic_applied\""));
    assert!(apply_json.contains("\"transaction\": \"committed_ui_cosmetic_skeleton_files\""));
    assert!(skeleton.contains("common_dir = profile_backgrounds"));
    assert!(skeleton.contains("sprite = GFX_bg_china"));
    assert!(
        apply_collision.contains("transaction target already exists and will not be overwritten")
    );
    assert!(missing.contains("asset `gfx/interface/profile/missing.dds` does not exist"));
    assert!(missing.contains("sprite `GFX_missing_bg` is not registered"));
    assert!(no_template_json.contains("no parent/game template found"));
    assert!(no_template_apply.contains("input plan still has TODOs"));
    assert!(p21_json.contains("\"phase_filter\": \"P21\""));
    assert!(p21_json.contains("\"status\": \"ready\""));
    assert!(p21_json.contains("\"command\": \"ui-cosmetic-common-plan\""));
    assert!(p21_json.contains("\"command\": \"ui-cosmetic-common-apply\""));
}

#[test]
fn knowledge_base_refresh_is_incremental_and_summarizes_templates() {
    let root = unique_temp_dir("knowledge-base-refresh");
    let mod_root = root.join("mod");
    let focus_dir = mod_root.join("common").join("national_focus");
    let events_dir = mod_root.join("events");
    let loc_dir = mod_root.join("localisation").join("simp_chinese");
    fs::create_dir_all(&focus_dir).unwrap();
    fs::create_dir_all(&events_dir).unwrap();
    fs::create_dir_all(&loc_dir).unwrap();
    fs::write(
        focus_dir.join("chi_focus.txt"),
        "focus_tree = { id = chi_tree focus = { id = CHI_new_path } }\n",
    )
    .unwrap();
    fs::write(
        events_dir.join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = { id = chi.1 title = chi.1.t desc = chi.1.d is_triggered_only = yes }\n",
    )
    .unwrap();
    fs::write(
        loc_dir.join("chi_l_simp_chinese.yml"),
        "l_simp_chinese:\n CHI_new_path:0 \"新道路\"\n CHI_new_path_desc:0 \"会议已经开始。\"\n chi.1.d:0 \"代表们进入会场。\"\n",
    )
    .unwrap();

    let knowledge = root.join("knowledge_base.json");
    let templates = root.join("template_summary.json");
    cmd_knowledge_base_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--incremental".to_string(),
        "--output".to_string(),
        knowledge.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        focus_dir.join("chi_focus.txt"),
        "focus_tree = { id = chi_tree focus = { id = CHI_new_path cost = 5 } }\n",
    )
    .unwrap();
    cmd_knowledge_base_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--incremental".to_string(),
        "--output".to_string(),
        knowledge.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_knowledge_template_summarize(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-evidence".to_string(),
        "--output".to_string(),
        templates.to_string_lossy().to_string(),
    ])
    .unwrap();

    let knowledge_json = read_utf8_lossy(&knowledge).unwrap();
    let template_json = read_utf8_lossy(&templates).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(knowledge_json.contains("\"schema\": \"hoi4skill.knowledge_base_refresh.v1\""));
    assert!(knowledge_json.contains("\"status\": \"incremental_refresh_ready\""));
    assert!(knowledge_json.contains("\"change\": \"changed\""));
    assert!(knowledge_json.contains("\"change\": \"unchanged\""));
    assert!(template_json.contains("\"schema\": \"hoi4skill.knowledge_template_summary.v1\""));
    assert!(template_json.contains("\"id\": \"national_focus\""));
    assert!(template_json.contains("\"id\": \"event_chain\""));
    assert!(template_json.contains("\"id\": \"localisation_prose\""));
    assert!(template_json.contains("\"status\": \"evidence_ready\""));
}

#[test]
fn p33_parent_template_summary_filters_changed_parent_files() {
    let root = unique_temp_dir("p33-parent-template-summary");
    let target = root.join("target");
    let parent = root.join("parent");
    let target_focus = target.join("common").join("national_focus");
    let parent_events = parent.join("events");
    fs::create_dir_all(&target_focus).unwrap();
    fs::create_dir_all(&parent_events).unwrap();
    fs::write(
        target_focus.join("target.txt"),
        "focus_tree = { id = target_tree focus = { id = TARGET_focus } }\n",
    )
    .unwrap();
    fs::write(
        parent_events.join("parent_events.txt"),
        "add_namespace = parent\ncountry_event = { id = parent.1 title = parent.1.t }\n",
    )
    .unwrap();
    let knowledge = root.join("kb_refresh.json");
    cmd_knowledge_base_refresh(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--incremental".to_string(),
        "--output".to_string(),
        knowledge.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        parent_events.join("parent_events.txt"),
        "add_namespace = parent\ncountry_event = { id = parent.1 title = parent.1.t desc = parent.1.d }\n",
    )
    .unwrap();
    cmd_knowledge_base_refresh(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--incremental".to_string(),
        "--output".to_string(),
        knowledge.to_string_lossy().to_string(),
    ])
    .unwrap();
    let summary = root.join("parent_template_summary.json");
    cmd_knowledge_template_summarize(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--source".to_string(),
        "parent".to_string(),
        "--changed-only".to_string(),
        "--knowledge".to_string(),
        knowledge.to_string_lossy().to_string(),
        "--require-evidence".to_string(),
        "--output".to_string(),
        summary.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&summary).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.knowledge_template_summary.v1\""));
    assert!(json.contains("\"source_filter\": \"parent\""));
    assert!(json.contains("\"changed_only\": true"));
    assert!(json.contains("dependency_mod:events/parent_events.txt"));
    assert!(!json.contains("target_mod:common/national_focus/target.txt"));
}

#[test]
fn p34_generic_ai_output_insurance_reports_unknown_scope_and_container_errors() {
    let root = unique_temp_dir("p34-generic-ai-output-insurance");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let docs = game_root.join("documentation");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&docs).unwrap();
    fs::write(docs.join("effects_documentation.md"), "## add_ideas\n").unwrap();
    fs::write(
        docs.join("modifiers_documentation.md"),
        "## political_power_gain\n## mio_cost_reduction\n## state_resource_oil\n",
    )
    .unwrap();
    fs::write(
        docs.join("triggers_documentation.md"),
        "## has_government\n",
    )
    .unwrap();
    let output = root.join("ai_output_insurance.json");
    let markdown = root.join("ai_output_insurance.md");
    let err = cmd_large_mod_ai_output_insurance(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "completion_reward = {\n political_p_gain = 0.10\n national_spirit = { modifier = { mio_cost_reduction = 0.1 } }\n SpriteType = { name = GFX_bad }\n}".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err().to_string();

    let json = read_utf8_lossy(&output).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("AI output insurance found"));
    assert!(json.contains("\"schema\": \"hoi4skill.generic_ai_output_insurance.v1\""));
    assert!(json.contains("\"status\": \"repair_context_required\""));
    assert!(json.contains("political_p_gain"));
    assert!(json.contains("political_power_gain"));
    assert!(json.contains("\"kind\": \"scope_error\""));
    assert!(json.contains("\"kind\": \"container_error\""));
    assert!(!json.contains("\"token\": \"0.10\""));
    assert!(md.contains("finding_count"));
}

#[test]
fn p35_to_p40_core_capability_audit_filters_are_ready() {
    let root = unique_temp_dir("p35-p40-core-capability");
    for (phase, command) in [
        ("P35", "route-blocker-audit"),
        ("P36", "history-scenario-plan"),
        ("P37", "flag-image-import"),
        ("P38", "localisation-token-check"),
        ("P39", "runtime-error-regression"),
        ("P40", "large-mod-release-gate"),
    ] {
        let output = root.join(format!("{phase}.json"));
        cmd_core_capability_audit(&[
            "--phase".to_string(),
            phase.to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            output.to_string_lossy().to_string(),
        ])
        .unwrap();
        let json = read_utf8_lossy(&output).unwrap();
        assert!(json.contains(&format!("\"phase_filter\": \"{phase}\"")));
        assert!(json.contains("\"status\": \"ready\""));
        assert!(json.contains(command));
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p2_safety_gates_reject_unregistered_symbols_and_wrong_scope() {
    let root = unique_temp_dir("p2-safety-gates");
    let game_root = root.join("Hearts of Iron IV");
    let docs = game_root.join("documentation");
    fs::create_dir_all(&docs).unwrap();
    fs::write(
        docs.join("modifiers_documentation.md"),
        "## political_power_gain\n## stability_factor\n## justify_war_goal_time\n## state_resource_oil\n## mio_cost_reduction\n",
    )
    .unwrap();
    fs::write(
        docs.join("triggers_documentation.md"),
        "## is_chinese_tag\n## can_declare_war_on\n",
    )
    .unwrap();
    fs::write(
        docs.join("effects_documentation.md"),
        "## create_wargoal\n## add_ai_strategy\n",
    )
    .unwrap();

    let bad_symbol = cmd_symbol_registration_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "modifier".to_string(),
        "--symbol".to_string(),
        "political_p_gain".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(bad_symbol.contains("unregistered modifier"));

    let symbol_report = root.join("symbol_report.json");
    cmd_symbol_registration_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "modifier".to_string(),
        "--symbol".to_string(),
        "political_power_gain".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        symbol_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let symbol_json = read_utf8_lossy(&symbol_report).unwrap();
    assert!(symbol_json.contains("\"status\": \"registered\""));

    let bad_condition = cmd_condition_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--condition".to_string(),
        "is_fake_trigger".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(bad_condition.contains("not registered HOI4 triggers"));

    let bad_scope = cmd_scope_compat_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--modifier".to_string(),
        "state_resource_oil".to_string(),
        "--container".to_string(),
        "national_spirit".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(bad_scope.contains("not safe in `national_spirit`"));

    let iterator_report = root.join("iterator_plan.json");
    cmd_iterator_effect_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--iterator".to_string(),
        "every_other_country".to_string(),
        "--condition".to_string(),
        "is_chinese_tag".to_string(),
        "--effect".to_string(),
        "create_wargoal".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        iterator_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let iterator_json = read_utf8_lossy(&iterator_report).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(iterator_json.contains("\"schema\": \"hoi4skill.iterator_effect_plan.v1\""));
    assert!(iterator_json.contains("every_other_country"));
    assert!(iterator_json.contains("limit"));
    assert!(iterator_json.contains("PREV"));
}

#[test]
fn p11_diplomacy_wargoal_and_ai_strategy_plans_validate_symbols() {
    let root = unique_temp_dir("p11-diplomacy");
    let game_root = root.join("Hearts of Iron IV");
    let docs = game_root.join("documentation");
    fs::create_dir_all(&docs).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("wargoals")).unwrap();
    fs::write(
        docs.join("triggers_documentation.md"),
        "## is_chinese_tag\n## can_declare_war_on\n",
    )
    .unwrap();
    fs::write(
        docs.join("effects_documentation.md"),
        "## create_wargoal\n## add_ai_strategy\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("wargoals")
            .join("00_wargoals.txt"),
        "wargoal_types = { annex_everything = { sprite_index = 1 } }\n",
    )
    .unwrap();

    let diplomacy = root.join("diplomacy.json");
    let iterator = root.join("iterator_diplomacy.json");
    let ai_strategy = root.join("ai_strategy.json");
    let wargoal = root.join("wargoal.json");
    cmd_diplomatic_effect_plan(&[
        "--text".to_string(),
        "所有中国TAG如果能对我宣战，就给他们吞并战争目标并提高AI宣战倾向".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--condition".to_string(),
        "is_chinese_tag".to_string(),
        "--wargoal-type".to_string(),
        "annex_everything".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        diplomacy.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_iterator_diplomacy_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--iterator".to_string(),
        "every_other_country".to_string(),
        "--condition".to_string(),
        "is_chinese_tag".to_string(),
        "--effect".to_string(),
        "create_wargoal".to_string(),
        "--wargoal-type".to_string(),
        "annex_everything".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        iterator.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ai_strategy_audit(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--type".to_string(),
        "declare_war".to_string(),
        "--target".to_string(),
        "PREV".to_string(),
        "--scope".to_string(),
        "ROOT".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        ai_strategy.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_war_goal_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--target-filter".to_string(),
        "is_chinese_tag".to_string(),
        "--type".to_string(),
        "annex_everything".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        wargoal.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_effect = cmd_iterator_diplomacy_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--iterator".to_string(),
        "every_other_country".to_string(),
        "--condition".to_string(),
        "is_chinese_tag".to_string(),
        "--effect".to_string(),
        "fake_wargoal_effect".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_wargoal = cmd_war_goal_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--target-filter".to_string(),
        "is_chinese_tag".to_string(),
        "--type".to_string(),
        "fake_wargoal".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let diplomacy_json = read_utf8_lossy(&diplomacy).unwrap();
    let iterator_json = read_utf8_lossy(&iterator).unwrap();
    let ai_strategy_json = read_utf8_lossy(&ai_strategy).unwrap();
    let wargoal_json = read_utf8_lossy(&wargoal).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(diplomacy_json.contains("\"schema\": \"hoi4skill.diplomatic_effect_plan.v1\""));
    assert!(diplomacy_json.contains("can_declare_war_on = ROOT"));
    assert!(iterator_json.contains("\"schema\": \"hoi4skill.iterator_diplomacy_plan.v1\""));
    assert!(iterator_json.contains("ROOT"));
    assert!(iterator_json.contains("PREV"));
    assert!(ai_strategy_json.contains("\"schema\": \"hoi4skill.ai_strategy_audit.v1\""));
    assert!(ai_strategy_json.contains("declare_war"));
    assert!(wargoal_json.contains("\"schema\": \"hoi4skill.war_goal_plan.v1\""));
    assert!(wargoal_json.contains("annex_everything"));
    assert!(bad_effect.contains("fake_wargoal_effect"));
    assert!(bad_wargoal.contains("fake_wargoal"));
}

#[test]
fn p3_transaction_registers_content_and_assembles_verified_national_spirit() {
    let root = unique_temp_dir("p3-transaction");
    let game_root = root.join("Hearts of Iron IV");
    let docs = game_root.join("documentation");
    fs::create_dir_all(&docs).unwrap();
    fs::write(
        docs.join("modifiers_documentation.md"),
        "## political_power_gain\n## stability_factor\n",
    )
    .unwrap();

    let transaction = root.join("author_transaction.json");
    let registry = root.join("content_registry.json");
    let code = root.join("assembled_code.json");
    cmd_author_mod_intent(&[
        "--text".to_string(),
        "国策效果：添加民族精神 伟大的中国共产党 效果：政治点数+5%".to_string(),
        "--prefix".to_string(),
        "chi".to_string(),
        "--output".to_string(),
        transaction.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_apply_author_transaction(&[
        "--input".to_string(),
        transaction.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--output".to_string(),
        registry.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_assemble_code(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "national_spirit".to_string(),
        "--id".to_string(),
        "chi_great_party".to_string(),
        "--picture".to_string(),
        "generic_political_reform".to_string(),
        "--modifier".to_string(),
        "political_power_gain".to_string(),
        "--value".to_string(),
        "0.05".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        code.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_assemble = cmd_assemble_code(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "national_spirit".to_string(),
        "--id".to_string(),
        "chi_bad".to_string(),
        "--modifier".to_string(),
        "political_p_gain".to_string(),
        "--value".to_string(),
        "0.05".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let transaction_json = read_utf8_lossy(&transaction).unwrap();
    let registry_json = read_utf8_lossy(&registry).unwrap();
    let code_json = read_utf8_lossy(&code).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(transaction_json.contains("\"schema\": \"hoi4skill.author_mod_intent.v1\""));
    assert!(transaction_json.contains("\"kind\": \"national_spirit\""));
    assert!(registry_json.contains("\"schema\": \"hoi4skill.content_registry.v1\""));
    assert!(registry_json.contains("\"status\": \"registry_written\""));
    assert!(code_json.contains("\"schema\": \"hoi4skill.assemble_code.v1\""));
    assert!(code_json.contains("political_power_gain = 0.05"));
    assert!(code_json.contains("ideas ="));
    assert!(bad_assemble.contains("political_p_gain"));
}

#[test]
fn p51_mod_transaction_plans_child_and_direct_operations_then_apply_review_pack() {
    let root = unique_temp_dir("p51-mod-transaction");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let child = root.join("child_plan.json");
    fs::write(
        &child,
        "{\n  \"schema\": \"hoi4skill.supply_network_plan.v1\",\n  \"ok\": true,\n  \"status\": \"supply_network_plan_ready\",\n  \"changed_files\": [\"map/supply_nodes.txt\"]\n}\n",
    )
    .unwrap();
    let plan = root.join("mod_transaction.json");
    let apply = root.join("mod_transaction_apply.json");
    cmd_mod_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "中国国策：工业动员；事件：工人大会；民族精神：工业热情".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi".to_string(),
        "--plan".to_string(),
        child.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_mod_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        root.join("apply_pack").to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.mod_transaction_plan.v1\""));
    assert!(plan_json.contains("\"requires_atomic\": true"));
    assert!(plan_json.contains("\"dependency_graph\""));
    assert!(plan_json.contains("\"rollback_records\""));
    assert!(plan_json.contains("\"operation_id\": \"op_001\""));
    assert!(plan_json.contains("\"target_file\""));
    assert!(plan_json.contains("\"required_scopes\""));
    assert!(plan_json.contains("\"required_symbols\""));
    assert!(plan_json.contains("\"system\": \"focus\""));
    assert!(plan_json.contains("\"system\": \"event\""));
    assert!(plan_json.contains("\"system\": \"idea\""));
    assert!(plan_json.contains("\"intent_kind\": \"child_plan\""));
    assert!(plan_json.contains("map/supply_nodes.txt"));
    assert!(plan_json.contains("validate --strict-code-index"));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.mod_transaction_apply.v1\""));
    assert!(apply_json.contains("\"transaction_stage\": \"apply_preflight\""));
    assert!(apply_json.contains("\"atomic\": true"));
    assert!(apply_json.contains("\"rollback_plan\""));
}

#[test]
fn p51_mod_transaction_blocks_raw_clausewitz_and_apply_without_final_check() {
    let root = unique_temp_dir("p51-mod-transaction-block");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let plan = root.join("raw_transaction.json");
    let err = cmd_mod_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "completion_reward = { add_political_power = 50 }".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("raw Clausewitz block detected"));
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.mod_transaction_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"events/chi_events.txt\"]\n}\n",
    )
    .unwrap();
    let apply_err = cmd_mod_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();
    assert!(apply_err.contains("requires --final-check"));
}

#[test]
fn p71_mod_transaction_bus_requires_atomic_and_reports_phase_capability() {
    let root = unique_temp_dir("p71-mod-transaction-bus");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let plan = root.join("mod_transaction.json");
    let phase = root.join("p71.json");
    cmd_mod_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件：资本家的反抗；本地化：保留颜色token".to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let no_atomic = cmd_mod_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P71".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"transaction_stage\": \"plan\""));
    assert!(plan_json.contains("\"dependency_graph\""));
    assert!(plan_json.contains("localisation -> content_text_refs"));
    assert!(no_atomic.contains("requires --atomic"));
    assert!(phase_json.contains("\"phase_filter\": \"P71\""));
    assert!(phase_json.contains("\"command\": \"mod-transaction-plan\""));
    assert!(phase_json.contains("\"command\": \"mod-transaction-apply\""));
}

#[test]
fn p104_mod_transaction_reports_unified_review_and_rollback_contract() {
    let root = unique_temp_dir("p104-mod-transaction-review-pack");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let plan = root.join("mod_transaction.json");
    let apply = root.join("mod_transaction_apply.json");
    let phase = root.join("p104.json");
    let apply_dir = root.join("apply_pack");

    cmd_mod_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件：资本家的反抗；民族精神：资本家的反抗；本地化：保留用户文案"
            .to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--prefix".to_string(),
        "chi".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_mod_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        apply_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P104".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    let changed_files_report = read_utf8_lossy(&apply_dir.join("changed_files.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"review_pack_contract\""));
    assert!(plan_json.contains("\"created_files\": []"));
    assert!(plan_json.contains("\"deleted_files\": []"));
    assert!(plan_json.contains("\"rollback_records\""));
    assert!(plan_json.contains("writers consume ModTransaction operations"));
    assert!(apply_json.contains("\"review_pack\""));
    assert!(apply_json.contains("\"ready_for_downstream_writers\": true"));
    assert!(apply_json.contains("\"changed_files_report\""));
    assert!(apply_json.contains("\"rollback_plan\""));
    assert!(changed_files_report.contains("common/national_focus"));
    assert!(phase_json.contains("\"phase_filter\": \"P104\""));
    assert!(phase_json.contains("\"command\": \"mod-transaction-plan\""));
    assert!(phase_json.contains("\"command\": \"mod-transaction-apply\""));
}

#[test]
fn p105_event_chain_author_plan_blocks_missing_followups_and_registers_phase() {
    let root = unique_temp_dir("p105-event-chain-author-plan");
    fs::create_dir_all(&root).unwrap();
    let good = root.join("event_chain_plan.json");
    let phase = root.join("p105.json");
    let text = "命名空间：cpc_chain\n事件键：opening_congress\n事件：开局党政会议\n选项A：推动整风\n后续事件A：整风会议\n\n事件键：rectification\n事件：整风会议\n选项A：通过决议\n";

    cmd_event_chain_author_plan(&[
        "--text".to_string(),
        text.to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        good.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing = cmd_event_chain_author_plan(&[
        "--namespace".to_string(),
        "cpc_chain".to_string(),
        "--text".to_string(),
        "事件：开局党政会议\n选项A：推动整风\n后续事件A：不存在的会议".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P105".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&good).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.event_chain_author_plan.v1\""));
    assert!(json.contains("\"direct_write\": false"));
    assert!(json.contains("\"node_count\": 2"));
    assert!(json.contains("\"edge_count\": 1"));
    assert!(json.contains("\"key\": \"opening_congress\""));
    assert!(json.contains("\"outgoing\": [\"rectification\"]"));
    assert!(json.contains("\"logic_checks\""));
    assert!(json.contains("dead events, missing follow-ups"));
    assert!(missing.contains("references missing follow-up event"));
    assert!(phase_json.contains("\"phase_filter\": \"P105\""));
    assert!(phase_json.contains("\"command\": \"event-chain-author-plan\""));
}

#[test]
fn p106_startdate_closure_plan_aggregates_history_oob_bookmark_and_stockpile() {
    let root = unique_temp_dir("p106-startdate-closure-plan");
    fs::create_dir_all(&root).unwrap();
    let transaction = root.join("history_transaction.json");
    let air = root.join("air_oob.json");
    let naval = root.join("naval_oob.json");
    let bookmark = root.join("bookmark.json");
    let stockpile = root.join("stockpile.json");
    let report = root.join("startdate_closure.json");
    let phase = root.join("p106.json");
    fs::write(
        &transaction,
        "{\n  \"schema\": \"hoi4skill.history_transaction_plan.v1\",\n  \"ok\": true,\n  \"tag\": \"PRC\",\n  \"enemy_tag\": \"CHI\",\n  \"technologies\": [\"infantry_weapons\"],\n  \"leader_matches\": [{\"id\":\"PRC_wang_ming\"}],\n  \"oob\": {\"id\":\"PRC_1936\"},\n  \"components\": [{\"component\": \"country_history\", \"status\": \"ready\"}, {\"component\": \"state_history\", \"status\": \"ready\"}, {\"component\": \"oob\", \"status\": \"ready\"}, {\"component\": \"diplomacy\", \"status\": \"ready\"}],\n  \"planned_files\": [\"history/countries/PRC.txt\", \"history/states/601-Jiangxi.txt\", \"history/units/PRC_1936.txt\", \"history/diplomacy/prc_chi.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &air,
        "{\"schema\":\"hoi4skill.typed_oob_plan.v1\",\"ok\":true,\"kind\":\"air\"}\n",
    )
    .unwrap();
    fs::write(
        &naval,
        "{\"schema\":\"hoi4skill.typed_oob_plan.v1\",\"ok\":true,\"kind\":\"naval\"}\n",
    )
    .unwrap();
    fs::write(
        &bookmark,
        "{\"schema\":\"hoi4skill.common_writer_plan.v1\",\"ok\":true,\"changed_files\":[\"common/bookmarks/PRC.txt\"],\"system\":\"bookmark\"}\n",
    )
    .unwrap();
    fs::write(
        &stockpile,
        "{\"schema\":\"hoi4skill.technology_equipment_plan.v1\",\"ok\":true,\"equipment\":[\"infantry_equipment\"]}\n",
    )
    .unwrap();

    cmd_startdate_closure_plan(&[
        "--input".to_string(),
        transaction.to_string_lossy().to_string(),
        "--report".to_string(),
        air.to_string_lossy().to_string(),
        "--report".to_string(),
        naval.to_string_lossy().to_string(),
        "--report".to_string(),
        bookmark.to_string_lossy().to_string(),
        "--report".to_string(),
        stockpile.to_string_lossy().to_string(),
        "--require-air-oob".to_string(),
        "--require-naval-oob".to_string(),
        "--require-bookmark".to_string(),
        "--require-stockpile".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_bookmark = cmd_startdate_closure_plan(&[
        "--input".to_string(),
        transaction.to_string_lossy().to_string(),
        "--require-bookmark".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P106".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.startdate_closure_plan.v1\""));
    assert!(json.contains("\"status\": \"startdate_closure_ready\""));
    assert!(json.contains("\"component\": \"country_history\""));
    assert!(json.contains("\"component\": \"air_oob\""));
    assert!(json.contains("\"component\": \"naval_oob\""));
    assert!(json.contains("\"component\": \"bookmark\""));
    assert!(json.contains("\"component\": \"stockpile\""));
    assert!(json.contains("new tag, character, bookmark"));
    assert!(missing_bookmark.contains("required bookmark"));
    assert!(phase_json.contains("\"phase_filter\": \"P106\""));
    assert!(phase_json.contains("\"command\": \"startdate-closure-plan\""));
}

#[test]
fn p107_asset_import_plan_routes_flags_icons_and_blocks_bad_formats() {
    let root = unique_temp_dir("p107-asset-import-plan");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(&mod_root).unwrap();
    let flag = root.join("flag.png");
    let icon = root.join("factory.webp");
    let bad = root.join("bad.bmp");
    fs::write(&flag, b"plan-only").unwrap();
    fs::write(&icon, b"plan-only").unwrap();
    fs::write(&bad, b"plan-only").unwrap();
    let flag_report = root.join("flag_asset.json");
    let icon_report = root.join("icon_asset.json");
    let phase = root.join("p107.json");

    cmd_asset_import_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "flag".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--file".to_string(),
        flag.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        flag_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_asset_import_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "focus_icon".to_string(),
        "--id".to_string(),
        "great_leap".to_string(),
        "--file".to_string(),
        icon.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        icon_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_err = cmd_asset_import_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "flag".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--file".to_string(),
        bad.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P107".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let flag_json = read_utf8_lossy(&flag_report).unwrap();
    let icon_json = read_utf8_lossy(&icon_report).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(flag_json.contains("\"schema\": \"hoi4skill.asset_import_plan.v1\""));
    assert!(flag_json.contains("\"kind\": \"flag\""));
    assert!(flag_json.contains("gfx/flags"));
    assert!(flag_json.contains("82x52"));
    assert!(flag_json.contains("41x26"));
    assert!(flag_json.contains("10x7"));
    assert!(flag_json.contains("flag-image-import"));
    assert!(icon_json.contains("\"kind\": \"focus_icon\""));
    assert!(icon_json.contains("\"sprite\": \"GFX_goal_great_leap\""));
    assert!(icon_json.contains("register-gui-asset"));
    assert!(bad_err.contains("unsupported asset source format"));
    assert!(phase_json.contains("\"phase_filter\": \"P107\""));
    assert!(phase_json.contains("\"command\": \"asset-import-plan\""));
}

#[test]
fn p108_localisation_placeholder_phase_is_ready() {
    let root = unique_temp_dir("phase-p108");
    fs::create_dir_all(&root).unwrap();
    let output = root.join("phase_p108.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P108".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P108\""));
    assert!(phase_json.contains("\"id\": \"author_placeholder_resolution_plan\""));
    assert!(phase_json.contains("\"id\": \"localisation_token_preservation_gate\""));
    assert!(phase_json.contains("author-placeholder-plan"));
}

#[test]
fn p71_child_author_compiler_plan_expands_system_operations_for_writer_gate() {
    let root = unique_temp_dir("p71-author-child-expansion");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let child = root.join("author_compiler.json");
    let plan = root.join("mod_transaction.json");
    let writer = root.join("writer_gate.json");
    fs::write(
        &child,
        "{\n  \"schema\": \"hoi4skill.author_compiler_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"common/national_focus/generated_focus.txt\", \"events/generated_events.txt\", \"common/ideas/generated_ideas.txt\", \"interface/generated_assets.gfx\", \"localisation/simp_chinese/generated_l_simp_chinese.yml\"],\n  \"operations\": [{\"system\": \"focus\"}, {\"system\": \"event\"}, {\"system\": \"idea\"}, {\"system\": \"asset\"}, {\"system\": \"localisation\"}]\n}\n",
    )
    .unwrap();
    cmd_mod_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--plan".to_string(),
        child.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_writer_readiness_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        writer.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let writer_json = read_utf8_lossy(&writer).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"system\": \"focus\""));
    assert!(plan_json.contains("\"system\": \"event\""));
    assert!(plan_json.contains("\"system\": \"idea\""));
    assert!(plan_json.contains("\"system\": \"asset\""));
    assert!(plan_json.contains("\"system\": \"localisation\""));
    assert!(!plan_json.contains("\"system\": \"content\""));
    assert!(writer_json.contains("\"ok\": true"));
}

#[test]
fn p72_runtime_evidence_gate_aggregates_lane_specific_runtime_reports() {
    let root = unique_temp_dir("p72-runtime-evidence-gate");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let transaction = root.join("transaction.json");
    let validation = root.join("validation.json");
    let regression = root.join("regression.json");
    let route = root.join("route.json");
    let map_runtime = root.join("map_runtime.json");
    let gui_runtime = root.join("gui_runtime.json");
    let gate = root.join("runtime_evidence_gate.json");
    let phase = root.join("p72.json");
    fs::write(
        &transaction,
        "{\n  \"schema\": \"hoi4skill.mod_transaction_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"common/national_focus/CHI.txt\", \"events/chi_events.txt\", \"map/supply_nodes.txt\", \"interface/chi.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &validation,
        "{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(&regression, "{\n  \"schema\": \"hoi4skill.runtime_error_regression.v1\",\n  \"ok\": true,\n  \"status\": \"no_runtime_regression\"\n}\n").unwrap();
    let missing_lane_evidence = cmd_runtime_evidence_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--transaction".to_string(),
        transaction.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::write(&route, "{\n  \"schema\": \"hoi4skill.route_guide.v1\",\n  \"ok\": true,\n  \"status\": \"route_ready\"\n}\n").unwrap();
    fs::write(&map_runtime, "{\n  \"schema\": \"hoi4skill.map_runtime_gate.v1\",\n  \"ok\": true,\n  \"status\": \"map_runtime_gate_ready\"\n}\n").unwrap();
    fs::write(&gui_runtime, "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true\n}\n").unwrap();
    cmd_runtime_evidence_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--transaction".to_string(),
        transaction.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--route-guide".to_string(),
        route.to_string_lossy().to_string(),
        "--map-runtime".to_string(),
        map_runtime.to_string_lossy().to_string(),
        "--gui-runtime".to_string(),
        gui_runtime.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P72".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(missing_lane_evidence.contains("route evidence is required"));
    assert!(missing_lane_evidence.contains("map runtime evidence is required"));
    assert!(missing_lane_evidence.contains("GUI runtime evidence is required"));
    assert!(gate_json.contains("\"schema\": \"hoi4skill.runtime_evidence_gate.v1\""));
    assert!(gate_json.contains("\"status\": \"runtime_evidence_ready\""));
    assert!(gate_json.contains("\"gui_runtime_ready\": true"));
    assert!(phase_json.contains("\"phase_filter\": \"P72\""));
    assert!(phase_json.contains("\"command\": \"runtime-evidence-gate\""));
}

#[test]
fn p72_runtime_evidence_gate_accepts_compact_json_and_asset_gfx_without_gui_runtime() {
    let root = unique_temp_dir("p72-runtime-compact-asset");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let transaction = root.join("transaction.json");
    let validation = root.join("validation.json");
    let regression = root.join("regression.json");
    let gate = root.join("runtime_gate.json");
    fs::write(
        &transaction,
        "{\"schema\":\"hoi4skill.mod_transaction_plan.v1\",\"ok\":true,\"changed_files\":[\"interface/generated_assets.gfx\",\"localisation/simp_chinese/generated_l_simp_chinese.yml\"]}",
    )
    .unwrap();
    fs::write(
        &validation,
        "{\"schema\":\"hoi4skill.validation_report.v1\",\"ok\":true}",
    )
    .unwrap();
    fs::write(
        &regression,
        "{\"schema\":\"hoi4skill.runtime_error_regression.v1\",\"ok\":true,\"status\":\"no_runtime_regression\"}",
    )
    .unwrap();
    cmd_runtime_evidence_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--transaction".to_string(),
        transaction.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(gate_json.contains("\"status\": \"runtime_evidence_ready\""));
    assert!(gate_json.contains("\"gui_runtime_required\": false"));
    assert!(gate_json.contains("\"validation_ready\": true"));
}

#[test]
fn p109_runtime_release_gate_requires_prior_phase_and_runtime_evidence() {
    let root = unique_temp_dir("p109-runtime-release-gate");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let validation = root.join("validation.json");
    let regression = root.join("regression.json");
    let runtime = root.join("runtime_evidence.json");
    let phases = root.join("phases.json");
    let gate = root.join("runtime_release_gate.json");
    let phase = root.join("p109.json");
    fs::write(
        &validation,
        "{\"schema\":\"hoi4skill.validation_report.v1\",\"ok\":true}",
    )
    .unwrap();
    fs::write(
        &regression,
        "{\"schema\":\"hoi4skill.runtime_error_regression.v1\",\"ok\":true,\"status\":\"no_runtime_regression\"}",
    )
    .unwrap();
    fs::write(
        &runtime,
        "{\"schema\":\"hoi4skill.runtime_evidence_gate.v1\",\"ok\":true,\"status\":\"runtime_evidence_ready\"}",
    )
    .unwrap();
    fs::write(
        &phases,
        "{\"schema\":\"hoi4skill.core_capability_audit.v1\",\"ok\":true,\"phases\":[{\"id\":\"P101\",\"ready\":true},{\"id\":\"P102\",\"ready\":true},{\"id\":\"P103\",\"ready\":true},{\"id\":\"P104\",\"ready\":true},{\"id\":\"P105\",\"ready\":true},{\"id\":\"P106\",\"ready\":true},{\"id\":\"P107\",\"ready\":true}]}",
    )
    .unwrap();
    let missing = cmd_runtime_release_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--runtime-evidence".to_string(),
        runtime.to_string_lossy().to_string(),
        "--phase-report".to_string(),
        phases.to_string_lossy().to_string(),
        "--require-p101-p108".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::write(
        &phases,
        "{\"schema\":\"hoi4skill.core_capability_audit.v1\",\"ok\":true,\"phases\":[{\"id\":\"P101\",\"ready\":true},{\"id\":\"P102\",\"ready\":true},{\"id\":\"P103\",\"ready\":true},{\"id\":\"P104\",\"ready\":true},{\"id\":\"P105\",\"ready\":true},{\"id\":\"P106\",\"ready\":true},{\"id\":\"P107\",\"ready\":true},{\"id\":\"P108\",\"ready\":true}],\"all_selected_ready\":true}",
    )
    .unwrap();
    cmd_runtime_release_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--runtime-evidence".to_string(),
        runtime.to_string_lossy().to_string(),
        "--phase-report".to_string(),
        phases.to_string_lossy().to_string(),
        "--require-p101-p108".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P109".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(missing.contains("P108 phase report is missing or not ready"));
    assert!(gate_json.contains("\"schema\": \"hoi4skill.runtime_release_gate.v1\""));
    assert!(gate_json.contains("\"status\": \"runtime_release_ready\""));
    assert!(gate_json.contains("\"runtime_error_regression_ready\": true"));
    assert!(gate_json.contains("\"phase\": \"P108\", \"ready\": true"));
    assert!(phase_json.contains("\"phase_filter\": \"P109\""));
    assert!(phase_json.contains("\"command\": \"runtime-release-gate\""));
}

#[test]
fn p110_export_mod_apply_requires_runtime_release_gate_and_writes_manifest() {
    let root = unique_temp_dir("p110-export-mod-apply");
    let mod_root = root.join("source_mod");
    let export_dir = root.join("launcher_mod");
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Test Export\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("events").join("test_events.txt"),
        "add_namespace = test\n",
    )
    .unwrap();
    let release_gate = root.join("runtime_release_gate.json");
    let export_report = root.join("export_report.json");
    let phase = root.join("p110.json");
    fs::write(
        &release_gate,
        "{\"schema\":\"hoi4skill.runtime_release_gate.v1\",\"ok\":true,\"status\":\"runtime_release_ready\"}",
    )
    .unwrap();
    let blocked = cmd_export_mod(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        export_dir.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    cmd_export_mod(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        export_dir.to_string_lossy().to_string(),
        "--runtime-release-gate".to_string(),
        release_gate.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        export_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P110".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&export_report).unwrap();
    let manifest = export_dir
        .join(".hoi4skill_export_manifests")
        .join("test_export_manifest.json");
    let rollback = export_dir
        .join(".hoi4skill_export_manifests")
        .join("test_export_rollback.json");
    let manifest_text = read_utf8_lossy(&manifest).unwrap();
    let rollback_text = read_utf8_lossy(&rollback).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    assert!(export_dir
        .join("test_export")
        .join("events")
        .join("test_events.txt")
        .exists());
    assert!(export_dir.join("test_export.mod").exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(blocked.contains("export execute requires --runtime-release-gate"));
    assert!(report.contains("\"schema\": \"hoi4skill.export_mod.v1\""));
    assert!(report.contains("\"status\": \"export_applied\""));
    assert!(report.contains("\"runtime_release_ready\": true"));
    assert!(manifest_text.contains("\"schema\": \"hoi4skill.export_mod_manifest.v1\""));
    assert!(manifest_text.contains("events/test_events.txt"));
    assert!(rollback_text.contains("\"schema\": \"hoi4skill.export_mod_rollback.v1\""));
    assert!(phase_json.contains("\"phase_filter\": \"P110\""));
    assert!(phase_json.contains("\"command\": \"export-mod-plan + export-mod-apply\""));
}

#[test]
fn p111_common_long_tail_registry_is_phase_ready_and_scoped() {
    let root = unique_temp_dir("p111-common-long-tail-registry");
    let mod_root = root.join("target");
    fs::create_dir_all(
        mod_root
            .join("common")
            .join("military_industrial_organization"),
    )
    .unwrap();
    fs::create_dir_all(mod_root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("military_industrial_organization")
            .join("demo_mio.txt"),
        "demo_mio = { }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("scripted_effects")
            .join("demo_effects.txt"),
        "demo_effect = { add_political_power = 1 }\n",
    )
    .unwrap();
    let registry = root.join("common_writer_registry.json");
    let phase = root.join("p111.json");

    cmd_common_writer_registry(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        registry.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P111".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let registry_json = read_utf8_lossy(&registry).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(registry_json.contains("\"schema\": \"hoi4skill.common_writer_registry.v1\""));
    assert!(registry_json.contains("\"system\": \"military_industrial_organization\""));
    assert!(registry_json
        .contains("\"allowed_containers\": [\"common/military_industrial_organization\"]"));
    assert!(registry_json.contains("\"required_scope\": \"mio\""));
    assert!(registry_json.contains("MIO modifiers must not be routed into national spirits"));
    assert!(registry_json.contains("\"system\": \"scripted_effects\""));
    assert!(registry_json.contains("review_pack_then_scope_gate"));
    assert!(phase_json.contains("\"phase_filter\": \"P111\""));
    assert!(phase_json.contains("\"command\": \"common-writer-registry\""));
    assert!(phase_json.contains("\"command\": \"common-writer-plan + scope-container-contract\""));
}

#[test]
fn p112_map_geography_phase_is_ready_with_risk_pipeline() {
    let root = unique_temp_dir("p112-map-geography-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p112.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P112".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P112\""));
    assert!(phase_json.contains("\"id\": \"map_risk_lane_pipeline\""));
    assert!(phase_json.contains("\"id\": \"map_runtime_release_chain\""));
    assert!(phase_json.contains("map-data-audit + map-intent-plan + map-transaction-gate"));
    assert!(phase_json.contains("map-topology-gate + map-runtime-gate + map-release-gate"));
}

#[test]
fn p113_weak_ai_repair_phase_is_ready() {
    let root = unique_temp_dir("p113-weak-ai-repair-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p113.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P113".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P113\""));
    assert!(phase_json.contains("\"id\": \"weak_ai_semantic_repair_search\""));
    assert!(phase_json.contains("\"id\": \"repair_context_and_regression_suite\""));
    assert!(phase_json.contains("\"command\": \"semantic-repair-search\""));
    assert!(
        phase_json.contains("\"command\": \"weak-ai-regression-suite + validate-repair-context\"")
    );
}

#[test]
fn p114_gameplay_route_phase_is_ready() {
    let root = unique_temp_dir("p114-route-guide-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p114.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P114".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P114\""));
    assert!(phase_json.contains("\"id\": \"indexed_route_graph_guidance\""));
    assert!(phase_json.contains("\"id\": \"gameplay_and_console_assistant\""));
    assert!(phase_json.contains("route-guide"));
    assert!(phase_json.contains("console-command-help"));
}

#[test]
fn p115_document_table_input_phase_is_ready() {
    let root = unique_temp_dir("p115-document-table-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p115.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P115".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P115\""));
    assert!(phase_json.contains("\"id\": \"document_table_author_compiler\""));
    assert!(phase_json.contains("\"id\": \"multi_source_asset_input_contract\""));
    assert!(phase_json.contains("author-compiler-plan --input/--file"));
    assert!(phase_json.contains("docx"));
    assert!(phase_json.contains("xlsx"));
    assert!(phase_json.contains("csv"));
}

#[test]
fn p116_final_workflow_phase_is_ready() {
    let root = unique_temp_dir("p116-final-workflow-phase");
    fs::create_dir_all(&root).unwrap();
    let phase = root.join("p116.json");

    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P116".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(phase_json.contains("\"phase_filter\": \"P116\""));
    assert!(phase_json.contains("\"id\": \"final_workflow_orchestration\""));
    assert!(phase_json.contains("\"id\": \"p101_p110_release_chain\""));
    assert!(phase_json.contains("large-mod-build-workflow + run-workflow"));
    assert!(phase_json.contains("knowledge-compatibility-plan + author-compiler-plan"));
    assert!(phase_json.contains("runtime-release-gate + export-mod"));
}

#[test]
fn p78_transaction_route_plan_satisfies_prewrite_route_evidence() {
    let root = unique_temp_dir("p78-transaction-route-plan");
    let target = root.join("target");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    let transaction = root.join("transaction.json");
    let route = root.join("transaction_route.json");
    let validation = root.join("validation.json");
    let regression = root.join("regression.json");
    let gate = root.join("runtime_gate.json");
    fs::write(
        &transaction,
        "{\n  \"schema\": \"hoi4skill.mod_transaction_plan.v1\",\n  \"ok\": true,\n  \"operations\": [{\"system\": \"focus\"}, {\"system\": \"event\"}],\n  \"dependency_graph\": [\"focus completion_reward -> event trigger\"],\n  \"changed_files\": [\"common/national_focus/generated_focus.txt\", \"events/generated_events.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(&validation, "{\"ok\":true}").unwrap();
    fs::write(
        &regression,
        "{\"ok\":true,\"status\":\"no_runtime_regression\"}",
    )
    .unwrap();
    cmd_transaction_route_plan(&[
        "--input".to_string(),
        transaction.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        route.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_runtime_evidence_gate(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--transaction".to_string(),
        transaction.to_string_lossy().to_string(),
        "--validation".to_string(),
        validation.to_string_lossy().to_string(),
        "--error-regression".to_string(),
        regression.to_string_lossy().to_string(),
        "--route-guide".to_string(),
        route.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let route_json = read_utf8_lossy(&route).unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(route_json.contains("\"schema\": \"hoi4skill.transaction_route_plan.v1\""));
    assert!(route_json.contains("\"status\": \"route_plan_ready\""));
    assert!(gate_json.contains("\"route_ready\": true"));
    assert!(gate_json.contains("\"route_prewrite_only\": true"));
    assert!(gate_json.contains("\"status\": \"prewrite_evidence_ready\""));
}

#[test]
fn p52_writer_coverage_audit_reports_direct_writer_gaps_and_atomic_apply_marker() {
    let root = unique_temp_dir("p52-writer-coverage");
    let target = root.join("target");
    fs::create_dir_all(&target).unwrap();
    let audit = root.join("writer_coverage.json");
    cmd_writer_coverage_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--output".to_string(),
        audit.to_string_lossy().to_string(),
    ])
    .unwrap();
    let strict_err = cmd_writer_coverage_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--require-direct-writers".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let plan = root.join("mod_transaction.json");
    let apply = root.join("mod_transaction_apply.json");
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.mod_transaction_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"events/chi_events.txt\"]\n}\n",
    )
    .unwrap();
    cmd_mod_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--atomic".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let audit_json = read_utf8_lossy(&audit).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(audit_json.contains("\"schema\": \"hoi4skill.writer_coverage_audit.v1\""));
    assert!(audit_json.contains("history:history-transaction-apply"));
    assert!(audit_json.contains("\"status\": \"manual_gate\""));
    assert!(!audit_json.contains("map_topology:map-topology-gate"));
    assert!(strict_err.contains("systems without direct writers"));
    assert!(apply_json.contains("\"atomic\": true"));
}

#[test]
fn p32_author_one_shot_outputs_reviewable_transaction_plan_without_write() {
    let root = unique_temp_dir("p32-author-one-shot");
    let plan = root.join("one_shot.json");
    fs::create_dir_all(&root).unwrap();

    cmd_author_one_shot(&[
        "--text".to_string(),
        "国策效果：添加民族精神 伟大的中国共产党 效果：政治点数 +5%".to_string(),
        "--prefix".to_string(),
        "cpc".to_string(),
        "--plan-output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&plan).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.author_one_shot_plan.v1\""));
    assert!(json.contains("\"status\": \"transaction_plan_ready\""));
    assert!(json.contains("\"direct_write\": false"));
    assert!(json.contains("\"transaction_plan\": {"));
    assert!(json.contains("\"schema\": \"hoi4skill.author_mod_intent.v1\""));
    assert!(json.contains("\"registered_items\""));
}

#[test]
fn p32_author_one_shot_refuses_execute_flag() {
    let err = cmd_author_one_shot(&[
        "--text".to_string(),
        "民族精神：测试 效果：稳定度 +5%".to_string(),
        "--execute".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("only writes a transaction plan"));
}

#[test]
fn p4_event_graph_route_guide_and_icon_registration_work() {
    let root = unique_temp_dir("p4-route");
    let mod_root = root.join("mod");
    let events = mod_root.join("events");
    fs::create_dir_all(&events).unwrap();
    fs::write(
        events.join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = { id = chi.1 option = { country_event = { id = chi.2 } } }\ncountry_event = { id = chi.2 option = { name = chi.2.a } }\n",
    )
    .unwrap();
    let graph = root.join("event_graph.json");
    let route = root.join("route.json");
    let icon_plan = root.join("icon_plan.json");
    let icon_import = root.join("icon_import.json");

    cmd_event_chain_graph(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        graph.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_route_guide(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--start".to_string(),
        "chi.1".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        route.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_icon_generate_plan(&[
        "--id".to_string(),
        "CHI_new_focus".to_string(),
        "--kind".to_string(),
        "focus".to_string(),
        "--output".to_string(),
        icon_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_import_generated_icon(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--sprite".to_string(),
        "GFX_focus_CHI_new_focus".to_string(),
        "--texturefile".to_string(),
        "gfx/interface/goals/CHI_new_focus.dds".to_string(),
        "--execute".to_string(),
        "--output".to_string(),
        icon_import.to_string_lossy().to_string(),
    ])
    .unwrap();

    let graph_json = read_utf8_lossy(&graph).unwrap();
    let route_json = read_utf8_lossy(&route).unwrap();
    let icon_plan_json = read_utf8_lossy(&icon_plan).unwrap();
    let icon_import_json = read_utf8_lossy(&icon_import).unwrap();
    let gfx = read_utf8_lossy(&mod_root.join("interface").join("generated_icons.gfx")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(graph_json.contains("\"schema\": \"hoi4skill.event_chain_graph.v1\""));
    assert!(graph_json.contains("chi.1"));
    assert!(route_json.contains("\"schema\": \"hoi4skill.route_guide.v1\""));
    assert!(route_json.contains("chi.2"));
    assert!(icon_plan_json.contains("\"schema\": \"hoi4skill.icon_generate_plan.v1\""));
    assert!(icon_import_json.contains("\"status\": \"icon_registered\""));
    assert!(gfx.contains("GFX_focus_CHI_new_focus"));
}

#[test]
fn p10_route_source_dead_event_and_blocker_audits_work() {
    let root = unique_temp_dir("p10-route");
    let mod_root = root.join("mod");
    let game = root.join("Hearts of Iron IV");
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("national_focus")).unwrap();
    fs::create_dir_all(mod_root.join("common").join("on_actions")).unwrap();
    fs::create_dir_all(game.join("documentation")).unwrap();
    fs::write(
        mod_root.join("events").join("chi_events.txt"),
        "add_namespace = chi\ncountry_event = { id = chi.1 option = { country_event = { id = chi.2 } } }\ncountry_event = { id = chi.2 trigger = { has_war = no } option = { name = chi.2.a } }\ncountry_event = { id = chi.3 trigger = { fake_trigger = yes } option = { name = chi.3.a } }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("national_focus")
            .join("CHI.txt"),
        "focus_tree = { id = chi_tree focus = { id = CHI_start completion_reward = { country_event = { id = chi.2 } } } }\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join("common")
            .join("on_actions")
            .join("00_on_actions.txt"),
        "on_startup = { effect = { country_event = { id = chi.2 } } }\n",
    )
    .unwrap();
    fs::write(
        game.join("documentation").join("triggers_documentation.md"),
        "## has_war\n",
    )
    .unwrap();

    let sources = root.join("sources.json");
    let on_actions = root.join("on_actions.json");
    let dead = root.join("dead.json");
    let blockers = root.join("blockers.json");
    cmd_trigger_source_graph(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--event".to_string(),
        "chi.2".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        sources.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_on_action_graph(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        on_actions.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_dead_event_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        dead.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_route = cmd_route_blocker_audit(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--target-event".to_string(),
        "chi.3".to_string(),
        "--game-root".to_string(),
        game.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blockers.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let sources_json = read_utf8_lossy(&sources).unwrap();
    let on_actions_json = read_utf8_lossy(&on_actions).unwrap();
    let dead_json = read_utf8_lossy(&dead).unwrap();
    let blockers_json = read_utf8_lossy(&blockers).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(sources_json.contains("\"schema\": \"hoi4skill.trigger_source_graph.v1\""));
    assert!(sources_json.contains("\"incoming_count\": 3"));
    assert!(sources_json.contains("CHI_start"));
    assert!(on_actions_json.contains("\"schema\": \"hoi4skill.on_action_graph.v1\""));
    assert!(on_actions_json.contains("on_startup"));
    assert!(dead_json.contains("\"schema\": \"hoi4skill.dead_event_audit.v1\""));
    assert!(dead_json.contains("chi.3"));
    assert!(blockers_json.contains("\"schema\": \"hoi4skill.route_blocker_audit.v1\""));
    assert!(bad_route.contains("fake_trigger"));
    assert!(bad_route.contains("no incoming route evidence"));
}

#[test]
fn p5_p6_ideation_export_state_and_console_helpers_work() {
    let root = unique_temp_dir("p5-p6-ideation");
    let mod_root = root.join("mod");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test\"\n").unwrap();
    let focus = root.join("focus_sketch.json");
    let export = root.join("export_plan.json");
    let state_plan = root.join("state_plan.json");
    let state_apply = root.join("state_apply.json");
    let console = root.join("console.json");
    let guide = root.join("guide.json");

    cmd_focus_ideation_plan(&[
        "--text".to_string(),
        "大明朝如果没亡，会有什么国策？".to_string(),
        "--prefix".to_string(),
        "ming".to_string(),
        "--output".to_string(),
        focus.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_export_mod(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        root.join("export").to_string_lossy().to_string(),
        "--output".to_string(),
        export.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_state_batch_plan(&[
        "--state".to_string(),
        "123".to_string(),
        "--owner".to_string(),
        "CHI".to_string(),
        "--resource".to_string(),
        "steel=10".to_string(),
        "--output".to_string(),
        state_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_state_batch_apply(&[
        "--input".to_string(),
        state_plan.to_string_lossy().to_string(),
        "--output".to_string(),
        state_apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_console_command_help(&[
        "--text".to_string(),
        "我想研究所有科技".to_string(),
        "--output".to_string(),
        console.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_gameplay_guide(&[
        "--text".to_string(),
        "卡冈诺维奇怎么走".to_string(),
        "--route".to_string(),
        "sov_kaganovich".to_string(),
        "--output".to_string(),
        guide.to_string_lossy().to_string(),
    ])
    .unwrap();

    let focus_json = read_utf8_lossy(&focus).unwrap();
    let export_json = read_utf8_lossy(&export).unwrap();
    let state_plan_json = read_utf8_lossy(&state_plan).unwrap();
    let state_apply_json = read_utf8_lossy(&state_apply).unwrap();
    let console_json = read_utf8_lossy(&console).unwrap();
    let guide_json = read_utf8_lossy(&guide).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(focus_json.contains("\"schema\": \"hoi4skill.focus_ideation_plan.v1\""));
    assert!(focus_json.contains("整顿锦衣卫"));
    assert!(export_json.contains("\"schema\": \"hoi4skill.export_mod.v1\""));
    assert!(state_plan_json.contains("\"schema\": \"hoi4skill.state_batch_plan.v1\""));
    assert!(state_apply_json.contains("\"schema\": \"hoi4skill.state_batch_apply.v1\""));
    assert!(console_json.contains("\"command\": \"research all\""));
    assert!(guide_json.contains("\"schema\": \"hoi4skill.gameplay_guide.v1\""));
}

#[test]
fn p12_history_oob_tech_equipment_plans_validate_indexed_ids() {
    let root = unique_temp_dir("p12-history");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("ideologies")).unwrap();
    fs::create_dir_all(game_root.join("common").join("resources")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units").join("equipment")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/China.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("ideologies")
            .join("00_ideologies.txt"),
        "ideologies = { communism = { types = { marxism = {} } } democratic = { types = { liberalism = {} } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  steel = { }\n  oil = { }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { sprite = infantry } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("technologies")
            .join("00_tech.txt"),
        "technologies = { infantry_weapons = { categories = { infantry } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("units")
            .join("equipment")
            .join("00_equipment.txt"),
        "equipments = { infantry_equipment = { type = infantry } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("123-Test.txt"),
        "state = { id = 123 provinces = { 9843 } history = { owner = CHI victory_points = { 9843 10 } } }\n",
    )
    .unwrap();

    let state_plan = root.join("state_plan.json");
    let oob = root.join("oob.json");
    let tech = root.join("tech.json");
    let history = root.join("history.json");
    cmd_state_batch_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state".to_string(),
        "123".to_string(),
        "--owner".to_string(),
        "CHI".to_string(),
        "--resource".to_string(),
        "steel=10".to_string(),
        "--victory-point".to_string(),
        "9843=10".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        state_plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_oob_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--text".to_string(),
        "给中国初始步兵师".to_string(),
        "--sub-unit".to_string(),
        "infantry".to_string(),
        "--equipment".to_string(),
        "infantry_equipment".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        oob.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_tech_equipment_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--technology".to_string(),
        "infantry_weapons".to_string(),
        "--equipment".to_string(),
        "infantry_equipment".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        tech.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_history_country_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--capital".to_string(),
        "9843".to_string(),
        "--ruling-party".to_string(),
        "communism".to_string(),
        "--oob".to_string(),
        "CHI_generated_oob".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        history.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_capital = cmd_history_country_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--capital".to_string(),
        "123".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let bad_equipment = cmd_tech_equipment_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "CHI".to_string(),
        "--equipment".to_string(),
        "fake_equipment".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let state_json = read_utf8_lossy(&state_plan).unwrap();
    let oob_json = read_utf8_lossy(&oob).unwrap();
    let tech_json = read_utf8_lossy(&tech).unwrap();
    let history_json = read_utf8_lossy(&history).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(state_json.contains("\"schema\": \"hoi4skill.state_batch_plan.v1\""));
    assert!(state_json.contains("\"indexed_validation\": true"));
    assert!(oob_json.contains("\"schema\": \"hoi4skill.oob_plan.v1\""));
    assert!(oob_json.contains("load_oob"));
    assert!(tech_json.contains("\"schema\": \"hoi4skill.tech_equipment_plan.v1\""));
    assert!(tech_json.contains("set_technology"));
    assert!(history_json.contains("\"schema\": \"hoi4skill.history_country_plan.v1\""));
    assert!(history_json.contains("\"capital_province_id\": 9843"));
    assert!(bad_capital.contains("not indexed as a province id"));
    assert!(bad_equipment.contains("fake_equipment"));
}

#[test]
fn p41_map_data_audit_classifies_map_risk_layers() {
    let root = unique_temp_dir("p41-map-data-audit");
    let game_root = root.join("Hearts of Iron IV");
    let parent = root.join("parent");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("map").join("strategicregions")).unwrap();
    fs::create_dir_all(parent.join("map")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI } provinces = { 100 101 } }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(
        game_root.join("map").join("strategicregions").join("1.txt"),
        "strategic_region = { id = 1 provinces = { 100 101 } }\n",
    )
    .unwrap();
    fs::write(parent.join("map").join("railways.txt"), "1 100 101\n").unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "dependencies={ \"Parent\" }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = PRC } provinces = { 100 101 } }\n",
    )
    .unwrap();
    let output = root.join("map_audit.json");
    cmd_map_data_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.map_data_audit.v1\""));
    assert!(json.contains("\"risk\": \"high\""));
    assert!(json.contains("\"risk\": \"medium\""));
    assert!(json.contains("\"category\": \"supply_network\""));
    assert!(json.contains("\"history_state_count\""));
}

#[test]
fn p42_map_intent_blocks_place_names_without_ids_and_routes_topology() {
    let root = unique_temp_dir("p42-map-intent");
    let output = root.join("map_intent.json");
    cmd_map_intent_plan(&[
        "--text".to_string(),
        "把江西给 PRC，资源加 10 钢，南昌胜利点 +5，并新增一个岛屿".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.map_intent_plan.v1\""));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"lane\": \"state_resources\""));
    assert!(json.contains("\"lane\": \"victory_points\""));
    assert!(json.contains("\"lane\": \"topology\""));
    assert!(json.contains("no explicit state/province id"));
}

#[test]
fn p94_map_transaction_gate_unifies_risk_reports_and_blocks_ungated_topology() {
    let root = unique_temp_dir("p94-map-transaction-gate");
    fs::create_dir_all(&root).unwrap();
    let audit = root.join("map_data_audit.json");
    let intent = root.join("map_intent.json");
    let state = root.join("state_transaction.json");
    let topology = root.join("map_topology.json");
    let gate = root.join("map_transaction_gate.json");
    let phase = root.join("p94.json");
    fs::write(
        &audit,
        "{\n  \"schema\": \"hoi4skill.map_data_audit.v1\",\n  \"ok\": true,\n  \"status\": \"map_data_audit_ready\"\n}\n",
    )
    .unwrap();
    fs::write(
        &intent,
        "{\n  \"schema\": \"hoi4skill.map_intent_plan.v1\",\n  \"ok\": true,\n  \"status\": \"map_intent_ready\"\n}\n",
    )
    .unwrap();
    fs::write(
        &state,
        "{\n  \"schema\": \"hoi4skill.state_transaction_plan.v1\",\n  \"ok\": true,\n  \"status\": \"state_transaction_ready\"\n}\n",
    )
    .unwrap();
    fs::write(
        &topology,
        "{\n  \"schema\": \"hoi4skill.map_topology_plan.v1\",\n  \"ok\": true,\n  \"status\": \"map_topology_review_pack_ready\"\n}\n",
    )
    .unwrap();

    cmd_map_transaction_gate(&[
        "--report".to_string(),
        audit.to_string_lossy().to_string(),
        "--report".to_string(),
        intent.to_string_lossy().to_string(),
        "--report".to_string(),
        state.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let topology_err = cmd_map_transaction_gate(&[
        "--report".to_string(),
        audit.to_string_lossy().to_string(),
        "--report".to_string(),
        intent.to_string_lossy().to_string(),
        "--report".to_string(),
        topology.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_core_capability_audit(&[
        "--phase".to_string(),
        "P94".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        phase.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&gate).unwrap();
    let phase_json = read_utf8_lossy(&phase).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.map_transaction_gate.v1\""));
    assert!(json.contains("\"status\": \"map_transaction_ready\""));
    assert!(json.contains("low:state_history_or_province_set"));
    assert!(topology_err.contains("map-topology-gate manual confirmation"));
    assert!(phase_json.contains("\"phase_filter\": \"P94\""));
    assert!(phase_json.contains("\"command\": \"map-transaction-gate\""));
    assert!(phase_json.contains("map-data-audit + map-intent-plan + province-query"));
}

#[test]
fn p43_state_transaction_plan_records_old_new_and_apply_pack() {
    let root = unique_temp_dir("p43-state-transaction");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("resources")).unwrap();
    fs::create_dir_all(game_root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/CHI.txt\"\nPRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  steel = {}\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("buildings")
            .join("00_buildings.txt"),
        "buildings = {\n  infrastructure = {\n    max_level = 5\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI victory_points = { 100 1 } } provinces = { 100 101 } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI controller = CHI victory_points = { 100 1 } } provinces = { 100 101 } }\n",
    )
    .unwrap();
    let plan = root.join("state_transaction.json");
    let apply = root.join("state_transaction_apply.json");
    cmd_state_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state".to_string(),
        "601".to_string(),
        "--owner".to_string(),
        "PRC".to_string(),
        "--resource".to_string(),
        "steel=10".to_string(),
        "--victory-point".to_string(),
        "100=5".to_string(),
        "--building".to_string(),
        "infrastructure=3".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_state_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        root.join("apply_pack").to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.state_transaction_plan.v1\""));
    assert!(plan_json.contains("\"old_value\": \"CHI\""));
    assert!(plan_json.contains("\"new_value\": \"PRC\""));
    assert!(plan_json.contains("\"field\": \"resource:steel\""));
    assert!(plan_json.contains("\"field\": \"victory_points\""));
    assert!(plan_json.contains("\"field\": \"building:infrastructure\""));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.state_transaction_apply.v1\""));
    assert!(apply_json.contains("\"rollback_plan\""));
}

#[test]
fn state_transaction_text_resolves_localised_states_and_resources() {
    let root = unique_temp_dir("state-transaction-text-resources");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("resources")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  tungsten = {}\n  oil = {}\n  coal = {}\n}\n",
    )
    .unwrap();
    for (id, key) in [
        (600, "STATE_600"),
        (602, "STATE_602"),
        (617, "STATE_617"),
        (615, "STATE_615"),
    ] {
        fs::write(
            game_root
                .join("history")
                .join("states")
                .join(format!("{id}.txt")),
            format!(
                "state = {{ id = {id} name = \"{key}\" history = {{ }} provinces = {{ {id}0 }} }}\n"
            ),
        )
        .unwrap();
    }
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_names_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_600: \"江西\"\n  STATE_602: \"湖南\"\n  STATE_617: \"乌鲁木齐\"\n  STATE_615: \"山西\"\n  state_resource_tungsten: \"钨\"\n  state_resource_oil: \"石油\"\n  state_resource_coal: \"煤\"\n  STATE_600: \"Jiangxi\"\n  state_resource_tungsten: \"Tungsten\"\n",
    )
    .unwrap();
    let plan = root.join("state_transaction.json");
    cmd_state_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "江西省，湖南省添加500钨矿，乌鲁木齐添加100石油，山西添加500媒".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&plan).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"state_id\": 600"));
    assert!(json.contains("\"state_id\": 602"));
    assert!(json.contains("\"state_id\": 617"));
    assert!(json.contains("\"state_id\": 615"));
    assert!(json.contains("\"field\": \"resource:tungsten\""));
    assert!(json.contains("\"field\": \"resource:oil\""));
    assert!(json.contains("\"field\": \"resource:coal\""));
    assert!(json.contains("\"new_value\": \"500\""));
    assert!(json.contains("\"new_value\": \"100\""));
}

#[test]
fn map_intent_text_resources_use_localisation_instead_of_requiring_ids() {
    let root = unique_temp_dir("map-intent-text-resources");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("resources")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  tungsten = {}\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("states").join("600.txt"),
        "state = { id = 600 name = \"STATE_600\" history = { } provinces = { 1 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_names_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_600: \"江西\"\n  state_resource_tungsten: \"钨\"\n  STATE_600: \"Jiangxi\"\n  state_resource_tungsten: \"Tungsten\"\n",
    )
    .unwrap();
    let output = root.join("map_intent.json");
    cmd_map_intent_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "江西省添加500钨矿".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"ok\": true"));
    assert!(json.contains("\"compiled_state_resources\""));
    assert!(json.contains("\"state_id\": 600"));
    assert!(json.contains("\"resource_id\": \"tungsten\""));
    assert!(!json.contains("no explicit state/province id"));
}

#[test]
fn map_intent_railway_route_uses_largest_victory_points_and_asks_for_path_and_forts() {
    let root = unique_temp_dir("map-intent-railway-route");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root.join("history").join("states").join("615-Shanxi.txt"),
        "state = { id = 615 name = \"STATE_615\" history = { victory_points = { 100 3 101 8 } } provinces = { 100 101 102 } }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("states").join("602-Hunan.txt"),
        "state = { id = 602 name = \"STATE_602\" history = { victory_points = { 200 1 201 10 } } provinces = { 200 201 202 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_names_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_615: \"山西\"\n  STATE_602: \"湖南\"\n  VICTORY_POINTS_101: \"太原\"\n  VICTORY_POINTS_201: \"长沙\"\n",
    )
    .unwrap();
    let output = root.join("map_intent_railway.json");
    cmd_map_intent_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "修一条从山西到湖南的铁路，链接这两个省份最大的胜利点，并且在每个省份路过的地方修一个补给站，然后修要塞保护铁路线".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"compiled_supply_routes\""));
    assert!(json.contains("\"province_id\": 101"));
    assert!(json.contains("\"province_localised_name\": \"太原\""));
    assert!(json.contains("\"province_id\": 201"));
    assert!(json.contains("\"province_localised_name\": \"长沙\""));
    assert!(json.contains("\"victory_point_value\": 8"));
    assert!(json.contains("\"victory_point_value\": 10"));
    assert!(json.contains("supply-node=101"));
    assert!(json.contains("supply-node=201"));
    assert!(json.contains("ordered intermediate province ids"));
    assert!(json.contains("fortification request needs explicit province ids or state ids"));
    assert!(!json.contains("no explicit state/province id"));
}

#[test]
fn state_transaction_text_blocks_unknown_localised_state_or_resource() {
    let root = unique_temp_dir("state-transaction-text-resource-block");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("resources")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("resources")
            .join("00_resources.txt"),
        "resources = {\n  oil = {}\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("states").join("600.txt"),
        "state = { id = 600 name = \"STATE_600\" history = { } provinces = { 1 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_names_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_600:0 \"江西\"\n  state_resource_oil:0 \"石油\"\n",
    )
    .unwrap();
    let err = cmd_state_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "火星省添加500秘银".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("state name"));
    assert!(err.contains("resource"));
}

#[test]
fn p43_state_transaction_blocks_vp_outside_state_and_apply_without_final_check() {
    let root = unique_temp_dir("p43-state-transaction-block");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI } provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI } provinces = { 100 } }\n",
    )
    .unwrap();
    let plan = root.join("bad_state_transaction.json");
    let err = cmd_state_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state".to_string(),
        "601".to_string(),
        "--victory-point".to_string(),
        "999=5".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("not indexed") || err.contains("not in state"));
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.state_transaction_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"history/states/601-Jiangxi.txt\"]\n}\n",
    )
    .unwrap();
    let apply_err = cmd_state_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();
    assert!(apply_err.contains("requires --final-check"));
}

#[test]
fn p52_state_transaction_apply_writes_target_override_for_simple_fields() {
    let root = unique_temp_dir("p52-state-direct-writer");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/CHI.txt\"\nPRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI controller = CHI } provinces = { 100 } }\n",
    )
    .unwrap();
    let plan = root.join("state_transaction.json");
    let apply = root.join("state_transaction_apply.json");
    let apply_dir = root.join("apply_pack");
    cmd_state_transaction_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state".to_string(),
        "601".to_string(),
        "--owner".to_string(),
        "PRC".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_state_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--write-overrides".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        apply_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let state_text = read_utf8_lossy(
        &target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
    )
    .unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(state_text.contains("owner = PRC"));
    assert!(apply_json.contains("\"status\": \"state_transaction_overrides_written\""));
    assert!(apply_json.contains("\"write_overrides\": true"));
    assert!(apply_json.contains("\"backup_files\""));
}

#[test]
fn p44_province_query_returns_reusable_state_and_vp_sets() {
    let root = unique_temp_dir("p44-province-query");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI victory_points = { 100 1 } buildings = { infrastructure = 1 naval_base = 1 } } provinces = { 100 101 } }\n",
    )
    .unwrap();
    let output = root.join("province_query.json");
    cmd_province_query(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state-id".to_string(),
        "601".to_string(),
        "--with-victory-point".to_string(),
        "--with-building".to_string(),
        "naval_base".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.province_query.v1\""));
    assert!(json.contains("\"province_set_id\": \"state_601_victory_points\""));
    assert!(json.contains("\"province_ids\": [100]"));
    assert!(json.contains("\"source_file\": \"history/states/601-Jiangxi.txt\""));
    assert!(json.contains("\"consumer_commands\""));
    assert!(json.contains("state-scoped building"));
}

#[test]
fn p44_province_query_blocks_place_name_without_id() {
    let root = unique_temp_dir("p44-province-query-block");
    let target = root.join("target");
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    let output = root.join("province_query_blocked.json");
    let err = cmd_province_query(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--text".to_string(),
        "江西所有省份".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("province-query has unresolved blockers"));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("requires explicit --state-id or --province-id"));
    assert!(json.contains("Which exact state id or province id"));
}

#[test]
fn p45_supply_network_plan_validates_endpoints_and_apply_pack() {
    let root = unique_temp_dir("p45-supply-network");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("common").join("buildings")).unwrap();
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(game_root.join("map").join("railways.txt"), "\n").unwrap();
    fs::write(game_root.join("map").join("supply_nodes.txt"), "100\n").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("buildings")
            .join("00_buildings.txt"),
        "buildings = {\n  naval_base = {\n    max_level = 10\n  }\n  air_base = {\n    max_level = 10\n  }\n  infrastructure = {\n    max_level = 5\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI } provinces = { 100 101 } }\n",
    )
    .unwrap();
    let plan = root.join("supply_network.json");
    let apply = root.join("supply_network_apply.json");
    cmd_supply_network_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--state-id".to_string(),
        "601".to_string(),
        "--railway".to_string(),
        "100-101=2".to_string(),
        "--supply-node".to_string(),
        "101".to_string(),
        "--naval-base".to_string(),
        "100".to_string(),
        "--air-base".to_string(),
        "2".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_supply_network_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        root.join("apply_pack").to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.supply_network_plan.v1\""));
    assert!(plan_json.contains("\"kind\": \"railway\""));
    assert!(plan_json.contains("\"kind\": \"supply_node\""));
    assert!(plan_json.contains("\"kind\": \"naval_base\""));
    assert!(plan_json.contains("\"changed_files\""));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.supply_network_apply.v1\""));
    assert!(apply_json.contains("\"rollback_plan\""));
}

#[test]
fn p45_supply_network_blocks_duplicate_supply_node_and_missing_final_check() {
    let root = unique_temp_dir("p45-supply-network-block");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(game_root.join("map").join("railways.txt"), "\n").unwrap();
    fs::write(game_root.join("map").join("supply_nodes.txt"), "100\n").unwrap();
    let plan = root.join("supply_network_blocked.json");
    let err = cmd_supply_network_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--supply-node".to_string(),
        "100".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("supply-network-plan has unresolved blockers"));
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.supply_network_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"map/supply_nodes.txt\"]\n}\n",
    )
    .unwrap();
    let apply_err = cmd_supply_network_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();
    assert!(apply_err.contains("requires --final-check"));
}

#[test]
fn p52_supply_network_apply_writes_existing_target_network_files() {
    let root = unique_temp_dir("p52-supply-direct-writer");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(target.join("map")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(game_root.join("map").join("railways.txt"), "\n").unwrap();
    fs::write(game_root.join("map").join("supply_nodes.txt"), "\n").unwrap();
    fs::write(
        target.join("map").join("railways.txt"),
        "# target railways\n",
    )
    .unwrap();
    fs::write(
        target.join("map").join("supply_nodes.txt"),
        "# target supply nodes\n",
    )
    .unwrap();
    let plan = root.join("supply_network.json");
    let apply = root.join("supply_network_apply.json");
    cmd_supply_network_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--railway".to_string(),
        "100-101=2".to_string(),
        "--supply-node".to_string(),
        "101".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_supply_network_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--write-overrides".to_string(),
        "--require-passed".to_string(),
        "--output-dir".to_string(),
        root.join("apply_pack").to_string_lossy().to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();
    let railways = read_utf8_lossy(&target.join("map").join("railways.txt")).unwrap();
    let nodes = read_utf8_lossy(&target.join("map").join("supply_nodes.txt")).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(railways.contains("2 100 101"));
    assert!(nodes.contains("101"));
    assert!(apply_json.contains("\"status\": \"supply_network_overrides_written\""));
    assert!(apply_json.contains("\"write_overrides\": true"));
}

#[test]
fn p53_runtime_session_plan_and_runner_collect_log_evidence() {
    let root = unique_temp_dir("p53-runtime-session");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    let launcher_dir = root.join("launcher_mods");
    let logs_dir = root.join("logs");
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&launcher_dir).unwrap();
    fs::create_dir_all(&logs_dir).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Target\"\n").unwrap();
    fs::write(logs_dir.join("error.log"), "").unwrap();
    fs::write(logs_dir.join("map.log"), "").unwrap();
    fs::write(logs_dir.join("setup.log"), "").unwrap();
    let plan = root.join("runtime_session_plan.json");
    let run = root.join("runtime_session.json");
    cmd_hoi4_runtime_session_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--launcher-dir".to_string(),
        launcher_dir.to_string_lossy().to_string(),
        "--logs-dir".to_string(),
        logs_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let no_confirm = cmd_hoi4_runtime_session_runner(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_hoi4_runtime_session_runner(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--manual-confirmed".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        run.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let run_json = read_utf8_lossy(&run).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.hoi4_runtime_session_plan.v1\""));
    assert!(plan_json.contains("\"status\": \"runtime_session_plan_ready\""));
    assert!(no_confirm.contains("requires --manual-confirmed"));
    assert!(run_json.contains("\"schema\": \"hoi4skill.hoi4_runtime_session_runner.v1\""));
    assert!(run_json.contains("\"status\": \"runtime_session_evidence_ready\""));
}

#[test]
fn p46_strategic_region_plan_validates_region_and_province_ids() {
    let root = unique_temp_dir("p46-strategic-region");
    let game_root = root.join("Hearts of Iron IV");
    let parent = root.join("parent");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(parent.join("map").join("strategicregions")).unwrap();
    fs::create_dir_all(target.join("map")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(
        parent.join("map").join("strategicregions").join("1.txt"),
        "strategic_region = { id = 1 name = \"STRATEGICREGION_1\" provinces = { 100 } }\n",
    )
    .unwrap();
    let output = root.join("strategic_region.json");
    cmd_strategic_region_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--region-id".to_string(),
        "1".to_string(),
        "--province".to_string(),
        "101".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.strategic_region_plan.v1\""));
    assert!(json.contains("\"status\": \"strategic_region_plan_ready\""));
    assert!(json.contains("\"kind\": \"add_province\""));
    assert!(json.contains("\"changed_files\": [\"map/strategicregions/1.txt\"]"));
}

#[test]
fn p46_strategic_region_blocks_duplicate_province_membership() {
    let root = unique_temp_dir("p46-strategic-region-block");
    let game_root = root.join("Hearts of Iron IV");
    let parent = root.join("parent");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(parent.join("map").join("strategicregions")).unwrap();
    fs::create_dir_all(target.join("map").join("strategicregions")).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n",
    )
    .unwrap();
    fs::write(
        parent.join("map").join("strategicregions").join("1.txt"),
        "strategic_region = { id = 1 name = \"STRATEGICREGION_1\" provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        target.join("map").join("strategicregions").join("2.txt"),
        "strategic_region = { id = 2 name = \"STRATEGICREGION_2\" provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        target.join("map").join("strategicregions").join("3.txt"),
        "strategic_region = { id = 3 name = \"STRATEGICREGION_3\" provinces = { 100 } }\n",
    )
    .unwrap();
    let output = root.join("strategic_region_blocked.json");
    let err = cmd_strategic_region_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--region-id".to_string(),
        "2".to_string(),
        "--province".to_string(),
        "100".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("strategic-region-plan has unresolved blockers"));
    assert!(json.contains("appears in multiple strategic regions"));
}

#[test]
fn p47_map_topology_plan_requires_review_evidence_and_gate_confirmation() {
    let root = unique_temp_dir("p47-map-topology");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(target.join("history").join("states")).unwrap();
    for file in [
        "provinces.bmp",
        "terrain.bmp",
        "rivers.bmp",
        "adjacencies.csv",
        "default.map",
        "continent.txt",
        "ambient_object.txt",
    ] {
        fs::write(game_root.join("map").join(file), "\n").unwrap();
    }
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n101;4;5;6;land;false;plains;1\n",
    )
    .unwrap();
    let plan = root.join("map_topology.json");
    let gate = root.join("map_topology_gate.json");
    cmd_map_topology_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--new-province".to_string(),
        "999".to_string(),
        "--rgb".to_string(),
        "7,8,9".to_string(),
        "--state-id".to_string(),
        "601".to_string(),
        "--definition-row".to_string(),
        "--province-pixel-evidence".to_string(),
        "--review-only".to_string(),
        "--adjacency".to_string(),
        "100-101".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_confirmation = cmd_map_topology_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    cmd_map_topology_gate(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--manual-confirmed".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let plan_json = read_utf8_lossy(&plan).unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(plan_json.contains("\"schema\": \"hoi4skill.map_topology_plan.v1\""));
    assert!(plan_json.contains("\"status\": \"map_topology_review_pack_ready\""));
    assert!(missing_confirmation.contains("requires --manual-confirmed"));
    assert!(gate_json.contains("\"schema\": \"hoi4skill.map_topology_gate.v1\""));
}

#[test]
fn p47_map_topology_blocks_missing_new_province_evidence() {
    let root = unique_temp_dir("p47-map-topology-block");
    let game_root = root.join("Hearts of Iron IV");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(
        game_root.join("map").join("definition.csv"),
        "100;1;2;3;land;false;plains;1\n",
    )
    .unwrap();
    let output = root.join("map_topology_blocked.json");
    let err = cmd_map_topology_plan(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--new-province".to_string(),
        "999".to_string(),
        "--rgb".to_string(),
        "1,2,3".to_string(),
        "--review-only".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("map-topology-plan has unresolved blockers"));
    assert!(json.contains("new province requires --state-id"));
    assert!(json.contains("new province requires --definition-row evidence"));
    assert!(json.contains("new province requires --province-pixel-evidence"));
}

#[test]
fn p48_map_override_risk_audit_lists_hashes_for_parent_overrides() {
    let root = unique_temp_dir("p48-map-override");
    let game_root = root.join("Hearts of Iron IV");
    let parent = root.join("parent");
    let target = root.join("target");
    fs::create_dir_all(game_root.join("map")).unwrap();
    fs::create_dir_all(parent.join("map")).unwrap();
    fs::create_dir_all(target.join("map")).unwrap();
    fs::write(game_root.join("map").join("railways.txt"), "1 100 101\n").unwrap();
    fs::write(parent.join("map").join("railways.txt"), "1 100 101\n").unwrap();
    fs::write(target.join("map").join("railways.txt"), "2 100 101\n").unwrap();
    let output = root.join("map_override.json");
    cmd_map_override_risk_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        parent.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.map_override_risk_audit.v1\""));
    assert!(json.contains("\"relative_path\": \"map/railways.txt\""));
    assert!(json.contains("\"target_hash\""));
    assert!(json.contains("\"source_hash\""));
    assert!(json.contains("\"changed\": true"));
}

#[test]
fn p48_map_override_risk_audit_blocks_stale_plan_changed_files() {
    let root = unique_temp_dir("p48-map-override-block");
    let target = root.join("target");
    fs::create_dir_all(&target).unwrap();
    let plan = root.join("map_plan.json");
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.map_topology_plan.v1\",\n  \"ok\": true,\n  \"changed_files\": [\"map/missing.txt\"]\n}\n",
    )
    .unwrap();
    let output = root.join("map_override_blocked.json");
    let err = cmd_map_override_risk_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--plan".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("map-override-risk-audit has unresolved blockers"));
    assert!(json.contains("stale map plan references missing target files"));
}

#[test]
fn p49_map_runtime_gate_blocks_new_map_errors_but_ignores_baseline() {
    let root = unique_temp_dir("p49-map-runtime");
    fs::create_dir_all(&root).unwrap();
    let baseline = root.join("baseline.log");
    let error_log = root.join("error.log");
    fs::write(&baseline, "[map.cpp:1]: province not found: 100\n").unwrap();
    fs::write(
        &error_log,
        "[map.cpp:1]: province not found: 100\n[map.cpp:2]: invalid adjacency 100 101\n",
    )
    .unwrap();
    let output = root.join("map_runtime.json");
    let err = cmd_map_runtime_gate(&[
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(err.contains("map-runtime-gate has unresolved blockers"));
    assert!(json.contains("\"new_error_count\": 1"));
    assert!(json.contains("invalid adjacency"));
}

#[test]
fn p50_map_release_gate_requires_runtime_and_accepts_ok_reports() {
    let root = unique_temp_dir("p50-map-release");
    let mod_root = root.join("target");
    fs::create_dir_all(&mod_root).unwrap();
    let audit = root.join("audit.json");
    let runtime = root.join("runtime.json");
    fs::write(
        &audit,
        "{\n  \"schema\": \"hoi4skill.map_data_audit.v1\",\n  \"ok\": true,\n  \"status\": \"map_data_audit_ready\"\n}\n",
    )
    .unwrap();
    let missing_runtime = cmd_map_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--report".to_string(),
        audit.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::write(
        &runtime,
        "{\n  \"schema\": \"hoi4skill.map_runtime_gate.v1\",\n  \"ok\": true,\n  \"status\": \"map_runtime_gate_ready\"\n}\n",
    )
    .unwrap();
    let output = root.join("map_release.json");
    cmd_map_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--report".to_string(),
        audit.to_string_lossy().to_string(),
        "--report".to_string(),
        runtime.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(missing_runtime.contains("map-release-gate has unresolved blockers"));
    assert!(json.contains("\"schema\": \"hoi4skill.map_release_gate.v1\""));
    assert!(json.contains("\"status\": \"map_release_ready\""));
    assert!(json.contains("\"release_manifest\""));
}

#[test]
fn p23_history_scenario_plan_decomposes_chinese_start_date_request() {
    let root = unique_temp_dir("p23-history-scenario");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game_root.join("common").join("characters")).unwrap();
    fs::create_dir_all(game_root.join("history").join("countries")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("history").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("diplomacy")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("technologies").join("00_tech.txt"),
        "technologies = { infantry_weapons = { start_year = 1936 } support_weapons = { year = 1936 } improved_weapons = { start_year = 1939 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("characters")
            .join("PRC_characters.txt"),
        "characters = { PRC_wang_ming = { country_leader = { ideology = communism traits = { } } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("countries")
            .join("PRC - Communist China.txt"),
        "capital = 100\noob = \"PRC_1936\"\nrecruit_character = PRC_wang_ming\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = {\n id = 601\n name = \"STATE_601\"\n history = {\n  owner = CHI\n  controller = CHI\n }\n provinces = {\n  100 101\n }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"Test\" location = 100 }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("diplomacy")
            .join("00_wars.txt"),
        "war = { attacker = PRC defender = CHI }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_601:0 \"江西省\"\n  PRC_wang_ming:0 \"王明\"\n",
    )
    .unwrap();

    let output = root.join("history_scenario.json");
    cmd_history_scenario_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "我要中国共产党拥有1936的所有科技，王明在台上，长征没有发生，中共夺取了江西省在和国民党打仗".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--enemy-tag".to_string(),
        "CHI".to_string(),
        "--leader-name".to_string(),
        "王明".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.history_scenario_plan.v1\""));
    assert!(json.contains("\"status\": \"history_scenario_ready\""));
    assert!(json.contains("\"tag\": \"PRC\""));
    assert!(json.contains("\"enemy_tag\": \"CHI\""));
    assert!(json.contains("\"id\": 601"));
    assert!(json.contains("\"localized_name\": \"江西省\""));
    assert!(json.contains("PRC_wang_ming"));
    assert!(json.contains("infantry_weapons"));
    assert!(json.contains("support_weapons"));
    assert!(!json.contains("improved_weapons"));
    assert!(json.contains("history/states state 601 owner/controller become PRC"));
    assert!(json.contains("history/diplomacy starts a war between PRC and CHI"));
}

#[test]
fn p23_history_scenario_plan_blocks_unverified_leader_and_state() {
    let root = unique_temp_dir("p23-history-scenario-block");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("technologies")
            .join("00_tech.txt"),
        "technologies = { infantry_weapons = { start_year = 1936 } }\n",
    )
    .unwrap();

    let err = cmd_history_scenario_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "我要中国共产党拥有1936的所有科技，王明在台上，长征没有发生，中共夺取了江西省在和国民党打仗".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--enemy-tag".to_string(),
        "CHI".to_string(),
        "--leader-name".to_string(),
        "王明".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err().to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("requested state is not verified"));
    assert!(err.contains("requested leader is not verified"));
    assert!(err.contains("no history/diplomacy war template was observed"));
}

#[test]
fn p36_history_scenario_does_not_infer_tag_from_one_character_country_name() {
    let root = unique_temp_dir("p36-history-no-short-country-infer");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PAR = \"countries/PAR.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("technologies")
            .join("00_tech.txt"),
        "technologies = { infantry_weapons = { start_year = 1936 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n PAR:0 \"国\"\n CHI:0 \"中华民国\"\n",
    )
    .unwrap();
    let output = root.join("history_scenario.json");
    cmd_history_scenario_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "中共夺取江西并和国民党开战，红军全部部署到江西".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"tag\": \"\""));
    assert!(json.contains("target country tag is not inferred"));
    assert!(!json.contains("\"tag\": \"PAR\""));
}

#[test]
fn p23_history_scenario_apply_writes_reviewable_patch_pack_only() {
    let root = unique_temp_dir("p23-history-scenario-apply");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let plan = root.join("history_scenario.json");
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.history_scenario_plan.v1\",\n  \"ok\": true,\n  \"targets\": {\"tag\": \"GER\", \"enemy_tag\": \"FRA\", \"technology_year\": 1936},\n  \"state\": {\"id\": 42, \"province_sample\": [123]},\n  \"leader_matches\": [{\"id\": \"GER_test_leader\", \"file\": \"common/characters/GER.txt\"}],\n  \"oob\": {\"id\": \"GER_1936\", \"file\": \"history/units/GER_1936.txt\"},\n  \"war_template\": \"history/diplomacy/00_wars.txt\",\n  \"technologies\": [\"infantry_weapons\", \"support_weapons\"],\n  \"planned_effects\": [\"GER receives all indexed 1936 technologies (2)\"],\n  \"planned_files\": [\"history/countries/GER.txt\", \"history/states/42.txt\", \"history/units/GER_1936.txt\", \"history/diplomacy/war.txt\"],\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    let output = root.join("apply.json");
    cmd_history_scenario_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let country_patch = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("history_scenario_apply")
            .join("country_history_patch.txt"),
    )
    .unwrap();
    let state_patch = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("history_scenario_apply")
            .join("state_history_patch.txt"),
    )
    .unwrap();
    assert!(!mod_root.join("history").exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.history_scenario_apply.v1\""));
    assert!(report.contains("\"status\": \"history_scenario_patch_pack_written\""));
    assert!(country_patch.contains("recruit_character = GER_test_leader"));
    assert!(country_patch.contains("infantry_weapons = 1"));
    assert!(country_patch.contains("support_weapons = 1"));
    assert!(state_patch.contains("owner = GER"));
    assert!(state_patch.contains("controller = GER"));
}

#[test]
fn p23_history_scenario_apply_requires_execute_and_final_check() {
    let root = unique_temp_dir("p23-history-scenario-apply-block");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    let plan = root.join("history_scenario.json");
    fs::write(
        &plan,
        "{\n  \"schema\": \"hoi4skill.history_scenario_plan.v1\",\n  \"ok\": true,\n  \"targets\": {\"tag\": \"GER\", \"technology_year\": 1936},\n  \"state\": {\"id\": 42},\n  \"leader_matches\": [{\"id\": \"GER_test_leader\"}],\n  \"oob\": {\"id\": \"GER_1936\"},\n  \"technologies\": [\"infantry_weapons\"],\n  \"planned_effects\": [],\n  \"planned_files\": [],\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    let err = cmd_history_scenario_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(!mod_root.join(".hoi4skill").exists());
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("history-scenario-apply requires --execute"));
    assert!(err.contains("history-scenario-apply requires --final-check"));
}

#[test]
fn p27_history_transaction_plan_audit_and_apply_patch_pack() {
    let root = unique_temp_dir("p27-history-transaction");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::create_dir_all(game_root.join("common").join("characters")).unwrap();
    fs::create_dir_all(game_root.join("history").join("countries")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("history").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("diplomacy")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("technologies").join("00_tech.txt"),
        "technologies = { infantry_weapons = { start_year = 1936 } support_weapons = { year = 1936 } improved_weapons = { start_year = 1939 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("characters")
            .join("PRC_characters.txt"),
        "characters = { PRC_wang_ming = { country_leader = { ideology = communism traits = { } } } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("countries")
            .join("PRC - Communist China.txt"),
        "capital = 100\noob = \"PRC_1936\"\nrecruit_character = PRC_wang_ming\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = {\n id = 601\n name = \"STATE_601\"\n history = {\n  owner = CHI\n  controller = CHI\n }\n provinces = {\n  100 101\n }\n}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"Test\" location = 100 }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("diplomacy")
            .join("00_wars.txt"),
        "war = { attacker = PRC defender = CHI }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_601:0 \"江西省\"\n  PRC_wang_ming:0 \"王明\"\n",
    )
    .unwrap();

    let plan = root.join("history_transaction.json");
    cmd_history_transaction_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "我要中国共产党拥有1936的所有科技，王明在台上，长征没有发生，中共夺取了江西省在和国民党打仗".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--enemy-tag".to_string(),
        "CHI".to_string(),
        "--leader-name".to_string(),
        "王明".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_history_transaction_audit(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    let apply = root.join("history_transaction_apply.json");
    let output_dir = root.join("transaction_pack");
    cmd_history_transaction_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let country_patch = read_utf8_lossy(&output_dir.join("country_history_patch.txt")).unwrap();
    let state_patch = read_utf8_lossy(&output_dir.join("state_history_patch.txt")).unwrap();
    let oob_patch = read_utf8_lossy(&output_dir.join("oob_patch.txt")).unwrap();
    let diplomacy_patch = read_utf8_lossy(&output_dir.join("diplomacy_patch.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"schema\": \"hoi4skill.history_transaction_plan.v1\""));
    assert!(plan_json.contains("\"component\": \"country_history\", \"status\": \"ready\""));
    assert!(plan_json.contains("\"component\": \"state_history\", \"status\": \"ready\""));
    assert!(plan_json.contains("\"component\": \"oob\", \"status\": \"ready\""));
    assert!(plan_json.contains("\"component\": \"diplomacy\", \"status\": \"ready\""));
    assert!(apply_json.contains("\"status\": \"history_transaction_patch_pack_written\""));
    assert!(country_patch.contains("recruit_character = PRC_wang_ming"));
    assert!(country_patch.contains("set_technology = {"));
    assert!(state_patch.contains("owner = PRC"));
    assert!(oob_patch.contains("PRC_1936"));
    assert!(diplomacy_patch.contains("attacker/initiator side `PRC`"));
}

#[test]
fn p27_history_transaction_blocks_missing_components() {
    let root = unique_temp_dir("p27-history-transaction-block");
    let game_root = root.join("Hearts of Iron IV");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("technologies")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\nCHI = \"countries/CHI.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("technologies")
            .join("00_tech.txt"),
        "technologies = { infantry_weapons = { start_year = 1936 } }\n",
    )
    .unwrap();

    let err = cmd_history_transaction_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "中共1936王明在台上，夺取江西并和国民党开战".to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--enemy-tag".to_string(),
        "CHI".to_string(),
        "--leader-name".to_string(),
        "王明".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("state_history component missing verified state"));
    assert!(err.contains("country_history component missing verified leader"));
    assert!(err.contains("oob component missing verified OOB id"));
    assert!(err.contains("diplomacy component missing observed war template"));
}

#[test]
fn p28_ambiguity_gate_requires_user_answers_for_icons_flags_and_aliases() {
    let root = unique_temp_dir("p28-ambiguity");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::create_dir_all(mod_root.join("gfx").join("flags").join("medium")).unwrap();
    fs::create_dir_all(mod_root.join("gfx").join("flags").join("small")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "CHI = \"countries/CHI.txt\"\nCPC = \"countries/CPC.txt\"\nPRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("countries_l_simp_chinese.yml"),
        "l_simp_chinese:\n  CHI:0 \"中华民国\"\n  CHI_DEF:0 \"中华民国\"\n  CPC:0 \"中华人民共和国\"\n  PRC:0 \"中华人民共和国\"\n  KMT_ICON_SAMPLE:0 \"£GFX_kmt_party_icon 国民党\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("test_icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_kmt_party_icon\" texturefile = \"gfx/interface/kmt.dds\" } }\n",
    )
    .unwrap();
    fs::write(mod_root.join("gfx").join("flags").join("CHI.tga"), "fake").unwrap();
    fs::write(
        mod_root
            .join("gfx")
            .join("flags")
            .join("medium")
            .join("CHI.tga"),
        "fake",
    )
    .unwrap();

    let report = root.join("ambiguity.json");
    let err = cmd_ambiguity_report(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "【国民党图标】【中华民国国旗】中华民国国民政府宣布【中华人民共和国领导人】到场"
            .to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        report.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("Flag placeholder"));
    assert!(err.contains("中华人民共和国领导人"));

    let report_json = read_utf8_lossy(&report).unwrap();
    assert!(report_json.contains("\"schema\": \"hoi4skill.ambiguity_report.v1\""));
    assert!(report_json.contains("\"kind\": \"flag\""));
    assert!(report_json.contains("\"kind\": \"leader_alias\""));
    assert!(report_json.contains("\"id\": \"CPC\""));
    assert!(report_json.contains("\"id\": \"PRC\""));
    assert!(report_json.contains("missing gfx/flags triplet"));
    assert!(!report_json.contains("icon_国民党图标"));

    let answers = root.join("answers.json");
    fs::write(
        &answers,
        "{\n  \"flag_中华民国国旗\": \"CHI\",\n  \"leader_alias_中华人民共和国领导人\": \"CPC\",\n  \"text_country_alias_中华人民共和国\": \"CPC\"\n}\n",
    )
    .unwrap();
    let resolved = root.join("resolved_intent.json");
    cmd_answer_ambiguity(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--answers".to_string(),
        answers.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        resolved.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_ambiguity_gate(&[
        "--input".to_string(),
        resolved.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn p28_ambiguity_answer_blocks_missing_question_id() {
    let root = unique_temp_dir("p28-ambiguity-answer-block");
    fs::create_dir_all(&root).unwrap();
    let report = root.join("ambiguity.json");
    let answers = root.join("answers.json");
    fs::write(
        &report,
        "{\n  \"schema\": \"hoi4skill.ambiguity_report.v1\",\n  \"ok\": false,\n  \"questions\": [{\"id\": \"flag_chi\", \"kind\": \"flag\"}, {\"id\": \"leader_prc\", \"kind\": \"leader_alias\"}]\n}\n",
    )
    .unwrap();
    fs::write(&answers, "{ \"flag_chi\": \"CHI\" }\n").unwrap();
    let err = cmd_answer_ambiguity(&[
        "--input".to_string(),
        report.to_string_lossy().to_string(),
        "--answers".to_string(),
        answers.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("leader_prc"));
}

#[test]
fn p29_parent_oob_and_history_compat_smoke_gate_parent_custom_units() {
    let root = unique_temp_dir("p29-parent-compat");
    let game_root = root.join("Hearts of Iron IV");
    let parent_root = root.join("Old World Parent");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("diplomacy")).unwrap();
    fs::create_dir_all(parent_root.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_root.join("history").join("countries")).unwrap();
    fs::create_dir_all(parent_root.join("history").join("states")).unwrap();
    fs::create_dir_all(parent_root.join("history").join("units")).unwrap();
    fs::create_dir_all(parent_root.join("history").join("diplomacy")).unwrap();
    fs::create_dir_all(parent_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "OWB = \"countries/OWB.txt\"\nNCR = \"countries/NCR.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("units")
            .join("00_official_units.txt"),
        "sub_units = { official_infantry = { sprite = infantry group = infantry priority = 10 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("diplomacy")
            .join("00_official_wars.txt"),
        "war = { attacker = official_game_root defender = NCR }\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("common")
            .join("units")
            .join("00_ghoul_units.txt"),
        "sub_units = { ghoul_infantry = { sprite = infantry group = infantry priority = 10 } ghoul_support_company = { group = support priority = 1 } }\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("localisation")
            .join("simp_chinese")
            .join("owb_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  ghoul_infantry:0 \"尸鬼\"\n  ghoul_support_company:0 \"尸鬼支援连\"\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("history")
            .join("countries")
            .join("OWB - Test.txt"),
        "capital = 10\noob = \"OWB_1936\"\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("history")
            .join("states")
            .join("10-Test.txt"),
        "state = { id = 10 history = { owner = OWB controller = OWB } provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("history")
            .join("units")
            .join("OWB_1936.txt"),
        "division = { name = \"Ghoul\" location = 100 }\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("history")
            .join("diplomacy")
            .join("00_wars.txt"),
        "war = { attacker = OWB defender = NCR }\n",
    )
    .unwrap();

    let oob = root.join("parent_oob_smoke.json");
    cmd_parent_oob_compat_smoke(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "基于旧世蓝调创建一个尸鬼突击师并部署到某州".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        oob.to_string_lossy().to_string(),
    ])
    .unwrap();
    let history = root.join("parent_history_smoke.json");
    cmd_parent_history_compat_smoke(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "OWB 开局部署尸鬼并和 NCR 开战".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        history.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate = root.join("parent_gate.json");
    cmd_parent_compat_release_gate(&[
        "--input".to_string(),
        oob.to_string_lossy().to_string(),
        "--input".to_string(),
        history.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();

    let oob_json = read_utf8_lossy(&oob).unwrap();
    let history_json = read_utf8_lossy(&history).unwrap();
    let gate_json = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(oob_json.contains("\"schema\": \"hoi4skill.parent_oob_compat_smoke.v1\""));
    assert!(oob_json.contains("\"id\": \"ghoul_infantry\""));
    assert!(oob_json.contains("\"class\": \"line_battalion\""));
    assert!(oob_json.contains("00_ghoul_units.txt"));
    assert!(!oob_json.contains("00_official_units.txt"));
    assert!(!oob_json.contains("official_infantry"));
    assert!(history_json.contains("\"schema\": \"hoi4skill.parent_history_compat_smoke.v1\""));
    assert!(history_json.contains("\"diplomacy\": 1"));
    assert!(!history_json.contains("00_official_wars.txt"));
    assert!(!history_json.contains("official_game_root"));
    assert!(gate_json.contains("\"status\": \"parent_compat_ready\""));
}

#[test]
fn p29_parent_compat_blocks_unknown_custom_unit_class() {
    let root = unique_temp_dir("p29-parent-compat-block");
    let game_root = root.join("Hearts of Iron IV");
    let parent_root = root.join("Mystery Parent");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(parent_root.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "ABC = \"countries/ABC.txt\"\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("common")
            .join("units")
            .join("00_mystery_units.txt"),
        "sub_units = { blade_maiden = { priority = 10 } }\n",
    )
    .unwrap();
    fs::write(
        parent_root
            .join("localisation")
            .join("simp_chinese")
            .join("mystery_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  blade_maiden:0 \"刀斧少女\"\n",
    )
    .unwrap();

    let err = cmd_parent_oob_compat_smoke(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "创建刀斧少女师".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("unknown class"));
    assert!(err.contains("blade_maiden"));
}

#[test]
fn p23_oob_relocation_rewrites_locations_and_adds_armored_divisions() {
    let root = unique_temp_dir("p23-oob-relocation");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { light_armor = { } motorized = { } }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("states").join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" history = { owner = CHI } provinces = { 100 101 } }\n",
    )
    .unwrap();
    fs::write(
        game_root.join("history").join("states").join("622-Shaanbei.txt"),
        "state = { id = 622 name = \"STATE_622\" history = { owner = PRC } provinces = { 10 11 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_601:0 \"江西省\"\n  STATE_622:0 \"陕北\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"红军一师\" location = 10 division_template = \"红军步兵师\" }\ndivision = { name = \"红军二师\" location = 11 division_template = \"红军步兵师\" }\n",
    )
    .unwrap();

    let plan = root.join("oob_relocation.json");
    cmd_oob_relocation_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--text".to_string(),
        "红军装甲师，十六坦五摩托车，共两个师，部署到江西省".to_string(),
        "--regiment".to_string(),
        "light_armor=16".to_string(),
        "--regiment".to_string(),
        "motorized=5".to_string(),
        "--source-state-id".to_string(),
        "622".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    let apply = root.join("oob_relocation_apply.json");
    cmd_oob_relocation_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        apply.to_string_lossy().to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let apply_json = read_utf8_lossy(&apply).unwrap();
    let oob =
        read_utf8_lossy(&mod_root.join("history").join("units").join("PRC_1936.txt")).unwrap();
    let backup_exists = mod_root
        .join(".hoi4skill")
        .join("oob_relocation_backup")
        .join("PRC_1936.txt")
        .exists();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"schema\": \"hoi4skill.oob_relocation_plan.v1\""));
    assert!(plan_json.contains("\"target_provinces\": [100, 101]"));
    assert!(plan_json.contains("\"source_provinces\": [10, 11]"));
    assert!(plan_json.contains("\"sub_unit\": \"light_armor\", \"count\": 16"));
    assert!(plan_json.contains("\"sub_unit\": \"motorized\", \"count\": 5"));
    assert!(apply_json.contains("\"schema\": \"hoi4skill.oob_relocation_apply.v1\""));
    assert!(apply_json.contains("\"status\": \"oob_relocation_applied\""));
    assert!(backup_exists);
    assert!(oob.contains("name = \"红军一师\" location = 100"));
    assert!(oob.contains("name = \"红军二师\" location = 101"));
    assert!(oob.contains("division_template = {\n\tname = \"红军装甲师\""));
    assert!(oob.contains("light_armor = { x = 0 y = 0 }"));
    assert!(oob.contains("motorized = { x = 1 y = 3 }"));
    assert!(oob.contains("name = \"红军装甲师 1\""));
    assert!(oob.contains("name = \"红军装甲师 2\""));
}

#[test]
fn p23_oob_relocation_infers_infantry_artillery_and_generic_division_name() {
    let root = unique_temp_dir("p23-oob-relocation-infantry-artillery");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { infantry = { } artillery_brigade = { } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 101 } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("state_l_simp_chinese.yml"),
        "l_simp_chinese:\n  STATE_601:0 \"江西省\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"红军一师\" location = 10 division_template = \"红军旧步兵师\" }\n",
    )
    .unwrap();

    let plan = root.join("oob_relocation.json");
    cmd_oob_relocation_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--text".to_string(),
        "组建红军步兵师，九步兵三炮兵，共一个师，部署到江西省".to_string(),
        "--regiment".to_string(),
        "infantry=9".to_string(),
        "--regiment".to_string(),
        "artillery_brigade=3".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        plan.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_oob_relocation_apply(&[
        "--input".to_string(),
        plan.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--final-check".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let plan_json = read_utf8_lossy(&plan).unwrap();
    let oob =
        read_utf8_lossy(&mod_root.join("history").join("units").join("PRC_1936.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(plan_json.contains("\"division_name\": \"红军步兵师\""));
    assert!(plan_json.contains("\"sub_unit\": \"infantry\", \"count\": 9"));
    assert!(plan_json.contains("\"sub_unit\": \"artillery_brigade\", \"count\": 3"));
    assert!(oob.contains("name = \"红军一师\" location = 100"));
    assert!(oob.contains("division_template = {\n\tname = \"红军步兵师\""));
    assert!(oob.contains("infantry = {"));
    assert!(oob.contains("artillery_brigade = {"));
}

#[test]
fn p23_oob_relocation_infers_special_forces_and_english_aliases() {
    let root = unique_temp_dir("p23-oob-relocation-special-forces");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("common").join("units")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("common").join("units").join("00_units.txt"),
        "sub_units = { mountaineers = { } marine = { } paratrooper = { } mechanized = { } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  mountaineers:0 \"山地\"\n  marine:0 \"海军陆战队\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"红军一师\" location = 10 }\n",
    )
    .unwrap();

    let output = root.join("oob_relocation.json");
    cmd_oob_relocation_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--target-state-id".to_string(),
        "601".to_string(),
        "--text".to_string(),
        "第一山地师，三山地二海军陆战队一paratrooper四mechanized，共一个师".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"division_name\": \"第一山地师\""));
    assert!(json.contains("\"sub_unit\": \"mountaineers\", \"count\": 3"));
    assert!(json.contains("\"sub_unit\": \"marine\", \"count\": 2"));
    assert!(json.contains("\"sub_unit\": \"paratrooper\", \"count\": 1"));
    assert!(json.contains("\"sub_unit\": \"mechanized\", \"count\": 4"));
}

#[test]
fn p23_oob_relocation_uses_parent_mod_localised_sub_unit_aliases() {
    let root = unique_temp_dir("p23-oob-relocation-parent-localised-units");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    let parent_mod = root.join("parent_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(parent_mod.join("common").join("units")).unwrap();
    fs::create_dir_all(parent_mod.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("common")
            .join("units")
            .join("owb_units.txt"),
        "sub_units = { owb_axe_girl = { } owb_ghoul = { } }\n",
    )
    .unwrap();
    fs::write(
        parent_mod
            .join("localisation")
            .join("simp_chinese")
            .join("owb_units_l_simp_chinese.yml"),
        "l_simp_chinese:\n  owb_axe_girl:0 \"刀斧少女\"\n  owb_ghoul:0 \"尸鬼\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"红军一师\" location = 10 }\n",
    )
    .unwrap();

    let output = root.join("oob_relocation.json");
    cmd_oob_relocation_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--dependency-mod".to_string(),
        parent_mod.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--target-state-id".to_string(),
        "601".to_string(),
        "--text".to_string(),
        "刀斧少女师，五刀斧少女三尸鬼，共一个师".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"division_name\": \"刀斧少女师\""));
    assert!(json.contains("\"sub_unit\": \"owb_axe_girl\", \"count\": 5"));
    assert!(json.contains("\"sub_unit\": \"owb_ghoul\", \"count\": 3"));
}

#[test]
fn p23_oob_relocation_blocks_unindexed_regiments_before_write() {
    let root = unique_temp_dir("p23-oob-relocation-block");
    let game_root = root.join("Hearts of Iron IV");
    let mod_root = root.join("target_mod");
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("history").join("states")).unwrap();
    fs::create_dir_all(mod_root.join("history").join("units")).unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("00_tags.txt"),
        "PRC = \"countries/PRC.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("history")
            .join("states")
            .join("601-Jiangxi.txt"),
        "state = { id = 601 name = \"STATE_601\" provinces = { 100 } }\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("history").join("units").join("PRC_1936.txt"),
        "division = { name = \"红军一师\" location = 10 }\n",
    )
    .unwrap();

    let err = cmd_oob_relocation_plan(&[
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "PRC".to_string(),
        "--oob".to_string(),
        "PRC_1936".to_string(),
        "--target-state-id".to_string(),
        "601".to_string(),
        "--regiment".to_string(),
        "fake_tank=16".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let oob =
        read_utf8_lossy(&mod_root.join("history").join("units").join("PRC_1936.txt")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("sub-unit `fake_tank` is not indexed"));
    assert!(oob.contains("location = 10"));
}
