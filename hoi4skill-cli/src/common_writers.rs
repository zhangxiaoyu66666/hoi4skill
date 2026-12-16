use crate::*;

pub(crate) fn cmd_on_action_insert_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let on_action = require_value(&map, "on-action")?;
    let event = require_value(&map, "event")?;
    let target_file = value(&map, "target-file").map(str::to_string);
    let event_command = value(&map, "event-command").unwrap_or("country_event");

    if !matches!(
        event_command,
        "country_event" | "news_event" | "state_event" | "unit_event" | "operative_event"
    ) {
        return Err(format!(
            "--event-command {event_command} is not a known HOI4 event command"
        ));
    }

    let roots = source_roots(&map, &target_root)?;
    let on_action_matches = collect_on_action_matches(&roots, &on_action)?;
    let event_matches = collect_event_id_matches(&roots, &event)?;

    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if on_action_matches.is_empty() {
        blockers.push(format!(
            "on_action `{on_action}` is not registered in target, parent, or game common/on_actions"
        ));
    }
    if event_matches.is_empty() {
        blockers.push(format!(
            "event `{event}` is not registered in target, parent, or game events"
        ));
    }

    let selected_on_action = select_on_action_match(
        &on_action_matches,
        target_file.as_deref(),
        &target_root,
        &mut blockers,
        &mut questions,
    );

    let mut operations = Vec::new();
    if blockers.is_empty() {
        if let Some(selected) = selected_on_action.as_ref() {
            operations.push(format!(
                "insert `{event_command} = {{ id = {event} }}` under `{on_action}` in {}",
                relative_slash_path(&selected.root, &selected.file)
            ));
        }
    }

    let ok = blockers.is_empty();
    let json = on_action_insert_plan_json(OnActionInsertReport {
        ok,
        target_root: &target_root,
        on_action: &on_action,
        event: &event,
        event_command,
        target_file: target_file.as_deref(),
        roots: &roots,
        on_action_matches: &on_action_matches,
        event_matches: &event_matches,
        operations: &operations,
        blockers: &blockers,
        questions: &questions,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_common_writer_registry(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let target_root = if let Some(raw) = value(&map, "mod-root") {
        resolve_mod_root(&normalize_path(raw)?)?.root
    } else {
        PathBuf::from(".")
    };
    let roots = source_roots(&map, &target_root)?;
    let mut blockers = Vec::new();
    if roots.is_empty() {
        blockers.push("no local source roots were provided".to_string());
    }
    let specs = common_writer_registry_specs();
    let observed = specs
        .iter()
        .map(|spec| common_writer_registry_row(spec, &roots))
        .collect::<Result<Vec<_>, _>>()?;
    let ok = blockers.is_empty()
        && specs.iter().all(|spec| {
            !spec.allowed_containers.is_empty()
                && !spec.required_scope.is_empty()
                && !spec.symbol_kinds.is_empty()
                && !spec.apply_mode.is_empty()
                && !spec.rollback_mode.is_empty()
        });
    let json = common_writer_registry_json(&roots, &observed, &blockers, ok);
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_scripted_effect_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "scripted-effect-plan",
            common_dir: "scripted_effects",
            id_args: &["effect", "id", "name"],
            value_keys: &[],
            default_file_suffix: "_scripted_effects.txt",
            template_rule: "scripted effects are top-level keyed blocks; the body must be assembled from indexed effect templates and scope/container gates",
        },
    )
}

pub(crate) fn cmd_scripted_trigger_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "scripted-trigger-plan",
            common_dir: "scripted_triggers",
            id_args: &["trigger", "id", "name"],
            value_keys: &[],
            default_file_suffix: "_scripted_triggers.txt",
            template_rule: "scripted triggers are top-level keyed blocks; trigger contents must come from indexed trigger templates",
        },
    )
}

pub(crate) fn cmd_scripted_localisation_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "scripted-localisation-plan",
            common_dir: "scripted_localisation",
            id_args: &["key", "id", "name"],
            value_keys: &["name"],
            default_file_suffix: "_scripted_loc.txt",
            template_rule: "scripted localisation ids are discovered from `name = <id>`; create a dedicated defined_text block only through a later writer",
        },
    )
}

pub(crate) fn cmd_opinion_modifier_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "opinion-modifier-plan",
            common_dir: "opinion_modifiers",
            id_args: &["modifier", "id"],
            value_keys: &[],
            default_file_suffix: "_opinion_modifiers.txt",
            template_rule:
                "opinion modifiers are top-level keyed blocks; duplicate keys are blockers",
        },
    )
}

pub(crate) fn cmd_game_rule_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "game-rule-plan",
            common_dir: "game_rules",
            id_args: &["rule", "id", "name"],
            value_keys: &["name"],
            default_file_suffix: "_game_rules.txt",
            template_rule: "game rules are discovered from `name = <id>` inside game_rule blocks; options need a later schema-aware writer",
        },
    )
}

