use crate::*;
mod reports;

pub(crate) fn cmd_author_mod_intent(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let prefix = value(&map, "prefix").unwrap_or("generated");
    let kind = value(&map, "kind")
        .map(str::to_string)
        .unwrap_or_else(|| infer_content_kind(&text).to_string());
    let title = value(&map, "title")
        .map(str::to_string)
        .unwrap_or_else(|| infer_content_title(&text, &kind));
    let id = value(&map, "id")
        .map(str::to_string)
        .unwrap_or_else(|| format!("{}_{}", prefix, slugify(&title, "content")));
    let effect_text = infer_effect_text(&text);
    let json = render_author_transaction_json(&kind, &id, &title, &effect_text);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_author_one_shot(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    if map.flags.contains("execute") {
        return Err(EngineError::Analysis("author-one-shot only writes a transaction plan; use apply-author-transaction --execute after review".to_string()));
    }
    let text = author_one_shot_text(&map)?;
    let prefix = value(&map, "prefix").unwrap_or("generated");
    let kind = value(&map, "kind")
        .map(str::to_string)
        .unwrap_or_else(|| infer_content_kind(&text).to_string());
    let title = value(&map, "title")
        .map(str::to_string)
        .unwrap_or_else(|| infer_content_title(&text, &kind));
    let id = value(&map, "id")
        .map(str::to_string)
        .unwrap_or_else(|| format!("{}_{}", prefix, slugify(&title, "content")));
    let effect_text = infer_effect_text(&text);
    let transaction = render_author_transaction_json(&kind, &id, &title, &effect_text);
    let json =
        render_author_one_shot_plan_json(&text, &kind, &id, &title, &effect_text, &transaction);
    let output = value(&map, "plan-output").or_else(|| value(&map, "output"));
    write_or_print(&json, output)
}

fn author_one_shot_text(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    Err(EngineError::Analysis(
        "author-one-shot requires --text, --request, or --input".to_string(),
    ))
}

pub(crate) fn cmd_register_content(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let kind = require_value(&map, "kind")?;
    let id = require_value(&map, "id")?;
    let title = value(&map, "title").unwrap_or(&id);
    let effect_text = value(&map, "effect").unwrap_or("");
    let json = render_content_registry_json(&kind, &id, title, effect_text, "registered_from_args");
    write_or_print(&json, content_registry_output(&map).as_deref())
}

pub(crate) fn cmd_apply_author_transaction(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = try_read_utf8_lossy(&input)?;
    let kind = json_field(&text, "kind").unwrap_or_else(|| "unknown".to_string());
    let id = json_field(&text, "id").unwrap_or_else(|| "unknown".to_string());
    let title = json_field(&text, "title").unwrap_or_else(|| id.clone());
    let effect_text = json_field(&text, "effect_text").unwrap_or_default();
    let status = if map.flags.contains("execute") {
        "registry_written"
    } else {
        "plan_only"
    };
    let json = render_content_registry_json(&kind, &id, &title, &effect_text, status);
    write_or_print(&json, content_registry_output(&map).as_deref())
}

pub(crate) fn cmd_mod_transaction_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, Some(&mod_root), false)?;
    let input_path = value(&map, "input").map(normalize_path).transpose()?;
    let text = if let Some(text) = value(&map, "text").or_else(|| value(&map, "request")) {
        text.to_string()
    } else if let Some(input) = &input_path {
        read_text_document(input)?
    } else {
        String::new()
    };
    let child_plans = repeated_values(&map, "plan")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if text.trim().is_empty() && child_plans.is_empty() {
        return Err(EngineError::Analysis(
            "mod-transaction-plan requires --text, --input, or --plan".to_string(),
        ));
    }
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !mod_root.exists() {
        blockers.push(format!("mod root `{}` does not exist", mod_root.display()));
    }
    if game_root.is_none() {
        blockers.push(
            "mod transaction requires --game-root for strict code-index evidence".to_string(),
        );
    }
    if mod_transaction_contains_raw_clausewitz(&text) {
        blockers.push("raw Clausewitz block detected; AI must submit structured intent or child plan, not final engine code".to_string());
        questions.push("Convert the raw code into structured fields such as system, id, title, effects, triggers, and changed files.".to_string());
    }
    let mut operation_json = Vec::new();
    let mut changed_files = BTreeSet::new();
    if !text.trim().is_empty() {
        let systems = mod_transaction_systems_from_text(&text, &map);
        for system in systems {
            let file = mod_transaction_default_changed_file(system, &map);
            changed_files.insert(file.clone());
            let operation_id = format!("op_{:03}", operation_json.len() + 1);
            operation_json.push(mod_transaction_operation_json(
                &operation_id,
                system,
                "direct_intent",
                "planned",
                &file,
                "input_text",
                "input_text",
                "medium",
                "system_writer",
                &mod_transaction_required_scopes(system),
                &mod_transaction_required_symbols(system),
                true,
                None,
            ));
        }
    }
    for plan in &child_plans {
        if !plan.exists() {
            blockers.push(format!("child plan `{}` does not exist", plan.display()));
            continue;
        }
        let plan_text = try_read_utf8_lossy(plan)?;
        let evidence = report_status(&plan_text);
        let schema = evidence.schema.unwrap_or_else(|| "unknown".to_string());
        let plan_ok = evidence.ok == Some(true) && evidence.status.as_deref() != Some("blocked");
        let plan_changed_files = mod_transaction_json_string_array(&plan_text, "changed_files");
        let systems =
            mod_transaction_systems_from_child_plan(&schema, &plan_text, &plan_changed_files);
        if plan_changed_files.is_empty() {
            blockers.push(format!(
                "child plan `{}` has no changed_files evidence",
                plan.display()
            ));
        }
        for file in &plan_changed_files {
            changed_files.insert(file.clone());
        }
        if !plan_ok {
            blockers.push(format!("child plan `{}` is not ok", plan.display()));
        }
        for system in systems {
            let system_changed_files =
                mod_transaction_changed_files_for_system(system, &plan_changed_files);
            let operation_id = format!("op_{:03}", operation_json.len() + 1);
            operation_json.push(mod_transaction_operation_json(
                &operation_id,
                system,
                "child_plan",
                if plan_ok {
                    "planned"
                } else {
                    "blocked_child_plan"
                },
                &system_changed_files.join(";"),
                &schema,
                &plan.display().to_string(),
                "inherited",
                "child_plan_writer",
                &mod_transaction_required_scopes(system),
                &mod_transaction_required_symbols(system),
                plan_ok,
                (!plan_ok).then_some("child plan is not ok"),
            ));
        }
    }
    if operation_json.is_empty() {
        blockers.push("transaction has no operations".to_string());
    }
    if operation_json.iter().any(|operation| {
        json_string_field(operation, "source_evidence").is_some_and(|source| source.is_empty())
    }) {
        blockers.push("operation without source evidence is not allowed".to_string());
    }
    let changed_files = changed_files.into_iter().collect::<Vec<_>>();
    let dependency_edges = mod_transaction_dependency_edges(&changed_files);
    let rollback_records = mod_transaction_rollback_records(&changed_files);
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::ModTransactionPlan {
        schema: "hoi4skill.mod_transaction_plan.v1",
        ok,
        status: if ok {
            "mod_transaction_plan_ready"
        } else {
            "blocked"
        },
        transaction_stage: "plan",
        requires_atomic: true,
        mod_root: &mod_root.to_string_lossy(),
        game_root: game_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        dependency_roots: &dependency_roots
            .iter()
            .map(|root| root.display().to_string())
            .collect::<Vec<_>>(),
        intent_source: &mod_transaction_intent_source(
            input_path.as_deref(),
            !text.trim().is_empty(),
            !child_plans.is_empty(),
        ),
        operation_count: operation_json.len(),
        operations: json::embedded_rows(&operation_json),
        dependency_graph: &dependency_edges,
        changed_files: &changed_files,
        created_files: [],
        deleted_files: [],
        review_pack_contract: json::embedded(&mod_transaction_review_pack_contract_json()),
        rollback_records,
        evidence: &mod_transaction_evidence(
            &mod_root,
            game_root.as_deref(),
            &dependency_roots,
            input_path.as_deref(),
            &child_plans,
        ),
        final_gates: &[
            "validate --strict-code-index",
            "check-text-alignment or validate --text-source when user-visible \
            text is present",
            "runtime/map/gui release gate when changed files touch those systems",
            "writer-readiness-gate --execute --final-check --atomic",
        ],
        blocking_count: blockers.len(),
        blockers: &blockers,
        questions: &questions,
        next_commands: &[
            "hoi4skill mod-transaction-apply --input <transaction.json> --execute \
            --final-check --atomic --require-passed",
        ],
        rules: &[
            "AI may provide structured intent or child plans only; raw Clausewitz \
            engine code cannot bypass Rust writers",
            "every operation must include source evidence and changed_files ownership",
            "P71 transaction bus owns dependencies, rollback records, and atomic \
            apply gates before any writer mutates files",
        ],
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_mod_transaction_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    let evidence = report_status(&plan);
    if evidence.schema.as_deref() != Some("hoi4skill.mod_transaction_plan.v1") {
        blockers.push("input is not a mod-transaction-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("mod transaction plan is not ok".to_string());
    }
    if !map.flags.contains("execute") {
        blockers.push("mod-transaction-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("mod-transaction-apply requires --final-check".to_string());
    }
    if !map.flags.contains("atomic") {
        blockers.push("mod-transaction-apply requires --atomic".to_string());
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("mod_transaction_apply"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let changed_files = mod_transaction_json_string_array(&plan, "changed_files");
    let dependency_edges = mod_transaction_dependency_edges(&changed_files);
    let rollback_records = mod_transaction_rollback_records(&changed_files);
    let changed_path = output_dir.join("changed_files.txt");
    fs::write(&changed_path, changed_files.join("\n"))
        .map_err(|e| format!("write {}: {e}", changed_path.display()))?;
    let rollback_path = output_dir.join("rollback_plan.md");
    fs::write(
        &rollback_path,
        mod_transaction_rollback_markdown(&input, &changed_files),
    )
    .map_err(|e| format!("write {}: {e}", rollback_path.display()))?;
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::ModTransactionApply {
        schema: "hoi4skill.mod_transaction_apply.v1",
        ok,
        status: if ok {
            "mod_transaction_review_pack_ready"
        } else {
            "blocked"
        },
        transaction_stage: "apply_preflight",
        input: &input.to_string_lossy(),
        execute: map.flags.contains("execute"),
        final_check: map.flags.contains("final-check"),
        atomic: map.flags.contains("atomic"),
        output_dir: &output_dir.to_string_lossy(),
        dependency_graph: &dependency_edges,
        changed_files: &changed_files,
        created_files: [],
        deleted_files: [],
        changed_files_report: &changed_path.to_string_lossy(),
        rollback_plan: &rollback_path.to_string_lossy(),
        review_pack: json::embedded(&mod_transaction_review_pack_json(
            &output_dir,
            &changed_path,
            &rollback_path,
        )),
        rollback_records,
        blocking_count: blockers.len(),
        blockers: &blockers,
        rules: &[
            "P71 apply emits a review/rollback pack and requires \
            execute/final-check/atomic before downstream writers mutate files",
            "final release still requires strict validation, text alignment, \
            runtime, GUI, map, and asset gates as applicable",
        ],
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_writer_coverage_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let rows = writer_coverage_rows();
    let direct_missing = rows
        .iter()
        .filter(|row| row.status != "direct_writer" && row.status != "manual_gate")
        .map(|row| format!("{}:{}", row.system, row.command))
        .collect::<Vec<_>>();
    let mut blockers = Vec::new();
    if map.flags.contains("require-direct-writers") && !direct_missing.is_empty() {
        blockers.push(format!(
            "systems without direct writers: {}",
            direct_missing.join(", ")
        ));
    }
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::WriterCoverageAudit {
        schema: "hoi4skill.writer_coverage_audit.v1",
        ok,
        status: if ok {
            "writer_coverage_report_ready"
        } else {
            "blocked"
        },
        mod_root: mod_root
            .as_ref()
            .map(|root| root.to_string_lossy())
            .as_deref(),
        writer_count: rows.len(),
        writers: &rows,
        direct_writer_missing: &direct_missing,
        blocking_count: blockers.len(),
        blockers: &blockers,
        rules: &[
            "P52 is complete only when high-frequency systems have direct writers \
            or an explicit review-pack-only policy",
            "direct writers must still run through mod-transaction-apply \
            --execute --final-check --atomic",
            "review-pack writers are safe but do not count as final direct \
            mutation coverage",
        ],
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_code_template_recommend(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let kind = value(&map, "kind").unwrap_or("all");
    let templates = code_templates()
        .into_iter()
        .filter(|template| kind == "all" || template.kind == kind)
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::CodeTemplateRecommend {
        schema: "hoi4skill.code_template_recommend.v1",
        ok: !templates.is_empty(),
        status: if templates.is_empty() {
            "no_template"
        } else {
            "templates_ready"
        },
        kind,
        template_count: templates.len(),
        templates: &templates,
        rule: "AI may choose among these template IDs; Rust assembly still \
            validates symbols and scope before final code",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_assemble_code(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let kind = require_value(&map, "kind")?;
    if kind != "national_spirit" {
        return Err(EngineError::Analysis(
            "P3 assemble-code currently supports --kind national_spirit".to_string(),
        ));
    }
    let id = require_value(&map, "id")?;
    let picture = value(&map, "picture").unwrap_or("generic_political_reform");
    let modifier = require_value(&map, "modifier")?;
    let value_raw = require_value(&map, "value")?;
    let index = transaction_game_index(&map)?;
    let mut blockers = Vec::new();
    if !index.modifiers.contains(&modifier) {
        blockers.push(format!("modifier `{modifier}` is not registered"));
    }
    let scope = transaction_modifier_scope(&modifier);
    if !transaction_modifier_scope_compatible(scope, "national_spirit") {
        blockers.push(format!(
            "modifier `{modifier}` is `{scope}` scope and cannot be assembled into a national spirit"
        ));
    }
    let ok = blockers.is_empty();
    let code = if ok {
        format!(
            "ideas = {{\n  country = {{\n    {id} = {{\n      picture = {picture}\n      modifier = {{\n        {modifier} = {value_raw}\n      }}\n    }}\n  }}\n}}\n"
        )
    } else {
        String::new()
    };
    let json = json::report_json(&reports::AssembleCode {
        schema: "hoi4skill.assemble_code.v1",
        ok,
        status: if ok { "assembled" } else { "blocked" },
        kind: &kind,
        id: &id,
        template: "national_spirit_modifier",
        modifier: &modifier,
        scope_class: scope,
        blockers: &blockers,
        code: &code,
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn mod_transaction_systems_from_text(text: &str, map: &ArgMap) -> Vec<&'static str> {
    let mut systems = BTreeSet::new();
    for system in repeated_values(map, "system") {
        systems.insert(mod_transaction_normalize_system(system));
    }
    let lower = text.to_ascii_lowercase();
    for (needles, system) in [
        (&["国策", "focus"][..], "focus"),
        (&["事件", "event"], "event"),
        (&["民族精神", "idea", "national spirit"], "idea"),
        (&["决议", "decision"], "decision"),
        (&["gui", "界面", "窗口"], "gui"),
        (&["history", "开局", "oob", "科技"], "history"),
        (&["地图", "省份", "铁路", "补给", "战略区域", "map"], "map"),
        (&["图标", "国旗", "asset", "sprite"], "asset"),
        (
            &["本地化", "翻译", "localisation", "localization"],
            "localisation",
        ),
    ] {
        if needles
            .iter()
            .any(|needle| text.contains(needle) || lower.contains(&needle.to_ascii_lowercase()))
        {
            systems.insert(system);
        }
    }
    if systems.is_empty() {
        systems.insert("content");
    }
    systems.into_iter().collect()
}

fn mod_transaction_default_changed_file(system: &str, map: &ArgMap) -> String {
    let tag = value(map, "tag").unwrap_or("TAG");
    let prefix = value(map, "prefix").unwrap_or("generated");
    match system {
        "focus" => format!("common/national_focus/{tag}.txt"),
        "event" => format!("events/{prefix}_events.txt"),
        "idea" => format!("common/ideas/{prefix}_ideas.txt"),
        "decision" => format!("common/decisions/{prefix}_decisions.txt"),
        "gui" => format!("interface/{prefix}.gui"),
        "history" => format!("history/countries/{tag}.txt"),
        "map" => "history/states/<state>.txt".to_string(),
        "asset" => format!("interface/{prefix}_sprites.gfx"),
        "localisation" => format!("localisation/simp_chinese/{prefix}_l_simp_chinese.yml"),
        _ => format!(".hoi4skill/{prefix}_content.txt"),
    }
}

fn content_registry_output(map: &ArgMap) -> Option<String> {
    value(map, "output").map(str::to_string).or_else(|| {
        value(map, "mod-root").map(|root| {
            PathBuf::from(root)
                .join(".hoi4skill")
                .join("content_registry.json")
                .display()
                .to_string()
        })
    })
}

fn transaction_game_index(map: &ArgMap) -> EngineResult<GameIndex> {
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    build_game_index_with_mod_paths(&game_root, &mod_paths)
}