pub(crate) fn cmd_bookmark_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "bookmark-plan",
            common_dir: "bookmarks",
            id_args: &["bookmark", "id", "name"],
            value_keys: &["name"],
            default_file_suffix: "_bookmarks.txt",
            template_rule: "bookmarks are discovered from `name = <id>`; country entries and dates need a later schema-aware writer",
        },
    )
}

pub(crate) fn cmd_bop_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "bop-plan",
            common_dir: "bop",
            id_args: &["bop", "id"],
            value_keys: &["id"],
            default_file_suffix: "_bop.txt",
            template_rule: "balance-of-power objects are discovered from `id = <id>`; range sides need a later schema-aware writer",
        },
    )
}

pub(crate) fn cmd_ai_strategy_definition_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "ai-strategy-definition-plan",
            common_dir: "ai_strategy",
            id_args: &["strategy", "id", "name"],
            value_keys: &["type", "id"],
            default_file_suffix: "_ai_strategy.txt",
            template_rule: "AI strategy entries must use indexed strategy types, ids, and target scopes; route logic must be checked before apply",
        },
    )
}

pub(crate) fn cmd_ai_strategy_plan_file(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "ai-strategy-plan-file",
            common_dir: "ai_strategy_plans",
            id_args: &["strategy-id", "plan", "id"],
            value_keys: &["id"],
            default_file_suffix: "_ai_strategy_plan.txt",
            template_rule: "AI strategy plans are discovered from `id = <id>`; strategy contents must use indexed AI strategy types",
        },
    )
}

pub(crate) fn cmd_character_common_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "character-common-plan",
            common_dir: "characters",
            id_args: &["character", "id"],
            value_keys: &["id"],
            default_file_suffix: "_characters.txt",
            template_rule: "characters require portrait, traits, ideology, advisor/leader roles, localisation, and history recruit evidence before a schema writer may apply",
        },
    )
}

pub(crate) fn cmd_country_leader_common_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "country-leader-common-plan",
            common_dir: "country_leader",
            id_args: &["leader", "id", "name"],
            value_keys: &["id", "name"],
            default_file_suffix: "_country_leader.txt",
            template_rule: "legacy country leaders are dependency-style sensitive; prefer indexed parent syntax and block if the target uses common/characters",
        },
    )
}

pub(crate) fn cmd_unit_common_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "unit-common-plan",
            common_dir: "units",
            id_args: &["unit", "id", "name"],
            value_keys: &["type", "id"],
            default_file_suffix: "_units.txt",
            template_rule: "unit definitions must be resolved through unit-taxonomy-build; unknown parent-mod units remain questions, not guessed aliases",
        },
    )
}

pub(crate) fn cmd_technology_common_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "technology-common-plan",
            common_dir: "technologies",
            id_args: &["technology", "tech", "id"],
            value_keys: &["id"],
            default_file_suffix: "_technologies.txt",
            template_rule: "technologies require indexed folder/tree/category/equipment references and cannot be created from a name alone",
        },
    )
}

pub(crate) fn cmd_mio_common_plan(args: &[String]) -> Result<(), String> {
    cmd_common_definition_plan(
        args,
        CommonSystemSpec {
            command: "mio-common-plan",
            common_dir: "military_industrial_organization",
            id_args: &["mio", "organization", "id"],
            value_keys: &["id"],
            default_file_suffix: "_mio.txt",
            template_rule: "MIO content must stay in MIO containers; MIO modifiers are blockers if routed into ideas, states, or country history",
        },
    )
}

pub(crate) fn cmd_common_writer_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let system = require_value(&map, "system")?;
    match normalize_common_writer_system(&system).as_str() {
        "on_actions" => cmd_on_action_insert_plan(args),
        "scripted_effects" => cmd_scripted_effect_plan(args),
        "scripted_triggers" => cmd_scripted_trigger_plan(args),
        "scripted_localisation" => cmd_scripted_localisation_plan(args),
        "opinion_modifiers" => cmd_opinion_modifier_plan(args),
        "bookmarks" => cmd_bookmark_plan(args),
        "game_rules" => cmd_game_rule_plan(args),
        "bop" => cmd_bop_plan(args),
        "ai_strategy" => cmd_ai_strategy_definition_plan(args),
        "ai_strategy_plans" => cmd_ai_strategy_plan_file(args),
        "characters" => cmd_character_common_plan(args),
        "country_leader" => cmd_country_leader_common_plan(args),
        "units" => cmd_unit_common_plan(args),
        "technologies" => cmd_technology_common_plan(args),
        "military_industrial_organization" => cmd_mio_common_plan(args),
        other => Err(format!(
            "unsupported common writer system `{other}`; run common-writer-registry for supported systems and writer policies"
        )),
    }
}

pub(crate) fn cmd_common_writer_apply(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !text.contains("\"schema\": \"hoi4skill.common_definition_plan.v1\"")
        && !text.contains("\"schema\": \"hoi4skill.on_action_insert_plan.v1\"")
    {
        blockers.push("input is not a supported common writer plan".to_string());
    }
    if !text.contains("\"ok\": true") {
        blockers.push("common writer plan is not ok".to_string());
    }
    if !map.flags.contains("execute") {
        blockers.push("common-writer-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("common-writer-apply requires --final-check".to_string());
    }
    if !map.flags.contains("atomic") {
        blockers.push("common-writer-apply requires --atomic".to_string());
    }
    let changed_files = common_writer_plan_changed_files(&text);
    if changed_files.is_empty() {
        blockers.push("common writer plan has no target changed_files".to_string());
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| PathBuf::from(".hoi4skill").join("common_writer_apply"));
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let changed_path = output_dir.join("changed_files.txt");
    fs::write(&changed_path, changed_files.join("\n"))
        .map_err(|e| format!("write {}: {e}", changed_path.display()))?;
    let rollback_path = output_dir.join("rollback_plan.md");
    fs::write(
        &rollback_path,
        common_writer_rollback_markdown(&input, &changed_files),
    )
    .map_err(|e| format!("write {}: {e}", rollback_path.display()))?;
    let ok = blockers.is_empty();
    let report = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"execute\": {},\n  \"final_check\": {},\n  \"atomic\": {},\n  \"changed_files\": {},\n  \"changed_files_report\": {},\n  \"rollback_plan\": {},\n  \"blockers\": {},\n  \"rules\": {}\n}}\n",
        json_str("hoi4skill.common_writer_apply.v1"),
        json_bool(ok),
        json_str(if ok { "common_writer_review_pack_ready" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_bool(map.flags.contains("execute")),
        json_bool(map.flags.contains("final-check")),
        json_bool(map.flags.contains("atomic")),
        json_array(&changed_files),
        json_str(&changed_path.display().to_string()),
        json_str(&rollback_path.display().to_string()),
        json_array(&blockers),
        json_array(&[
            "common-writer-apply is the P73 apply gate; schema-specific writers must consume this review pack before mutating common files".to_string(),
            "final release still requires validate --strict-code-index and runtime-evidence-gate".to_string(),
        ])
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn cmd_common_definition_plan(args: &[String], spec: CommonSystemSpec) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let id = first_present_value(&map, spec.id_args)
        .ok_or_else(|| format!("missing one of {}", spec.id_args.join(", ")))?;
    let target_file = value(&map, "target-file")
        .map(str::to_string)
        .unwrap_or_else(|| {
            format!(
                "common/{}/{}{}",
                spec.common_dir,
                sanitize_common_file_stem(&id),
                spec.default_file_suffix
            )
        });
    let allow_existing = map.flags.contains("allow-existing");
    let roots = source_roots(&map, &target_root)?;
    let matches = collect_common_definition_matches(&roots, spec.common_dir, &id, spec.value_keys)?;

    let mut blockers = Vec::new();
    if !allow_existing && !matches.is_empty() {
        blockers.push(format!(
            "{} `{id}` already exists; pass --allow-existing only when intentionally extending it",
            spec.common_dir
        ));
    }
    if !target_file.starts_with(&format!("common/{}/", spec.common_dir)) {
        blockers.push(format!(
            "--target-file must stay under common/{}/",
            spec.common_dir
        ));
    }

    let operations = if blockers.is_empty() {
        vec![format!(
            "plan {} `{id}` in {target_file}; final writer must use a schema-specific template",
            spec.common_dir
        )]
    } else {
        Vec::new()
    };
    let ok = blockers.is_empty();
    let json = common_definition_plan_json(CommonDefinitionReport {
        ok,
        command: spec.command,
        common_dir: spec.common_dir,
        target_root: &target_root,
        id: &id,
        target_file: &target_file,
        roots: &roots,
        matches: &matches,
        operations: &operations,
        blockers: &blockers,
        template_rule: spec.template_rule,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

fn source_roots(map: &ArgMap, target_root: &Path) -> Result<Vec<SourceRoot>, String> {
    let mut roots = Vec::new();
    roots.push(SourceRoot {
        role: "target",
        root: target_root.to_path_buf(),
    });
    for raw in repeated_values(map, "mod-path") {
        let root = resolve_mod_root(&normalize_path(raw)?)?.root;
        if !roots.iter().any(|entry| entry.root == root) {
            roots.push(SourceRoot {
                role: "parent",
                root,
            });
        }
    }
    if let Some(raw) = value(map, "game-root") {
        let root = normalize_path(raw)?;
        if !roots.iter().any(|entry| entry.root == root) {
            roots.push(SourceRoot { role: "game", root });
        }
    }
    Ok(roots)
}

fn first_present_value(map: &ArgMap, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value(map, key).map(str::to_string))
}
