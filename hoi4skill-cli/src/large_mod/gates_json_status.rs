#[allow(unused_imports)]
use super::*;

pub(super) fn compact_request_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("；")
}

pub(super) fn ascii_slug(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if (ch.is_ascii_whitespace() || ch == '_' || ch == '-') && !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "user_focus".to_string()
    } else {
        out
    }
}

pub(super) fn write_work_package_run_input_templates(
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
    output_dir: &Path,
) -> Result<Vec<WorkPackageRunInputTemplate>, String> {
    let input_dir = output_dir.join("inputs");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let templates = vec![
        WorkPackageRunInputTemplate {
            kind: "style_context",
            path: input_dir.join("style_context.md"),
            required: false,
            writer: "work-package-style-context",
        },
        WorkPackageRunInputTemplate {
            kind: "focus_layout",
            path: input_dir.join("focus_layout.txt"),
            required: true,
            writer: "apply-focus-layout",
        },
        WorkPackageRunInputTemplate {
            kind: "event_cards",
            path: input_dir.join("event_cards.txt"),
            required: true,
            writer: "apply-event-cards",
        },
        WorkPackageRunInputTemplate {
            kind: "feature_cards",
            path: input_dir.join("feature_cards.txt"),
            required: true,
            writer: "apply-feature-cards",
        },
        WorkPackageRunInputTemplate {
            kind: "intent",
            path: input_dir.join("intent.txt"),
            required: true,
            writer: "author-intent",
        },
        WorkPackageRunInputTemplate {
            kind: "dynamic_modifier_intent",
            path: input_dir.join("dynamic_modifier_intent.txt"),
            required: false,
            writer: "plan-dynamic-modifier-change",
        },
        WorkPackageRunInputTemplate {
            kind: "localisation_placeholders",
            path: input_dir.join("localisation_placeholders.txt"),
            required: true,
            writer: "author-placeholder-plan",
        },
        WorkPackageRunInputTemplate {
            kind: "translated_localisation",
            path: input_dir.join("translated_l_simp_chinese.yml"),
            required: false,
            writer: "translate-localisation --apply",
        },
    ];
    for template in &templates {
        let text = work_package_run_input_template_text(template.kind, package, blueprint);
        write_if_missing(&template.path, text.as_bytes())?;
    }
    Ok(templates)
}

pub(super) fn work_package_run_input_template_text(
    kind: &str,
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
) -> String {
    let token = package_token(package);
    let tag = package_tag(package).unwrap_or_else(|| "TAG".to_string());
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), token);
    match kind {
        "focus_layout" => format!(
            "# hoi4skill.work_package_input.focus_layout.v1\n# package: {}\n# Fill this with structured focus layout; Rust writer emits Clausewitz.\n开局整顿 | id = {prefix}_opening | x = 0 | y = 0 | 奖励 = 政治点数 +50\n路线分歧 | id = {prefix}_route_split | x = -1 | y = 1 | 前置 = {prefix}_opening | 奖励 = 稳定度 +5%\n制度巩固 | id = {prefix}_institutional_reform | x = 1 | y = 1 | 前置 = {prefix}_opening | 奖励 = 战争支持度 +5%\n",
            package.id
        ),
        "event_cards" => format!(
            "# hoi4skill.work_package_input.event_cards.v1\n# package: {}\n事件：开局政治会议\n类型：country_event\n标题：政治会议召开\n描述：各派代表已经抵达首都，新的路线争论将决定国家命运。\n选项：维持现状\n效果：政治点数 +25\n选项：推动改革\n效果：稳定度 +3%\n",
            package.id
        ),
        "feature_cards" => format!(
            "# hoi4skill.work_package_input.feature_cards.v1\n# package: {}\n决议：召开地方整顿会议\n描述：地方派系必须重新接受中央协调。\n花费：25\n效果：稳定度 +2%\n\n民族精神：临时政治妥协\n描述：各派暂时停止公开争斗，但深层矛盾仍在积累。\n效果：稳定度 +5%\n",
            package.id
        ),
        "intent" => format!(
            "# hoi4skill.work_package_input.intent.v1\n# One natural-language effect per line. CLI compiles and rejects unindexed syntax.\n{}：战争正当化 = -10%\n新增民族精神：临时政治妥协，稳定度 +5%\n",
            blueprint.acronym
        ),
        "dynamic_modifier_intent" => {
            "# hoi4skill.work_package_input.dynamic_modifier_intent.v1\n# Use only for indexed dynamic modifiers; do not describe national spirits here.\n中国制造 的效果 建造速度 +10%\n生产效率上限 +0.05\n".to_string()
        }
        "localisation_placeholders" => format!(
            "# hoi4skill.work_package_input.localisation_placeholders.v1\n# Use user-visible prose with tokens; unresolved tokens require questions, not invention.\n【红色：【{tag}国旗】【{tag}领导人】】宣布新的政治路线已经开始执行。\n"
        ),
        "translated_localisation" => {
            "l_simp_chinese:\n # Paste reviewed translated localisation here before running translate-localisation --apply.\n".to_string()
        }
        "style_context" => "# hoi4skill.work_package_input.style_context.v1\n# Optional. Generate with:\n# hoi4skill work-package-style-context --style-mod <local style mod> --output style_context.md\n# Use this for style density, cadence, and structure only. Do not copy source prose.\n".to_string(),
        _ => String::new(),
    }
}

pub(super) fn work_package_run_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    output_dir: &Path,
    input_templates: &[WorkPackageRunInputTemplate],
    map: &ArgMap,
) -> Result<String, String> {
    let root = mod_root.display().to_string();
    let package_token = package_token(package);
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    let game_root = value(map, "game-root")
        .map(str::to_string)
        .unwrap_or_else(|| "<HOI4 root>".to_string());
    let mod_paths = repeated_values(map, "mod-path")
        .iter()
        .map(|path| path.to_string())
        .collect::<Vec<_>>();
    let style_mods = repeated_values(map, "style-mod")
        .iter()
        .map(|path| path.to_string())
        .collect::<Vec<_>>();
    let request = value(map, "request").unwrap_or("");
    let changed_file = value(map, "changed-file")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{}.txt", package.id))
                .display()
                .to_string()
        });
    let text_source = value(map, "text-source")
        .or_else(|| value(map, "input"))
        .map(str::to_string)
        .unwrap_or_else(|| "<user request or authoring source>".to_string());
    let authoring_dir = output_dir.join("authoring");
    let lanes =
        work_package_run_content_lanes(package, tag.as_deref(), &namespace, &root, output_dir);
    let evidence_commands = work_package_run_evidence_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        &changed_file,
        &text_source,
    );
    let writer_commands = work_package_run_writer_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        tag.as_deref(),
        output_dir,
        &style_mods,
    );
    let gate_commands = work_package_run_gate_commands(
        package,
        &root,
        &game_root,
        &mod_paths,
        &changed_file,
        &text_source,
    );
    let artifacts = work_package_run_artifacts(package, &root, output_dir);
    let input_template_json = input_templates
        .iter()
        .map(WorkPackageRunInputTemplate::to_json)
        .collect::<Vec<_>>();
    let stop_conditions = work_package_run_stop_conditions();
    let can_author = start_state.blocked_by.is_empty();
    let requires_game_root = !value(map, "game-root")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);

    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_run.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"output_dir\": {},\n  \"request\": {},\n  \"game_root\": {},\n  \"mod_paths\": {},\n  \"style_mods\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {},\n    \"token\": {},\n    \"tag\": {},\n    \"namespace\": {},\n    \"state\": {},\n    \"can_author\": {},\n    \"blocked_by\": {}\n  }},\n  \"authoring_pack\": {{\n    \"dir\": {},\n    \"start\": {},\n    \"plan\": {},\n    \"context\": {},\n    \"assets\": {},\n    \"manifest\": {}\n  }},\n  \"input_templates\": [{}],\n  \"content_lanes\": [{}],\n  \"ai_output_contract\": {},\n  \"evidence_commands\": {},\n  \"writer_commands\": {},\n  \"gate_commands\": {},\n  \"artifacts\": [{}],\n  \"safety\": {{\n    \"final_code_allowed\": false,\n    \"requires_game_root_before_final_code\": {},\n    \"requires_strict_code_index\": true,\n    \"requires_text_alignment\": true,\n    \"requires_boundary_gate\": true,\n    \"requires_release_gate\": true,\n    \"blocked_until_writer_outputs_exist\": true\n  }},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(request),
        json_str(&game_root),
        json_array(&mod_paths),
        json_array(&style_mods),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&package_token),
        json_optional_str(tag.as_deref()),
        json_str(&namespace),
        json_str(&start_state.state),
        json_bool(can_author),
        json_array(&start_state.blocked_by),
        json_str(&authoring_dir.display().to_string()),
        json_str(&authoring_dir.join("start.md").display().to_string()),
        json_str(&authoring_dir.join("plan.json").display().to_string()),
        json_str(&authoring_dir.join("context.md").display().to_string()),
        json_str(&authoring_dir.join("assets.md").display().to_string()),
        json_str(&authoring_dir.join("manifest.json").display().to_string()),
        input_template_json.join(",\n    "),
        lanes.join(",\n    "),
        work_package_run_ai_output_contract_json(),
        json_array(&evidence_commands),
        json_array(&writer_commands),
        json_array(&gate_commands),
        artifacts.join(",\n    "),
        json_bool(requires_game_root),
        json_array(&stop_conditions),
    ))
}

pub(super) fn work_package_run_content_lanes(
    package: &WorkPackage,
    tag: Option<&str>,
    namespace: &str,
    root: &str,
    output_dir: &Path,
) -> Vec<String> {
    let tag = tag.unwrap_or("<TAG>");
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), package_token(package));
    let inputs = output_dir.join("inputs");
    [
        (
            "style_context",
            inputs.join("style_context.md"),
            "safe style profile from user-selected local mods; structure and cadence only",
            "hoi4skill work-package-style-context --style-mod <local style mod>".to_string(),
            "anti-copy style context, built-in event templates, focus/idea/event density profile",
        ),
        (
            "national_focus",
            inputs.join("focus_layout.txt"),
            "structured focus layout cards",
            format!("hoi4skill apply-focus-layout --tag {tag} --prefix {prefix} --final-check"),
            "focus ids, prerequisites, rewards, localisation titles and descriptions",
        ),
        (
            "event_chain",
            inputs.join("event_cards.txt"),
            "event cards with options, triggers, effects, pictures, localisation",
            format!("hoi4skill apply-event-cards --namespace {namespace} --final-check"),
            "event ids, namespace reservations, options, descriptions, follow-up links",
        ),
        (
            "decisions",
            inputs.join("feature_cards.txt"),
            "feature cards for decisions and categories",
            format!("hoi4skill apply-feature-cards --tag {tag} --prefix {prefix} --final-check"),
            "decision category, visible/available/remove/effect blocks, AI weights",
        ),
        (
            "national_spirits",
            inputs.join("intent.txt"),
            "natural-language author intent for focus/event/decision effects, ideas, localisation, and dynamic modifiers",
            format!("hoi4skill author-intent --tag {tag} --prefix {prefix} --execute --final-check"),
            "Rust-routed authoring through focus/event/decision writers, add_ideas/remove_ideas/swap_ideas, and idea modifiers",
        ),
        (
            "dynamic_modifiers",
            inputs.join("dynamic_modifier_intent.txt"),
            "dynamic modifier change intent plus scripted_effect reuse plan",
            format!(
                "hoi4skill plan-dynamic-modifier-change --game-root <HOI4 root> --output {}",
                work_package_run_report_path(root, "dynamic_modifier_change_plan.json")
            ),
            "scripted_effect protocol, tooltip, temp variables, no national-spirit misuse",
        ),
        (
            "localisation",
            inputs.join("localisation_placeholders.txt"),
            "player-visible text and token placeholders",
            "hoi4skill author-placeholder-plan --game-root <HOI4 root>".to_string(),
            "Chinese localisation keys, icons, flags, leaders, color tokens, text alignment",
        ),
    ]
    .into_iter()
    .map(|(kind, input, model_input, writer, final_gate)| {
        format!(
            "{{\"kind\": {}, \"input\": {}, \"model_input\": {}, \"writer_or_checker\": {}, \"final_gate\": {}}}",
            json_str(kind),
            json_str(&input.display().to_string()),
            json_str(model_input),
            json_str(&writer),
            json_str(final_gate)
        )
    })
    .collect()
}

pub(super) fn work_package_run_ai_output_contract_json() -> String {
    let allowed = vec![
        "natural-language intent".to_string(),
        "structured focus layout cards".to_string(),
        "event cards".to_string(),
        "feature cards for decisions, ideas, and reusable effects".to_string(),
        "style context from user-selected local mods".to_string(),
        "localisation text with explicit tokens".to_string(),
    ];
    let forbidden = vec![
        "raw Clausewitz code emitted directly by the model".to_string(),
        "unindexed effects, triggers, modifiers, sprites, pictures, technologies, resources, or tags".to_string(),
        "dynamic modifiers represented as national spirits".to_string(),
        "English localisation or extra systems unless the literal user request authorizes them".to_string(),
        "placeholder ids, TODO script, invented tags, invented icons, or invented leader tokens".to_string(),
    ];
    format!(
        "{{\"schema\": {}, \"model_final_code_allowed\": false, \"rust_writer_required\": true, \"allowed_outputs\": {}, \"forbidden_outputs\": {}}}",
        json_str("hoi4skill.ai_output_contract.v1"),
        json_array(&allowed),
        json_array(&forbidden),
    )
}

pub(super) fn work_package_run_evidence_commands(
    package: &WorkPackage,
    root: &str,
    game_root: &str,
    mod_paths: &[String],
    changed_file: &str,
    text_source: &str,
) -> Vec<String> {
    let namespace = package.id.replace('-', "_");
    let mod_path_args = work_package_run_mod_path_args(mod_paths);
    let report = |name: String| work_package_run_report_path(root, &name);
    vec![
        format!(
            "hoi4skill detect-hoi4-path --hoi4-path {game_root} --output {}",
            report("hoi4_path.json".to_string())
        ),
        format!(
            "hoi4skill build-mod-index {root} --output {}",
            report("mod_index.json".to_string())
        ),
        format!(
            "hoi4skill code-catalog --game-root {game_root}{mod_path_args} --output {}",
            report("code_catalog.json".to_string())
        ),
        format!(
            "hoi4skill feature-context {root} --output {}",
            report(format!("feature_context_{}.md", package.id))
        ),
        format!(
            "hoi4skill reserve-id {root} --kind event --namespace {namespace} --output {}",
            report(format!("reserve_{}.json", package.id))
        ),
        format!(
            "hoi4skill check-work-package-boundary --mod-root {root} --package {} --changed-file {changed_file} --strict-names --fail-on-violation --output {}",
            package.id,
            report(format!("boundary_{}.json", package.id))
        ),
        format!(
            "hoi4skill check-text-alignment --mod-root {root} --input {text_source} --output {}",
            report("text_alignment.json".to_string())
        ),
    ]
}

pub(super) fn work_package_run_writer_commands(
    package: &WorkPackage,
    root: &str,
    game_root: &str,
    mod_paths: &[String],
    tag: Option<&str>,
    output_dir: &Path,
    style_mods: &[String],
) -> Vec<String> {
    let tag = tag.unwrap_or("<TAG>");
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), package_token(package));
    let mod_path_args = work_package_run_mod_path_args(mod_paths);
    let inputs = output_dir.join("inputs");
    let focus_input = inputs.join("focus_layout.txt").display().to_string();
    let event_input = inputs.join("event_cards.txt").display().to_string();
    let feature_input = inputs.join("feature_cards.txt").display().to_string();
    let intent_input = inputs.join("intent.txt").display().to_string();
    let dynamic_input = inputs
        .join("dynamic_modifier_intent.txt")
        .display()
        .to_string();
    let placeholders_input = inputs
        .join("localisation_placeholders.txt")
        .display()
        .to_string();
    let translated_input = inputs
        .join("translated_l_simp_chinese.yml")
        .display()
        .to_string();
    let style_output = inputs.join("style_context.md").display().to_string();
    let report = |name: String| work_package_run_report_path(root, &name);
    let style_mod_args = if style_mods.is_empty() {
        " --style-mod <local style mod>".to_string()
    } else {
        style_mods
            .iter()
            .map(|path| format!(" --style-mod {path}"))
            .collect::<Vec<_>>()
            .join("")
    };
    vec![
        format!("hoi4skill work-package-style-context{style_mod_args} --language all --template auto --output {style_output}"),
        format!("hoi4skill author-intent --input {intent_input} --execute --mod-root {root} --tag {tag} --prefix {prefix} --game-root {game_root}{mod_path_args} --final-check --output {}", report(format!("author_intent_{}.json", package.id))),
        format!("hoi4skill compile-intent --input {intent_input} --kind auto --tag {tag} --prefix {prefix} --game-root {game_root}{mod_path_args} --strict-code-index --require-final-code --output {}", report(format!("compile_intent_{}.json", package.id))),
        format!("hoi4skill apply-focus-layout --input {focus_input} --mod-root {root} --tag {tag} --prefix {prefix} --game-root {game_root}{mod_path_args} --final-check --output {}", report(format!("apply_focus_{}.json", package.id))),
        format!("hoi4skill apply-event-cards --input {event_input} --mod-root {root} --tag {tag} --prefix {prefix} --game-root {game_root}{mod_path_args} --final-check --output {}", report(format!("apply_events_{}.json", package.id))),
        format!("hoi4skill apply-feature-cards --input {feature_input} --mod-root {root} --tag {tag} --prefix {prefix} --game-root {game_root}{mod_path_args} --final-check --output {}", report(format!("apply_features_{}.json", package.id))),
        format!("hoi4skill plan-dynamic-modifier-change --input {dynamic_input} --game-root {game_root}{mod_path_args} --output {}", report(format!("dynamic_modifier_change_plan_{}.json", package.id))),
        format!("hoi4skill author-placeholder-plan --input {placeholders_input} --game-root {game_root}{mod_path_args} --output {}", report(format!("placeholder_plan_{}.json", package.id))),
        format!("hoi4skill translate-localisation --mod-root {root} --from english --to simp_chinese --translated-input {translated_input} --apply --report {}", report(format!("translation_apply_{}.json", package.id))),
    ]
}

pub(super) fn work_package_run_gate_commands(
    package: &WorkPackage,
    root: &str,
    game_root: &str,
    mod_paths: &[String],
    changed_file: &str,
    text_source: &str,
) -> Vec<String> {
    let mod_path_args = work_package_run_mod_path_args(mod_paths);
    let report = |name: String| work_package_run_report_path(root, &name);
    vec![
        format!("hoi4skill validate {root} --game-root {game_root}{mod_path_args} --strict-code-index --changed-only --changed-file {changed_file} --output {}", report(format!("validation_{}.json", package.id))),
        format!("hoi4skill validate-repair-context {root} --game-root {game_root}{mod_path_args} --changed-only --changed-file {changed_file} --output {}", report(format!("validation_repair_context_{}.json", package.id))),
        format!(
            "hoi4skill large-mod-ai-output-insurance --mod-root {root} --package {} --input <failed_output.md> --game-root {game_root}{mod_path_args} --output {} --markdown-output {}",
            package.id,
            report(format!("ai_output_insurance_{}.json", package.id)),
            report(format!("ai_output_insurance_{}.md", package.id))
        ),
        format!("hoi4skill loc-audit {root} --output {}", report("loc_audit.json".to_string())),
        format!("hoi4skill check-text-alignment --mod-root {root} --input {text_source} --output {}", report("text_alignment.json".to_string())),
        format!("hoi4skill gfx-audit {root} --output {}", report("gfx_audit.json".to_string())),
        format!("hoi4skill logic-audit {root} --output {}", report("logic_audit.json".to_string())),
        format!("hoi4skill work-package-status --mod-root {root} --package {} --output {}", package.id, report(format!("status_{}.json", package.id))),
        format!("hoi4skill work-package-readiness --mod-root {root} --package {} --output {}", package.id, report(format!("readiness_{}.json", package.id))),
        format!("hoi4skill work-package-handoff --mod-root {root} --package {} --output {}", package.id, report(format!("handoff_{}.md", package.id))),
        format!("hoi4skill work-package-merge-gate --mod-root {root} --package {} --output {}", package.id, report(format!("merge_gate_{}.json", package.id))),
        format!("hoi4skill large-mod-capability-audit --mod-root {root} --package {} --output {}", package.id, report(format!("capability_{}.json", package.id))),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output {}", report("release_gate.json".to_string())),
    ]
}

pub(super) fn work_package_run_mod_path_args(mod_paths: &[String]) -> String {
    mod_paths
        .iter()
        .map(|path| format!(" --mod-path {path}"))
        .collect::<Vec<_>>()
        .join("")
}

pub(super) fn work_package_run_report_path(root: &str, file_name: &str) -> String {
    let root = root.trim_end_matches(['/', '\\']);
    format!("{root}/.hoi4skill/{file_name}")
}

pub(super) fn work_package_run_artifacts(
    package: &WorkPackage,
    root: &str,
    output_dir: &Path,
) -> Vec<String> {
    [
        ("run_manifest", output_dir.join("run.json")),
        (
            "authoring_start",
            output_dir.join("authoring").join("start.md"),
        ),
        (
            "authoring_plan",
            output_dir.join("authoring").join("plan.json"),
        ),
        (
            "authoring_context",
            output_dir.join("authoring").join("context.md"),
        ),
        (
            "authoring_assets",
            output_dir.join("authoring").join("assets.md"),
        ),
        (
            "style_context",
            output_dir.join("inputs").join("style_context.md"),
        ),
        (
            "package_boundary",
            PathBuf::from(work_package_run_report_path(
                root,
                &format!("boundary_{}.json", package.id),
            )),
        ),
        (
            "package_status",
            PathBuf::from(work_package_run_report_path(
                root,
                &format!("status_{}.json", package.id),
            )),
        ),
        (
            "package_validation",
            PathBuf::from(work_package_run_report_path(
                root,
                &format!("validation_{}.json", package.id),
            )),
        ),
        (
            "package_handoff",
            PathBuf::from(work_package_run_report_path(
                root,
                &format!("handoff_{}.md", package.id),
            )),
        ),
        (
            "release_gate",
            PathBuf::from(work_package_run_report_path(root, "release_gate.json")),
        ),
    ]
    .into_iter()
    .map(|(kind, path)| {
        format!(
            "{{\"kind\": {}, \"path\": {}}}",
            json_str(kind),
            json_str(&path.display().to_string())
        )
    })
    .collect()
}

pub(super) fn work_package_run_stop_conditions() -> Vec<String> {
    vec![
        "Stop if package.state is blocked_by_dependencies or can_author is false.".to_string(),
        "Stop if detect-hoi4-path cannot prove a local HOI4 game root before final code.".to_string(),
        "Stop if any writer command reports draft output, missing code-index evidence, or safety blockers.".to_string(),
        "Stop if dynamic modifier intent is routed to a national spirit instead of scripted_effect/dynamic modifier protocol.".to_string(),
        "Stop if localisation token lookup cannot resolve a user-visible icon, flag, leader, cosmetic tag, or color token; ask the user instead of inventing it.".to_string(),
        "Stop if check-text-alignment misses user-provided player-visible text.".to_string(),
        "Stop if boundary, validation, logic, loc, gfx, merge, playtest, regression, or release gate reports needs_review.".to_string(),
    ]
}

pub(super) struct WorkPackageRunExecution {
    pub(super) ok: bool,
    pub(super) report: String,
    pub(super) repair_bundle: Option<PathBuf>,
}

pub(super) struct WorkPackageRunRetrievedRepairContext {
    pub(super) status: String,
    pub(super) markdown_path: PathBuf,
    pub(super) json_path: PathBuf,
    pub(super) markdown: String,
}

pub(crate) struct WorkPackageRunStep {
    pub(crate) kind: String,
    pub(crate) name: String,
    pub(crate) command: String,
    pub(crate) status: String,
    pub(crate) error: Option<String>,
}

#[derive(Clone)]
pub(crate) struct WorkPackageRunFileSnapshot {
    pub(super) files: BTreeMap<String, Vec<u8>>,
}

pub(super) fn execute_work_package_run(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: &Path,
    output_dir: &Path,
    input_templates: &[WorkPackageRunInputTemplate],
    map: &ArgMap,
) -> Result<WorkPackageRunExecution, String> {
    let mut steps = Vec::new();
    let game_root = value(map, "game-root").map(str::to_string);
    let start_state = work_package_start_state(package, packages, Some(mod_root));
    if !start_state.blocked_by.is_empty() && !map.flags.contains("allow-blocked") {
        let error = format!(
            "package is blocked by dependency package(s): {}",
            start_state.blocked_by.join(", ")
        );
        steps.push(WorkPackageRunStep {
            kind: "preflight".to_string(),
            name: "dependency_gate".to_string(),
            command: "work_package_start_state".to_string(),
            status: "blocked".to_string(),
            error: Some(error.clone()),
        });
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            game_root.as_deref(),
            &steps,
            &error,
            map,
        );
    }
    let Some(game_root) = game_root
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    else {
        let error = "run-work-package --execute requires --game-root before writer execution";
        steps.push(WorkPackageRunStep {
            kind: "preflight".to_string(),
            name: "game_root_gate".to_string(),
            command: "require --game-root".to_string(),
            status: "blocked".to_string(),
            error: Some(error.to_string()),
        });
        return finish_failed_work_package_run(
            blueprint, package, mod_root, output_dir, None, &steps, error, map,
        );
    };
    for template in input_templates.iter().filter(|template| template.required) {
        if !template.path.exists() {
            let error = format!(
                "required input template is missing: {}",
                template.path.display()
            );
            steps.push(WorkPackageRunStep {
                kind: "preflight".to_string(),
                name: format!("input_template_{}", template.kind),
                command: template.path.display().to_string(),
                status: "missing".to_string(),
                error: Some(error.clone()),
            });
            return finish_failed_work_package_run(
                blueprint,
                package,
                mod_root,
                output_dir,
                Some(game_root),
                &steps,
                &error,
                map,
            );
        }
    }

    let tag = package_tag(package).unwrap_or_else(|| "TAG".to_string());
    let prefix = format!("{}_{}", tag.to_ascii_lowercase(), package_token(package));
    let mod_path_args = work_package_execute_mod_path_args(map);
    let inputs = output_dir.join("inputs");
    let report_dir = output_dir.join("execution");
    fs::create_dir_all(&report_dir).map_err(|e| format!("create {}: {e}", report_dir.display()))?;
    let style_mods = repeated_values(map, "style-mod");
    if !style_mods.is_empty() {
        let mut args = Vec::new();
        for style_mod in &style_mods {
            args.push("--style-mod".to_string());
            args.push(style_mod.to_string());
        }
        args.extend([
            "--language".to_string(),
            "all".to_string(),
            "--template".to_string(),
            "auto".to_string(),
            "--output".to_string(),
            inputs.join("style_context.md").display().to_string(),
        ]);
        let command_text = format!("hoi4skill work-package-style-context {}", args.join(" "));
        match cmd_work_package_style_context(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "pre_writer".to_string(),
                name: "style_context".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "pre_writer".to_string(),
                    name: "style_context".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &err,
                    map,
                );
            }
        }
    }
    let before_snapshot = snapshot_work_package_allowed_files(mod_root, package)?;
    let mut writer_steps = vec![
        (
            "author_intent",
            "author-intent",
            vec![
                "--input".to_string(),
                inputs.join("intent.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir.join("author_intent.json").display().to_string(),
            ],
            cmd_author_intent as fn(&[String]) -> Result<(), String>,
        ),
        (
            "compile_intent",
            "compile-intent",
            vec![
                "--input".to_string(),
                inputs.join("intent.txt").display().to_string(),
                "--kind".to_string(),
                "auto".to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--strict-code-index".to_string(),
                "--require-final-code".to_string(),
                "--output".to_string(),
                report_dir.join("compile_intent.json").display().to_string(),
            ],
            cmd_compile_intent as fn(&[String]) -> Result<(), String>,
        ),
        (
            "apply_focus_layout",
            "apply-focus-layout",
            vec![
                "--input".to_string(),
                inputs.join("focus_layout.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_focus_layout.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_focus_layout as fn(&[String]) -> Result<(), String>,
        ),
        (
            "apply_event_cards",
            "apply-event-cards",
            vec![
                "--input".to_string(),
                inputs.join("event_cards.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_event_cards.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_event_cards as fn(&[String]) -> Result<(), String>,
        ),
        (
            "apply_feature_cards",
            "apply-feature-cards",
            vec![
                "--input".to_string(),
                inputs.join("feature_cards.txt").display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("apply_feature_cards.json")
                    .display()
                    .to_string(),
            ],
            cmd_apply_feature_cards as fn(&[String]) -> Result<(), String>,
        ),
        (
            "dynamic_modifier_change",
            "plan-dynamic-modifier-change",
            vec![
                "--input".to_string(),
                inputs
                    .join("dynamic_modifier_intent.txt")
                    .display()
                    .to_string(),
                "--execute".to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--tag".to_string(),
                tag.clone(),
                "--prefix".to_string(),
                prefix.clone(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--final-check".to_string(),
                "--output".to_string(),
                report_dir
                    .join("dynamic_modifier_change_plan.json")
                    .display()
                    .to_string(),
            ],
            cmd_plan_dynamic_modifier_change as fn(&[String]) -> Result<(), String>,
        ),
    ];
    if map.flags.contains("apply-localisation") {
        writer_steps.push((
            "translate_localisation_apply",
            "translate-localisation",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--from".to_string(),
                "english".to_string(),
                "--to".to_string(),
                "simp_chinese".to_string(),
                "--translated-input".to_string(),
                inputs
                    .join("translated_l_simp_chinese.yml")
                    .display()
                    .to_string(),
                "--apply".to_string(),
                "--report".to_string(),
                report_dir
                    .join("translation_apply.json")
                    .display()
                    .to_string(),
            ],
            cmd_translate_localisation as fn(&[String]) -> Result<(), String>,
        ));
    }
    for (_, _, args, _) in &mut writer_steps {
        args.extend(mod_path_args.clone());
    }
    let mut placeholder_preflight_done = false;
    for (name, command, args, runner) in writer_steps {
        if !placeholder_preflight_done && is_work_package_mutating_writer(name) {
            let placeholder_preflight_text =
                work_package_placeholder_preflight_input(input_templates)?;
            let placeholder_preflight_input = report_dir.join("placeholder_preflight_input.txt");
            fs::write(&placeholder_preflight_input, &placeholder_preflight_text)
                .map_err(|e| format!("write {}: {e}", placeholder_preflight_input.display()))?;
            let mut placeholder_preflight_args = vec![
                "--input".to_string(),
                placeholder_preflight_input.display().to_string(),
                "--game-root".to_string(),
                game_root.to_string(),
                "--output".to_string(),
                report_dir
                    .join("placeholder_plan.json")
                    .display()
                    .to_string(),
            ];
            placeholder_preflight_args.extend(mod_path_args.clone());
            let placeholder_preflight_command = format!(
                "hoi4skill author-placeholder-plan {}",
                placeholder_preflight_args.join(" ")
            );
            match cmd_author_placeholder_plan(&placeholder_preflight_args) {
                Ok(()) => steps.push(WorkPackageRunStep {
                    kind: "pre_writer".to_string(),
                    name: "placeholder_plan".to_string(),
                    command: placeholder_preflight_command,
                    status: "ok".to_string(),
                    error: None,
                }),
                Err(err) => {
                    steps.push(WorkPackageRunStep {
                        kind: "pre_writer".to_string(),
                        name: "placeholder_plan".to_string(),
                        command: placeholder_preflight_command,
                        status: "failed".to_string(),
                        error: Some(err.clone()),
                    });
                    return finish_failed_work_package_run(
                        blueprint,
                        package,
                        mod_root,
                        output_dir,
                        Some(game_root),
                        &steps,
                        &err,
                        map,
                    );
                }
            }
            placeholder_preflight_done = true;
        }
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "writer".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                if is_non_blocking_work_package_writer(name) {
                    steps.push(WorkPackageRunStep {
                        kind: "writer_audit".to_string(),
                        name: name.to_string(),
                        command: command_text,
                        status: "needs_review".to_string(),
                        error: Some(err),
                    });
                    continue;
                }
                steps.push(WorkPackageRunStep {
                    kind: "writer".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &err,
                    map,
                );
            }
        }
    }
    let plain_localisation_entries =
        plain_localisation_entries_from_request(value(map, "request").unwrap_or_default(), &prefix);
    if !plain_localisation_entries.is_empty() {
        let loc_path = target_localisation_path(mod_root, &tag);
        let command_text = format!(
            "hoi4skill apply-plain-localisation --mod-root {} --tag {} --prefix {} --request <author request>",
            mod_root.display(),
            tag,
            prefix
        );
        match append_localisation_entries(&loc_path, &plain_localisation_entries) {
            Ok(_) => steps.push(WorkPackageRunStep {
                kind: "writer".to_string(),
                name: "apply_plain_localisation".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "writer".to_string(),
                    name: "apply_plain_localisation".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return finish_failed_work_package_run(
                    blueprint,
                    package,
                    mod_root,
                    output_dir,
                    Some(game_root),
                    &steps,
                    &err,
                    map,
                );
            }
        }
    }
    let changed_paths = diff_work_package_allowed_files(mod_root, package, &before_snapshot)?;
    let changed_file_path = write_work_package_run_changed_file(mod_root, package, &changed_paths)?;
    steps.push(WorkPackageRunStep {
        kind: "post_gate".to_string(),
        name: "changed_file".to_string(),
        command: changed_file_path.display().to_string(),
        status: "ok".to_string(),
        error: None,
    });
    if let Err(err) = run_work_package_post_gates(
        package,
        mod_root,
        output_dir,
        &changed_file_path,
        &mut steps,
    ) {
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            Some(game_root),
            &steps,
            &err,
            map,
        );
    }
    if let Err(err) = run_work_package_success_evidence(
        package,
        mod_root,
        output_dir,
        &changed_file_path,
        &mut steps,
        map,
    ) {
        return finish_failed_work_package_run(
            blueprint,
            package,
            mod_root,
            output_dir,
            Some(game_root),
            &steps,
            &err,
            map,
        );
    }
    let report = work_package_run_execution_report_json(
        blueprint,
        package,
        mod_root,
        output_dir,
        Some(game_root),
        "ok",
        &steps,
        None,
        None,
    );
    Ok(WorkPackageRunExecution {
        ok: true,
        report,
        repair_bundle: None,
    })
}

pub(super) fn is_non_blocking_work_package_writer(name: &str) -> bool {
    matches!(name, "author_intent" | "compile_intent")
}

pub(super) fn is_work_package_mutating_writer(name: &str) -> bool {
    !is_non_blocking_work_package_writer(name)
}

pub(super) fn work_package_execute_mod_path_args(map: &ArgMap) -> Vec<String> {
    repeated_values(map, "mod-path")
        .into_iter()
        .flat_map(|path| ["--mod-path".to_string(), path.to_string()])
        .collect()
}

pub(crate) fn snapshot_work_package_allowed_files(
    mod_root: &Path,
    package: &WorkPackage,
) -> Result<WorkPackageRunFileSnapshot, String> {
    let mut files = BTreeMap::new();
    for prefix in work_package_boundary_allowed_prefixes(package) {
        let root = mod_root.join(&prefix);
        if !root.exists() {
            continue;
        }
        collect_work_package_snapshot_files(mod_root, &root, &mut files)?;
    }
    Ok(WorkPackageRunFileSnapshot { files })
}

pub(super) fn collect_work_package_snapshot_files(
    mod_root: &Path,
    root: &Path,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    if root.is_file() {
        let rel = slash_path(root.strip_prefix(mod_root).unwrap_or(root));
        if rel.starts_with(".hoi4skill/") {
            return Ok(());
        }
        let bytes = fs::read(root).map_err(|e| format!("read {}: {e}", root.display()))?;
        files.insert(rel, bytes);
        return Ok(());
    }
    if !root.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(root).map_err(|e| format!("read {}: {e}", root.display()))? {
        let entry = entry.map_err(|e| format!("read {}: {e}", root.display()))?;
        collect_work_package_snapshot_files(mod_root, &entry.path(), files)?;
    }
    Ok(())
}

pub(crate) fn diff_work_package_allowed_files(
    mod_root: &Path,
    package: &WorkPackage,
    before: &WorkPackageRunFileSnapshot,
) -> Result<Vec<String>, String> {
    let after = snapshot_work_package_allowed_files(mod_root, package)?;
    let mut changed = Vec::new();
    for (path, bytes) in &after.files {
        if before.files.get(path) != Some(bytes) {
            changed.push(path.clone());
        }
    }
    for path in before.files.keys() {
        if !after.files.contains_key(path) {
            changed.push(path.clone());
        }
    }
    changed.sort();
    changed.dedup();
    Ok(changed)
}

pub(crate) fn write_work_package_run_changed_file(
    mod_root: &Path,
    package: &WorkPackage,
    changed_paths: &[String],
) -> Result<PathBuf, String> {
    let path = mod_root
        .join(".hoi4skill")
        .join(format!("changed_{}.txt", package.id));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let mut text = changed_paths.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(path)
}

pub(super) fn run_work_package_post_gates(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    changed_file_path: &Path,
    steps: &mut Vec<WorkPackageRunStep>,
) -> Result<(), String> {
    let post_dir = output_dir.join("post_gates");
    fs::create_dir_all(&post_dir).map_err(|e| format!("create {}: {e}", post_dir.display()))?;
    let gates: Vec<(&str, &str, Vec<String>, fn(&[String]) -> Result<(), String>)> = vec![
        (
            "boundary_gate",
            "check-work-package-boundary",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--changed-file".to_string(),
                changed_file_path.display().to_string(),
                "--strict-names".to_string(),
                "--fail-on-violation".to_string(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("boundary_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_check_work_package_boundary as fn(&[String]) -> Result<(), String>,
        ),
        (
            "package_status",
            "work-package-status",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("status_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_status as fn(&[String]) -> Result<(), String>,
        ),
        (
            "package_readiness",
            "work-package-readiness",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("readiness_{}.json", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_readiness as fn(&[String]) -> Result<(), String>,
        ),
        (
            "package_handoff",
            "work-package-handoff",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                mod_root
                    .join(".hoi4skill")
                    .join(format!("handoff_{}.md", package.id))
                    .display()
                    .to_string(),
            ],
            cmd_work_package_handoff as fn(&[String]) -> Result<(), String>,
        ),
    ];
    for (name, command, args, runner) in gates {
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "post_gate".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "post_gate".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return Err(err);
            }
        }
    }
    let summary_path = post_dir.join("post_gates.json");
    let summary = work_package_run_steps_json("hoi4skill.work_package_post_gates.v1", steps);
    fs::write(&summary_path, summary)
        .map_err(|e| format!("write {}: {e}", summary_path.display()))?;
    Ok(())
}

pub(crate) fn run_work_package_success_evidence(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    changed_file_path: &Path,
    steps: &mut Vec<WorkPackageRunStep>,
    map: &ArgMap,
) -> Result<(), String> {
    let evidence_dir = output_dir.join("evidence");
    fs::create_dir_all(&evidence_dir)
        .map_err(|e| format!("create {}: {e}", evidence_dir.display()))?;
    let playtest_report = mod_root
        .join(".hoi4skill")
        .join(format!("playtest_{}.json", package.id));
    let playtest_plan = mod_root.join(".hoi4skill").join("playtest_plan.json");
    let playtest_gate = mod_root.join(".hoi4skill").join("playtest_gate.json");
    let package_text_alignment = mod_root
        .join(".hoi4skill")
        .join(format!("text_alignment_{}.json", package.id));
    let package_validation = mod_root
        .join(".hoi4skill")
        .join(format!("validation_{}.json", package.id));
    let package_content_audit = mod_root
        .join(".hoi4skill")
        .join(format!("content_audit_{}.json", package.id));
    let package_sample_acceptance = mod_root
        .join(".hoi4skill")
        .join(format!("sample_acceptance_{}.json", package.id));
    let content_audit = mod_root.join(".hoi4skill").join("content_audit.json");
    let evidence_pack = mod_root.join(".hoi4skill").join("evidence_pack.json");
    let review_brief = mod_root.join(".hoi4skill").join("review_brief.md");
    let release_gate = mod_root.join(".hoi4skill").join("release_gate.json");
    let run_manifest = output_dir.join("run.json");
    let expected_texts =
        author_request_alignment_expectations(value(map, "request").unwrap_or_default());
    if !expected_texts.is_empty() {
        let mut text_alignment_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            package_text_alignment.display().to_string(),
        ];
        for text in &expected_texts {
            text_alignment_args.push("--expect-text".to_string());
            text_alignment_args.push(text.clone());
        }
        let command_text = format!(
            "hoi4skill check-text-alignment {}",
            text_alignment_args.join(" ")
        );
        match cmd_check_text_alignment(&text_alignment_args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: "package_text_alignment".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: "package_text_alignment".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return Err(err);
            }
        }
    }

    let changed_paths = read_changed_paths_file(changed_file_path)?;
    if value(map, "game-root").is_none() {
        steps.push(WorkPackageRunStep {
            kind: "evidence".to_string(),
            name: "package_validation".to_string(),
            command: format!(
                "hoi4skill validate {} --game-root <missing>",
                mod_root.display()
            ),
            status: "skipped".to_string(),
            error: None,
        });
    } else if !changed_paths.is_empty() {
        let mut validation_args = vec![
            mod_root.display().to_string(),
            "--game-root".to_string(),
            require_value(map, "game-root")?.to_string(),
            "--strict-code-index".to_string(),
            "--changed-only".to_string(),
            "--output".to_string(),
            package_validation.display().to_string(),
        ];
        for mod_path in repeated_values(map, "mod-path") {
            validation_args.push("--mod-path".to_string());
            validation_args.push(mod_path.to_string());
        }
        for changed in &changed_paths {
            validation_args.push("--changed".to_string());
            validation_args.push(changed.clone());
        }
        for text in &expected_texts {
            validation_args.push("--expect-text".to_string());
            validation_args.push(text.clone());
        }
        let command_text = format!("hoi4skill validate {}", validation_args.join(" "));
        match cmd_validate(&validation_args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: "package_validation".to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: "package_validation".to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return Err(err);
            }
        }
    } else {
        steps.push(WorkPackageRunStep {
            kind: "evidence".to_string(),
            name: "package_validation".to_string(),
            command: format!(
                "hoi4skill validate {} --changed-only <no changed files>",
                mod_root.display()
            ),
            status: "skipped".to_string(),
            error: None,
        });
    }

    let args_and_runners: Vec<(&str, &str, Vec<String>, fn(&[String]) -> Result<(), String>)> = vec![
        (
            "playtest_report_skeleton",
            "work-package-playtest-report",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--result".to_string(),
                "needs_review".to_string(),
                "--summary".to_string(),
                "auto-generated after writer execution; launch HOI4 and verify focus/event/decision/national-spirit/dynamic-modifier/localisation loop before marking passed".to_string(),
                "--finding".to_string(),
                "manual in-game playtest not completed".to_string(),
                "--evidence".to_string(),
                run_manifest.display().to_string(),
                "--evidence".to_string(),
                changed_file_path.display().to_string(),
                "--output".to_string(),
                playtest_report.display().to_string(),
            ],
            cmd_work_package_playtest_report as fn(&[String]) -> Result<(), String>,
        ),
        (
            "playtest_plan",
            "large-mod-playtest-plan",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                playtest_plan.display().to_string(),
            ],
            cmd_large_mod_playtest_plan as fn(&[String]) -> Result<(), String>,
        ),
        (
            "playtest_gate",
            "large-mod-playtest-gate",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                playtest_gate.display().to_string(),
            ],
            cmd_large_mod_playtest_gate as fn(&[String]) -> Result<(), String>,
        ),
        (
            "package_content_audit",
            "large-mod-content-audit",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--output".to_string(),
                package_content_audit.display().to_string(),
            ],
            cmd_large_mod_content_audit as fn(&[String]) -> Result<(), String>,
        ),
        (
            "content_audit",
            "large-mod-content-audit",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                content_audit.display().to_string(),
            ],
            cmd_large_mod_content_audit as fn(&[String]) -> Result<(), String>,
        ),
        (
            "package_sample_acceptance",
            "large-mod-sample-acceptance",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--package".to_string(),
                package.id.clone(),
                "--check-written".to_string(),
                "--require-accepted".to_string(),
                "--output".to_string(),
                package_sample_acceptance.display().to_string(),
            ],
            cmd_large_mod_sample_acceptance as fn(&[String]) -> Result<(), String>,
        ),
        (
            "evidence_pack",
            "large-mod-evidence-pack",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                evidence_pack.display().to_string(),
            ],
            cmd_large_mod_evidence_pack as fn(&[String]) -> Result<(), String>,
        ),
        (
            "review_brief",
            "large-mod-review-brief",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                review_brief.display().to_string(),
            ],
            cmd_large_mod_review_brief as fn(&[String]) -> Result<(), String>,
        ),
        (
            "release_gate_snapshot",
            "large-mod-release-gate",
            vec![
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--output".to_string(),
                release_gate.display().to_string(),
            ],
            cmd_large_mod_release_gate as fn(&[String]) -> Result<(), String>,
        ),
    ];
    for (name, command, args, runner) in args_and_runners {
        let command_text = format!("hoi4skill {command} {}", args.join(" "));
        match runner(&args) {
            Ok(()) => steps.push(WorkPackageRunStep {
                kind: "evidence".to_string(),
                name: name.to_string(),
                command: command_text,
                status: "ok".to_string(),
                error: None,
            }),
            Err(err) => {
                steps.push(WorkPackageRunStep {
                    kind: "evidence".to_string(),
                    name: name.to_string(),
                    command: command_text,
                    status: "failed".to_string(),
                    error: Some(err.clone()),
                });
                return Err(err);
            }
        }
    }
    let summary_path = evidence_dir.join("evidence_steps.json");
    let summary = work_package_run_steps_json("hoi4skill.work_package_success_evidence.v1", steps);
    fs::write(&summary_path, summary)
        .map_err(|e| format!("write {}: {e}", summary_path.display()))?;
    if map.flags.contains("require-playtest-pass") {
        return Err(
            "run-work-package generated a needs_review playtest skeleton; rerun after real in-game playtest evidence is attached".to_string(),
        );
    }
    Ok(())
}

pub(crate) fn read_changed_paths_file(path: &Path) -> Result<Vec<String>, String> {
    let text = read_utf8_lossy(path)?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

pub(super) fn author_request_alignment_expectations(request: &str) -> Vec<String> {
    let mut out = Vec::new();
    for labels in [
        &["国策", "focus"][..],
        &["事件", "事件文案", "event text", "event"][..],
        &["决议", "decision"][..],
        &[
            "增加民族精神",
            "新增民族精神",
            "民族精神",
            "national spirit",
            "national idea",
        ][..],
        &["本地化", "localisation", "localization"][..],
    ] {
        if let Some(value) = extract_labeled_value(request, labels) {
            push_unique_alignment_expectation(&mut out, &value);
        }
    }
    let event_desc = event_description_from_user_request(request);
    if event_desc != request.trim() {
        push_unique_alignment_expectation(&mut out, &event_desc);
    }
    for title in extract_event_chain_titles(request) {
        if title != "用户需求事件" {
            push_unique_alignment_expectation(&mut out, &title);
        }
    }
    out
}

pub(super) fn push_unique_alignment_expectation(out: &mut Vec<String>, value: &str) {
    let value = cleanup_labeled_value(value);
    if !is_alignment_text_candidate(&value) {
        return;
    }
    let key = normalize_text_for_alignment(&value);
    if key.is_empty()
        || out
            .iter()
            .any(|existing| normalize_text_for_alignment(existing) == key)
    {
        return;
    }
    out.push(value);
}

pub(super) fn finish_failed_work_package_run(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> Result<WorkPackageRunExecution, String> {
    let repair_bundle = write_work_package_run_repair_bundle(
        blueprint, package, mod_root, output_dir, game_root, steps, error, map,
    )?;
    let report = work_package_run_execution_report_json(
        blueprint,
        package,
        mod_root,
        output_dir,
        game_root,
        "failed",
        steps,
        Some(error),
        Some(&repair_bundle),
    );
    Ok(WorkPackageRunExecution {
        ok: false,
        report,
        repair_bundle: Some(repair_bundle),
    })
}

pub(super) fn write_work_package_run_repair_bundle(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> Result<PathBuf, String> {
    let repair_dir = mod_root
        .join(".hoi4skill")
        .join(format!("repair_bundle_{}", package.id));
    fs::create_dir_all(&repair_dir).map_err(|e| format!("create {}: {e}", repair_dir.display()))?;
    let failed_output_path = repair_dir.join("failed_output.md");
    let repair_prompt_path = repair_dir.join("repair_prompt.md");
    let input_repair_prompt_path = repair_dir.join("input_repair_prompt.md");
    let repair_bundle_path = repair_dir.join("repair_bundle.json");
    let failed_output = work_package_run_failed_output_markdown(
        blueprint, package, mod_root, output_dir, game_root, steps, error,
    );
    fs::write(&failed_output_path, &failed_output)
        .map_err(|e| format!("write {}: {e}", failed_output_path.display()))?;
    let retrieved_context = write_work_package_run_retrieved_repair_context(
        package,
        mod_root,
        output_dir,
        &repair_dir,
        game_root,
        steps,
        error,
        map,
    )?;
    let edit_context_path = output_dir.join("authoring").join("context.md");
    let edit_context = read_utf8_lossy(&edit_context_path).unwrap_or_else(|_| {
        format!(
            "# Work Package {}\n\nNo authoring context was available.",
            package.id
        )
    });
    let failed_output_input = (failed_output_path.clone(), failed_output.clone());
    let retrieved_context_input = (
        retrieved_context.markdown_path.clone(),
        retrieved_context.markdown.clone(),
    );
    let repair_prompt = render_ai_repair_prompt(
        value(map, "request"),
        &edit_context_path,
        &edit_context,
        Some(&retrieved_context_input),
        Some(&failed_output_input),
        80_000,
        40_000,
        40_000,
    );
    fs::write(&repair_prompt_path, repair_prompt)
        .map_err(|e| format!("write {}: {e}", repair_prompt_path.display()))?;
    let input_repair_prompt = work_package_input_repair_prompt_markdown(
        package,
        mod_root,
        output_dir,
        game_root,
        &failed_output_path,
        &retrieved_context.markdown_path,
        &repair_bundle_path,
        value(map, "request"),
    );
    fs::write(&input_repair_prompt_path, input_repair_prompt)
        .map_err(|e| format!("write {}: {e}", input_repair_prompt_path.display()))?;
    let artifacts = [
        ("failed_output_pack", failed_output_path.clone()),
        (
            "retrieved_code_context",
            retrieved_context.markdown_path.clone(),
        ),
        (
            "retrieved_code_context_json",
            retrieved_context.json_path.clone(),
        ),
        ("ai_repair_prompt", repair_prompt_path.clone()),
        ("input_repair_prompt", input_repair_prompt_path.clone()),
        ("run_manifest", output_dir.join("run.json")),
        ("execution_report", output_dir.join("execution_report.json")),
    ]
    .into_iter()
    .map(|(name, path)| {
        format!(
            "{{\"name\": {}, \"path\": {}}}",
            json_str(name),
            json_str(&path.display().to_string())
        )
    })
    .collect::<Vec<_>>()
    .join(", ");
    let next_commands = vec![
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
            repair_bundle_path.display()
        ),
        format!(
            "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
            mod_root.display(),
            package.id
        ),
        format!(
            "hoi4skill large-mod-release-gate --mod-root {} --output {}",
            mod_root.display(),
            work_package_run_report_path(&mod_root.display().to_string(), "release_gate.json")
        ),
    ];
    let bundle = format!(
        "{{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": \"repair_prompt_ready\",\n  \"validation_ok\": false,\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"output_dir\": {},\n  \"package\": {},\n  \"source\": \"run-work-package\",\n  \"retrieval_status\": {},\n  \"artifacts\": [{}],\n  \"next_commands\": {}\n}}\n",
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root),
        json_str(&repair_dir.display().to_string()),
        json_str(&package.id),
        json_str(&retrieved_context.status),
        artifacts,
        json_array(&next_commands),
    );
    fs::write(&repair_bundle_path, bundle)
        .map_err(|e| format!("write {}: {e}", repair_bundle_path.display()))?;
    Ok(repair_bundle_path)
}

pub(super) fn work_package_input_repair_prompt_markdown(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    failed_output_path: &Path,
    retrieved_context_path: &Path,
    repair_bundle_path: &Path,
    request: Option<&str>,
) -> String {
    let mut out = String::new();
    out.push_str("# Work Package Input Repair Prompt\n\n");
    out.push_str("- schema: `hoi4skill.work_package_input_repair_prompt.v1`\n");
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!("- output_dir: `{}`\n", output_dir.display()));
    out.push_str(&format!(
        "- game_root: `{}`\n",
        game_root.unwrap_or("<missing>")
    ));
    if let Some(request) = request {
        out.push_str(&format!(
            "- user_request: `{}`\n",
            truncate_chars(&request.replace('`', "'"), 500)
        ));
    }
    out.push_str(&format!(
        "- failed_output: `{}`\n",
        failed_output_path.display()
    ));
    out.push_str(&format!(
        "- retrieved_code_context: `{}`\n",
        retrieved_context_path.display()
    ));
    out.push_str("\n## Task\n\n");
    out.push_str("Repair the work-package input templates only. Return only fenced blocks whose info string starts with `hoi4skill-input:` and one of the allowed kinds below. Do not output diffs, final Clausewitz files, file paths, prose outside fenced blocks, or changes to `common/`, `events/`, `localisation/`, `interface/`, or any other final mod directory.\n");
    out.push_str("\n## Allowed Output Blocks\n\n");
    for kind in work_package_repair_input_kinds() {
        out.push_str(&format!(
            "- ```hoi4skill-input:{kind}``` writes `{}`\n",
            work_package_repair_input_filename(kind)
        ));
    }
    out.push_str("\n## Apply Command\n\n");
    out.push_str(&markdown_fence(
        "powershell",
        &format!(
            "hoi4skill apply-work-package-repair --repair-bundle \"{}\" --input \"<ai_repair_inputs.md>\" --execute --game-root \"<HOI4 root>\"",
            repair_bundle_path.display()
        ),
    ));
    let evidence_answers_path = mod_root
        .join(".hoi4skill")
        .join(format!("context_evidence_answers_{}.md", package.id));
    if let Ok(answers) = read_utf8_lossy(&evidence_answers_path) {
        out.push_str("\n## User Context Evidence Answers\n\n");
        out.push_str("- status: `recorded_not_verified`\n");
        out.push_str("- rule: Use these answers as hints only; verify symbols against local HOI4/dependency indexes before final output.\n\n");
        out.push_str(&markdown_fence(
            "markdown",
            &truncate_chars(&answers, 12_000),
        ));
    }
    let style_context_path = output_dir.join("inputs").join("style_context.md");
    out.push_str("\n## Style Context\n\n");
    out.push_str(&format!("- path: `{}`\n", style_context_path.display()));
    out.push_str("- rule: Apply this style context to repaired focus, event, idea, intent, and localisation inputs for cadence and density only.\n");
    out.push_str("- rule: Do not copy source prose, titles, option text, named jokes, or worldbuilding from style mods.\n\n");
    match read_utf8_lossy(&style_context_path) {
        Ok(text) => out.push_str(&markdown_fence(
            "markdown",
            &truncate_chars(&text, 16_000),
        )),
        Err(_) => out.push_str(
            "- No style context file exists yet; use the built-in templates and user request only.\n",
        ),
    }
    out.push_str("\n## Current Input Templates\n\n");
    let input_dir = output_dir.join("inputs");
    for kind in work_package_repair_input_kinds() {
        let filename = work_package_repair_input_filename(kind);
        let path = input_dir.join(filename);
        out.push_str(&format!("### `{kind}` -> `{}`\n\n", path.display()));
        match read_utf8_lossy(&path) {
            Ok(text) => out.push_str(&markdown_fence(
                &format!("hoi4skill-input:{kind}"),
                &truncate_chars(&text, 12_000),
            )),
            Err(_) => out.push_str("- Missing current input file; emit a complete replacement block only if this kind is needed.\n"),
        }
        out.push('\n');
    }
    out.push_str("\n## Stop Rules\n\n");
    out.push_str("- If the retrieved context lacks a required symbol, dynamic modifier helper, sprite, tag, leader, or localisation token, ask for evidence in plain text instead of inventing a block.\n");
    out.push_str("- Dynamic modifier requests belong in `dynamic_modifier_intent`, not `feature_cards`, unless the user explicitly asked for a national spirit.\n");
    out.push_str("- National spirit creation or replacement belongs in `feature_cards`/`intent`; use writer-owned structured text, not raw final files.\n");
    out.push_str("- Localisation icons, colors, flags, leaders, and cosmetic tag aliases belong in `localisation_placeholders`; unresolved tokens must remain questions, not guessed keys.\n");
    out
}

pub(super) fn work_package_repair_input_kinds() -> &'static [&'static str] {
    &[
        "focus_layout",
        "event_cards",
        "feature_cards",
        "intent",
        "dynamic_modifier_intent",
        "localisation_placeholders",
        "translated_localisation",
    ]
}

pub(super) fn write_work_package_run_retrieved_repair_context(
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    repair_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> Result<WorkPackageRunRetrievedRepairContext, String> {
    let markdown_path = repair_dir.join("retrieved_code_context.md");
    let json_path = repair_dir.join("retrieved_code_context.json");
    let queries = work_package_run_repair_queries(package, output_dir, steps, error, map);
    let context = build_work_package_run_retrieved_repair_context(
        package, mod_root, game_root, &queries, map,
    );
    fs::write(&markdown_path, &context.markdown)
        .map_err(|e| format!("write {}: {e}", markdown_path.display()))?;
    fs::write(&json_path, &context.json)
        .map_err(|e| format!("write {}: {e}", json_path.display()))?;
    Ok(WorkPackageRunRetrievedRepairContext {
        status: context.status,
        markdown_path,
        json_path,
        markdown: context.markdown,
    })
}

pub(super) struct WorkPackageRunRetrievedRepairPayload {
    pub(super) status: String,
    pub(super) markdown: String,
    pub(super) json: String,
}

pub(super) fn build_work_package_run_retrieved_repair_context(
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    queries: &[String],
    map: &ArgMap,
) -> WorkPackageRunRetrievedRepairPayload {
    let Some(game_root) = game_root.filter(|value| !value.trim().is_empty()) else {
        return work_package_run_retrieved_repair_unavailable(
            package,
            mod_root,
            None,
            queries,
            "missing_game_root",
            "No --game-root was available, so local HOI4 code retrieval was not possible.",
        );
    };
    let game_root_path = match normalize_path(game_root) {
        Ok(path) => path,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not normalize --game-root: {err}"),
            );
        }
    };
    let dependency_roots = match dependency_mod_roots(map) {
        Ok(paths) => paths,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not resolve --mod-path dependencies: {err}"),
            );
        }
    };
    let index = match build_game_index_with_mod_paths(&game_root_path, &dependency_roots) {
        Ok(index) => index,
        Err(err) => {
            return work_package_run_retrieved_repair_unavailable(
                package,
                mod_root,
                Some(game_root),
                queries,
                "unavailable",
                &format!("Could not build local strict code index: {err}"),
            );
        }
    };
    let library_path = value(map, "code-library")
        .map(normalize_path)
        .transpose()
        .ok()
        .flatten();
    let libraries = ensure_clausewitz_libraries(&game_root_path, &[], library_path.as_deref())
        .unwrap_or_default();
    let mut symbols = Vec::new();
    push_exact_indexed_symbols_from_queries(&mut symbols, &index, queries);
    for query in queries.iter().take(10) {
        for symbol in related_code_symbol_matches(&index, query, None, 6) {
            if !symbols.iter().any(|existing: &CodeSymbolMatch| {
                existing.category == symbol.category
                    && existing.kind == symbol.kind
                    && existing.symbol == symbol.symbol
            }) {
                symbols.push(symbol);
            }
            if symbols.len() >= 30 {
                break;
            }
        }
        if symbols.len() >= 30 {
            break;
        }
    }
    let mut examples = Vec::new();
    if !libraries.is_empty() {
        for query in queries.iter().take(8) {
            if let Ok(found) = query_clausewitz_libraries(&libraries, query, None, 3) {
                for example in found {
                    if !examples.iter().any(|existing: &ClausewitzExample| {
                        existing.system == example.system
                            && existing.symbol == example.symbol
                            && existing.source == example.source
                    }) {
                        examples.push(example);
                    }
                    if examples.len() >= 12 {
                        break;
                    }
                }
            }
            if examples.len() >= 12 {
                break;
            }
        }
    }
    let status = if symbols.is_empty() && examples.is_empty() {
        "no_matches"
    } else {
        "ok"
    };
    let markdown = work_package_run_retrieved_repair_markdown(
        package,
        mod_root,
        Some(game_root),
        status,
        queries,
        &symbols,
        &examples,
        None,
    );
    let json = work_package_run_retrieved_repair_json(
        package,
        mod_root,
        Some(game_root),
        status,
        queries,
        &symbols,
        &examples,
        None,
    );
    WorkPackageRunRetrievedRepairPayload {
        status: status.to_string(),
        markdown,
        json,
    }
}

pub(super) fn push_exact_indexed_symbols_from_queries(
    out: &mut Vec<CodeSymbolMatch>,
    index: &GameIndex,
    queries: &[String],
) {
    for query in queries.iter().take(40) {
        for symbol in backtick_code_symbols(query) {
            for matched in code_symbol_matches(index, &symbol, None) {
                if !out.iter().any(|existing| {
                    existing.category == matched.category
                        && existing.kind == matched.kind
                        && existing.symbol == matched.symbol
                }) {
                    out.push(matched);
                }
                if out.len() >= 30 {
                    return;
                }
            }
        }
    }
}

pub(super) fn backtick_code_symbols(text: &str) -> Vec<String> {
    let mut rest = text;
    let mut out = Vec::new();
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            break;
        };
        let symbol = rest[..end].trim();
        if author_intent_workflow_code_symbol_like(symbol)
            && !out.iter().any(|existing| existing == symbol)
        {
            out.push(symbol.to_string());
        }
        rest = &rest[end + 1..];
    }
    out
}

pub(super) fn work_package_run_retrieved_repair_unavailable(
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    queries: &[String],
    status: &str,
    reason: &str,
) -> WorkPackageRunRetrievedRepairPayload {
    let markdown = work_package_run_retrieved_repair_markdown(
        package,
        mod_root,
        game_root,
        status,
        queries,
        &[],
        &[],
        Some(reason),
    );
    let json = work_package_run_retrieved_repair_json(
        package,
        mod_root,
        game_root,
        status,
        queries,
        &[],
        &[],
        Some(reason),
    );
    WorkPackageRunRetrievedRepairPayload {
        status: status.to_string(),
        markdown,
        json,
    }
}

pub(super) fn work_package_run_repair_queries(
    package: &WorkPackage,
    output_dir: &Path,
    steps: &[WorkPackageRunStep],
    error: &str,
    map: &ArgMap,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, &package.title);
    push_work_package_repair_query(&mut queries, error);
    if let Some(request) = value(map, "request") {
        push_work_package_repair_query(&mut queries, request);
    }
    for step in steps {
        push_work_package_repair_query(&mut queries, &step.name);
        push_work_package_repair_query(&mut queries, &step.command);
        if let Some(error) = &step.error {
            push_work_package_repair_query(&mut queries, error);
        }
    }
    let inputs = output_dir.join("inputs");
    for name in [
        "intent.txt",
        "focus_layout.txt",
        "event_cards.txt",
        "feature_cards.txt",
        "dynamic_modifier_intent.txt",
        "localisation_placeholders.txt",
    ] {
        if let Ok(text) = read_utf8_lossy(&inputs.join(name)) {
            for line in text.lines() {
                push_work_package_repair_query(&mut queries, line);
            }
        }
    }
    queries.truncate(40);
    queries
}

pub(crate) fn ai_output_insurance_queries(
    package: &WorkPackage,
    source: &str,
    map: &ArgMap,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, &package.title);
    if let Some(request) = value(map, "request") {
        push_work_package_repair_query(&mut queries, request);
    }
    let analysis = analyze_large_mod_ai_output_insurance_source(source);
    if analysis.direct_clausewitz_code {
        push_work_package_repair_query(&mut queries, "compile-intent strict-code-index");
        push_work_package_repair_query(&mut queries, "structured work package inputs");
    }
    if analysis.dynamic_modifier_as_national_spirit {
        push_work_package_repair_query(&mut queries, "dynamic modifier scripted_effect protocol");
        push_work_package_repair_query(&mut queries, "custom_effect_tooltip set_temp_variable");
        push_work_package_repair_query(&mut queries, "add_dynamic_modifier dynamic_modifier");
    }
    if ai_output_mentions_localisation_placeholder_or_icon(source) {
        push_work_package_repair_query(&mut queries, "localisation placeholders icon spriteType");
        push_work_package_repair_query(&mut queries, "author-placeholder-plan localisation");
    }
    for line in source.lines() {
        for query in ai_output_insurance_error_queries(line) {
            push_work_package_repair_query(&mut queries, &query);
        }
        push_work_package_repair_query(&mut queries, line);
        for token in ai_output_insurance_code_tokens(line) {
            push_work_package_repair_query(&mut queries, &token);
        }
    }
    queries.truncate(60);
    queries
}

pub(super) fn ai_output_insurance_error_queries(line: &str) -> Vec<String> {
    let mut queries = Vec::new();
    for (needle, kind) in [
        ("unknown effect `", "effect"),
        ("unknown trigger `", "trigger"),
        ("unknown modifier `", "modifier"),
        ("unindexed effect `", "effect"),
        ("unindexed trigger `", "trigger"),
        ("unindexed modifier `", "modifier"),
        ("unindexed icon `", "resource_id"),
        ("unknown icon `", "resource_id"),
        ("unindexed country scope `", "country_tag"),
        ("unknown country tag `", "country_tag"),
        ("unknown idea `", "idea"),
        ("unindexed idea `", "idea"),
        ("event picture `", "event_picture"),
        ("unknown event picture `", "event_picture"),
    ] {
        for symbol in extract_backtick_symbols_after(line, needle) {
            push_ai_output_error_query(&mut queries, kind, &symbol);
        }
    }
    for (needle, kind) in [
        ("unknown effect ", "effect"),
        ("unknown trigger ", "trigger"),
        ("unknown modifier ", "modifier"),
        ("unindexed effect ", "effect"),
        ("unindexed trigger ", "trigger"),
        ("unindexed modifier ", "modifier"),
    ] {
        if let Some(symbol) = extract_identifier_after(line, needle) {
            push_ai_output_error_query(&mut queries, kind, &symbol);
        }
    }
    queries
}

pub(super) fn extract_backtick_symbols_after(line: &str, needle: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    let mut offset = 0usize;
    let mut symbols = Vec::new();
    while let Some(idx) = lower[offset..].find(&needle_lower) {
        let start = offset + idx + needle.len();
        let Some(rest) = line.get(start..) else {
            break;
        };
        let Some(end) = rest.find('`') else {
            break;
        };
        let symbol = rest[..end].trim();
        if !symbol.is_empty() && !symbols.iter().any(|existing| existing == symbol) {
            symbols.push(symbol.to_string());
        }
        offset = start + end + 1;
        if symbols.len() >= 8 {
            break;
        }
    }
    symbols
}

pub(super) fn extract_identifier_after(line: &str, needle: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    let idx = lower.find(&needle_lower)?;
    let start = idx + needle.len();
    let rest = line.get(start..)?.trim_start();
    let symbol = rest
        .trim_start_matches(['`', '\'', '"'])
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-' | '@')))
        .next()
        .unwrap_or("")
        .trim_matches(['`', '\'', '"']);
    (!symbol.is_empty()).then(|| symbol.to_string())
}

pub(super) fn push_ai_output_error_query(out: &mut Vec<String>, kind: &str, symbol: &str) {
    let symbol = symbol.trim();
    if symbol.is_empty() {
        return;
    }
    for query in [
        symbol.to_string(),
        format!("{kind} {symbol}"),
        format!("check-code-symbol {kind} {symbol}"),
    ] {
        if !out.iter().any(|existing| existing == &query) {
            out.push(query);
        }
    }
}

pub(super) fn ai_output_insurance_code_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    for raw in
        line.split(|ch: char| !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-' | '@')))
    {
        let token = raw
            .trim_matches(|ch: char| matches!(ch, '_' | '.' | '-' | '@'))
            .trim();
        if token.len() < 3 {
            continue;
        }
        let looks_like_code = token.contains('_')
            || token.contains('.')
            || token.starts_with("GFX")
            || token.chars().all(|ch| ch.is_ascii_uppercase());
        if looks_like_code && !tokens.iter().any(|existing| existing == token) {
            tokens.push(token.to_string());
        }
        if tokens.len() >= 20 {
            break;
        }
    }
    tokens
}

pub(super) struct LargeModAiOutputInsuranceAnalysis {
    pub(super) direct_clausewitz_code: bool,
    pub(super) dynamic_modifier_as_national_spirit: bool,
    pub(super) suspicious_code_tokens: Vec<String>,
}

impl LargeModAiOutputInsuranceAnalysis {
    pub(super) fn blocking_count(&self) -> usize {
        usize::from(self.direct_clausewitz_code)
            + usize::from(self.dynamic_modifier_as_national_spirit)
            + usize::from(!self.suspicious_code_tokens.is_empty())
    }

    pub(super) fn to_json(&self) -> String {
        let mut findings = Vec::new();
        if self.direct_clausewitz_code {
            findings.push(
                "ai_output_contains_direct_clausewitz_code_use_structured_inputs".to_string(),
            );
        }
        if self.dynamic_modifier_as_national_spirit {
            findings.push(
                "dynamic_modifier_appears_routed_through_add_ideas_or_national_spirit".to_string(),
            );
        }
        if !self.suspicious_code_tokens.is_empty() {
            findings.push("suspicious_code_tokens_require_indexed_writer_validation".to_string());
        }
        format!(
            "{{\"direct_clausewitz_code\": {}, \"dynamic_modifier_as_national_spirit\": {}, \"suspicious_code_tokens\": {}, \"blocking_count\": {}, \"findings\": {}}}",
            json_bool(self.direct_clausewitz_code),
            json_bool(self.dynamic_modifier_as_national_spirit),
            json_array(&self.suspicious_code_tokens),
            self.blocking_count(),
            json_array(&findings),
        )
    }
}

pub(super) fn analyze_large_mod_ai_output_insurance_source(
    source: &str,
) -> LargeModAiOutputInsuranceAnalysis {
    let direct_clausewitz_code = source
        .lines()
        .any(ai_output_line_looks_like_clausewitz_code);
    let dynamic_modifier_as_national_spirit = ai_output_mentions_dynamic_modifier(source)
        && source
            .lines()
            .any(|line| line.contains("add_ideas") || line.contains("swap_ideas"));
    let mut suspicious_code_tokens = Vec::new();
    for line in source.lines() {
        for token in ai_output_insurance_code_tokens(line) {
            if !suspicious_code_tokens
                .iter()
                .any(|existing| existing == &token)
            {
                suspicious_code_tokens.push(token);
            }
            if suspicious_code_tokens.len() >= 30 {
                break;
            }
        }
        if suspicious_code_tokens.len() >= 30 {
            break;
        }
    }
    LargeModAiOutputInsuranceAnalysis {
        direct_clausewitz_code,
        dynamic_modifier_as_national_spirit,
        suspicious_code_tokens,
    }
}

pub(super) fn ai_output_line_looks_like_clausewitz_code(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return false;
    }
    trimmed.contains(" = {")
        || trimmed.ends_with("= {")
        || trimmed.starts_with("country_event =")
        || trimmed.starts_with("news_event =")
        || trimmed.starts_with("state_event =")
        || trimmed.starts_with("option =")
        || trimmed.starts_with("completion_reward =")
        || trimmed.starts_with("available =")
        || trimmed.starts_with("visible =")
        || trimmed.starts_with("complete_effect =")
}

pub(super) fn ai_output_mentions_dynamic_modifier(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    lower.contains("dynamic_modifier")
        || lower.contains("dynamic modifier")
        || source.contains("动态修正")
        || source.contains("动态修饰")
        || source.contains("的效果")
}

pub(super) fn ai_output_mentions_localisation_placeholder_or_icon(source: &str) -> bool {
    let lower = source.to_ascii_lowercase();
    source.contains('【')
        || source.contains('§')
        || lower.contains("localisation")
        || lower.contains("localization")
        || lower.contains("sprite")
        || lower.contains("spriteType")
        || lower.contains("gfx_")
        || lower.contains("icon")
        || lower.contains("flag")
        || source.contains("图标")
        || source.contains("国旗")
        || source.contains("本地化")
}

pub(super) fn large_mod_ai_output_insurance_repair_plan_json(
    analysis: &LargeModAiOutputInsuranceAnalysis,
    mod_root: &Path,
    package: &WorkPackage,
    game_root: Option<&str>,
    source: &str,
    queries: &[String],
) -> String {
    let mut steps = Vec::new();
    let root = mod_root.display().to_string();
    let game = game_root.unwrap_or("<HOI4 root>");
    if analysis.direct_clausewitz_code {
        steps.push(format!(
            "{{\"id\": \"direct_clausewitz_code\", \"severity\": \"blocking\", \"required_route\": \"convert intent to writer-owned inputs before final script output\", \"forbidden_fallback\": \"do not paste AI Clausewitz directly into final mod files\", \"commands\": {}}}",
            json_array(&[format!("hoi4skill compile-intent --kind auto --game-root {game} --strict-code-index --text <natural-language-effect>"),
                format!("hoi4skill run-work-package --mod-root {root} --package {} --game-root {game} --execute", package.id)])
        ));
    }
    if analysis.dynamic_modifier_as_national_spirit {
        steps.push(format!(
            "{{\"id\": \"dynamic_modifier_as_national_spirit\", \"severity\": \"blocking\", \"required_route\": \"regenerate dynamic_modifier_intent and use verified dynamic modifier/scripted_effect protocol\", \"forbidden_fallback\": \"do not replace add_dynamic_modifier/scripted_effect protocol with add_ideas, remove_ideas, has_idea, or swap_ideas\", \"commands\": {}}}",
            json_array(&[format!("hoi4skill plan-dynamic-modifier-change --mod-path {root} --game-root {game} --strict-code-index --text <dynamic modifier intent>"),
                format!("hoi4skill large-mod-ai-output-insurance --mod-root {root} --package {} --input <failed_output.md> --game-root {game}", package.id)])
        ));
    }
    if !analysis.suspicious_code_tokens.is_empty() {
        let mut commands = Vec::new();
        for token in analysis.suspicious_code_tokens.iter().take(8) {
            commands.push(format!(
                "hoi4skill check-code-symbol --game-root {game} --mod-path {root} --symbol {token}"
            ));
        }
        steps.push(format!(
            "{{\"id\": \"suspicious_code_tokens\", \"severity\": \"blocking\", \"required_route\": \"verify every symbol through strict code index or semantic candidates before writer rerun\", \"forbidden_fallback\": \"do not silently rename, drop, or invent unindexed effects, triggers, ideas, sprites, tags, or modifiers\", \"symbols\": {}, \"commands\": {}}}",
            json_array(&analysis.suspicious_code_tokens.iter().take(20).cloned().collect::<Vec<_>>()),
            json_array(&commands)
        ));
    }
    if ai_output_mentions_localisation_placeholder_or_icon(source) {
        steps.push(format!(
            "{{\"id\": \"localisation_placeholder_or_icon\", \"severity\": \"review\", \"required_route\": \"route icons, flags, colour codes, leaders, country aliases, and cosmetic tags through localisation_placeholders plus strict validation\", \"forbidden_fallback\": \"do not invent spriteType, cosmetic tag, country tag, scripted localisation, or icon aliases when local evidence is missing\", \"commands\": {}}}",
            json_array(&[format!("hoi4skill author-placeholder-plan --mod-root {root} --game-root {game} --text <localisation prose>"),
                format!("hoi4skill check-text-alignment --mod-root {root} --input <user request>")])
        ));
    }
    if steps.is_empty() {
        steps.push(format!(
            "{{\"id\": \"no_blocking_pattern_detected\", \"severity\": \"review\", \"required_route\": \"still use retrieved local evidence and writer-owned inputs before accepting the output\", \"forbidden_fallback\": \"do not treat no pattern match as permission to bypass validate --strict-code-index\", \"queries\": {}}}",
            json_array(&queries.iter().take(20).cloned().collect::<Vec<_>>())
        ));
    }
    format!("[{}]", steps.join(", "))
}

pub(super) fn large_mod_ai_output_insurance_repair_plan_markdown(
    analysis: &LargeModAiOutputInsuranceAnalysis,
    mod_root: &Path,
    package: &WorkPackage,
    game_root: Option<&str>,
    source: &str,
) -> String {
    let mut out = String::new();
    let root = mod_root.display();
    let game = game_root.unwrap_or("<HOI4 root>");
    out.push_str("## Repair Plan\n\n");
    if analysis.direct_clausewitz_code {
        out.push_str("- `direct_clausewitz_code`: convert prose/effects through `compile-intent --strict-code-index` or package inputs; do not paste AI Clausewitz into final files.\n");
    }
    if analysis.dynamic_modifier_as_national_spirit {
        out.push_str("- `dynamic_modifier_as_national_spirit`: regenerate `dynamic_modifier_intent.txt`; use `plan-dynamic-modifier-change` and verified `custom_effect_tooltip`/variable/scripted-effect protocol, not `add_ideas` or `swap_ideas`.\n");
    }
    if !analysis.suspicious_code_tokens.is_empty() {
        out.push_str("- `suspicious_code_tokens`: run `check-code-symbol` or semantic lookup for every listed token before rerunning writers.\n");
    }
    if ai_output_mentions_localisation_placeholder_or_icon(source) {
        out.push_str("- `localisation_placeholder_or_icon`: route prose through `localisation_placeholders.txt` and `author-placeholder-plan`; ask the user when local icon, flag, cosmetic tag, or scripted localisation evidence is missing.\n");
    }
    if analysis.blocking_count() == 0
        && !ai_output_mentions_localisation_placeholder_or_icon(source)
    {
        out.push_str("- `review`: use retrieved evidence and writer-owned inputs; final output still needs strict validation.\n");
    }
    out.push_str(&format!(
        "- rerun: `hoi4skill run-work-package --mod-root {root} --package {} --execute --game-root {game}`\n\n",
        package.id
    ));
    out
}

pub(super) fn large_mod_ai_output_insurance_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    source: &str,
    queries: &[String],
    payload: &WorkPackageRunRetrievedRepairPayload,
) -> String {
    let retrieval_ok = payload.status == "ok";
    let analysis = analyze_large_mod_ai_output_insurance_source(source);
    let repair_plan = large_mod_ai_output_insurance_repair_plan_json(
        &analysis, mod_root, package, game_root, source, queries,
    );
    let source_line_count = source
        .lines()
        .filter(|line| !line.trim().is_empty())
        .count();
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-ai-output-insurance --mod-root {} --package {} --input <failed_output.md> --game-root <HOI4 root> --output .hoi4skill/ai_output_insurance_{}.json --markdown-output .hoi4skill/ai_output_insurance_{}.md",
            mod_root.display(),
            package.id,
            package.id,
            package.id
        ),
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {}/.hoi4skill/repair_bundle_{} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>",
            mod_root.display(),
            package.id
        ),
        format!(
            "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
            mod_root.display(),
            package.id
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.ai_output_insurance.v1\",\n  \"status\": {},\n  \"retrieval_ok\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"package\": {},\n  \"source_line_count\": {},\n  \"query_count\": {},\n  \"queries\": {},\n  \"analysis\": {},\n  \"repair_plan\": {},\n  \"retrieved_context\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&payload.status),
        json_bool(retrieval_ok),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root),
        json_str(&package.id),
        source_line_count,
        queries.len(),
        json_array(&queries.iter().take(60).cloned().collect::<Vec<_>>()),
        analysis.to_json(),
        repair_plan,
        payload.json,
        json_array(&next_commands),
        json_array(&large_mod_ai_output_insurance_stop_conditions()),
    )
}

pub(super) fn large_mod_ai_output_insurance_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    source: &str,
    payload: &WorkPackageRunRetrievedRepairPayload,
) -> String {
    let mut out = String::new();
    out.push_str("# AI Output Insurance\n\n");
    out.push_str("- schema: `hoi4skill.ai_output_insurance.v1`\n");
    out.push_str(&format!("- status: `{}`\n", payload.status));
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!(
        "- game_root: `{}`\n",
        game_root.unwrap_or("<missing>")
    ));
    out.push_str("- rule: use this as repair context for structured inputs only; Rust writers still assemble final Clausewitz.\n");
    out.push_str("- rule: if retrieval status is not `ok`, ask for evidence or rerun with a valid game/dependency root before writing final code.\n\n");
    let analysis = analyze_large_mod_ai_output_insurance_source(source);
    out.push_str("## Blocking Analysis\n\n");
    out.push_str(&format!(
        "- direct_clausewitz_code: `{}`\n",
        analysis.direct_clausewitz_code
    ));
    out.push_str(&format!(
        "- dynamic_modifier_as_national_spirit: `{}`\n",
        analysis.dynamic_modifier_as_national_spirit
    ));
    out.push_str(&format!(
        "- blocking_count: `{}`\n",
        analysis.blocking_count()
    ));
    if !analysis.suspicious_code_tokens.is_empty() {
        out.push_str(&format!(
            "- suspicious_code_tokens: `{}`\n",
            analysis.suspicious_code_tokens.join(", ")
        ));
    }
    out.push('\n');
    out.push_str(&large_mod_ai_output_insurance_repair_plan_markdown(
        &analysis, mod_root, package, game_root, source,
    ));
    out.push_str("## Suspect AI Output\n\n");
    out.push_str(&markdown_fence("text", &truncate_chars(source, 20_000)));
    out.push_str("\n## Retrieved Local Evidence\n\n");
    out.push_str(&payload.markdown);
    out
}

pub(super) fn large_mod_ai_output_insurance_stop_conditions() -> Vec<String> {
    vec![
        "Do not apply AI output directly to final mod files; repair structured work-package inputs and rerun Rust writers.".to_string(),
        "If retrieval_ok is false, missing, or ambiguous, ask for the missing HOI4 install/dependency/symbol evidence instead of inventing code.".to_string(),
        "If the AI output used dynamic modifiers as national spirits, regenerate dynamic_modifier_intent or verified scripted-effect protocol inputs instead.".to_string(),
        "If the AI output contains unknown localisation icons, flags, cosmetic tags, or scripted localisation scopes, route them through localisation_placeholders and strict validation.".to_string(),
    ]
}

pub(super) fn push_work_package_repair_query(out: &mut Vec<String>, raw: &str) {
    let mut text = raw.trim();
    if text.is_empty() || text.starts_with('#') {
        return;
    }
    if let Some((_, after)) = text.split_once("error:") {
        text = after.trim();
    }
    let text = text
        .trim_matches('`')
        .replace(['\r', '\n', '\t'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let text = truncate_chars(&text, 260);
    if text.len() < 3 {
        return;
    }
    if !out.iter().any(|existing| existing == &text) {
        out.push(text);
    }
}

pub(super) fn work_package_run_retrieved_repair_markdown(
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    status: &str,
    queries: &[String],
    symbols: &[CodeSymbolMatch],
    examples: &[ClausewitzExample],
    reason: Option<&str>,
) -> String {
    let mut out = String::new();
    out.push_str("# Retrieved Repair Code Context\n\n");
    out.push_str("- schema: `hoi4skill.work_package_retrieved_repair_context.v1`\n");
    out.push_str(&format!("- status: `{status}`\n"));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!(
        "- game_root: `{}`\n",
        game_root.unwrap_or("<missing>")
    ));
    if let Some(reason) = reason {
        out.push_str(&format!(
            "- retrieval_error: `{}`\n",
            reason.replace('`', "'")
        ));
    }
    out.push_str("- rule: use these local examples and symbols only to repair structured inputs; Rust writers still emit final Clausewitz.\n");
    out.push_str("- rule: if no matching symbol or example exists, stop and ask for evidence instead of inventing syntax, IDs, sprites, or modifiers.\n\n");
    out.push_str("## Queries\n\n");
    for query in queries.iter().take(20) {
        out.push_str(&format!("- `{}`\n", query.replace('`', "'")));
    }
    out.push_str("\n## Related Indexed Symbols\n\n");
    if symbols.is_empty() {
        out.push_str("- No related indexed symbols were found.\n");
    } else {
        for symbol in symbols.iter().take(30) {
            out.push_str(&format!(
                "- `{}` / `{}`: `{}`\n",
                symbol.category, symbol.kind, symbol.symbol
            ));
        }
    }
    out.push_str("\n## Retrieved Clausewitz Examples\n\n");
    if examples.is_empty() {
        out.push_str("- No local Clausewitz examples were retrieved.\n");
    } else {
        for example in examples.iter().take(12) {
            out.push_str(&format!(
                "### {} `{}`\n\n- source: `{}`\n\n",
                example.system,
                example.symbol,
                example.source.replace('`', "'")
            ));
            out.push_str(&markdown_fence(
                "hoi4",
                &truncate_chars(&example.code, 8_000),
            ));
            out.push('\n');
        }
    }
    out
}

pub(super) fn work_package_run_retrieved_repair_json(
    package: &WorkPackage,
    mod_root: &Path,
    game_root: Option<&str>,
    status: &str,
    queries: &[String],
    symbols: &[CodeSymbolMatch],
    examples: &[ClausewitzExample],
    reason: Option<&str>,
) -> String {
    let symbol_json = symbols
        .iter()
        .take(30)
        .map(|symbol| {
            format!(
                "{{\"category\": {}, \"kind\": {}, \"symbol\": {}}}",
                json_str(symbol.category),
                json_str(symbol.kind),
                json_str(&symbol.symbol)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let example_json = examples
        .iter()
        .take(12)
        .map(|example| {
            format!(
                "{{\"system\": {}, \"symbol\": {}, \"source\": {}, \"code\": {}}}",
                json_str(&example.system),
                json_str(&example.symbol),
                json_str(&example.source),
                json_str(&truncate_chars(&example.code, 8_000))
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_retrieved_repair_context.v1\",\n  \"status\": {},\n  \"package\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"retrieval_error\": {},\n  \"queries\": {},\n  \"related_symbols\": [{}],\n  \"examples\": [{}],\n  \"anti_hallucination_rule\": {}\n}}\n",
        json_str(status),
        json_str(&package.id),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root),
        json_optional_str(reason),
        json_array(&queries.iter().take(40).cloned().collect::<Vec<_>>()),
        symbol_json,
        example_json,
        json_str("If status is not ok or no related local evidence exists, fail generation or ask the user instead of inventing HOI4 code.")
    )
}

pub(super) fn work_package_run_failed_output_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    steps: &[WorkPackageRunStep],
    error: &str,
) -> String {
    let mut out = String::new();
    out.push_str("# Work Package Run Failed Output\n\n");
    out.push_str("- schema: `hoi4skill.work_package_run_failed_output.v1`\n");
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!(
        "- game_root: `{}`\n",
        game_root.unwrap_or("<missing>")
    ));
    out.push_str(&format!("- output_dir: `{}`\n", output_dir.display()));
    out.push_str("\n## Blocking Error\n\n");
    out.push_str("```text\n");
    out.push_str(error);
    out.push_str("\n```\n\n");
    out.push_str("## Steps\n\n");
    for step in steps {
        out.push_str(&format!("- `{}`: `{}`\n", step.name, step.status));
        out.push_str(&format!("  command: `{}`\n", step.command));
        if let Some(error) = &step.error {
            out.push_str("  error:\n");
            out.push_str("  ```text\n");
            for line in error.lines() {
                out.push_str("  ");
                out.push_str(line);
                out.push('\n');
            }
            out.push_str("  ```\n");
        }
    }
    out.push_str("\n## Repair Rules\n\n");
    out.push_str("- Fix only the listed failed step or its required input template.\n");
    out.push_str("- Do not bypass Rust writers by emitting raw Clausewitz code.\n");
    out.push_str("- Keep dynamic modifiers on the scripted_effect/dynamic modifier path, not as national spirits.\n");
    out.push_str("- Rerun `run-work-package --execute` after repair.\n");
    out
}

pub(super) fn work_package_run_execution_report_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    mod_root: &Path,
    output_dir: &Path,
    game_root: Option<&str>,
    status: &str,
    steps: &[WorkPackageRunStep],
    error: Option<&str>,
    repair_bundle: Option<&Path>,
) -> String {
    let step_json = work_package_run_step_entries_json(steps);
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_run_execution.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod\": {},\n  \"package\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"output_dir\": {},\n  \"error\": {},\n  \"repair_bundle\": {},\n  \"steps\": [{}]\n}}\n",
        json_str(status),
        json_bool(status == "ok"),
        json_str(&blueprint.name),
        json_str(&package.id),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root),
        json_str(&output_dir.display().to_string()),
        json_optional_str(error),
        json_optional_str(repair_bundle.map(|path| path.display().to_string()).as_deref()),
        step_json,
    )
}

pub(super) fn work_package_run_steps_json(schema: &str, steps: &[WorkPackageRunStep]) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"steps\": [{}]\n}}\n",
        json_str(schema),
        work_package_run_step_entries_json(steps)
    )
}

pub(super) fn work_package_run_step_entries_json(steps: &[WorkPackageRunStep]) -> String {
    steps
        .iter()
        .map(|step| {
            format!(
                "{{\"kind\": {}, \"name\": {}, \"command\": {}, \"status\": {}, \"error\": {}}}",
                json_str(&step.kind),
                json_str(&step.name),
                json_str(&step.command),
                json_str(&step.status),
                json_optional_str(step.error.as_deref())
            )
        })
        .collect::<Vec<_>>()
        .join(",\n    ")
}

pub(super) fn work_package_claim_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    assignee: &str,
    output: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let start_state = work_package_start_state(package, packages, mod_root);
    let can_start = start_state.state == "ready_to_start";
    let commands = vec![
        format!(
            "hoi4skill work-package-start-brief --mod-root {root} --package {} --output .hoi4skill/start_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill generate-work-package --mod-root {root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-release-claim --mod-root {root} --package {} --released-by <assignee> --reason <reason> --output .hoi4skill/claim_releases/release_{}.json",
            package.id, package.id
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_claim.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claim_path\": {},\n  \"assignee\": {},\n  \"can_start\": {},\n  \"state\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {}\n  }},\n  \"depends_on\": {},\n  \"blocked_by\": {},\n  \"allowed_paths\": {},\n  \"identity_terms\": {},\n  \"commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&output.display().to_string()),
        json_str(assignee),
        json_bool(can_start),
        json_str(&start_state.state),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_array(&start_state.dependencies),
        json_array(&start_state.blocked_by),
        json_array(&work_package_boundary_allowed_prefixes(package)),
        json_array(&work_package_identity_terms(package, blueprint)),
        json_array(&commands),
        json_array(&work_package_claim_stop_conditions()),
    )
}

pub(super) fn work_package_claim_stop_conditions() -> Vec<String> {
    vec![
        "Do not start work when can_start is false.".to_string(),
        "Do not overwrite another active claim without explicit --force and human coordination."
            .to_string(),
        "Do not use a claim as permission to write outside package boundaries.".to_string(),
    ]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn work_package_claim_release_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claim_path: &Path,
    release_path: &Path,
    claim_text: &str,
    released_by: &str,
    reason: &str,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let previous_assignee = status_json_string_field(claim_text, "assignee");
    let previous_state = status_json_string_field(claim_text, "state");
    let commands = vec![
        format!(
            "hoi4skill work-package-dispatch-board --mod-root {root} --output .hoi4skill/dispatch_board.md"
        ),
        format!(
            "hoi4skill work-package-claims --mod-root {root} --output .hoi4skill/claims.json"
        ),
        format!(
            "hoi4skill work-package-claim --mod-root {root} --package {} --assignee <assignee>",
            package.id
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_claim_release.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {}\n  }},\n  \"claim_path\": {},\n  \"release_path\": {},\n  \"previous_assignee\": {},\n  \"previous_state\": {},\n  \"released_by\": {},\n  \"reason\": {},\n  \"commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&claim_path.display().to_string()),
        json_str(&release_path.display().to_string()),
        json_optional_str(previous_assignee.as_deref()),
        json_optional_str(previous_state.as_deref()),
        json_str(released_by),
        json_str(reason),
        json_array(&commands),
        json_array(&work_package_claim_release_stop_conditions()),
    )
}

pub(super) fn work_package_claim_release_stop_conditions() -> Vec<String> {
    vec![
        "Do not release another assignee's claim without a recorded coordination reason."
            .to_string(),
        "Regenerate the dispatch board after claim release.".to_string(),
        "Do not treat release as package completion or handoff evidence.".to_string(),
    ]
}

pub(super) struct WorkPackageClaimSummary {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) claim_status: String,
    pub(super) current_state: String,
    pub(super) claim_state: Option<String>,
    pub(super) assignee: Option<String>,
    pub(super) claim_path: PathBuf,
    pub(super) blocked_by: Vec<String>,
    pub(super) summary: Vec<String>,
}

pub(super) fn work_package_claim_summary(
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> WorkPackageClaimSummary {
    let claim_path = claims_dir.join(format!("claim_{}.json", package.id));
    let start_state = work_package_start_state(package, packages, mod_root);
    let mut assignee = None;
    let mut claim_state = None;
    let mut claim_status = "unclaimed".to_string();
    let mut summary = Vec::new();
    if claim_path.exists() {
        match read_utf8_lossy(&claim_path) {
            Ok(text) => {
                assignee = status_json_string_field(&text, "assignee");
                claim_state = status_json_string_field(&text, "state");
                if start_state.state == "blocked_by_dependencies"
                    || start_state.state == "needs_review"
                {
                    claim_status = "blocked_claim".to_string();
                    summary.push(format!("current_state={}", start_state.state));
                } else {
                    claim_status = "claimed".to_string();
                }
            }
            Err(err) => {
                claim_status = "needs_review".to_string();
                summary.push(err);
            }
        }
    } else {
        summary.push(format!("current_state={}", start_state.state));
    }
    WorkPackageClaimSummary {
        id: package.id.clone(),
        kind: package.kind.clone(),
        title: package.title.clone(),
        claim_status,
        current_state: start_state.state,
        claim_state,
        assignee,
        claim_path,
        blocked_by: start_state.blocked_by,
        summary,
    }
}

pub(super) fn work_package_claims_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut claimed_count = 0usize;
    let mut unclaimed_count = 0usize;
    let mut stale_or_blocked_count = 0usize;
    let package_json = packages
        .iter()
        .map(|package| {
            let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
            if claim.claim_path.exists() {
                claimed_count += 1;
            } else {
                unclaimed_count += 1;
            }
            if claim.claim_status == "blocked_claim" || claim.claim_status == "needs_review" {
                stale_or_blocked_count += 1;
            }
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"claim_status\": {},\n      \"current_state\": {},\n      \"claim_state\": {},\n      \"assignee\": {},\n      \"claim_path\": {},\n      \"blocked_by\": {},\n      \"summary\": {}\n    }}",
                json_str(&claim.id),
                json_str(&claim.kind),
                json_str(&claim.title),
                json_str(&claim.claim_status),
                json_str(&claim.current_state),
                json_optional_str(claim.claim_state.as_deref()),
                json_optional_str(claim.assignee.as_deref()),
                json_str(&claim.claim_path.display().to_string()),
                json_array(&claim.blocked_by),
                json_array(&claim.summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill work-package-start-briefs --mod-root {root} --ready-only --output-dir .hoi4skill/start_briefs --output .hoi4skill/start_briefs_manifest.json"),
        format!("hoi4skill work-package-claims --mod-root {root} --output .hoi4skill/claims.json"),
        format!("hoi4skill work-package-release-claim --mod-root {root} --package <package_id> --released-by <assignee> --reason <reason>"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_claims.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"claimed_count\": {},\n  \"unclaimed_count\": {},\n  \"stale_or_blocked_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        packages.len(),
        claimed_count,
        unclaimed_count,
        stale_or_blocked_count,
        package_json,
        json_array(&next_commands),
        json_array(&work_package_claims_stop_conditions()),
    )
}

pub(super) fn work_package_claims_stop_conditions() -> Vec<String> {
    vec![
        "Do not dispatch unclaimed packages without a claim artifact.".to_string(),
        "Re-check blocked_claim entries before continuing work.".to_string(),
        "Treat claim files as coordination records, not as permission to bypass package boundaries."
            .to_string(),
    ]
}

pub(super) fn work_package_dispatch_board_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let claims = packages
        .iter()
        .map(|package| work_package_claim_summary(package, packages, mod_root, claims_dir))
        .collect::<Vec<_>>();
    let claimed_count = claims
        .iter()
        .filter(|claim| claim.claim_path.exists())
        .count();
    let unclaimed_count = claims.len().saturating_sub(claimed_count);
    let blocked_claim_count = claims
        .iter()
        .filter(|claim| {
            claim.claim_status == "blocked_claim" || claim.claim_status == "needs_review"
        })
        .count();
    let ready_unclaimed_count = claims
        .iter()
        .filter(|claim| {
            claim.claim_status == "unclaimed" && claim.current_state == "ready_to_start"
        })
        .count();
    let mut out = String::new();
    out.push_str(&format!(
        "# Work Package Dispatch Board: {}\n\n",
        blueprint.name
    ));
    out.push_str("- schema: `hoi4skill.work_package_dispatch_board.v1`\n");
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- claims_dir: `{}`\n", claims_dir.display()));
    out.push_str(&format!(
        "- packages: `{}` claimed, `{}` unclaimed, `{}` blocked/stale, `{}` ready-unclaimed\n",
        claimed_count, unclaimed_count, blocked_claim_count, ready_unclaimed_count
    ));

    out.push_str("\n## Dispatch Table\n\n");
    out.push_str("| Package | Kind | Assignee | Claim | Current | Blocked By | Claim Path |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- |\n");
    for claim in &claims {
        out.push_str(&format!(
            "| `{}` | `{}` | {} | `{}` | `{}` | {} | `{}` |\n",
            claim.id,
            claim.kind,
            markdown_table_cell(claim.assignee.as_deref().unwrap_or("unassigned")),
            claim.claim_status,
            claim.current_state,
            markdown_table_cell(&claim.blocked_by.join(", ")),
            claim.claim_path.display()
        ));
    }

    out.push_str("\n## Ready To Claim\n\n");
    let ready_unclaimed = claims
        .iter()
        .filter(|claim| {
            claim.claim_status == "unclaimed" && claim.current_state == "ready_to_start"
        })
        .collect::<Vec<_>>();
    if ready_unclaimed.is_empty() {
        out.push_str("- No unclaimed package is currently ready to start.\n");
    } else {
        for claim in ready_unclaimed {
            out.push_str(&format!(
                "- `{}`: `hoi4skill work-package-claim --mod-root {} --package {} --assignee <assignee>`\n",
                claim.id, root, claim.id
            ));
        }
    }

    out.push_str("\n## Claim Maintenance\n\n");
    let claimed_packages = claims
        .iter()
        .filter(|claim| claim.claim_path.exists())
        .collect::<Vec<_>>();
    if claimed_packages.is_empty() {
        out.push_str("- No active claim needs release or reassignment.\n");
    } else {
        for claim in claimed_packages {
            out.push_str(&format!(
                "- `{}`: `hoi4skill work-package-release-claim --mod-root {} --package {} --released-by <assignee> --reason <reason>`\n",
                claim.id, root, claim.id
            ));
        }
    }

    out.push_str("\n## Next Commands\n\n");
    for command in [
        format!("hoi4skill work-package-claims --mod-root {root} --output .hoi4skill/claims.json"),
        format!("hoi4skill work-package-dispatch-board --mod-root {root} --output .hoi4skill/dispatch_board.md"),
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill work-package-release-claim --mod-root {root} --package <package_id> --released-by <assignee> --reason <reason>"),
    ] {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not assign a package whose current state is `blocked_by_dependencies`.\n");
    out.push_str("- Resolve `blocked_claim` rows before continuing claimed work.\n");
    out.push_str("- A dispatch board is coordination evidence, not permission to bypass package boundaries.\n");
    out
}

pub(super) fn large_mod_dispatch_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
    allow_unclaimed: bool,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let claims = packages
        .iter()
        .map(|package| work_package_claim_summary(package, packages, mod_root, claims_dir))
        .collect::<Vec<_>>();
    let mut claim_count = 0usize;
    let mut ready_unclaimed_count = 0usize;
    let mut blocked_claim_count = 0usize;
    let mut stale_claim_count = 0usize;
    let mut needs_review_count = 0usize;
    let mut blocking_count = 0usize;
    let package_json = claims
        .iter()
        .map(|claim| {
            let has_claim = claim.claim_path.exists();
            if has_claim {
                claim_count += 1;
            }
            let mut blockers = Vec::new();
            let dispatch_status = if claim.claim_status == "needs_review" {
                needs_review_count += 1;
                blockers.push("claim_needs_review".to_string());
                "needs_review"
            } else if claim.claim_status == "blocked_claim" {
                blocked_claim_count += 1;
                blockers.push("claimed_package_is_not_ready".to_string());
                "blocked_claim"
            } else if claim.claim_status == "claimed" && claim.current_state == "already_handed_off"
            {
                stale_claim_count += 1;
                blockers.push("claim_exists_after_handoff".to_string());
                "stale_claim"
            } else if claim.claim_status == "unclaimed" && claim.current_state == "ready_to_start" {
                ready_unclaimed_count += 1;
                if !allow_unclaimed {
                    blockers.push("ready_package_unclaimed".to_string());
                }
                "ready_unclaimed"
            } else if claim.claim_status == "claimed" {
                "claimed"
            } else {
                "waiting"
            };
            blocking_count += blockers.len();
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"dispatch_status\": {},\n      \"claim_status\": {},\n      \"current_state\": {},\n      \"assignee\": {},\n      \"claim_path\": {},\n      \"blocked_by\": {},\n      \"blockers\": {},\n      \"summary\": {}\n    }}",
                json_str(&claim.id),
                json_str(&claim.kind),
                json_str(&claim.title),
                json_str(dispatch_status),
                json_str(&claim.claim_status),
                json_str(&claim.current_state),
                json_optional_str(claim.assignee.as_deref()),
                json_str(&claim.claim_path.display().to_string()),
                json_array(&claim.blocked_by),
                json_array(&blockers),
                json_array(&claim.summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let dispatchable = blocking_count == 0;
    let next_commands = vec![
        format!("hoi4skill work-package-claims --mod-root {root} --output .hoi4skill/claims.json"),
        format!("hoi4skill work-package-dispatch-board --mod-root {root} --output .hoi4skill/dispatch_board.md"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill work-package-claim --mod-root {root} --package <package_id> --assignee <assignee>"),
        format!("hoi4skill work-package-release-claim --mod-root {root} --package <package_id> --released-by <assignee> --reason <reason>"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_dispatch_gate.v1\",\n  \"dispatchable\": {},\n  \"allow_unclaimed\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"claim_count\": {},\n  \"ready_unclaimed_count\": {},\n  \"blocked_claim_count\": {},\n  \"stale_claim_count\": {},\n  \"needs_review_count\": {},\n  \"blocking_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(dispatchable),
        json_bool(allow_unclaimed),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        packages.len(),
        claim_count,
        ready_unclaimed_count,
        blocked_claim_count,
        stale_claim_count,
        needs_review_count,
        blocking_count,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_dispatch_gate_stop_conditions()),
    )
}

pub(super) fn large_mod_dispatch_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not dispatch ready packages that have no active claim unless --allow-unclaimed is explicit."
            .to_string(),
        "Do not continue blocked_claim or needs_review packages without refreshing dependencies and claims."
            .to_string(),
        "Release stale claims after package handoff before treating the dispatch board as current."
            .to_string(),
    ]
}

#[derive(Clone, Debug)]
pub(super) struct WorkPackageReportStatus {
    pub(super) path: PathBuf,
    pub(super) schema: Option<String>,
    pub(super) status: String,
    pub(super) summary: Vec<String>,
}

pub(super) fn collect_work_package_status_reports(
    mod_root: Option<&Path>,
    map: &ArgMap,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for report in repeated_values(map, "report") {
        paths.push(normalize_path(report)?);
    }
    if let Some(root) = mod_root {
        let hoi4skill_dir = root.join(".hoi4skill");
        for name in [
            "mod_index.json",
            "ownership_map.json",
            "dependency_graph.json",
            "mod_dependencies.json",
            "dependency_resolution.json",
            "resolved_dependencies.json",
            "mod_knowledge.json",
            "knowledge_base.json",
            "loc_audit.json",
            "text_alignment.json",
            "loc_sync.json",
            "loc_token_check.json",
            "localisation_token_check.json",
            "translation_apply.json",
            "ai_repair_context.json",
            "validation_repair_context.json",
            "repair_context.json",
            "ai_context_contract.json",
            "context_contract.json",
            "placeholder_plan.json",
            "author_placeholder_plan.json",
            "gfx_register.json",
            "gfx_registration.json",
            "gfx_report.json",
            "register_gfx_icons.json",
            "intent.json",
            "intent_compile.json",
            "compile_intent.json",
            "dynamic_modifier_change_plan.json",
            "event_cards.json",
            "feature_cards.json",
            "focus_layout.json",
            "gfx_audit.json",
            "logic_audit.json",
            "error_log_report.json",
            "error_log.json",
            "validation.json",
            "runtime_evidence.json",
            "runtime_evidence_gate.json",
            "merge_gate.json",
            "regression_gate.json",
            "playtest_gate.json",
            "capability_audit.json",
            "content_audit.json",
            "work_package_status.json",
            "readiness.json",
        ] {
            let path = hoi4skill_dir.join(name);
            if path.exists() {
                paths.push(path);
            }
        }
        let repair_bundle_report_names = [
            "repair_bundle.json",
            "ai_repair_context.json",
            "validation_repair_context.json",
            "repair_context.json",
            "validation.json",
            "logic_audit.json",
            "loc_audit.json",
            "gfx_audit.json",
            "boundary.json",
            "error_log_report.json",
        ];
        let repair_bundle_dir = hoi4skill_dir.join("repair_bundle");
        for name in &repair_bundle_report_names {
            let path = repair_bundle_dir.join(name);
            if path.exists() {
                paths.push(path);
            }
        }
        if hoi4skill_dir.is_dir() {
            for entry in fs::read_dir(&hoi4skill_dir)
                .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
            {
                let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if path.is_dir() && name.starts_with("repair_bundle") {
                    for report_name in &repair_bundle_report_names {
                        let report_path = path.join(report_name);
                        if report_path.exists() {
                            paths.push(report_path);
                        }
                    }
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn collect_large_mod_release_gate_reports(
    mod_root: Option<&Path>,
    map: &ArgMap,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = collect_work_package_status_reports(mod_root, map)?;
    if let Some(root) = mod_root {
        let hoi4skill_dir = root.join(".hoi4skill");
        if hoi4skill_dir.is_dir() {
            for entry in fs::read_dir(&hoi4skill_dir)
                .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
            {
                let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if path.extension().and_then(|ext| ext.to_str()) == Some("json")
                    && (name.starts_with("boundary_")
                        || name.starts_with("status_")
                        || name.starts_with("plan_")
                        || name.starts_with("author_intent_")
                        || name.starts_with("apply_focus_")
                        || name.starts_with("apply_events_")
                        || name.starts_with("apply_features_")
                        || name.starts_with("compile_intent_")
                        || name.starts_with("ingest_")
                        || name.starts_with("dynamic_modifier_change_plan_")
                        || name.starts_with("event_cards_")
                        || name.starts_with("feature_cards_")
                        || name.starts_with("focus_layout_")
                        || name.starts_with("ai_output_insurance_")
                        || name.starts_with("placeholder_plan_")
                        || name.starts_with("author_placeholder_plan_")
                        || name.starts_with("translation_apply_")
                        || is_gfx_registration_report_name(name))
                {
                    paths.push(path);
                }
            }
        }
        paths.extend(collect_work_package_run_execution_reports(root)?);
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn collect_work_package_run_execution_reports(
    root: &Path,
) -> Result<Vec<PathBuf>, String> {
    let runs_dir = root.join(".hoi4skill").join("work_package_runs");
    if !runs_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(&runs_dir).map_err(|e| format!("read {}: {e}", runs_dir.display()))? {
        let entry = entry.map_err(|e| format!("read {}: {e}", runs_dir.display()))?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let report = path.join("execution_report.json");
        if report.is_file() {
            paths.push(report);
        }
        let ingest_report = path.join("ingest_report.json");
        if ingest_report.is_file() {
            paths.push(ingest_report);
        }
        let execution_dir = path.join("execution");
        if execution_dir.is_dir() {
            for name in [
                "apply_focus_layout.json",
                "apply_event_cards.json",
                "apply_feature_cards.json",
                "dynamic_modifier_change_plan.json",
                "placeholder_plan.json",
                "translation_apply.json",
            ] {
                let report_path = execution_dir.join(name);
                if report_path.is_file() {
                    paths.push(report_path);
                }
            }
        }
    }
    Ok(paths)
}

pub(super) fn collect_large_mod_playtest_reports(
    mod_root: Option<&Path>,
    map: &ArgMap,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for report in repeated_values(map, "report") {
        paths.push(normalize_path(report)?);
    }
    if let Some(root) = mod_root {
        let hoi4skill_dir = root.join(".hoi4skill");
        if hoi4skill_dir.is_dir() {
            for entry in fs::read_dir(&hoi4skill_dir)
                .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
            {
                let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if path.extension().and_then(|ext| ext.to_str()) == Some("json")
                    && name.starts_with("playtest_")
                {
                    paths.push(path);
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn collect_large_mod_fix_queue_reports(
    mod_root: Option<&Path>,
    map: &ArgMap,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = collect_large_mod_release_gate_reports(mod_root, map)?;
    if let Some(root) = mod_root {
        let hoi4skill_dir = root.join(".hoi4skill");
        if hoi4skill_dir.is_dir() {
            for entry in fs::read_dir(&hoi4skill_dir)
                .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
            {
                let entry = entry.map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?;
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                    continue;
                }
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if name.starts_with("validation_")
                    || name.starts_with("error_log_")
                    || name.starts_with("playtest_")
                    || name.starts_with("merge_gate_")
                    || name.starts_with("review_")
                    || matches!(
                        name,
                        "validation.json"
                            | "error_log.json"
                            | "error_log_report.json"
                            | "loc_audit.json"
                            | "loc_sync.json"
                            | "gfx_audit.json"
                            | "logic_audit.json"
                            | "playtest_gate.json"
                            | "merge_gate.json"
                            | "release_gate.json"
                    )
                {
                    paths.push(path);
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

pub(super) fn work_package_status_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let report_statuses = reports
        .iter()
        .map(|path| read_work_package_report_status(path))
        .collect::<Result<Vec<_>, _>>()?;
    let needs_review = report_statuses
        .iter()
        .any(|report| report.status == "needs_review");
    let status = if needs_review { "needs_review" } else { "ok" };
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let package_json = packages
        .iter()
        .map(|package| {
            let package_status = work_package_status(package, mod_root, needs_review);
            let next_commands = work_package_status_next_commands(package, &root);
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"status\": {},\n      \"allowed_paths\": {},\n      \"deliverables\": {},\n      \"validation_steps\": {},\n      \"next_commands\": {}\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_str(&package_status),
                json_array(&package.allowed_paths),
                json_array(&package.deliverables),
                json_array(&package.validation_steps),
                json_array(&next_commands),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let report_json = report_statuses
        .iter()
        .map(|report| {
            format!(
                "{{\n      \"path\": {},\n      \"schema\": {},\n      \"status\": {},\n      \"summary\": {}\n    }}",
                json_str(&report.path.display().to_string()),
                json_optional_str(report.schema.as_deref()),
                json_str(&report.status),
                json_array(&report.summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let recommended_commands = work_package_status_recommended_commands(&root);
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"report_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"report_files\": [\n{}\n  ],\n  \"recommended_next_commands\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        report_statuses.len(),
        package_json,
        report_json,
        json_array(&recommended_commands),
    ))
}

pub(super) fn work_package_status(
    package: &WorkPackage,
    mod_root: Option<&Path>,
    reports_need_review: bool,
) -> String {
    if reports_need_review {
        return "needs_review".to_string();
    }
    if let Some(root) = mod_root {
        let package_path = root
            .join(".hoi4skill")
            .join("work_packages")
            .join(format!("{}.md", package.id));
        if package_path.exists() {
            return "scaffolded".to_string();
        }
    }
    "planned".to_string()
}

pub(super) fn work_package_status_next_commands(
    package: &WorkPackage,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill work-package-start-brief --mod-root {mod_root} --package {} --output .hoi4skill/start_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill generate-work-package --mod-root {mod_root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill asset-pack-plan --mod-root {mod_root} --package {} --output .hoi4skill/assets_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill validate {mod_root} --changed-only --changed <planned-file> --strict-code-index --output .hoi4skill/validation_{}.json",
            package.id
        ),
        format!(
            "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
            package.id, package.id
        ),
    ]
}

pub(super) fn work_package_status_recommended_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill split-work-packages --mod-root {mod_root}"),
        format!("hoi4skill build-mod-index {mod_root} --output .hoi4skill/mod_index.json"),
        format!("hoi4skill loc-audit {mod_root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {mod_root} --output .hoi4skill/gfx_audit.json"),
        format!("hoi4skill logic-audit {mod_root} --output .hoi4skill/logic_audit.json"),
        format!(
            "hoi4skill work-package-status --mod-root {mod_root} --output .hoi4skill/work_package_status.json"
        ),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {mod_root} --output .hoi4skill/dispatch_gate.json"),
    ]
}

pub(super) fn collect_boundary_changed_paths(
    map: &ArgMap,
    mod_root: Option<&Path>,
) -> Result<Vec<String>, String> {
    let mut changed = repeated_values(map, "changed")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if let Some(changed_file) = value(map, "changed-file") {
        let path = normalize_path(changed_file)?;
        let text = read_utf8_lossy(&path)?;
        changed.extend(
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_string),
        );
    }
    if map.flags.contains("from-git")
        || map.flags.contains("changed-from-git")
        || map.flags.contains("git")
    {
        let git_root = if let Some(root) = value(map, "git-root") {
            normalize_path(root)?
        } else {
            mod_root
                .ok_or_else(|| "missing --mod-root or --git-root for --from-git".to_string())?
                .to_path_buf()
        };
        changed.extend(collect_git_changed_paths(&git_root)?);
    }
    changed.sort();
    changed.dedup();
    if changed.is_empty() {
        return Err("missing --changed, --changed-file, or --from-git".to_string());
    }
    Ok(changed)
}

pub(crate) fn collect_git_changed_paths(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("status")
        .arg("--porcelain=v1")
        .arg("-z")
        .arg("--untracked-files=all")
        .output()
        .map_err(|err| format!("run git status in {}: {err}", root.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "git status failed in {}{}",
            root.display(),
            if stderr.is_empty() {
                String::new()
            } else {
                format!(": {stderr}")
            }
        ));
    }
    Ok(parse_git_porcelain_z_changed_paths(&output.stdout))
}

pub(crate) fn parse_git_porcelain_z_changed_paths(output: &[u8]) -> Vec<String> {
    let mut paths = Vec::new();
    let mut fields = output.split(|byte| *byte == 0).peekable();
    while let Some(field) = fields.next() {
        if field.is_empty() || field.len() < 4 {
            continue;
        }
        let status = &field[..2];
        let path = &field[3..];
        if !path.is_empty() {
            paths.push(String::from_utf8_lossy(path).replace('\\', "/"));
        }
        if matches!(status.first(), Some(b'R' | b'C')) || matches!(status.get(1), Some(b'R' | b'C'))
        {
            fields.next();
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

pub(super) fn identify_work_packages_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    changed: &[String],
    strict_names: bool,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut assigned_count = 0usize;
    let mut unassigned_count = 0usize;
    let mut ambiguous_count = 0usize;
    let mut package_ids = BTreeSet::new();
    let changed_json = changed
        .iter()
        .map(|raw| {
            let normalized = normalize_boundary_path(raw, mod_root);
            let matches = packages
                .iter()
                .filter_map(|package| {
                    work_package_match_for_path(&normalized, package, blueprint, strict_names).map(
                        |allowed_by| {
                            package_ids.insert(package.id.clone());
                            format!(
                                "{{\"id\": {}, \"kind\": {}, \"title\": {}, \"allowed_by\": {}}}",
                                json_str(&package.id),
                                json_str(&package.kind),
                                json_str(&package.title),
                                json_str(&allowed_by)
                            )
                        },
                    )
                })
                .collect::<Vec<_>>();
            let status = match matches.len() {
                0 => {
                    unassigned_count += 1;
                    "unassigned"
                }
                1 => {
                    assigned_count += 1;
                    "assigned"
                }
                _ => {
                    ambiguous_count += 1;
                    "ambiguous"
                }
            };
            format!(
                "{{\n      \"path\": {},\n      \"normalized\": {},\n      \"status\": {},\n      \"matches\": [{}]\n    }}",
                json_str(raw),
                json_str(&normalized),
                json_str(status),
                matches.join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = package_ids
        .iter()
        .map(|id| {
            format!(
                "hoi4skill check-work-package-boundary --mod-root {root} --package {id} --changed-file .hoi4skill/changed_{id}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{id}.json"
            )
        })
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.changed_work_packages.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"strict_names\": {},\n  \"package_count\": {},\n  \"changed_count\": {},\n  \"assigned_count\": {},\n  \"unassigned_count\": {},\n  \"ambiguous_count\": {},\n  \"affected_packages\": {},\n  \"changed_files\": [\n{}\n  ],\n  \"next_commands\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_bool(strict_names),
        packages.len(),
        changed.len(),
        assigned_count,
        unassigned_count,
        ambiguous_count,
        json_array(&package_ids.into_iter().collect::<Vec<_>>()),
        changed_json,
        json_array(&next_commands),
    )
}

#[derive(Clone, Debug, Default)]
pub(super) struct LargeModChangedScope {
    pub(super) expected_package_count: i64,
    pub(super) expected_country_package_count: i64,
    pub(super) affected_packages: Vec<String>,
    pub(super) affected_country_packages: Vec<String>,
}

pub(super) fn large_mod_changed_scope_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    changed: &[String],
) -> String {
    let mut affected = BTreeSet::new();
    let mut affected_country = BTreeSet::new();
    let mut assigned_count = 0usize;
    let mut unassigned_count = 0usize;
    let mut ambiguous_count = 0usize;
    let changed_json = changed
        .iter()
        .map(|raw| {
            let normalized = normalize_boundary_path(raw, Some(mod_root));
            let matches = packages
                .iter()
                .filter_map(|package| {
                    work_package_match_for_path(&normalized, package, blueprint, true).map(
                        |allowed_by| {
                            affected.insert(package.id.clone());
                            if package.kind == "country" {
                                affected_country.insert(package.id.clone());
                            }
                            format!(
                                "{{\"id\": {}, \"kind\": {}, \"title\": {}, \"allowed_by\": {}}}",
                                json_str(&package.id),
                                json_str(&package.kind),
                                json_str(&package.title),
                                json_str(&allowed_by)
                            )
                        },
                    )
                })
                .collect::<Vec<_>>();
            let status = match matches.len() {
                0 => {
                    unassigned_count += 1;
                    "unassigned"
                }
                1 => {
                    assigned_count += 1;
                    "assigned"
                }
                _ => {
                    ambiguous_count += 1;
                    "ambiguous"
                }
            };
            format!(
                "{{\"path\": {}, \"normalized\": {}, \"status\": {}, \"matches\": [{}]}}",
                json_str(raw),
                json_str(&normalized),
                json_str(status),
                matches.join(", ")
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let affected_packages = affected.into_iter().collect::<Vec<_>>();
    let affected_country_packages = affected_country.into_iter().collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_changed_scope.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"changed_count\": {},\n  \"assigned_count\": {},\n  \"unassigned_count\": {},\n  \"ambiguous_count\": {},\n  \"expected_package_count\": {},\n  \"expected_country_package_count\": {},\n  \"affected_packages\": {},\n  \"affected_country_packages\": {},\n  \"changed_files\": [{}]\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        changed.len(),
        assigned_count,
        unassigned_count,
        ambiguous_count,
        affected_packages.len(),
        affected_country_packages.len(),
        json_array(&affected_packages),
        json_array(&affected_country_packages),
        changed_json,
    )
}

pub(super) fn split_changed_work_packages_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    output_dir: &Path,
    changed: &[String],
    strict_names: bool,
) -> Result<String, String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut assignments: BTreeMap<String, Vec<String>> = packages
        .iter()
        .map(|package| (package.id.clone(), Vec::new()))
        .collect();
    let mut unassigned = Vec::new();
    let mut ambiguous = Vec::new();
    for raw in changed {
        let normalized = normalize_boundary_path(raw, mod_root);
        let matches = packages
            .iter()
            .filter(|package| {
                work_package_match_for_path(&normalized, package, blueprint, strict_names).is_some()
            })
            .map(|package| package.id.clone())
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [] => unassigned.push(normalized),
            [id] => assignments.entry(id.clone()).or_default().push(normalized),
            _ => ambiguous.push(format!("{} -> {}", normalized, matches.join(", "))),
        }
    }
    for files in assignments.values_mut() {
        files.sort();
        files.dedup();
    }
    unassigned.sort();
    unassigned.dedup();
    ambiguous.sort();
    ambiguous.dedup();

    let mut affected_package_count = 0usize;
    let mut generated = Vec::new();
    for package in packages {
        let files = assignments.get(&package.id).cloned().unwrap_or_default();
        if !files.is_empty() {
            affected_package_count += 1;
        }
        let path = output_dir.join(format!("changed_{}.txt", package.id));
        fs::write(&path, changed_list_text(&files))
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        generated.push((package.id.clone(), path, files.len()));
    }
    let unassigned_path = output_dir.join("changed_unassigned.txt");
    fs::write(&unassigned_path, changed_list_text(&unassigned))
        .map_err(|e| format!("write {}: {e}", unassigned_path.display()))?;
    let ambiguous_path = output_dir.join("changed_ambiguous.txt");
    fs::write(&ambiguous_path, changed_list_text(&ambiguous))
        .map_err(|e| format!("write {}: {e}", ambiguous_path.display()))?;

    let generated_json = generated
        .iter()
        .map(|(id, path, count)| {
            format!(
                "{{\"package\": {}, \"path\": {}, \"changed_count\": {}}}",
                json_str(id),
                json_str(&path.display().to_string()),
                count
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let next_commands = generated
        .iter()
        .filter(|(_, _, count)| *count > 0)
        .map(|(id, path, _)| {
            format!(
                "hoi4skill check-work-package-boundary --mod-root {root} --package {id} --changed-file {} --strict-names --fail-on-violation --output .hoi4skill/boundary_{id}.json",
                path.display()
            )
        })
        .collect::<Vec<_>>();
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.split_changed_work_packages.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"output_dir\": {},\n  \"strict_names\": {},\n  \"package_count\": {},\n  \"changed_count\": {},\n  \"affected_package_count\": {},\n  \"unassigned_count\": {},\n  \"ambiguous_count\": {},\n  \"generated_files\": [{}],\n  \"unassigned_file\": {},\n  \"ambiguous_file\": {},\n  \"next_commands\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_bool(strict_names),
        packages.len(),
        changed.len(),
        affected_package_count,
        unassigned.len(),
        ambiguous.len(),
        generated_json,
        json_str(&unassigned_path.display().to_string()),
        json_str(&ambiguous_path.display().to_string()),
        json_array(&next_commands),
    ))
}

pub(super) fn work_package_readiness_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut ready_count = 0usize;
    let mut blocked_count = 0usize;
    let mut missing_package_count = 0usize;
    let package_json = packages
        .iter()
        .map(|package| {
            let artifacts = work_package_readiness_artifacts(package, mod_root);
            let mut missing = Vec::new();
            let mut blocking = Vec::new();
            let artifact_json = artifacts
                .iter()
                .map(|artifact| {
                    let exists = artifact.path.exists();
                    if !exists {
                        missing.push(artifact.label.to_string());
                    }
                    let mut status = if exists { "present" } else { "missing" }.to_string();
                    let mut summary = Vec::new();
                    if exists && artifact.report_like {
                        match read_work_package_report_status(&artifact.path) {
                            Ok(report) => {
                                status = report.status;
                                summary = report.summary;
                                if status == "needs_review" {
                                    blocking.push(artifact.label.to_string());
                                }
                            }
                            Err(err) => {
                                status = "needs_review".to_string();
                                summary.push(err);
                                blocking.push(artifact.label.to_string());
                            }
                        }
                    }
                    format!(
                        "{{\"label\": {}, \"path\": {}, \"exists\": {}, \"status\": {}, \"summary\": {}}}",
                        json_str(artifact.label),
                        json_str(&artifact.path.display().to_string()),
                        json_bool(exists),
                        json_str(&status),
                        json_array(&summary)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let ready = missing.is_empty() && blocking.is_empty();
            if ready {
                ready_count += 1;
            } else {
                blocked_count += 1;
            }
            if !missing.is_empty() {
                missing_package_count += 1;
            }
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"ready\": {},\n      \"missing_artifacts\": {},\n      \"blocking_artifacts\": {},\n      \"artifacts\": [{}]\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_bool(ready),
                json_array(&missing),
                json_array(&blocking),
                artifact_json
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill split-changed-work-packages --mod-root {root} --changed-file <changed-files.txt> --strict-names --output .hoi4skill/split_changed.json"),
        format!("hoi4skill work-package-readiness --mod-root {root} --output .hoi4skill/readiness.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"ready_count\": {},\n  \"blocked_count\": {},\n  \"missing_package_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        ready_count,
        blocked_count,
        missing_package_count,
        package_json,
        json_array(&next_commands),
    ))
}

pub(super) struct WorkPackageArtifact {
    pub(super) label: &'static str,
    pub(super) path: PathBuf,
    pub(super) report_like: bool,
}

pub(super) fn work_package_readiness_artifacts(
    package: &WorkPackage,
    mod_root: Option<&Path>,
) -> Vec<WorkPackageArtifact> {
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    vec![
        WorkPackageArtifact {
            label: "changed",
            path: base.join(format!("changed_{}.txt", package.id)),
            report_like: false,
        },
        WorkPackageArtifact {
            label: "plan",
            path: base.join(format!("plan_{}.json", package.id)),
            report_like: true,
        },
        WorkPackageArtifact {
            label: "assets",
            path: base.join(format!("assets_{}.md", package.id)),
            report_like: false,
        },
        WorkPackageArtifact {
            label: "boundary",
            path: base.join(format!("boundary_{}.json", package.id)),
            report_like: true,
        },
        WorkPackageArtifact {
            label: "status",
            path: base.join(format!("status_{}.json", package.id)),
            report_like: true,
        },
        WorkPackageArtifact {
            label: "validation",
            path: base.join(format!("validation_{}.json", package.id)),
            report_like: true,
        },
    ]
}

#[derive(Debug)]
pub(super) struct WorkPackageReadinessSummary {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) ready: bool,
    pub(super) missing: Vec<String>,
    pub(super) blocking: Vec<String>,
    pub(super) changed_path: PathBuf,
    pub(super) handoff_path: PathBuf,
}

pub(super) fn work_package_readiness_summary(
    package: &WorkPackage,
    mod_root: Option<&Path>,
) -> WorkPackageReadinessSummary {
    let mut missing = Vec::new();
    let mut blocking = Vec::new();
    let artifacts = work_package_readiness_artifacts(package, mod_root);
    for artifact in &artifacts {
        if !artifact.path.exists() {
            missing.push(artifact.label.to_string());
            continue;
        }
        if artifact.report_like {
            match read_work_package_report_status(&artifact.path) {
                Ok(report) => {
                    if report.status == "needs_review" {
                        blocking.push(artifact.label.to_string());
                    }
                }
                Err(_) => blocking.push(artifact.label.to_string()),
            }
        }
    }
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    WorkPackageReadinessSummary {
        id: package.id.clone(),
        kind: package.kind.clone(),
        title: package.title.clone(),
        ready: missing.is_empty() && blocking.is_empty(),
        missing,
        blocking,
        changed_path: base.join(format!("changed_{}.txt", package.id)),
        handoff_path: base.join(format!("handoff_{}.md", package.id)),
    }
}

pub(super) fn large_mod_dashboard_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let package_summaries = packages
        .iter()
        .map(|package| work_package_readiness_summary(package, mod_root))
        .collect::<Vec<_>>();
    let ready_count = package_summaries
        .iter()
        .filter(|package| package.ready)
        .count();
    let blocked_count = package_summaries.len().saturating_sub(ready_count);
    let required_reports = large_mod_required_release_reports();
    let mut report_rows = Vec::new();
    let mut missing_required_count = 0usize;
    let mut blocking_report_count = 0usize;
    for name in &required_reports {
        let path = base.join(name);
        if !path.exists() {
            missing_required_count += 1;
            report_rows.push((name.clone(), path, "missing".to_string(), String::new()));
            continue;
        }
        match read_work_package_report_status(&path) {
            Ok(report) => {
                if report.status == "needs_review" {
                    blocking_report_count += 1;
                }
                report_rows.push((name.clone(), path, report.status, report.summary.join("; ")));
            }
            Err(err) => {
                blocking_report_count += 1;
                report_rows.push((name.clone(), path, "needs_review".to_string(), err));
            }
        }
    }
    let mut extra_report_rows = Vec::new();
    for path in extra_reports {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if required_reports.iter().any(|required| required == name) {
            continue;
        }
        match read_work_package_report_status(path) {
            Ok(report) => {
                if report.status == "needs_review" {
                    blocking_report_count += 1;
                }
                extra_report_rows.push((
                    name.to_string(),
                    path.to_path_buf(),
                    report.status,
                    report.summary.join("; "),
                ));
            }
            Err(err) => {
                blocking_report_count += 1;
                extra_report_rows.push((
                    name.to_string(),
                    path.to_path_buf(),
                    "needs_review".to_string(),
                    err,
                ));
            }
        }
    }
    let releasable =
        missing_required_count == 0 && blocking_report_count == 0 && blocked_count == 0;

    let mut out = String::new();
    out.push_str(&format!("# Large Mod Dashboard: {}\n\n", blueprint.name));
    out.push_str("- schema: `hoi4skill.large_mod_dashboard.v1`\n");
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!(
        "- release_ready: `{}`\n",
        if releasable { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "- packages: `{}` ready, `{}` blocked, `{}` total\n",
        ready_count,
        blocked_count,
        package_summaries.len()
    ));
    out.push_str(&format!(
        "- reports: `{}` missing required, `{}` blocking\n",
        missing_required_count, blocking_report_count
    ));

    out.push_str("\n## Work Packages\n\n");
    out.push_str("| Package | Title | Kind | State | Missing | Blocking | Changed | Handoff |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for package in &package_summaries {
        out.push_str(&format!(
            "| `{}` | {} | `{}` | `{}` | {} | {} | `{}` | `{}` |\n",
            package.id,
            markdown_table_cell(&package.title),
            package.kind,
            if package.ready { "ready" } else { "blocked" },
            markdown_table_cell(&package.missing.join(", ")),
            markdown_table_cell(&package.blocking.join(", ")),
            package.changed_path.display(),
            package.handoff_path.display()
        ));
    }

    out.push_str("\n## Required Reports\n\n");
    out.push_str("| Report | Status | Path | Summary |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for (name, path, status, summary) in &report_rows {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            name,
            status,
            path.display(),
            markdown_table_cell(summary)
        ));
    }

    if !extra_report_rows.is_empty() {
        out.push_str("\n## Package Reports\n\n");
        out.push_str("| Report | Status | Path | Summary |\n");
        out.push_str("| --- | --- | --- | --- |\n");
        for (name, path, status, summary) in &extra_report_rows {
            out.push_str(&format!(
                "| `{}` | `{}` | `{}` | {} |\n",
                name,
                status,
                path.display(),
                markdown_table_cell(summary)
            ));
        }
    }

    out.push_str("\n## Next Commands\n\n");
    for command in large_mod_dashboard_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not release while any required report is missing or needs review.\n");
    out.push_str("- Do not release while any work package is blocked or missing artifacts.\n");
    out.push_str(
        "- Use package handoff files before assigning package work to another author or agent.\n",
    );
    Ok(out)
}

pub(super) fn large_mod_dashboard_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-ci-plan --mod-root {mod_root} --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill large-mod-ownership-map --mod-root {mod_root} --output .hoi4skill/ownership_map.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {mod_root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill prepare-edit-context --input <request-or-workbook> --mod-root {mod_root} --tag <TAG> --prefix <prefix> --game-root <HOI4 root> --output .hoi4skill/edit_context.md"),
        format!("hoi4skill large-mod-milestone-plan --mod-root {mod_root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-execution-queue --mod-root {mod_root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill work-package-status --mod-root {mod_root} --output .hoi4skill/work_package_status.json"),
        format!("hoi4skill work-package-readiness --mod-root {mod_root} --output .hoi4skill/readiness.json"),
        format!("hoi4skill check-text-alignment --mod-root {mod_root} --input <request-or-workbook> --output .hoi4skill/text_alignment.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {mod_root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {mod_root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {mod_root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {mod_root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {mod_root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {mod_root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-playtest-plan --mod-root {mod_root} --output .hoi4skill/playtest_plan.json"),
    ]
}

pub(super) fn large_mod_dependency_graph_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut packages_by_layer = packages.iter().collect::<Vec<_>>();
    packages_by_layer.sort_by(|left, right| {
        work_package_layer(&left.kind)
            .cmp(&work_package_layer(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });
    let package_ids = packages
        .iter()
        .map(|package| package.id.clone())
        .collect::<Vec<_>>();
    let node_json = packages_by_layer
        .iter()
        .map(|package| {
            let dependencies = work_package_dependency_ids(package, packages);
            let dependents = package_ids
                .iter()
                .filter(|id| {
                    packages
                        .iter()
                        .find(|candidate| &candidate.id == *id)
                        .map(|candidate| {
                            work_package_dependency_ids(candidate, packages)
                                .iter()
                                .any(|dependency| dependency == &package.id)
                        })
                        .unwrap_or(false)
                })
                .cloned()
                .collect::<Vec<_>>();
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"layer\": {},\n      \"layer_name\": {},\n      \"depends_on\": {},\n      \"unlocks\": {},\n      \"allowed_paths\": {}\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                work_package_layer(&package.kind),
                json_str(&work_package_layer_name(&package.kind)),
                json_array(&dependencies),
                json_array(&dependents),
                json_array(&package.allowed_paths),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let mut edges = Vec::new();
    for package in &packages_by_layer {
        for dependency in work_package_dependency_ids(package, packages) {
            edges.push(work_package_dependency_edge_json(package, &dependency));
        }
    }
    let execution_layers = ["system", "country", "region"]
        .iter()
        .map(|kind| {
            let ids = packages_by_layer
                .iter()
                .filter(|package| package.kind == *kind)
                .map(|package| package.id.clone())
                .collect::<Vec<_>>();
            format!(
                "{{\n      \"layer\": {},\n      \"name\": {},\n      \"packages\": {}\n    }}",
                work_package_layer(kind),
                json_str(&work_package_layer_name(kind)),
                json_array(&ids),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --strict-names --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"edge_count\": {},\n  \"cycle_count\": 0,\n  \"nodes\": [\n{}\n  ],\n  \"edges\": [\n{}\n  ],\n  \"execution_layers\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        edges.len(),
        node_json,
        edges.join(",\n"),
        execution_layers,
        json_array(&next_commands),
        json_array(&large_mod_dependency_graph_stop_conditions()),
    )
}

pub(super) fn work_package_layer(kind: &str) -> usize {
    match kind {
        "system" => 1,
        "country" => 2,
        "region" => 3,
        _ => 9,
    }
}

pub(super) fn work_package_layer_name(kind: &str) -> String {
    match kind {
        "system" => "system_contracts",
        "country" => "country_content",
        "region" => "regional_integration",
        _ => "unknown",
    }
    .to_string()
}

pub(super) fn work_package_dependency_ids(
    package: &WorkPackage,
    packages: &[WorkPackage],
) -> Vec<String> {
    packages
        .iter()
        .filter(|candidate| match package.kind.as_str() {
            "country" => candidate.kind == "system",
            "region" => candidate.kind == "system" || candidate.kind == "country",
            _ => false,
        })
        .map(|candidate| candidate.id.clone())
        .collect()
}

pub(super) fn work_package_dependency_edge_json(package: &WorkPackage, dependency: &str) -> String {
    let reason = match package.kind.as_str() {
        "country" => "country package depends on shared system contracts",
        "region" if dependency.starts_with("system_") => {
            "regional integration depends on shared system contracts"
        }
        "region" => "regional integration depends on country package surfaces",
        _ => "package dependency",
    };
    format!(
        "{{\n      \"package\": {},\n      \"depends_on\": {},\n      \"reason\": {}\n    }}",
        json_str(&package.id),
        json_str(dependency),
        json_str(reason),
    )
}

pub(super) fn large_mod_dependency_graph_stop_conditions() -> Vec<String> {
    vec![
        "Do not schedule a package before its dependency layer has status and handoff evidence."
            .to_string(),
        "Do not use the dependency graph to expand a package edit surface.".to_string(),
        "Do not treat the graph as gameplay evidence; still run final strict-code-index validation."
            .to_string(),
    ]
}

pub(super) fn large_mod_milestone_plan_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let milestones = large_mod_effective_milestones(blueprint);
    let milestone_json = milestones
        .iter()
        .enumerate()
        .map(|(idx, milestone)| {
            let phase = large_mod_milestone_phase(idx);
            let package_ids = packages
                .iter()
                .filter(|package| large_mod_package_matches_milestone_phase(package, phase))
                .map(|package| package.id.clone())
                .collect::<Vec<_>>();
            format!(
                "{{\n      \"index\": {},\n      \"id\": {},\n      \"title\": {},\n      \"phase\": {},\n      \"packages\": {},\n      \"required_reports\": {},\n      \"commands\": {},\n      \"exit_criteria\": {}\n    }}",
                idx + 1,
                json_str(&slugify(milestone, &format!("milestone_{}", idx + 1))),
                json_str(milestone),
                json_str(phase),
                json_array(&package_ids),
                json_array(&large_mod_milestone_required_reports(phase)),
                json_array(&large_mod_milestone_commands(phase, &root, packages)),
                json_array(&large_mod_milestone_exit_criteria(phase)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-milestone-plan --mod-root {root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --strict-names --output .hoi4skill/ci_plan.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_milestone_plan.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"milestone_count\": {},\n  \"milestones\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        milestones.len(),
        milestone_json,
        json_array(&next_commands),
        json_array(&large_mod_milestone_stop_conditions()),
    )
}

pub(super) fn large_mod_effective_milestones(blueprint: &LargeModBlueprint) -> Vec<String> {
    let defaults = [
        "system_contracts",
        "country_content_pass",
        "regional_integration_pass",
        "localisation_and_asset_pass",
        "playtest_regression",
    ];
    let mut milestones = blueprint.milestones.clone();
    if milestones.is_empty() {
        milestones = defaults.iter().map(|value| value.to_string()).collect();
    }
    while milestones.len() < defaults.len() {
        milestones.push(defaults[milestones.len()].to_string());
    }
    milestones
}

pub(super) fn large_mod_milestone_phase(index: usize) -> &'static str {
    match index {
        0 => "system_contracts",
        1 => "country_content",
        2 => "regional_integration",
        3 => "localisation_assets",
        _ => "regression_release",
    }
}

pub(super) fn large_mod_package_matches_milestone_phase(
    package: &WorkPackage,
    phase: &str,
) -> bool {
    matches!(
        (phase, package.kind.as_str()),
        ("system_contracts", "system")
            | ("country_content", "country")
            | ("regional_integration", "region")
    )
}

pub(super) fn large_mod_milestone_required_reports(phase: &str) -> Vec<String> {
    match phase {
        "system_contracts" => vec![
            "ownership_map.json".to_string(),
            "dependency_graph.json".to_string(),
            "ci_plan.json".to_string(),
        ],
        "country_content" => vec![
            "work_package_status.json".to_string(),
            "readiness.json".to_string(),
        ],
        "regional_integration" => vec![
            "logic_audit.json".to_string(),
            "work_package_status.json".to_string(),
            "readiness.json".to_string(),
        ],
        "localisation_assets" => vec![
            "loc_audit.json".to_string(),
            "gfx_audit.json".to_string(),
            "evidence_pack.json".to_string(),
        ],
        _ => vec![
            "validation.json".to_string(),
            "release_gate.json".to_string(),
            "review_brief.md".to_string(),
        ],
    }
}

pub(super) fn large_mod_milestone_commands(
    phase: &str,
    mod_root: &str,
    packages: &[WorkPackage],
) -> Vec<String> {
    match phase {
        "system_contracts" => vec![
            format!("hoi4skill large-mod-ownership-map --mod-root {mod_root} --output .hoi4skill/ownership_map.json"),
            format!("hoi4skill large-mod-dependency-graph --mod-root {mod_root} --output .hoi4skill/dependency_graph.json"),
            format!("hoi4skill large-mod-ci-plan --mod-root {mod_root} --strict-names --output .hoi4skill/ci_plan.json"),
        ],
        "country_content" | "regional_integration" => packages
            .iter()
            .filter(|package| large_mod_package_matches_milestone_phase(package, phase))
            .flat_map(|package| {
                vec![
                    format!(
                        "hoi4skill generate-work-package --mod-root {mod_root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
                        package.id, package.id
                    ),
                    format!(
                        "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
                        package.id, package.id
                    ),
                ]
            })
            .chain(vec![
                format!("hoi4skill work-package-status --mod-root {mod_root} --output .hoi4skill/work_package_status.json"),
                format!("hoi4skill work-package-readiness --mod-root {mod_root} --output .hoi4skill/readiness.json"),
            ])
            .collect(),
        "localisation_assets" => vec![
            format!("hoi4skill loc-audit {mod_root} --output .hoi4skill/loc_audit.json"),
            format!("hoi4skill gfx-audit {mod_root} --output .hoi4skill/gfx_audit.json"),
            format!("hoi4skill large-mod-evidence-pack --mod-root {mod_root} --output .hoi4skill/evidence_pack.json"),
        ],
        _ => vec![
            format!("hoi4skill validate {mod_root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
            format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
            format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
            format!("hoi4skill large-mod-review-brief --mod-root {mod_root} --output .hoi4skill/review_brief.md"),
            format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
            format!("hoi4skill large-mod-playtest-plan --mod-root {mod_root} --output .hoi4skill/playtest_plan.json"),
        ],
    }
}

pub(super) fn large_mod_milestone_exit_criteria(phase: &str) -> Vec<String> {
    match phase {
        "system_contracts" => vec![
            "Ownership map exists before parallel package work starts.".to_string(),
            "Dependency graph has no cycles and lists every package.".to_string(),
        ],
        "country_content" => vec![
            "Every country package has plan, changed-file, boundary, status, validation, and handoff artifacts.".to_string(),
            "No country package is blocked in readiness.".to_string(),
        ],
        "regional_integration" => vec![
            "Regional packages only integrate existing country and system surfaces.".to_string(),
            "Logic audit has no blocking focus, event, or trigger reference issues.".to_string(),
        ],
        "localisation_assets" => vec![
            "Localisation and GFX audits have no missing release-blocking references.".to_string(),
            "Evidence pack includes required reports and package artifacts.".to_string(),
        ],
        _ => vec![
            "Final validation uses strict-code-index against the local game/dependency codebase.".to_string(),
            "Release gate is releasable and review brief decision is release_ready.".to_string(),
        ],
    }
}

pub(super) fn large_mod_milestone_stop_conditions() -> Vec<String> {
    vec![
        "Do not advance a milestone while any listed required report is missing.".to_string(),
        "Do not schedule later package layers before dependency predecessors have handoff evidence."
            .to_string(),
        "Do not use milestone planning as permission to create unrequested countries, history, GUI, technologies, or characters.".to_string(),
    ]
}

pub(super) fn large_mod_execution_queue_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let summaries = packages
        .iter()
        .map(|package| {
            (
                package.id.clone(),
                work_package_readiness_summary(package, mod_root),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut queued = packages.iter().collect::<Vec<_>>();
    queued.sort_by(|left, right| {
        work_package_layer(&left.kind)
            .cmp(&work_package_layer(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });
    let mut completed_count = 0usize;
    let mut ready_to_start_count = 0usize;
    let mut blocked_count = 0usize;
    let mut needs_review_count = 0usize;
    let package_json = queued
        .iter()
        .enumerate()
        .map(|(idx, package)| {
            let summary = summaries.get(&package.id).expect("summary exists");
            let dependencies = work_package_dependency_ids(package, packages);
            let blocked_by = dependencies
                .iter()
                .filter(|dependency| {
                    summaries
                        .get(*dependency)
                        .map(|summary| !work_package_completion_ready(summary))
                        .unwrap_or(true)
                })
                .cloned()
                .collect::<Vec<_>>();
            let status = if !blocked_by.is_empty() {
                blocked_count += 1;
                "blocked_by_dependencies"
            } else if work_package_completion_ready(summary) {
                completed_count += 1;
                "completed"
            } else if !summary.blocking.is_empty() {
                needs_review_count += 1;
                "needs_review"
            } else {
                ready_to_start_count += 1;
                "ready_to_start"
            };
            format!(
                "{{\n      \"queue_index\": {},\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"layer\": {},\n      \"status\": {},\n      \"depends_on\": {},\n      \"blocked_by\": {},\n      \"missing_artifacts\": {},\n      \"blocking_artifacts\": {},\n      \"handoff\": {},\n      \"next_commands\": {}\n    }}",
                idx + 1,
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                work_package_layer(&package.kind),
                json_str(status),
                json_array(&dependencies),
                json_array(&blocked_by),
                json_array(&summary.missing),
                json_array(&summary.blocking),
                json_str(&summary.handoff_path.display().to_string()),
                json_array(&large_mod_execution_queue_package_commands(package, &root)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill work-package-start-briefs --mod-root {root} --ready-only --output-dir .hoi4skill/start_briefs --output .hoi4skill/start_briefs_manifest.json"),
        format!("hoi4skill work-package-claims --mod-root {root} --output .hoi4skill/claims.json"),
        format!("hoi4skill work-package-dispatch-board --mod-root {root} --output .hoi4skill/dispatch_board.md"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill work-package-readiness --mod-root {root} --output .hoi4skill/readiness.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {root} --output .hoi4skill/dashboard.md"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_execution_queue.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"completed_count\": {},\n  \"ready_to_start_count\": {},\n  \"blocked_count\": {},\n  \"needs_review_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        completed_count,
        ready_to_start_count,
        blocked_count,
        needs_review_count,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_execution_queue_stop_conditions()),
    )
}

pub(super) fn work_package_completion_ready(summary: &WorkPackageReadinessSummary) -> bool {
    summary.ready && summary.handoff_path.exists()
}

pub(super) fn large_mod_execution_queue_package_commands(
    package: &WorkPackage,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill work-package-claim --mod-root {mod_root} --package {} --assignee <assignee> --output .hoi4skill/claims/claim_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-start-brief --mod-root {mod_root} --package {} --output .hoi4skill/start_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill generate-work-package --mod-root {mod_root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-readiness --mod-root {mod_root} --package {} --output .hoi4skill/readiness_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-review-checklist --mod-root {mod_root} --package {} --output .hoi4skill/review_checklist_{}.md",
            package.id, package.id
        ),
    ]
}

pub(super) fn large_mod_execution_queue_stop_conditions() -> Vec<String> {
    vec![
        "Do not start a package while status is blocked_by_dependencies.".to_string(),
        "Do not mark a dependency complete without both readiness success and handoff markdown."
            .to_string(),
        "Do not use queue order to expand a package edit surface beyond ownership and boundary reports."
            .to_string(),
    ]
}

pub(super) fn large_mod_next_actions_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let required_reports = large_mod_required_release_reports();
    let mut priority = 1usize;
    let mut blocking_count = 0usize;
    let mut actions = Vec::new();

    for name in &required_reports {
        let path = base.join(name);
        if !path.exists() {
            blocking_count += 1;
            actions.push(large_mod_action_json(
                priority,
                true,
                "global",
                None,
                "missing_required_report",
                &format!("required report `{name}` is missing"),
                &path,
                &large_mod_required_report_command(name, &root),
            ));
            priority += 1;
            continue;
        }
        let report = read_work_package_report_status(&path)?;
        if report.status == "needs_review" {
            blocking_count += 1;
            actions.push(large_mod_action_json(
                priority,
                true,
                "global",
                None,
                "report_needs_review",
                &report.summary.join("; "),
                &path,
                &large_mod_required_report_command(name, &root),
            ));
            priority += 1;
        }
    }

    for path in extra_reports {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if required_reports.iter().any(|required| required == name) {
            continue;
        }
        let report = read_work_package_report_status(path)?;
        if report.status == "needs_review" {
            blocking_count += 1;
            actions.push(large_mod_action_json(
                priority,
                true,
                "package_report",
                None,
                "report_needs_review",
                &report.summary.join("; "),
                path,
                &large_mod_report_rerun_command(name, &root),
            ));
            priority += 1;
        }
    }

    for package in packages {
        let summary = work_package_readiness_summary(package, mod_root);
        for missing in &summary.missing {
            let path = work_package_artifact_path(package, mod_root, missing);
            blocking_count += 1;
            actions.push(large_mod_action_json(
                priority,
                true,
                "work_package",
                Some(&package.id),
                "missing_package_artifact",
                &format!("missing `{missing}` artifact for `{}`", package.id),
                &path,
                &work_package_artifact_command(package, missing, &root),
            ));
            priority += 1;
        }
        for blocking in &summary.blocking {
            let path = work_package_artifact_path(package, mod_root, blocking);
            blocking_count += 1;
            actions.push(large_mod_action_json(
                priority,
                true,
                "work_package",
                Some(&package.id),
                "package_artifact_needs_review",
                &format!("`{blocking}` artifact needs review for `{}`", package.id),
                &path,
                &work_package_artifact_command(package, blocking, &root),
            ));
            priority += 1;
        }
        if summary.ready && !summary.handoff_path.exists() {
            actions.push(large_mod_action_json(
                priority,
                false,
                "work_package",
                Some(&package.id),
                "handoff_missing",
                &format!("ready package `{}` has no handoff markdown", package.id),
                &summary.handoff_path,
                &format!(
                    "hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md",
                    package.id, package.id
                ),
            ));
            priority += 1;
        }
    }

    if actions.is_empty() {
        actions.push(large_mod_action_json(
            priority,
            false,
            "release",
            None,
            "release_gate",
            "no blocking next actions found; run the final release gate",
            &base.join("release_gate.json"),
            &format!(
                "hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"
            ),
        ));
    }
    let action_json = actions.join(",\n");
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_next_actions.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"action_count\": {},\n  \"blocking_count\": {},\n  \"actions\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        actions.len(),
        blocking_count,
        action_json,
        json_array(&large_mod_next_action_stop_conditions()),
    ))
}

#[derive(Clone, Debug)]
pub(super) struct LargeModProductionPackage {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) stage: String,
    pub(super) ready: bool,
    pub(super) handoff: bool,
    pub(super) claim_status: String,
    pub(super) assignee: Option<String>,
    pub(super) missing: Vec<String>,
    pub(super) blocking: Vec<String>,
    pub(super) blocked_by: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct LargeModProductionReport {
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) path: PathBuf,
    pub(super) required: bool,
    pub(super) exists: bool,
    pub(super) status: String,
    pub(super) schema: Option<String>,
    pub(super) summary: Vec<String>,
    pub(super) blocking: bool,
}

#[derive(Clone, Debug)]
pub(super) struct LargeModProductionSnapshot {
    pub(super) mod_name: String,
    pub(super) acronym: String,
    pub(super) mod_root: String,
    pub(super) blueprint: String,
    pub(super) claims_dir: String,
    pub(super) decision: String,
    pub(super) package_count: usize,
    pub(super) ready_package_count: usize,
    pub(super) handoff_count: usize,
    pub(super) claimed_count: usize,
    pub(super) blocked_package_count: usize,
    pub(super) report_count: usize,
    pub(super) missing_required_report_count: usize,
    pub(super) blocking_report_count: usize,
    pub(super) blocking_count: usize,
    pub(super) packages: Vec<LargeModProductionPackage>,
    pub(super) reports: Vec<LargeModProductionReport>,
    pub(super) next_commands: Vec<String>,
    pub(super) stop_conditions: Vec<String>,
}

pub(super) fn large_mod_production_snapshot_state(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
    extra_reports: &[PathBuf],
) -> Result<LargeModProductionSnapshot, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let mut production_packages = Vec::new();
    let mut ready_package_count = 0usize;
    let mut handoff_count = 0usize;
    let mut claimed_count = 0usize;
    let mut blocked_package_count = 0usize;

    for package in packages {
        let readiness = work_package_readiness_summary(package, mod_root);
        let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
        let handoff = readiness.handoff_path.exists();
        if readiness.ready {
            ready_package_count += 1;
        }
        if handoff {
            handoff_count += 1;
        }
        if claim.claim_path.exists() {
            claimed_count += 1;
        }
        let package_blocking = !readiness.ready
            || claim.claim_status == "blocked_claim"
            || claim.claim_status == "needs_review";
        if package_blocking {
            blocked_package_count += 1;
        }
        let stage = if !readiness.ready {
            "blocked"
        } else if claim.claim_status == "blocked_claim" || claim.claim_status == "needs_review" {
            "claim_blocked"
        } else if handoff {
            "handoff_ready"
        } else if claim.claim_status == "claimed" {
            "in_progress"
        } else {
            "ready_unclaimed"
        };
        production_packages.push(LargeModProductionPackage {
            id: readiness.id,
            kind: readiness.kind,
            title: readiness.title,
            stage: stage.to_string(),
            ready: readiness.ready,
            handoff,
            claim_status: claim.claim_status,
            assignee: claim.assignee,
            missing: readiness.missing,
            blocking: readiness.blocking,
            blocked_by: claim.blocked_by,
        });
    }

    let required_reports = large_mod_required_release_reports();
    let required_set = required_reports.iter().cloned().collect::<BTreeSet<_>>();
    let mut report_paths = Vec::new();
    for name in large_mod_production_report_names() {
        report_paths.push(base.join(name));
    }
    for report in extra_reports {
        report_paths.push(report.to_path_buf());
    }
    report_paths.sort();
    report_paths.dedup();

    let mut production_reports = Vec::new();
    let mut missing_required_report_count = 0usize;
    let mut blocking_report_count = 0usize;
    for path in report_paths {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("<report>")
            .to_string();
        let required = required_set.contains(&name);
        let exists = path.exists();
        let (status, schema, summary, blocking) = if !exists {
            if required {
                missing_required_report_count += 1;
            }
            ("missing".to_string(), None, Vec::new(), required)
        } else {
            match read_work_package_report_status(&path) {
                Ok(report) => {
                    let blocking = report.status == "needs_review";
                    if blocking {
                        blocking_report_count += 1;
                    }
                    (report.status, report.schema, report.summary, blocking)
                }
                Err(err) => {
                    blocking_report_count += 1;
                    ("needs_review".to_string(), None, vec![err], true)
                }
            }
        };
        production_reports.push(LargeModProductionReport {
            name: name.clone(),
            kind: large_mod_production_report_kind(&name),
            path,
            required,
            exists,
            status,
            schema,
            summary,
            blocking,
        });
    }

    let blocking_count =
        blocked_package_count + missing_required_report_count + blocking_report_count;
    let decision = if blocking_count == 0 {
        "release_candidate"
    } else {
        "blocked"
    }
    .to_string();
    let next_commands = large_mod_production_next_commands(&root);
    Ok(LargeModProductionSnapshot {
        mod_name: blueprint.name.clone(),
        acronym: blueprint.acronym.clone(),
        mod_root: root.clone(),
        blueprint: blueprint_path.display().to_string(),
        claims_dir: claims_dir.display().to_string(),
        decision,
        package_count: production_packages.len(),
        ready_package_count,
        handoff_count,
        claimed_count,
        blocked_package_count,
        report_count: production_reports.len(),
        missing_required_report_count,
        blocking_report_count,
        blocking_count,
        packages: production_packages,
        reports: production_reports,
        next_commands,
        stop_conditions: large_mod_production_stop_conditions(),
    })
}

pub(super) fn large_mod_production_snapshot_json(snapshot: &LargeModProductionSnapshot) -> String {
    let package_json = snapshot
        .packages
        .iter()
        .map(large_mod_production_package_json)
        .collect::<Vec<_>>()
        .join(",\n");
    let report_json = snapshot
        .reports
        .iter()
        .map(large_mod_production_report_json)
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_snapshot.v1\",\n  \"decision\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"ready_package_count\": {},\n  \"handoff_count\": {},\n  \"claimed_count\": {},\n  \"blocked_package_count\": {},\n  \"report_count\": {},\n  \"missing_required_report_count\": {},\n  \"blocking_report_count\": {},\n  \"blocking_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"reports\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&snapshot.decision),
        json_str(&snapshot.mod_name),
        json_str(&snapshot.acronym),
        json_str(&snapshot.mod_root),
        json_str(&snapshot.blueprint),
        json_str(&snapshot.claims_dir),
        snapshot.package_count,
        snapshot.ready_package_count,
        snapshot.handoff_count,
        snapshot.claimed_count,
        snapshot.blocked_package_count,
        snapshot.report_count,
        snapshot.missing_required_report_count,
        snapshot.blocking_report_count,
        snapshot.blocking_count,
        package_json,
        report_json,
        json_array(&snapshot.next_commands),
        json_array(&snapshot.stop_conditions),
    )
}

pub(super) fn large_mod_production_package_json(package: &LargeModProductionPackage) -> String {
    format!(
        "    {{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"stage\": {},\n      \"ready\": {},\n      \"handoff\": {},\n      \"claim_status\": {},\n      \"assignee\": {},\n      \"missing\": {},\n      \"blocking\": {},\n      \"blocked_by\": {}\n    }}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_str(&package.stage),
        json_bool(package.ready),
        json_bool(package.handoff),
        json_str(&package.claim_status),
        json_optional_str(package.assignee.as_deref()),
        json_array(&package.missing),
        json_array(&package.blocking),
        json_array(&package.blocked_by),
    )
}

pub(super) fn large_mod_production_report_json(report: &LargeModProductionReport) -> String {
    format!(
        "    {{\n      \"name\": {},\n      \"kind\": {},\n      \"path\": {},\n      \"required\": {},\n      \"exists\": {},\n      \"status\": {},\n      \"schema\": {},\n      \"summary\": {},\n      \"blocking\": {}\n    }}",
        json_str(&report.name),
        json_str(&report.kind),
        json_str(&report.path.display().to_string()),
        json_bool(report.required),
        json_bool(report.exists),
        json_str(&report.status),
        json_optional_str(report.schema.as_deref()),
        json_array(&report.summary),
        json_bool(report.blocking),
    )
}

pub(super) fn large_mod_production_brief_markdown(snapshot: &LargeModProductionSnapshot) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Large Mod Production Brief: {}\n\n",
        snapshot.mod_name
    ));
    out.push_str("- schema: `hoi4skill.large_mod_production_brief.v1`\n");
    out.push_str(&format!("- decision: `{}`\n", snapshot.decision));
    out.push_str(&format!("- acronym: `{}`\n", snapshot.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", snapshot.mod_root));
    out.push_str(&format!("- blueprint: `{}`\n", snapshot.blueprint));
    out.push_str(&format!("- claims_dir: `{}`\n", snapshot.claims_dir));
    out.push_str(&format!(
        "- packages: `{}` ready, `{}` handoff, `{}` claimed, `{}` blocked, `{}` total\n",
        snapshot.ready_package_count,
        snapshot.handoff_count,
        snapshot.claimed_count,
        snapshot.blocked_package_count,
        snapshot.package_count
    ));
    out.push_str(&format!(
        "- reports: `{}` missing required, `{}` blocking, `{}` tracked\n",
        snapshot.missing_required_report_count,
        snapshot.blocking_report_count,
        snapshot.report_count
    ));
    out.push_str(&format!(
        "- total blockers: `{}`\n",
        snapshot.blocking_count
    ));

    out.push_str("\n## Immediate Blockers\n\n");
    if snapshot.blocking_count == 0 {
        out.push_str("- No blocking production issue found in the current snapshot.\n");
    } else {
        for report in snapshot
            .reports
            .iter()
            .filter(|report| report.required && !report.exists)
        {
            out.push_str(&format!(
                "- Missing required report: `{}` at `{}`\n",
                report.name,
                report.path.display()
            ));
        }
        for report in snapshot.reports.iter().filter(|report| report.blocking) {
            out.push_str(&format!(
                "- Blocking report: `{}` status `{}` ({})\n",
                report.name,
                report.status,
                markdown_table_cell(&report.summary.join("; "))
            ));
        }
        for package in snapshot
            .packages
            .iter()
            .filter(|package| package.stage == "blocked" || package.stage == "claim_blocked")
        {
            let details = [
                format!("missing={}", package.missing.join(",")),
                format!("blocking={}", package.blocking.join(",")),
                format!("blocked_by={}", package.blocked_by.join(",")),
            ]
            .join("; ");
            out.push_str(&format!(
                "- Package `{}` is `{}`: {}\n",
                package.id,
                package.stage,
                markdown_table_cell(&details)
            ));
        }
    }

    out.push_str("\n## Package State\n\n");
    out.push_str(
        "| Package | Kind | Stage | Ready | Handoff | Claim | Assignee | Missing | Blocking |\n",
    );
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for package in &snapshot.packages {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` | {} | {} | {} |\n",
            package.id,
            package.kind,
            package.stage,
            package.ready,
            package.handoff,
            package.claim_status,
            markdown_table_cell(package.assignee.as_deref().unwrap_or("unassigned")),
            markdown_table_cell(&package.missing.join(", ")),
            markdown_table_cell(&package.blocking.join(", "))
        ));
    }

    out.push_str("\n## Report State\n\n");
    out.push_str("| Report | Kind | Required | Exists | Status | Summary |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for report in &snapshot.reports {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | {} |\n",
            report.name,
            report.kind,
            report.required,
            report.exists,
            report.status,
            markdown_table_cell(&report.summary.join("; "))
        ));
    }

    out.push_str("\n## Next Commands\n\n");
    for command in &snapshot.next_commands {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    for condition in &snapshot.stop_conditions {
        out.push_str(&format!("- {condition}\n"));
    }
    out
}

pub(super) fn large_mod_production_report_names() -> Vec<String> {
    let mut names = large_mod_required_release_reports();
    for name in [
        "ci_plan.json",
        "ownership_map.json",
        "dependency_graph.json",
        "milestone_plan.json",
        "execution_queue.json",
        "dispatch_gate.json",
        "merge_gate.json",
        "playtest_gate.json",
        "playtest_plan.json",
        "fix_queue.json",
        "regression_plan.json",
        "release_bundle.json",
        "next_actions.json",
        "risk_register.json",
        "production_snapshot.json",
    ] {
        names.push(name.to_string());
    }
    names.sort();
    names.dedup();
    names
}

pub(super) fn large_mod_production_report_kind(name: &str) -> String {
    match name {
        "ci_plan.json" => "ci_plan",
        "ownership_map.json" => "ownership",
        "dependency_graph.json" => "dependency",
        "milestone_plan.json" => "milestone",
        "execution_queue.json" => "execution",
        "dispatch_gate.json" => "dispatch_gate",
        "merge_gate.json" => "merge_gate",
        "playtest_gate.json" => "playtest_gate",
        "playtest_plan.json" => "playtest_plan",
        "fix_queue.json" => "fix_queue",
        "regression_plan.json" => "regression_plan",
        "regression_gate.json" => "regression_gate",
        "release_bundle.json" => "release_bundle",
        "next_actions.json" => "next_actions",
        "risk_register.json" => "risk_register",
        "production_snapshot.json" => "production_snapshot",
        _ if name.starts_with("boundary_") => "package_boundary",
        _ if name.starts_with("status_") => "package_status",
        _ => "release_report",
    }
    .to_string()
}

pub(super) fn large_mod_production_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-next-actions --mod-root {mod_root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {mod_root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {mod_root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-production-snapshot --mod-root {mod_root} --output .hoi4skill/production_snapshot.json"),
        format!("hoi4skill large-mod-production-brief --mod-root {mod_root} --output .hoi4skill/production_brief.md"),
    ]
}

pub(super) fn large_mod_production_stop_conditions() -> Vec<String> {
    vec![
        "Do not hand off production while blocking_count is greater than zero.".to_string(),
        "Do not treat claimed packages as complete without package handoff evidence.".to_string(),
        "Do not use this snapshot as a substitute for strict-code-index validation or release gate approval.".to_string(),
    ]
}

#[derive(Clone, Debug)]
pub(super) struct LargeModFixQueueItem {
    pub(super) severity: String,
    pub(super) blocking: bool,
    pub(super) package: Option<String>,
    pub(super) kind: String,
    pub(super) reason: String,
    pub(super) evidence: PathBuf,
    pub(super) source_schema: Option<String>,
    pub(super) source_summary: Vec<String>,
    pub(super) context: Option<String>,
    pub(super) command: String,
}

pub(super) fn large_mod_fix_queue_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut items = large_mod_collect_fix_queue_items(packages, blueprint, mod_root, reports)?;
    items.sort_by(|left, right| {
        severity_rank(&left.severity)
            .cmp(&severity_rank(&right.severity))
            .then_with(|| right.blocking.cmp(&left.blocking))
            .then_with(|| left.package.cmp(&right.package))
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.evidence.cmp(&right.evidence))
            .then_with(|| left.reason.cmp(&right.reason))
    });
    let blocking_count = items.iter().filter(|item| item.blocking).count();
    let high_count = items.iter().filter(|item| item.severity == "high").count();
    let unassigned_count = items.iter().filter(|item| item.package.is_none()).count();
    let package_ids = items
        .iter()
        .filter_map(|item| item.package.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let item_json = items
        .iter()
        .enumerate()
        .map(|(idx, item)| large_mod_fix_queue_item_json(idx + 1, item))
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-fix-queue --mod-root {root} --output .hoi4skill/fix_queue.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_fix_queue.v1\",\n  \"healthy\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"report_count\": {},\n  \"item_count\": {},\n  \"blocking_count\": {},\n  \"high_count\": {},\n  \"unassigned_count\": {},\n  \"affected_packages\": {},\n  \"items\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(blocking_count == 0 && high_count == 0),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        reports.len(),
        items.len(),
        blocking_count,
        high_count,
        unassigned_count,
        json_array(&package_ids),
        item_json,
        json_array(&next_commands),
        json_array(&large_mod_fix_queue_stop_conditions()),
    ))
}

pub(super) fn large_mod_regression_plan_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let items = large_mod_collect_fix_queue_items(packages, blueprint, mod_root, reports)?;
    let mut grouped: BTreeMap<Option<String>, Vec<LargeModFixQueueItem>> = BTreeMap::new();
    for item in items {
        grouped.entry(item.package.clone()).or_default().push(item);
    }
    let scenario_json = grouped
        .iter()
        .enumerate()
        .map(|(idx, (package_id, items))| {
            large_mod_regression_scenario_json(
                idx + 1,
                package_id.as_deref(),
                items,
                packages,
                &root,
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let package_scenario_count = grouped.keys().filter(|package| package.is_some()).count();
    let unassigned_count = grouped.get(&None).map(Vec::len).unwrap_or(0);
    let high_count = grouped
        .values()
        .flatten()
        .filter(|item| item.severity == "high")
        .count();
    let fix_item_count = grouped.values().map(Vec::len).sum::<usize>();
    let affected_packages = grouped.keys().filter_map(Clone::clone).collect::<Vec<_>>();
    let global_commands = vec![
        format!("hoi4skill large-mod-fix-queue --mod-root {root} --output .hoi4skill/fix_queue.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill loc-audit {root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {root} --output .hoi4skill/gfx_audit.json"),
        format!("hoi4skill logic-audit {root} --output .hoi4skill/logic_audit.json"),
        format!("hoi4skill analyze-error-log --input <error.log> --mod-root {root} --output .hoi4skill/error_log_report.json"),
        format!("hoi4skill large-mod-regression-gate --mod-root {root} --output .hoi4skill/regression_gate.json"),
        format!("hoi4skill large-mod-regression-brief --mod-root {root} --output .hoi4skill/regression_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_regression_plan.v1\",\n  \"healthy\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"report_count\": {},\n  \"fix_item_count\": {},\n  \"scenario_count\": {},\n  \"package_scenario_count\": {},\n  \"unassigned_count\": {},\n  \"high_count\": {},\n  \"affected_packages\": {},\n  \"scenarios\": [\n{}\n  ],\n  \"global_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(fix_item_count == 0 && high_count == 0),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        reports.len(),
        fix_item_count,
        grouped.len(),
        package_scenario_count,
        unassigned_count,
        high_count,
        json_array(&affected_packages),
        scenario_json,
        json_array(&global_commands),
        json_array(&large_mod_regression_plan_stop_conditions()),
    ))
}

pub(super) fn large_mod_regression_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
    plan_path: &Path,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let fix_items = large_mod_collect_fix_queue_items(packages, blueprint, mod_root, reports)?;
    let mut blocking = Vec::new();
    for item in &fix_items {
        blocking.push(large_mod_regression_gate_blocker_json(
            "fix_queue_item",
            item.package.as_deref(),
            &item.kind,
            &item.reason,
            &item.evidence,
            &item.command,
        ));
    }

    let (plan_exists, affected_packages, plan_unassigned_count) = if plan_path.exists() {
        let text = read_utf8_lossy(plan_path)?;
        let packages = parse_json_string_array_field(&text, "affected_packages")
            .into_iter()
            .collect::<Vec<_>>();
        (
            true,
            packages,
            status_json_i64_field(&text, "unassigned_count").unwrap_or(0),
        )
    } else {
        (false, Vec::new(), 0)
    };
    if !plan_exists {
        blocking.push(large_mod_regression_gate_blocker_json(
            "missing_regression_plan",
            None,
            "missing_regression_plan",
            "regression plan is missing",
            plan_path,
            &format!(
                "hoi4skill large-mod-regression-plan --mod-root {root} --output .hoi4skill/regression_plan.json"
            ),
        ));
    }
    if plan_unassigned_count > 0 {
        blocking.push(large_mod_regression_gate_blocker_json(
            "unassigned_regression_items",
            None,
            "unassigned_regression_items",
            &format!("regression plan still has {plan_unassigned_count} unassigned item(s)"),
            plan_path,
            &format!(
                "hoi4skill identify-work-packages --mod-root {root} --changed <fixed-file> --strict-names --output .hoi4skill/changed_work_packages.json"
            ),
        ));
    }

    let mut package_rows = Vec::new();
    for package_id in &affected_packages {
        let Some(package) = packages.iter().find(|package| &package.id == package_id) else {
            blocking.push(large_mod_regression_gate_blocker_json(
                "unknown_package",
                Some(package_id),
                "unknown_package",
                &format!("regression plan references unknown package `{package_id}`"),
                plan_path,
                &format!(
                    "hoi4skill large-mod-regression-plan --mod-root {root} --output .hoi4skill/regression_plan.json"
                ),
            ));
            continue;
        };
        let checks = [
            (
                "boundary",
                base.join(format!("boundary_{}.json", package.id)),
            ),
            (
                "validation",
                base.join(format!("validation_{}.json", package.id)),
            ),
            (
                "error_log",
                base.join(format!("error_log_{}.json", package.id)),
            ),
            (
                "playtest",
                base.join(format!("playtest_{}.json", package.id)),
            ),
        ];
        let mut check_rows = Vec::new();
        let mut package_blockers = 0usize;
        for (kind, path) in checks {
            let (status, schema, summary) = large_mod_regression_gate_check_status(&path);
            if status != "ok" {
                package_blockers += 1;
                blocking.push(large_mod_regression_gate_blocker_json(
                    "package_regression_check",
                    Some(&package.id),
                    kind,
                    &format!(
                        "`{kind}` regression check for `{}` is `{status}`",
                        package.id
                    ),
                    &path,
                    &large_mod_regression_gate_check_command(kind, &package.id, &root),
                ));
            }
            check_rows.push(format!(
                "{{\"kind\": {}, \"path\": {}, \"status\": {}, \"schema\": {}, \"summary\": {}}}",
                json_str(kind),
                json_str(&path.display().to_string()),
                json_str(&status),
                json_optional_str(schema.as_deref()),
                json_array(&summary),
            ));
        }
        package_rows.push(format!(
            "    {{\"id\": {}, \"kind\": {}, \"title\": {}, \"status\": {}, \"blocking_count\": {}, \"checks\": [{}]}}",
            json_str(&package.id),
            json_str(&package.kind),
            json_str(&package.title),
            json_str(if package_blockers == 0 { "passed" } else { "blocked" }),
            package_blockers,
            check_rows.join(", "),
        ));
    }

    let gate_passed = blocking.is_empty() && plan_exists;
    let next_commands = vec![
        format!("hoi4skill large-mod-regression-plan --mod-root {root} --output .hoi4skill/regression_plan.json"),
        format!("hoi4skill large-mod-regression-gate --mod-root {root} --output .hoi4skill/regression_gate.json"),
        format!("hoi4skill large-mod-regression-brief --mod-root {root} --output .hoi4skill/regression_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"plan\": {},\n  \"plan_exists\": {},\n  \"report_count\": {},\n  \"fix_item_count\": {},\n  \"affected_package_count\": {},\n  \"unassigned_count\": {},\n  \"blocking_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"blocking\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(gate_passed),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&plan_path.display().to_string()),
        json_bool(plan_exists),
        reports.len(),
        fix_items.len(),
        affected_packages.len(),
        plan_unassigned_count,
        blocking.len(),
        package_rows.join(",\n"),
        blocking.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_regression_gate_stop_conditions()),
    ))
}

pub(super) fn large_mod_regression_gate_check_status(
    path: &Path,
) -> (String, Option<String>, Vec<String>) {
    if !path.exists() {
        return ("missing".to_string(), None, Vec::new());
    }
    match read_work_package_report_status(path) {
        Ok(report) => (report.status, report.schema, report.summary),
        Err(err) => ("needs_review".to_string(), None, vec![err]),
    }
}

pub(super) fn large_mod_regression_gate_blocker_json(
    scope: &str,
    package: Option<&str>,
    kind: &str,
    reason: &str,
    evidence: &Path,
    command: &str,
) -> String {
    format!(
        "    {{\"scope\": {}, \"package\": {}, \"kind\": {}, \"reason\": {}, \"evidence\": {}, \"command\": {}}}",
        json_str(scope),
        json_optional_str(package),
        json_str(kind),
        json_str(reason),
        json_str(&evidence.display().to_string()),
        json_str(command),
    )
}

pub(super) fn large_mod_regression_gate_check_command(
    kind: &str,
    package_id: &str,
    mod_root: &str,
) -> String {
    match kind {
        "boundary" => format!(
            "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {package_id} --changed <fixed-file> --strict-names --fail-on-violation --output .hoi4skill/boundary_{package_id}.json"
        ),
        "validation" => format!(
            "hoi4skill validate {mod_root} --changed-only --changed <fixed-file> --strict-code-index --output .hoi4skill/validation_{package_id}.json"
        ),
        "error_log" => format!(
            "hoi4skill analyze-error-log --input <error.log> --mod-root {mod_root} --changed-only --changed <fixed-file> --output .hoi4skill/error_log_{package_id}.json"
        ),
        "playtest" => format!(
            "hoi4skill work-package-playtest-report --mod-root {mod_root} --package {package_id} --result passed --summary <regression-summary> --output .hoi4skill/playtest_{package_id}.json"
        ),
        _ => format!("hoi4skill large-mod-regression-plan --mod-root {mod_root}"),
    }
}

pub(super) fn large_mod_regression_brief_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
    plan_path: &Path,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let fix_items = large_mod_collect_fix_queue_items(packages, blueprint, mod_root, reports)?;
    let (plan_exists, affected_packages, plan_unassigned_count) = if plan_path.exists() {
        let text = read_utf8_lossy(plan_path)?;
        (
            true,
            parse_json_string_array_field(&text, "affected_packages")
                .into_iter()
                .collect::<Vec<_>>(),
            status_json_i64_field(&text, "unassigned_count").unwrap_or(0),
        )
    } else {
        (false, Vec::new(), 0)
    };

    let mut blocking_notes = Vec::new();
    if !plan_exists {
        blocking_notes.push("regression plan is missing".to_string());
    }
    if plan_unassigned_count > 0 {
        blocking_notes.push(format!(
            "regression plan still has {plan_unassigned_count} unassigned item(s)"
        ));
    }
    for item in &fix_items {
        blocking_notes.push(format!(
            "{}: {}",
            item.package.as_deref().unwrap_or("unassigned"),
            item.kind
        ));
    }

    let mut package_rows = Vec::new();
    for package_id in &affected_packages {
        if let Some(package) = packages.iter().find(|package| &package.id == package_id) {
            let checks = [
                (
                    "boundary",
                    base.join(format!("boundary_{}.json", package.id)),
                ),
                (
                    "validation",
                    base.join(format!("validation_{}.json", package.id)),
                ),
                (
                    "error_log",
                    base.join(format!("error_log_{}.json", package.id)),
                ),
                (
                    "playtest",
                    base.join(format!("playtest_{}.json", package.id)),
                ),
            ];
            let mut status_parts = Vec::new();
            let mut package_blockers = Vec::new();
            for (kind, path) in checks {
                let (status, _schema, summary) = large_mod_regression_gate_check_status(&path);
                status_parts.push(format!("{kind}={status}"));
                if status != "ok" {
                    package_blockers.push(format!("{kind}:{status}"));
                    blocking_notes.push(format!("{}: {kind} is {status}", package.id));
                }
                if !summary.is_empty() && status != "ok" {
                    package_blockers.push(summary.join("; "));
                }
            }
            package_rows.push((
                package.id.clone(),
                package.kind.clone(),
                if package_blockers.is_empty() {
                    "passed".to_string()
                } else {
                    "blocked".to_string()
                },
                status_parts,
                package_blockers,
            ));
        } else {
            blocking_notes.push(format!("unknown package `{package_id}` in regression plan"));
            package_rows.push((
                package_id.clone(),
                "unknown".to_string(),
                "blocked".to_string(),
                Vec::new(),
                vec!["unknown package".to_string()],
            ));
        }
    }

    let regression_passed = plan_exists && blocking_notes.is_empty();
    let mut out = String::new();
    out.push_str(&format!(
        "# Large Mod Regression Brief: {}\n\n",
        blueprint.name
    ));
    out.push_str("- schema: `hoi4skill.large_mod_regression_brief.v1`\n");
    out.push_str(&format!(
        "- decision: `{}`\n",
        if regression_passed {
            "regression_passed"
        } else {
            "blocked"
        }
    ));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- plan: `{}`\n", plan_path.display()));
    out.push_str(&format!(
        "- regression: `{}` package scenario(s), `{}` current fix item(s), `{}` unassigned item(s)\n",
        affected_packages.len(),
        fix_items.len(),
        plan_unassigned_count
    ));

    out.push_str("\n## Blocking Summary\n\n");
    if blocking_notes.is_empty() {
        out.push_str("- No blocking regression items found.\n");
    } else {
        for note in &blocking_notes {
            out.push_str(&format!("- `{}`\n", markdown_table_cell(note)));
        }
    }

    out.push_str("\n## Package Regression Status\n\n");
    out.push_str("| Package | Kind | Status | Checks | Blockers |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for (id, kind, status, checks, blockers) in &package_rows {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} | {} |\n",
            id,
            kind,
            status,
            markdown_table_cell(&checks.join(", ")),
            markdown_table_cell(&blockers.join("; "))
        ));
    }

    out.push_str("\n## Reviewer Commands\n\n");
    for command in large_mod_regression_brief_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not close regression while decision is `blocked`.\n");
    out.push_str("- Do not accept missing validation, error-log, boundary, or playtest evidence as a pass.\n");
    out.push_str("- Regenerate release gate only after `large-mod-regression-gate` passes.\n");
    Ok(out)
}

pub(super) fn large_mod_regression_brief_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-regression-plan --mod-root {mod_root} --output .hoi4skill/regression_plan.json"),
        format!("hoi4skill large-mod-regression-gate --mod-root {mod_root} --output .hoi4skill/regression_gate.json"),
        format!("hoi4skill large-mod-regression-brief --mod-root {mod_root} --output .hoi4skill/regression_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
    ]
}

pub(super) fn large_mod_collect_fix_queue_items(
    packages: &[WorkPackage],
    blueprint: &LargeModBlueprint,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<Vec<LargeModFixQueueItem>, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut items = Vec::new();
    for report in reports {
        items.extend(large_mod_fix_items_for_report(
            packages, blueprint, mod_root, report, &root,
        )?);
    }
    Ok(items)
}

pub(super) fn large_mod_regression_scenario_json(
    scenario_index: usize,
    package_id: Option<&str>,
    items: &[LargeModFixQueueItem],
    packages: &[WorkPackage],
    mod_root: &str,
) -> String {
    let severity = if items.iter().any(|item| item.severity == "high") {
        "high"
    } else {
        "medium"
    };
    let status = if package_id.is_some() {
        "package_regression_required"
    } else {
        "routing_required"
    };
    let contexts = items
        .iter()
        .filter_map(|item| item.context.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let kinds = items
        .iter()
        .map(|item| item.kind.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let evidence = items
        .iter()
        .map(|item| item.evidence.display().to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let commands = large_mod_regression_commands(package_id, packages, mod_root, &contexts);
    format!(
        "    {{\"scenario_index\": {}, \"status\": {}, \"severity\": {}, \"package\": {}, \"fix_count\": {}, \"kinds\": {}, \"contexts\": {}, \"evidence\": {}, \"commands\": {}}}",
        scenario_index,
        json_str(status),
        json_str(severity),
        json_optional_str(package_id),
        items.len(),
        json_array(&kinds),
        json_array(&contexts),
        json_array(&evidence),
        json_array(&commands),
    )
}

pub(super) fn large_mod_regression_commands(
    package_id: Option<&str>,
    packages: &[WorkPackage],
    mod_root: &str,
    contexts: &[String],
) -> Vec<String> {
    if let Some(package_id) = package_id {
        let changed = contexts
            .iter()
            .filter_map(|context| large_mod_context_changed_path(context))
            .next()
            .unwrap_or_else(|| "<fixed-file>".to_string());
        let package_exists = packages.iter().any(|package| package.id == package_id);
        let mut commands = Vec::new();
        if package_exists {
            commands.push(format!(
                "hoi4skill work-package-start-brief --mod-root {mod_root} --package {package_id} --output .hoi4skill/start_{package_id}.md"
            ));
            commands.push(format!(
                "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {package_id} --changed {changed} --strict-names --fail-on-violation --output .hoi4skill/boundary_{package_id}.json"
            ));
            commands.push(format!(
                "hoi4skill validate {mod_root} --changed-only --changed {changed} --strict-code-index --output .hoi4skill/validation_{package_id}.json"
            ));
            commands.push(format!(
                "hoi4skill analyze-error-log --input <error.log> --mod-root {mod_root} --changed-only --changed {changed} --output .hoi4skill/error_log_{package_id}.json"
            ));
            commands.push(format!(
                "hoi4skill work-package-playtest-report --mod-root {mod_root} --package {package_id} --result passed --summary <regression-summary> --output .hoi4skill/playtest_{package_id}.json"
            ));
        }
        commands
    } else {
        vec![
            format!("hoi4skill identify-work-packages --mod-root {mod_root} --changed <fixed-file> --strict-names --output .hoi4skill/changed_work_packages.json"),
            format!("hoi4skill split-changed-work-packages --mod-root {mod_root} --changed <fixed-file> --strict-names --output .hoi4skill/split_changed.json"),
            format!("hoi4skill large-mod-fix-queue --mod-root {mod_root} --output .hoi4skill/fix_queue.json"),
        ]
    }
}

pub(super) fn large_mod_context_changed_path(context: &str) -> Option<String> {
    let trimmed = context.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((path, line)) = trimmed.rsplit_once(':') {
        if !path.ends_with(':') && line.chars().all(|ch| ch.is_ascii_digit()) {
            return Some(path.to_string());
        }
    }
    Some(trimmed.to_string())
}

pub(super) fn large_mod_fix_items_for_report(
    packages: &[WorkPackage],
    blueprint: &LargeModBlueprint,
    mod_root: Option<&Path>,
    path: &Path,
    root: &str,
) -> Result<Vec<LargeModFixQueueItem>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = read_utf8_lossy(path)?;
    let status = read_work_package_report_status(path)?;
    if status.status != "needs_review" {
        return Ok(Vec::new());
    }
    if status.schema.as_deref() == Some("hoi4skill.error_log_report.v1") {
        let diagnostics = large_mod_error_log_diagnostic_fix_items(
            packages, blueprint, mod_root, path, root, &text, &status,
        );
        if !diagnostics.is_empty() {
            return Ok(diagnostics);
        }
    }
    Ok(vec![large_mod_report_fix_item(
        packages, blueprint, mod_root, path, root, status,
    )])
}

pub(super) fn large_mod_error_log_diagnostic_fix_items(
    packages: &[WorkPackage],
    blueprint: &LargeModBlueprint,
    mod_root: Option<&Path>,
    path: &Path,
    root: &str,
    text: &str,
    status: &WorkPackageReportStatus,
) -> Vec<LargeModFixQueueItem> {
    json_objects_in_array_field(text, "diagnostics")
        .into_iter()
        .map(|object| {
            let severity = status_json_string_field(&object, "severity")
                .unwrap_or_else(|| "error".to_string());
            let category = status_json_string_field(&object, "category")
                .unwrap_or_else(|| "error_log".to_string());
            let file = status_json_string_field(&object, "file")
                .or_else(|| status_json_string_field(&object, "resolved_file"));
            let line = status_json_i64_field(&object, "line");
            let message = status_json_string_field(&object, "message")
                .unwrap_or_else(|| status.summary.join("; "));
            let suggestion = status_json_string_field(&object, "suggestion");
            let package = file
                .as_deref()
                .and_then(|file| large_mod_package_for_path(packages, blueprint, mod_root, file))
                .or_else(|| large_mod_package_from_report_path(path));
            let context = file.as_ref().map(|file| match line {
                Some(line) => format!("{file}:{line}"),
                None => file.clone(),
            });
            let reason = if message.trim().is_empty() {
                category.clone()
            } else {
                format!("{category}: {message}")
            };
            let command = large_mod_fix_queue_command(package.as_deref(), root, file.as_deref());
            LargeModFixQueueItem {
                severity: large_mod_fix_queue_severity(&severity, &category),
                blocking: severity != "warning",
                package,
                kind: format!("error_log_{category}"),
                reason,
                evidence: path.to_path_buf(),
                source_schema: status.schema.clone(),
                source_summary: suggestion.into_iter().collect(),
                context,
                command,
            }
        })
        .collect()
}

pub(super) fn large_mod_report_fix_item(
    packages: &[WorkPackage],
    blueprint: &LargeModBlueprint,
    mod_root: Option<&Path>,
    path: &Path,
    root: &str,
    status: WorkPackageReportStatus,
) -> LargeModFixQueueItem {
    let schema = status.schema.as_deref().unwrap_or("unknown");
    let mut package = large_mod_package_from_report_path(path);
    let kind = large_mod_fix_queue_kind(schema, path);
    let severity = if large_mod_fix_queue_report_is_global(path, package.as_deref()) {
        "high"
    } else {
        "medium"
    };
    let context = package
        .as_deref()
        .and_then(|package_id| packages.iter().find(|package| package.id == package_id))
        .map(|package| package.title.clone())
        .or_else(|| {
            status
                .summary
                .iter()
                .find_map(|summary| summary.strip_prefix("file=").map(str::to_string))
        });
    if package.is_none() {
        package = status
            .summary
            .iter()
            .find_map(|summary| summary.strip_prefix("file="))
            .and_then(|file| large_mod_package_for_path(packages, blueprint, mod_root, file));
    }
    let command = large_mod_fix_queue_command(package.as_deref(), root, None);
    LargeModFixQueueItem {
        severity: severity.to_string(),
        blocking: true,
        package,
        kind,
        reason: status.summary.join("; "),
        evidence: path.to_path_buf(),
        source_schema: status.schema,
        source_summary: status.summary,
        context,
        command,
    }
}

pub(super) fn large_mod_fix_queue_item_json(
    priority: usize,
    item: &LargeModFixQueueItem,
) -> String {
    format!(
        "    {{\"priority\": {}, \"severity\": {}, \"blocking\": {}, \"package\": {}, \"kind\": {}, \"reason\": {}, \"evidence\": {}, \"source_schema\": {}, \"source_summary\": {}, \"context\": {}, \"command\": {}}}",
        priority,
        json_str(&item.severity),
        json_bool(item.blocking),
        json_optional_str(item.package.as_deref()),
        json_str(&item.kind),
        json_str(&item.reason),
        json_str(&item.evidence.display().to_string()),
        json_optional_str(item.source_schema.as_deref()),
        json_array(&item.source_summary),
        json_optional_str(item.context.as_deref()),
        json_str(&item.command),
    )
}

pub(super) fn large_mod_package_from_report_path(path: &Path) -> Option<String> {
    package_id_from_report_path(path).or_else(|| package_id_from_playtest_report_path(path))
}

pub(super) fn large_mod_package_for_path(
    packages: &[WorkPackage],
    blueprint: &LargeModBlueprint,
    mod_root: Option<&Path>,
    raw_path: &str,
) -> Option<String> {
    let normalized = normalize_boundary_path(raw_path, mod_root);
    let matches = packages
        .iter()
        .filter(|package| {
            work_package_match_for_path(&normalized, package, blueprint, false).is_some()
        })
        .map(|package| package.id.clone())
        .collect::<Vec<_>>();
    if matches.len() == 1 {
        matches.into_iter().next()
    } else {
        packages
            .iter()
            .find(|package| boundary_path_matches_package_identity(&normalized, package, blueprint))
            .map(|package| package.id.clone())
    }
}

pub(super) fn large_mod_fix_queue_kind(schema: &str, path: &Path) -> String {
    match schema {
        "hoi4skill.validation.v1" => "validation_failure".to_string(),
        "hoi4skill.loc_audit.v1" => "localisation_audit".to_string(),
        "hoi4skill.loc_sync.v1" => "localisation_sync".to_string(),
        "hoi4skill.gfx_audit.v1" => "gfx_audit".to_string(),
        "hoi4skill.logic_audit.v1" => "logic_audit".to_string(),
        "hoi4skill.playtest_report.v1" => "playtest_finding".to_string(),
        "hoi4skill.work_package_boundary.v1" => "boundary_violation".to_string(),
        _ => path
            .file_stem()
            .and_then(|name| name.to_str())
            .map(|name| format!("report_needs_review:{name}"))
            .unwrap_or_else(|| "report_needs_review".to_string()),
    }
}

pub(super) fn large_mod_fix_queue_report_is_global(path: &Path, package: Option<&str>) -> bool {
    package.is_none() && large_mod_package_from_report_path(path).is_none()
}

pub(super) fn large_mod_fix_queue_severity(raw_severity: &str, category: &str) -> String {
    let raw = raw_severity.to_ascii_lowercase();
    if raw == "warning" {
        "medium".to_string()
    } else if ["syntax", "script_command", "event_namespace"].contains(&category) {
        "high".to_string()
    } else {
        "medium".to_string()
    }
}

pub(super) fn large_mod_fix_queue_command(
    package: Option<&str>,
    mod_root: &str,
    file: Option<&str>,
) -> String {
    if let Some(package) = package {
        format!(
            "hoi4skill work-package-start-brief --mod-root {mod_root} --package {package} --output .hoi4skill/start_{package}.md"
        )
    } else if let Some(file) = file {
        format!(
            "hoi4skill identify-work-packages --mod-root {mod_root} --changed {} --strict-names --output .hoi4skill/changed_work_packages.json",
            file
        )
    } else {
        format!(
            "hoi4skill large-mod-next-actions --mod-root {mod_root} --output .hoi4skill/next_actions.json"
        )
    }
}

pub(super) fn json_objects_in_array_field(text: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\"");
    let Some(idx) = text.find(&marker) else {
        return Vec::new();
    };
    let after_key = &text[idx + marker.len()..];
    let Some(colon) = after_key.find(':') else {
        return Vec::new();
    };
    let after_colon = after_key[colon + 1..].trim_start();
    let Some(array_body) = after_colon.strip_prefix('[') else {
        return Vec::new();
    };
    let mut objects = Vec::new();
    let mut object_start = None;
    let mut brace_depth = 0usize;
    let mut bracket_depth = 1usize;
    let mut in_string = false;
    let mut escaped = false;
    for (idx, ch) in array_body.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_string {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '[' => bracket_depth += 1,
            ']' => {
                bracket_depth = bracket_depth.saturating_sub(1);
                if bracket_depth == 0 {
                    break;
                }
            }
            '{' => {
                if brace_depth == 0 && bracket_depth == 1 {
                    object_start = Some(idx);
                }
                brace_depth += 1;
            }
            '}' => {
                brace_depth = brace_depth.saturating_sub(1);
                if brace_depth == 0 {
                    if let Some(start) = object_start.take() {
                        objects.push(array_body[start..=idx].to_string());
                    }
                }
            }
            _ => {}
        }
    }
    objects
}

pub(super) fn large_mod_fix_queue_stop_conditions() -> Vec<String> {
    vec![
        "Do not treat a fix queue item as resolved until the producing report is rerun and no longer needs review.".to_string(),
        "Do not edit outside the assigned package boundary while fixing a package-scoped item.".to_string(),
        "Unassigned error-log items must be routed through identify-work-packages before package work starts.".to_string(),
    ]
}

pub(super) fn large_mod_regression_plan_stop_conditions() -> Vec<String> {
    vec![
        "Do not close a fix queue item until the package regression scenario and global gates are rerun.".to_string(),
        "Do not mark unassigned regression work complete before identify-work-packages assigns the touched files.".to_string(),
        "Do not release while the regenerated fix queue still contains high severity or blocking items.".to_string(),
    ]
}

pub(super) fn large_mod_regression_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not pass regression while the regenerated fix queue still contains any item.".to_string(),
        "Do not pass regression while any affected package is missing boundary, validation, error-log, or playtest evidence.".to_string(),
        "Do not continue to release gate until regression_gate reports regression_passed=true.".to_string(),
    ]
}

#[derive(Clone, Debug)]
pub(super) struct LargeModRisk {
    pub(super) severity: String,
    pub(super) blocking: bool,
    pub(super) scope: String,
    pub(super) package: Option<String>,
    pub(super) kind: String,
    pub(super) reason: String,
    pub(super) evidence: PathBuf,
    pub(super) command: String,
}

pub(super) fn large_mod_risk_register_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
    claims_dir: &Path,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let mut risks = Vec::new();
    let required_reports = large_mod_required_release_reports();

    for name in &required_reports {
        let path = base.join(name);
        if !path.exists() {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "global".to_string(),
                package: None,
                kind: "missing_required_report".to_string(),
                reason: format!("required report `{name}` is missing"),
                evidence: path,
                command: large_mod_required_report_command(name, &root),
            });
            continue;
        }
        let report = read_work_package_report_status(&path)?;
        if report.status == "needs_review" {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "global".to_string(),
                package: None,
                kind: "required_report_needs_review".to_string(),
                reason: report.summary.join("; "),
                evidence: path,
                command: large_mod_required_report_command(name, &root),
            });
        }
    }

    for path in extra_reports {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if required_reports.iter().any(|required| required == name) {
            continue;
        }
        let report = read_work_package_report_status(path)?;
        if report.status == "needs_review" {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "package_report".to_string(),
                package: package_id_from_report_path(path),
                kind: "report_needs_review".to_string(),
                reason: report.summary.join("; "),
                evidence: path.to_path_buf(),
                command: large_mod_report_rerun_command(name, &root),
            });
        }
    }

    for package in packages {
        let summary = work_package_readiness_summary(package, mod_root);
        for missing in &summary.missing {
            let severity = if ["boundary", "status", "validation"].contains(&missing.as_str()) {
                "high"
            } else {
                "medium"
            };
            risks.push(LargeModRisk {
                severity: severity.to_string(),
                blocking: true,
                scope: "work_package".to_string(),
                package: Some(package.id.clone()),
                kind: "missing_package_artifact".to_string(),
                reason: format!("missing `{missing}` artifact for `{}`", package.id),
                evidence: work_package_artifact_path(package, mod_root, missing),
                command: work_package_artifact_command(package, missing, &root),
            });
        }
        for blocking in &summary.blocking {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "work_package".to_string(),
                package: Some(package.id.clone()),
                kind: "package_artifact_needs_review".to_string(),
                reason: format!("`{blocking}` artifact needs review for `{}`", package.id),
                evidence: work_package_artifact_path(package, mod_root, blocking),
                command: work_package_artifact_command(package, blocking, &root),
            });
        }
        if summary.ready && !summary.handoff_path.exists() {
            risks.push(LargeModRisk {
                severity: "medium".to_string(),
                blocking: false,
                scope: "work_package".to_string(),
                package: Some(package.id.clone()),
                kind: "handoff_missing".to_string(),
                reason: format!("ready package `{}` has no handoff markdown", package.id),
                evidence: summary.handoff_path.clone(),
                command: format!(
                    "hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md",
                    package.id, package.id
                ),
            });
        }

        let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
        if claim.claim_status == "needs_review" {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "dispatch".to_string(),
                package: Some(package.id.clone()),
                kind: "claim_needs_review".to_string(),
                reason: format!("claim for `{}` cannot be read", package.id),
                evidence: claim.claim_path.clone(),
                command: format!(
                    "hoi4skill work-package-release-claim --mod-root {root} --package {} --released-by <assignee> --reason <reason>",
                    package.id
                ),
            });
        } else if claim.claim_status == "blocked_claim" {
            risks.push(LargeModRisk {
                severity: "high".to_string(),
                blocking: true,
                scope: "dispatch".to_string(),
                package: Some(package.id.clone()),
                kind: "blocked_claim".to_string(),
                reason: format!(
                    "claim for `{}` exists while current_state is `{}`",
                    package.id, claim.current_state
                ),
                evidence: claim.claim_path.clone(),
                command: format!(
                    "hoi4skill work-package-release-claim --mod-root {root} --package {} --released-by <assignee> --reason <reason>",
                    package.id
                ),
            });
        } else if claim.claim_status == "claimed" && claim.current_state == "already_handed_off" {
            risks.push(LargeModRisk {
                severity: "medium".to_string(),
                blocking: true,
                scope: "dispatch".to_string(),
                package: Some(package.id.clone()),
                kind: "stale_claim_after_handoff".to_string(),
                reason: format!("claim for `{}` remains after package handoff", package.id),
                evidence: claim.claim_path.clone(),
                command: format!(
                    "hoi4skill work-package-release-claim --mod-root {root} --package {} --released-by <assignee> --reason <reason>",
                    package.id
                ),
            });
        } else if claim.claim_status == "unclaimed" && claim.current_state == "ready_to_start" {
            risks.push(LargeModRisk {
                severity: "medium".to_string(),
                blocking: false,
                scope: "dispatch".to_string(),
                package: Some(package.id.clone()),
                kind: "ready_package_unclaimed".to_string(),
                reason: format!("ready package `{}` has no active claim", package.id),
                evidence: claim.claim_path.clone(),
                command: format!(
                    "hoi4skill work-package-claim --mod-root {root} --package {} --assignee <assignee>",
                    package.id
                ),
            });
        }
    }

    risks.sort_by(|left, right| {
        severity_rank(&left.severity)
            .cmp(&severity_rank(&right.severity))
            .then_with(|| right.blocking.cmp(&left.blocking))
            .then_with(|| left.scope.cmp(&right.scope))
            .then_with(|| left.package.cmp(&right.package))
            .then_with(|| left.kind.cmp(&right.kind))
    });

    let high_count = risks.iter().filter(|risk| risk.severity == "high").count();
    let medium_count = risks
        .iter()
        .filter(|risk| risk.severity == "medium")
        .count();
    let low_count = risks.iter().filter(|risk| risk.severity == "low").count();
    let blocking_count = risks.iter().filter(|risk| risk.blocking).count();
    let risk_json = risks
        .iter()
        .enumerate()
        .map(|(idx, risk)| large_mod_risk_json(idx + 1, risk))
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_risk_register.v1\",\n  \"healthy\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"risk_count\": {},\n  \"blocking_count\": {},\n  \"high_count\": {},\n  \"medium_count\": {},\n  \"low_count\": {},\n  \"risks\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(blocking_count == 0 && high_count == 0),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        packages.len(),
        risks.len(),
        blocking_count,
        high_count,
        medium_count,
        low_count,
        risk_json,
        json_array(&next_commands),
        json_array(&large_mod_risk_register_stop_conditions()),
    ))
}

pub(super) fn severity_rank(severity: &str) -> usize {
    match severity {
        "high" => 0,
        "medium" => 1,
        "low" => 2,
        _ => 3,
    }
}

pub(super) fn large_mod_risk_json(priority: usize, risk: &LargeModRisk) -> String {
    format!(
        "    {{\"priority\": {}, \"severity\": {}, \"blocking\": {}, \"scope\": {}, \"package\": {}, \"kind\": {}, \"reason\": {}, \"evidence\": {}, \"command\": {}}}",
        priority,
        json_str(&risk.severity),
        json_bool(risk.blocking),
        json_str(&risk.scope),
        json_optional_str(risk.package.as_deref()),
        json_str(&risk.kind),
        json_str(&risk.reason),
        json_str(&risk.evidence.display().to_string()),
        json_str(&risk.command),
    )
}

pub(super) fn large_mod_risk_register_stop_conditions() -> Vec<String> {
    vec![
        "Do not release while high severity or blocking risks remain.".to_string(),
        "Do not dispatch packages with blocked or stale claims.".to_string(),
        "Do not treat a missing boundary, status, or validation artifact as a nonblocking risk."
            .to_string(),
    ]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn large_mod_action_json(
    priority: usize,
    blocking: bool,
    scope: &str,
    package: Option<&str>,
    kind: &str,
    reason: &str,
    path: &Path,
    command: &str,
) -> String {
    format!(
        "    {{\"priority\": {}, \"blocking\": {}, \"scope\": {}, \"package\": {}, \"kind\": {}, \"reason\": {}, \"path\": {}, \"command\": {}}}",
        priority,
        json_bool(blocking),
        json_str(scope),
        json_optional_str(package),
        json_str(kind),
        json_str(reason),
        json_str(&path.display().to_string()),
        json_str(command),
    )
}

pub(super) fn large_mod_required_report_command(name: &str, mod_root: &str) -> String {
    match name {
        "mod_index.json" => {
            format!("hoi4skill build-mod-index {mod_root} --output .hoi4skill/mod_index.json")
        }
        "loc_audit.json" => {
            format!("hoi4skill loc-audit {mod_root} --output .hoi4skill/loc_audit.json")
        }
        "gfx_audit.json" => {
            format!("hoi4skill gfx-audit {mod_root} --output .hoi4skill/gfx_audit.json")
        }
        "logic_audit.json" => {
            format!("hoi4skill logic-audit {mod_root} --output .hoi4skill/logic_audit.json")
        }
        "ownership_map.json" => {
            format!("hoi4skill large-mod-ownership-map --mod-root {mod_root} --output .hoi4skill/ownership_map.json")
        }
        "validation.json" => {
            format!("hoi4skill validate {mod_root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json")
        }
        "work_package_status.json" => {
            format!("hoi4skill work-package-status --mod-root {mod_root} --output .hoi4skill/work_package_status.json")
        }
        "readiness.json" => {
            format!("hoi4skill work-package-readiness --mod-root {mod_root} --output .hoi4skill/readiness.json")
        }
        _ => format!("hoi4skill large-mod-dashboard --mod-root {mod_root}"),
    }
}

pub(super) fn large_mod_report_rerun_command(name: &str, mod_root: &str) -> String {
    if name.starts_with("boundary_") {
        let package = name
            .trim_start_matches("boundary_")
            .trim_end_matches(".json");
        format!(
            "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {package} --changed-file .hoi4skill/changed_{package}.txt --strict-names --fail-on-violation --output .hoi4skill/{name}"
        )
    } else if name.starts_with("status_") {
        let package = name.trim_start_matches("status_").trim_end_matches(".json");
        format!(
            "hoi4skill work-package-status --mod-root {mod_root} --package {package} --output .hoi4skill/{name}"
        )
    } else {
        format!("inspect .hoi4skill/{name} and rerun the producing command")
    }
}

pub(super) fn work_package_artifact_path(
    package: &WorkPackage,
    mod_root: Option<&Path>,
    label: &str,
) -> PathBuf {
    work_package_readiness_artifacts(package, mod_root)
        .into_iter()
        .find(|artifact| artifact.label == label)
        .map(|artifact| artifact.path)
        .unwrap_or_else(|| {
            mod_root
                .map(|root| root.join(".hoi4skill"))
                .unwrap_or_else(|| PathBuf::from(".hoi4skill"))
                .join(format!("{}_{}", label, package.id))
        })
}

pub(super) fn work_package_artifact_command(
    package: &WorkPackage,
    label: &str,
    mod_root: &str,
) -> String {
    match label {
        "changed" => {
            format!("hoi4skill split-changed-work-packages --mod-root {mod_root} --changed-file <changed-files.txt> --strict-names --output .hoi4skill/split_changed.json")
        }
        "plan" => format!(
            "hoi4skill generate-work-package --mod-root {mod_root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
            package.id, package.id
        ),
        "assets" => format!(
            "hoi4skill asset-pack-plan --mod-root {mod_root} --package {} --output .hoi4skill/assets_{}.md",
            package.id, package.id
        ),
        "boundary" => format!(
            "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {} --changed-file .hoi4skill/changed_{}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{}.json",
            package.id, package.id, package.id
        ),
        "status" => format!(
            "hoi4skill work-package-status --mod-root {mod_root} --package {} --output .hoi4skill/status_{}.json",
            package.id, package.id
        ),
        "validation" => format!(
            "hoi4skill validate {mod_root} --changed-only --changed <planned-file> --strict-code-index --output .hoi4skill/validation_{}.json",
            package.id
        ),
        _ => format!("hoi4skill work-package-handoff --mod-root {mod_root} --package {}", package.id),
    }
}

pub(super) fn large_mod_next_action_stop_conditions() -> Vec<String> {
    vec![
        "Run blocking actions before treating the dashboard as release-ready.".to_string(),
        "Do not skip boundary or validation artifacts for a package with changed files."
            .to_string(),
        "Do not hand off package work without a package handoff markdown file.".to_string(),
    ]
}

pub(super) fn large_mod_ownership_map_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let package_json = packages
        .iter()
        .map(|package| {
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"token\": {},\n      \"tag\": {},\n      \"namespace\": {},\n      \"identity_terms\": {},\n      \"allowed_paths\": {}\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_str(&package_token(package)),
                json_optional_str(package_tag(package).as_deref()),
                json_str(&package_namespace(package, blueprint)),
                json_array(&work_package_identity_terms(package, blueprint)),
                json_array(&work_package_boundary_allowed_prefixes(package)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let mut owners_by_path: BTreeMap<String, Vec<&WorkPackage>> = BTreeMap::new();
    for package in packages {
        for path in work_package_boundary_allowed_prefixes(package) {
            owners_by_path.entry(path).or_default().push(package);
        }
    }
    let mut shared_path_count = 0usize;
    let path_json = owners_by_path
        .iter()
        .map(|(path, owners)| {
            let owner_json = owners
                .iter()
                .map(|package| {
                    format!(
                        "{{\"id\": {}, \"kind\": {}, \"title\": {}}}",
                        json_str(&package.id),
                        json_str(&package.kind),
                        json_str(&package.title)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let requires_identity_terms = owners.len() > 1 && !path.starts_with(".hoi4skill/");
            if owners.len() > 1 {
                shared_path_count += 1;
            }
            format!(
                "{{\n      \"path\": {},\n      \"owner_count\": {},\n      \"requires_identity_terms\": {},\n      \"owners\": [{}]\n    }}",
                json_str(path),
                owners.len(),
                json_bool(requires_identity_terms),
                owner_json
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-ownership-map --mod-root {root} --output .hoi4skill/ownership_map.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill large-mod-milestone-plan --mod-root {root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill split-changed-work-packages --mod-root {root} --changed-file <changed-files.txt> --strict-names --output .hoi4skill/split_changed.json"),
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --strict-names --output .hoi4skill/ci_plan.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"path_count\": {},\n  \"shared_path_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"paths\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        owners_by_path.len(),
        shared_path_count,
        package_json,
        path_json,
        json_array(&next_commands),
        json_array(&large_mod_ownership_stop_conditions()),
    )
}

pub(super) fn large_mod_ownership_stop_conditions() -> Vec<String> {
    vec![
        "Use --strict-names for changed-file routing whenever a path has multiple owners."
            .to_string(),
        "Do not assign shared paths by directory prefix alone; require package identity terms."
            .to_string(),
        "Do not expand a package edit surface without updating the blueprint or literal user request."
            .to_string(),
    ]
}

pub(super) struct EvidenceFileEntry {
    pub(super) path: PathBuf,
    pub(super) kind: String,
    pub(super) package: Option<String>,
    pub(super) required: bool,
    pub(super) report_like: bool,
}

pub(super) fn large_mod_evidence_pack_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for name in large_mod_required_release_reports() {
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: base.join(name),
                kind: "required_report".to_string(),
                package: None,
                required: true,
                report_like: true,
            },
        );
    }
    for report in extra_reports {
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: report.to_path_buf(),
                kind: "package_report".to_string(),
                package: package_id_from_report_path(report),
                required: false,
                report_like: true,
            },
        );
    }
    for package in packages {
        for artifact in work_package_readiness_artifacts(package, mod_root) {
            push_evidence_entry(
                &mut entries,
                &mut seen,
                EvidenceFileEntry {
                    path: artifact.path,
                    kind: format!("package_{}", artifact.label),
                    package: Some(package.id.clone()),
                    required: true,
                    report_like: artifact.report_like,
                },
            );
        }
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: base.join(format!("handoff_{}.md", package.id)),
                kind: "package_handoff".to_string(),
                package: Some(package.id.clone()),
                required: false,
                report_like: false,
            },
        );
    }

    let mut missing_count = 0usize;
    let mut needs_review_count = 0usize;
    let file_json = entries
        .iter()
        .map(|entry| {
            let exists = entry.path.exists();
            if !exists {
                missing_count += 1;
            }
            let (status, schema, summary) = if exists && entry.report_like {
                match read_work_package_report_status(&entry.path) {
                    Ok(report) => {
                        if report.status == "needs_review" {
                            needs_review_count += 1;
                        }
                        (report.status, report.schema, report.summary)
                    }
                    Err(err) => {
                        needs_review_count += 1;
                        ("needs_review".to_string(), None, vec![err])
                    }
                }
            } else if exists {
                ("present".to_string(), None, Vec::new())
            } else {
                ("missing".to_string(), None, Vec::new())
            };
            format!(
                "{{\n      \"path\": {},\n      \"kind\": {},\n      \"package\": {},\n      \"required\": {},\n      \"exists\": {},\n      \"status\": {},\n      \"schema\": {},\n      \"summary\": {}\n    }}",
                json_str(&entry.path.display().to_string()),
                json_str(&entry.kind),
                json_optional_str(entry.package.as_deref()),
                json_bool(entry.required),
                json_bool(exists),
                json_str(&status),
                json_optional_str(schema.as_deref()),
                json_array(&summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let complete = missing_count == 0 && needs_review_count == 0;
    let next_commands = vec![
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill large-mod-milestone-plan --mod-root {root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-production-snapshot --mod-root {root} --output .hoi4skill/production_snapshot.json"),
        format!("hoi4skill large-mod-production-brief --mod-root {root} --output .hoi4skill/production_brief.md"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_evidence_pack.v1\",\n  \"complete\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"file_count\": {},\n  \"missing_count\": {},\n  \"needs_review_count\": {},\n  \"files\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(complete),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        entries.len(),
        missing_count,
        needs_review_count,
        file_json,
        json_array(&next_commands),
        json_array(&large_mod_evidence_stop_conditions()),
    ))
}

pub(super) fn push_evidence_entry(
    entries: &mut Vec<EvidenceFileEntry>,
    seen: &mut BTreeSet<String>,
    entry: EvidenceFileEntry,
) {
    let key = normalize_boundary_slashes(&entry.path.display().to_string());
    if seen.insert(key) {
        entries.push(entry);
    }
}

pub(super) fn package_id_from_report_path(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if name == "error_log_report.json" {
        return None;
    }
    for prefix in [
        "boundary_",
        "status_",
        "validation_",
        "error_log_",
        "merge_gate_",
        "review_",
        "plan_",
    ] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return Some(rest.trim_end_matches(".json").to_string());
        }
    }
    None
}

pub(super) fn large_mod_evidence_stop_conditions() -> Vec<String> {
    vec![
        "Do not treat the evidence pack as complete while any required file is missing."
            .to_string(),
        "Do not release while any included report needs review.".to_string(),
        "Keep package handoff files with the evidence pack before cross-agent review.".to_string(),
    ]
}

pub(super) fn large_mod_review_brief_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let package_summaries = packages
        .iter()
        .map(|package| work_package_readiness_summary(package, mod_root))
        .collect::<Vec<_>>();
    let ready_count = package_summaries
        .iter()
        .filter(|package| package.ready)
        .count();
    let blocked_packages = package_summaries
        .iter()
        .filter(|package| !package.ready)
        .collect::<Vec<_>>();

    let mut required_rows = Vec::new();
    let mut missing_required = Vec::new();
    let mut blocking_reports = Vec::new();
    for name in large_mod_required_release_reports() {
        let path = base.join(&name);
        if !path.exists() {
            missing_required.push(name.clone());
            required_rows.push((name, path, "missing".to_string(), String::new()));
            continue;
        }
        let report = read_work_package_report_status(&path)?;
        if report.status == "needs_review" {
            blocking_reports.push(name.clone());
        }
        required_rows.push((name, path, report.status, report.summary.join("; ")));
    }

    let mut package_report_rows = Vec::new();
    for path in extra_reports {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if required_rows
            .iter()
            .any(|(required, _, _, _)| required == name)
        {
            continue;
        }
        let report = read_work_package_report_status(path)?;
        if report.status == "needs_review" {
            blocking_reports.push(name.to_string());
        }
        package_report_rows.push((
            name.to_string(),
            path.to_path_buf(),
            report.status,
            report.summary.join("; "),
        ));
    }

    let release_ready =
        missing_required.is_empty() && blocking_reports.is_empty() && blocked_packages.is_empty();
    let mut out = String::new();
    out.push_str(&format!("# Large Mod Review Brief: {}\n\n", blueprint.name));
    out.push_str("- schema: `hoi4skill.large_mod_review_brief.v1`\n");
    out.push_str(&format!(
        "- decision: `{}`\n",
        if release_ready {
            "release_ready"
        } else {
            "blocked"
        }
    ));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!(
        "- packages: `{}` ready, `{}` blocked, `{}` total\n",
        ready_count,
        blocked_packages.len(),
        package_summaries.len()
    ));
    out.push_str(&format!(
        "- reports: `{}` missing required, `{}` needs review\n",
        missing_required.len(),
        blocking_reports.len()
    ));

    out.push_str("\n## Review Findings\n\n");
    if release_ready {
        out.push_str("- No blocking findings found in the current report set.\n");
    } else {
        for name in &missing_required {
            out.push_str(&format!("- Missing required report: `{name}`\n"));
        }
        for name in &blocking_reports {
            out.push_str(&format!("- Report needs review: `{name}`\n"));
        }
        for package in &blocked_packages {
            let missing = if package.missing.is_empty() {
                "none".to_string()
            } else {
                package.missing.join(", ")
            };
            let blocking = if package.blocking.is_empty() {
                "none".to_string()
            } else {
                package.blocking.join(", ")
            };
            out.push_str(&format!(
                "- Package `{}` blocked: missing [{}], blocking [{}]\n",
                package.id, missing, blocking
            ));
        }
    }

    out.push_str("\n## Required Evidence\n\n");
    out.push_str("| Report | Status | Path | Summary |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for (name, path, status, summary) in &required_rows {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            name,
            status,
            path.display(),
            markdown_table_cell(summary)
        ));
    }

    out.push_str("\n## Package Readiness\n\n");
    out.push_str("| Package | Title | State | Missing | Blocking | Handoff |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for package in &package_summaries {
        out.push_str(&format!(
            "| `{}` | {} | `{}` | {} | {} | `{}` |\n",
            package.id,
            markdown_table_cell(&package.title),
            if package.ready { "ready" } else { "blocked" },
            markdown_table_cell(&package.missing.join(", ")),
            markdown_table_cell(&package.blocking.join(", ")),
            package.handoff_path.display()
        ));
    }

    if !package_report_rows.is_empty() {
        out.push_str("\n## Package Reports\n\n");
        out.push_str("| Report | Status | Path | Summary |\n");
        out.push_str("| --- | --- | --- | --- |\n");
        for (name, path, status, summary) in &package_report_rows {
            out.push_str(&format!(
                "| `{}` | `{}` | `{}` | {} |\n",
                name,
                status,
                path.display(),
                markdown_table_cell(summary)
            ));
        }
    }

    out.push_str("\n## Reviewer Commands\n\n");
    for command in large_mod_review_brief_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not approve while the decision is `blocked`.\n");
    out.push_str(
        "- Do not approve missing required reports or package artifacts as acceptable partial work.\n",
    );
    out.push_str("- Use the evidence pack and package handoffs as the review attachment list.\n");
    Ok(out)
}

pub(super) fn large_mod_review_brief_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-next-actions --mod-root {mod_root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {mod_root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {mod_root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill large-mod-milestone-plan --mod-root {mod_root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-execution-queue --mod-root {mod_root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {mod_root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {mod_root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-review-brief --mod-root {mod_root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {mod_root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-notes --mod-root {mod_root} --output .hoi4skill/release_notes.md"),
    ]
}

pub(super) fn large_mod_release_bundle_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let entries = large_mod_release_bundle_entries(packages, mod_root, extra_reports);
    let mut missing_required = Vec::new();
    let mut review_required = Vec::new();
    let mut needs_review_count = 0usize;
    let file_json = entries
        .iter()
        .map(|entry| {
            let (exists, status, schema, summary) = large_mod_release_entry_status(entry);
            if entry.required && !exists {
                missing_required.push(entry.path.display().to_string());
            }
            if status == "needs_review" {
                needs_review_count += 1;
                review_required.push(entry.path.display().to_string());
            }
            format!(
                "{{\n      \"path\": {},\n      \"kind\": {},\n      \"package\": {},\n      \"required\": {},\n      \"exists\": {},\n      \"status\": {},\n      \"schema\": {},\n      \"summary\": {}\n    }}",
                json_str(&entry.path.display().to_string()),
                json_str(&entry.kind),
                json_optional_str(entry.package.as_deref()),
                json_bool(entry.required),
                json_bool(exists),
                json_str(&status),
                json_optional_str(schema.as_deref()),
                json_array(&summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let release_candidate = missing_required.is_empty() && needs_review_count == 0;
    let next_commands = vec![
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill work-package-merge-gates --mod-root {root} --output-dir .hoi4skill/merge_gates --output .hoi4skill/merge_gates/manifest.json"),
        format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
        format!("hoi4skill large-mod-review-queue --mod-root {root} --output .hoi4skill/review_queue.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-release-notes --mod-root {root} --output .hoi4skill/release_notes.md"),
        format!("hoi4skill large-mod-playtest-plan --mod-root {root} --output .hoi4skill/playtest_plan.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_release_bundle.v1\",\n  \"release_candidate\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"file_count\": {},\n  \"required_count\": {},\n  \"missing_required_count\": {},\n  \"needs_review_count\": {},\n  \"missing_required\": {},\n  \"review_required\": {},\n  \"files\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(release_candidate),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        entries.len(),
        entries.iter().filter(|entry| entry.required).count(),
        missing_required.len(),
        needs_review_count,
        json_array(&missing_required),
        json_array(&review_required),
        file_json,
        json_array(&next_commands),
        json_array(&large_mod_release_bundle_stop_conditions()),
    ))
}

pub(super) fn large_mod_release_brief_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let entries = large_mod_release_bundle_entries(packages, mod_root, extra_reports);
    let mut missing_required = Vec::new();
    let mut review_required = Vec::new();
    let mut kind_counts: BTreeMap<String, (usize, usize, usize, usize)> = BTreeMap::new();
    let mut rows = Vec::new();

    for entry in &entries {
        let (exists, status, _schema, summary) = large_mod_release_entry_status(entry);
        let counts = kind_counts
            .entry(entry.kind.clone())
            .or_insert((0, 0, 0, 0));
        counts.0 += 1;
        if entry.required {
            counts.1 += 1;
        }
        if entry.required && !exists {
            counts.2 += 1;
            missing_required.push(entry.path.display().to_string());
        }
        if status == "needs_review" {
            counts.3 += 1;
            review_required.push(entry.path.display().to_string());
        }
        rows.push((
            entry.kind.clone(),
            entry.package.clone(),
            entry.required,
            status,
            entry.path.clone(),
            summary,
        ));
    }

    let release_candidate = missing_required.is_empty() && review_required.is_empty();
    let mut out = String::new();
    out.push_str(&format!(
        "# Large Mod Release Brief: {}\n\n",
        blueprint.name
    ));
    out.push_str("- schema: `hoi4skill.large_mod_release_brief.v1`\n");
    out.push_str(&format!(
        "- decision: `{}`\n",
        if release_candidate {
            "release_candidate"
        } else {
            "blocked"
        }
    ));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- packages: `{}`\n", packages.len()));
    out.push_str(&format!(
        "- artifacts: `{}` total, `{}` required, `{}` missing required, `{}` needs review\n",
        entries.len(),
        entries.iter().filter(|entry| entry.required).count(),
        missing_required.len(),
        review_required.len()
    ));

    out.push_str("\n## Release Findings\n\n");
    if release_candidate {
        out.push_str("- No blocking release-bundle findings found in the current artifact set.\n");
    } else {
        for path in &missing_required {
            out.push_str(&format!("- Missing required artifact: `{path}`\n"));
        }
        for path in &review_required {
            out.push_str(&format!("- Artifact needs review: `{path}`\n"));
        }
    }

    out.push_str("\n## Artifact Groups\n\n");
    out.push_str("| Kind | Files | Required | Missing Required | Needs Review |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    for (kind, (files, required, missing, needs_review)) in &kind_counts {
        out.push_str(&format!(
            "| `{kind}` | `{files}` | `{required}` | `{missing}` | `{needs_review}` |\n"
        ));
    }

    out.push_str("\n## Required Artifacts\n\n");
    out.push_str("| Kind | Package | Status | Path | Summary |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for (kind, package, _required, status, path, summary) in
        rows.iter().filter(|(_, _, required, _, _, _)| *required)
    {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | {} |\n",
            kind,
            package.as_deref().unwrap_or("-"),
            status,
            path.display(),
            markdown_table_cell(&summary.join("; "))
        ));
    }

    out.push_str("\n## Review Required Artifacts\n\n");
    let review_rows = rows
        .iter()
        .filter(|(_, _, _, status, _, _)| status == "needs_review")
        .collect::<Vec<_>>();
    if review_rows.is_empty() {
        out.push_str("- No artifact summaries require review.\n");
    } else {
        out.push_str("| Kind | Package | Path | Summary |\n");
        out.push_str("| --- | --- | --- | --- |\n");
        for (kind, package, _required, _status, path, summary) in review_rows {
            out.push_str(&format!(
                "| `{}` | `{}` | `{}` | {} |\n",
                kind,
                package.as_deref().unwrap_or("-"),
                path.display(),
                markdown_table_cell(&summary.join("; "))
            ));
        }
    }

    out.push_str("\n## Reviewer Commands\n\n");
    for command in large_mod_release_brief_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not publish while the decision is `blocked`.\n");
    out.push_str("- Do not omit package handoff files from the release attachment set.\n");
    out.push_str(
        "- Regenerate this brief after changing any package artifact, gate, or review report.\n",
    );
    Ok(out)
}

pub(super) fn large_mod_release_brief_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {mod_root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {mod_root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {mod_root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-playtest-plan --mod-root {mod_root} --output .hoi4skill/playtest_plan.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {mod_root} --output .hoi4skill/dashboard.md"),
    ]
}

pub(super) fn large_mod_release_bundle_entries(
    packages: &[WorkPackage],
    mod_root: Option<&Path>,
    extra_reports: &[PathBuf],
) -> Vec<EvidenceFileEntry> {
    let base = mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"));
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();

    for name in large_mod_required_release_reports() {
        let kind = large_mod_required_release_report_kind(&name);
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: base.join(name),
                kind,
                package: None,
                required: true,
                report_like: true,
            },
        );
    }
    for (name, kind, report_like) in large_mod_release_bundle_artifacts() {
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: base.join(name),
                kind,
                package: None,
                required: true,
                report_like,
            },
        );
    }
    for package in packages {
        for artifact in work_package_readiness_artifacts(package, mod_root) {
            push_evidence_entry(
                &mut entries,
                &mut seen,
                EvidenceFileEntry {
                    path: artifact.path,
                    kind: format!("package_{}", artifact.label),
                    package: Some(package.id.clone()),
                    required: true,
                    report_like: artifact.report_like,
                },
            );
        }
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: base.join(format!("handoff_{}.md", package.id)),
                kind: "package_handoff".to_string(),
                package: Some(package.id.clone()),
                required: true,
                report_like: false,
            },
        );
    }
    for report in extra_reports {
        push_evidence_entry(
            &mut entries,
            &mut seen,
            EvidenceFileEntry {
                path: report.to_path_buf(),
                kind: "extra_report".to_string(),
                package: package_id_from_report_path(report),
                required: false,
                report_like: true,
            },
        );
    }
    entries
}

pub(super) fn large_mod_required_release_report_kind(name: &str) -> String {
    match name {
        "regression_gate.json" => "regression_gate".to_string(),
        "playtest_gate.json" => "playtest_gate".to_string(),
        _ => "release_report".to_string(),
    }
}

pub(super) fn large_mod_release_entry_status(
    entry: &EvidenceFileEntry,
) -> (bool, String, Option<String>, Vec<String>) {
    let exists = entry.path.exists();
    if exists && entry.report_like {
        match read_work_package_report_status(&entry.path) {
            Ok(report) => (exists, report.status, report.schema, report.summary),
            Err(err) => (exists, "needs_review".to_string(), None, vec![err]),
        }
    } else if exists {
        (exists, "present".to_string(), None, Vec::new())
    } else {
        (exists, "missing".to_string(), None, Vec::new())
    }
}

pub(super) fn large_mod_playtest_plan_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let summaries = packages
        .iter()
        .map(|package| (package, work_package_readiness_summary(package, mod_root)))
        .collect::<Vec<_>>();
    let ready_for_playtest_count = summaries
        .iter()
        .filter(|(_, summary)| summary.ready && summary.handoff_path.exists())
        .count();
    let handoff_pending_count = summaries
        .iter()
        .filter(|(_, summary)| summary.ready && !summary.handoff_path.exists())
        .count();
    let blocked_count = summaries
        .iter()
        .filter(|(_, summary)| !summary.ready)
        .count();
    let scenario_json = summaries
        .iter()
        .enumerate()
        .map(|(idx, (package, summary))| {
            let status = large_mod_playtest_status(summary);
            let focus = large_mod_playtest_focus(package);
            let commands = large_mod_playtest_package_commands(package, summary, &root);
            format!(
                "{{\n      \"scenario_index\": {},\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"status\": {},\n      \"missing_artifacts\": {},\n      \"blocking_artifacts\": {},\n      \"handoff\": {},\n      \"changed_files\": {},\n      \"playtest_focus\": {},\n      \"commands\": {}\n    }}",
                idx + 1,
                json_str(&summary.id),
                json_str(&summary.kind),
                json_str(&summary.title),
                json_str(&status),
                json_array(&summary.missing),
                json_array(&summary.blocking),
                json_str(&summary.handoff_path.display().to_string()),
                json_str(&summary.changed_path.display().to_string()),
                json_array(&focus),
                json_array(&commands),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let global_commands = vec![
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill loc-audit {root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {root} --output .hoi4skill/gfx_audit.json"),
        format!("hoi4skill logic-audit {root} --output .hoi4skill/logic_audit.json"),
        format!("hoi4skill analyze-error-log --input <error.log> --mod-root {root} --output .hoi4skill/error_log_report.json"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-playtest-brief --mod-root {root} --output .hoi4skill/playtest_brief.md"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_playtest_plan.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"scenario_count\": {},\n  \"ready_for_playtest_count\": {},\n  \"handoff_pending_count\": {},\n  \"blocked_count\": {},\n  \"scenarios\": [\n{}\n  ],\n  \"global_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        summaries.len(),
        ready_for_playtest_count,
        handoff_pending_count,
        blocked_count,
        scenario_json,
        json_array(&global_commands),
        json_array(&large_mod_playtest_stop_conditions()),
    )
}

pub(super) fn large_mod_playtest_status(summary: &WorkPackageReadinessSummary) -> String {
    if summary.ready && summary.handoff_path.exists() {
        "ready_for_playtest".to_string()
    } else if summary.ready {
        "handoff_pending".to_string()
    } else {
        "blocked".to_string()
    }
}

pub(super) fn large_mod_playtest_focus(package: &WorkPackage) -> Vec<String> {
    match package.kind.as_str() {
        "country" => vec![
            "country_selection_smoke".to_string(),
            "focus_tree_start_and_first_branch".to_string(),
            "events_decisions_and_spirits_surface".to_string(),
            "localisation_and_goal_icons_visible".to_string(),
        ],
        "region" => vec![
            "regional_integration_smoke".to_string(),
            "cross_country_event_targets".to_string(),
            "decision_visibility_and_ai_weights".to_string(),
            "no_out_of_scope_country_state_or_tag_creation".to_string(),
        ],
        "system" => vec![
            "system_regression_smoke".to_string(),
            "scripted_effect_trigger_contracts".to_string(),
            "on_action_or_decision_entry_points".to_string(),
            "save_load_and_error_log_cleanliness".to_string(),
        ],
        _ => vec!["package_smoke".to_string()],
    }
}

pub(super) fn large_mod_playtest_package_commands(
    package: &WorkPackage,
    summary: &WorkPackageReadinessSummary,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill work-package-review-checklist --mod-root {mod_root} --package {} --output .hoi4skill/review_checklist_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-merge-gate --mod-root {mod_root} --package {} --output .hoi4skill/merge_gate_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill validate {mod_root} --changed-only --changed-file {} --strict-code-index --output .hoi4skill/validation_{}.json",
            summary.changed_path.display(),
            package.id
        ),
        format!("hoi4skill analyze-error-log --input <error.log> --mod-root {mod_root} --changed-only --changed-file {} --output .hoi4skill/error_log_{}.json", summary.changed_path.display(), package.id),
    ]
}

pub(super) fn large_mod_playtest_stop_conditions() -> Vec<String> {
    vec![
        "Do not schedule blocked packages for playtest before required artifacts are present."
            .to_string(),
        "Do not treat handoff_pending packages as ready for external QA.".to_string(),
        "Attach validation and error-log reports to every completed playtest scenario.".to_string(),
    ]
}

pub(super) fn large_mod_playtest_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut reports_by_package: BTreeMap<String, PathBuf> = BTreeMap::new();
    for report in reports {
        if let Some(package) = package_id_from_playtest_report_path(report) {
            reports_by_package.insert(package, report.to_path_buf());
        }
    }

    let mut passed_count = 0usize;
    let mut missing_report_count = 0usize;
    let mut needs_review_count = 0usize;
    let mut blocked_package_count = 0usize;
    let package_json = packages
        .iter()
        .map(|package| {
            let summary = work_package_readiness_summary(package, mod_root);
            let mut blockers = Vec::new();
            if !summary.ready {
                blocked_package_count += 1;
                blockers.push("package_not_ready".to_string());
            }
            if !summary.handoff_path.exists() {
                blockers.push("missing_handoff".to_string());
            }
            let report_path = reports_by_package
                .get(&package.id)
                .cloned()
                .unwrap_or_else(|| large_mod_default_playtest_report_path(package, mod_root));
            let mut report_summary = Vec::new();
            let report_status = if report_path.exists() {
                match read_work_package_report_status(&report_path) {
                    Ok(report) => {
                        report_summary = report.summary;
                        match playtest_report_missing_release_evidence(&report_path) {
                            Ok(missing) if !missing.is_empty() && report.status != "needs_review" => {
                                needs_review_count += 1;
                                for item in missing {
                                    if !report_summary.iter().any(|existing| existing == &item) {
                                        report_summary.push(item);
                                    }
                                }
                                blockers.push("playtest_missing_release_evidence".to_string());
                            }
                            Ok(_) => {}
                            Err(err) => {
                                needs_review_count += 1;
                                report_summary.push(err);
                                blockers.push("playtest_needs_review".to_string());
                            }
                        }
                        if report.status == "needs_review" {
                            needs_review_count += 1;
                            blockers.push("playtest_needs_review".to_string());
                        }
                        report.status
                    }
                    Err(err) => {
                        needs_review_count += 1;
                        report_summary.push(err);
                        blockers.push("playtest_needs_review".to_string());
                        "needs_review".to_string()
                    }
                }
            } else {
                missing_report_count += 1;
                blockers.push("missing_playtest_report".to_string());
                "missing".to_string()
            };
            let gate_status = if blockers.is_empty() {
                passed_count += 1;
                "passed"
            } else {
                "blocked"
            };
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"gate_status\": {},\n      \"readiness\": {},\n      \"handoff\": {},\n      \"playtest_report\": {},\n      \"playtest_report_status\": {},\n      \"blockers\": {},\n      \"report_summary\": {},\n      \"next_commands\": {}\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_str(gate_status),
                json_str(if summary.ready { "ready" } else { "blocked" }),
                json_str(&summary.handoff_path.display().to_string()),
                json_str(&report_path.display().to_string()),
                json_str(&report_status),
                json_array(&blockers),
                json_array(&report_summary),
                json_array(&large_mod_playtest_gate_package_commands(package, &summary, &root)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let playtest_complete = passed_count == packages.len();
    let next_commands = vec![
        format!("hoi4skill large-mod-playtest-plan --mod-root {root} --output .hoi4skill/playtest_plan.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-playtest-brief --mod-root {root} --output .hoi4skill/playtest_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"passed_count\": {},\n  \"blocked_package_count\": {},\n  \"missing_report_count\": {},\n  \"needs_review_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(playtest_complete),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        passed_count,
        blocked_package_count,
        missing_report_count,
        needs_review_count,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_playtest_gate_stop_conditions()),
    ))
}

pub(super) fn large_mod_default_playtest_report_path(
    package: &WorkPackage,
    mod_root: Option<&Path>,
) -> PathBuf {
    mod_root
        .map(|root| root.join(".hoi4skill"))
        .unwrap_or_else(|| PathBuf::from(".hoi4skill"))
        .join(format!("playtest_{}.json", package.id))
}

pub(super) fn playtest_report_missing_release_evidence(path: &Path) -> Result<Vec<String>, String> {
    let text = read_utf8_lossy(path)?;
    if status_json_string_field(&text, "schema").as_deref() != Some("hoi4skill.playtest_report.v1")
    {
        return Ok(Vec::new());
    }
    let mut missing = Vec::new();
    if status_json_string_field(&text, "validation_report").is_none() {
        missing.push("validation_report=missing".to_string());
    }
    if status_json_string_field(&text, "error_log_report").is_none() {
        missing.push("error_log_report=missing".to_string());
    }
    Ok(missing)
}

pub(super) fn package_id_from_playtest_report_path(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    name.strip_prefix("playtest_")?
        .strip_suffix(".json")
        .map(str::to_string)
}

pub(super) fn large_mod_playtest_gate_package_commands(
    package: &WorkPackage,
    summary: &WorkPackageReadinessSummary,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-playtest-plan --mod-root {mod_root} --output .hoi4skill/playtest_plan.json"),
        format!(
            "hoi4skill validate {mod_root} --changed-only --changed-file {} --strict-code-index --output .hoi4skill/validation_{}.json",
            summary.changed_path.display(),
            package.id
        ),
        format!("hoi4skill analyze-error-log --input <error.log> --mod-root {mod_root} --changed-only --changed-file {} --output .hoi4skill/error_log_{}.json", summary.changed_path.display(), package.id),
        format!(
            "hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"
        ),
    ]
}

pub(super) fn large_mod_playtest_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not treat playtest as complete while any package gate_status is blocked.".to_string(),
        "Do not accept missing playtest reports for ready packages.".to_string(),
        "Regenerate release bundle and release brief after playtest gate changes.".to_string(),
    ]
}

pub(super) fn large_mod_playtest_brief_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut reports_by_package: BTreeMap<String, PathBuf> = BTreeMap::new();
    for report in reports {
        if let Some(package) = package_id_from_playtest_report_path(report) {
            reports_by_package.insert(package, report.to_path_buf());
        }
    }

    let mut passed_count = 0usize;
    let mut missing_report_count = 0usize;
    let mut needs_review_count = 0usize;
    let mut blocked_package_count = 0usize;
    let mut rows = Vec::new();
    let mut findings = Vec::new();

    for package in packages {
        let summary = work_package_readiness_summary(package, mod_root);
        let mut blockers = Vec::new();
        if !summary.ready {
            blocked_package_count += 1;
            blockers.push("package_not_ready".to_string());
        }
        if !summary.handoff_path.exists() {
            blockers.push("missing_handoff".to_string());
        }
        let report_path = reports_by_package
            .get(&package.id)
            .cloned()
            .unwrap_or_else(|| large_mod_default_playtest_report_path(package, mod_root));
        let mut report_summary = Vec::new();
        let report_status = if report_path.exists() {
            match read_work_package_report_status(&report_path) {
                Ok(report) => {
                    report_summary = report.summary;
                    match playtest_report_missing_release_evidence(&report_path) {
                        Ok(missing) if !missing.is_empty() && report.status != "needs_review" => {
                            needs_review_count += 1;
                            for item in missing {
                                if !report_summary.iter().any(|existing| existing == &item) {
                                    report_summary.push(item);
                                }
                            }
                            blockers.push("playtest_missing_release_evidence".to_string());
                        }
                        Ok(_) => {}
                        Err(err) => {
                            needs_review_count += 1;
                            report_summary.push(err);
                            blockers.push("playtest_needs_review".to_string());
                        }
                    }
                    if report.status == "needs_review" {
                        needs_review_count += 1;
                        blockers.push("playtest_needs_review".to_string());
                    }
                    report.status
                }
                Err(err) => {
                    needs_review_count += 1;
                    report_summary.push(err);
                    blockers.push("playtest_needs_review".to_string());
                    "needs_review".to_string()
                }
            }
        } else {
            missing_report_count += 1;
            blockers.push("missing_playtest_report".to_string());
            "missing".to_string()
        };
        let gate_status = if blockers.is_empty() {
            passed_count += 1;
            "passed"
        } else {
            for blocker in &blockers {
                findings.push(format!("{}: {}", package.id, blocker));
            }
            "blocked"
        };
        rows.push((
            package.id.clone(),
            package.kind.clone(),
            package.title.clone(),
            gate_status.to_string(),
            if summary.ready { "ready" } else { "blocked" }.to_string(),
            report_status,
            report_path,
            blockers,
            report_summary,
        ));
    }

    let playtest_complete = passed_count == packages.len();
    let mut out = String::new();
    out.push_str(&format!(
        "# Large Mod Playtest Brief: {}\n\n",
        blueprint.name
    ));
    out.push_str("- schema: `hoi4skill.large_mod_playtest_brief.v1`\n");
    out.push_str(&format!(
        "- decision: `{}`\n",
        if playtest_complete {
            "playtest_complete"
        } else {
            "blocked"
        }
    ));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!(
        "- packages: `{}` passed, `{}` blocked package readiness, `{}` missing playtest reports, `{}` needs review\n",
        passed_count,
        blocked_package_count,
        missing_report_count,
        needs_review_count
    ));

    out.push_str("\n## Playtest Findings\n\n");
    if findings.is_empty() {
        out.push_str("- No blocking playtest findings found in the current report set.\n");
    } else {
        for finding in &findings {
            out.push_str(&format!("- `{finding}`\n"));
        }
    }

    out.push_str("\n## Package Playtest Status\n\n");
    out.push_str(
        "| Package | Kind | Gate | Readiness | Report | Report Path | Blockers | Summary |\n",
    );
    out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- |\n");
    for (id, kind, _title, gate_status, readiness, report_status, report_path, blockers, summary) in
        &rows
    {
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` | {} | {} |\n",
            id,
            kind,
            gate_status,
            readiness,
            report_status,
            report_path.display(),
            markdown_table_cell(&blockers.join(", ")),
            markdown_table_cell(&summary.join("; "))
        ));
    }

    out.push_str("\n## Reviewer Commands\n\n");
    for command in large_mod_playtest_brief_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not approve playtest while the decision is `blocked`.\n");
    out.push_str("- Do not accept missing package playtest reports as implicit passes.\n");
    out.push_str("- Regenerate release bundle and release brief after playtest changes.\n");
    Ok(out)
}

pub(super) fn large_mod_playtest_brief_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-playtest-plan --mod-root {mod_root} --output .hoi4skill/playtest_plan.json"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-playtest-brief --mod-root {mod_root} --output .hoi4skill/playtest_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {mod_root} --output .hoi4skill/release_brief.md"),
    ]
}

pub(super) fn large_mod_release_notes_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    playtest_reports: &[PathBuf],
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut reports_by_package: BTreeMap<String, PathBuf> = BTreeMap::new();
    for report in playtest_reports {
        if let Some(package) = package_id_from_playtest_report_path(report) {
            reports_by_package.insert(package, report.to_path_buf());
        }
    }

    let mut ready_count = 0usize;
    let mut handoff_count = 0usize;
    let mut playtest_passed_count = 0usize;
    let mut needs_review_count = 0usize;
    let mut rows = Vec::new();
    for package in packages {
        let summary = work_package_readiness_summary(package, mod_root);
        if summary.ready {
            ready_count += 1;
        }
        if summary.handoff_path.exists() {
            handoff_count += 1;
        }
        let report_path = reports_by_package
            .get(&package.id)
            .cloned()
            .unwrap_or_else(|| large_mod_default_playtest_report_path(package, mod_root));
        let (playtest_status, report_summary) = if report_path.exists() {
            match read_work_package_report_status(&report_path) {
                Ok(report) => {
                    if report.status == "ok" {
                        playtest_passed_count += 1;
                    } else {
                        needs_review_count += 1;
                    }
                    (report.status, report.summary)
                }
                Err(err) => {
                    needs_review_count += 1;
                    ("needs_review".to_string(), vec![err])
                }
            }
        } else {
            ("missing".to_string(), Vec::new())
        };
        rows.push((
            package.kind.clone(),
            package.id.clone(),
            package.title.clone(),
            if summary.ready { "ready" } else { "blocked" }.to_string(),
            if summary.handoff_path.exists() {
                "present"
            } else {
                "missing"
            }
            .to_string(),
            summary.handoff_path,
            playtest_status,
            report_path,
            report_summary,
        ));
    }

    let mut out = String::new();
    out.push_str(&format!("# Release Notes Draft: {}\n\n", blueprint.name));
    out.push_str("- schema: `hoi4skill.large_mod_release_notes.v1`\n");
    out.push_str("- status: `draft_requires_human_review`\n");
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!(
        "- package evidence: `{}` ready, `{}` handoffs, `{}` playtest passed, `{}` playtest needs review\n",
        ready_count, handoff_count, playtest_passed_count, needs_review_count
    ));
    out.push_str("\n## Release Summary\n\n");
    out.push_str(&format!("- Mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- Packages in scope: `{}`\n", packages.len()));
    out.push_str("- This draft is generated from package metadata, handoff files, and playtest reports only.\n");

    for kind in ["country", "system", "region"] {
        let matching = rows
            .iter()
            .filter(|(row_kind, _, _, _, _, _, _, _, _)| row_kind == kind)
            .collect::<Vec<_>>();
        if matching.is_empty() {
            continue;
        }
        out.push_str(&format!("\n## {} Packages\n\n", title_case_ascii(kind)));
        for (
            _,
            id,
            title,
            readiness,
            handoff,
            handoff_path,
            playtest_status,
            report_path,
            summary,
        ) in matching
        {
            out.push_str(&format!("- `{id}`: {title}\n"));
            out.push_str(&format!("  - readiness: `{readiness}`\n"));
            out.push_str(&format!(
                "  - handoff: `{handoff}` at `{}`\n",
                handoff_path.display()
            ));
            out.push_str(&format!(
                "  - playtest: `{playtest_status}` at `{}`\n",
                report_path.display()
            ));
            if !summary.is_empty() {
                out.push_str(&format!(
                    "  - evidence summary: {}\n",
                    markdown_table_cell(&summary.join("; "))
                ));
            }
        }
    }

    out.push_str("\n## Release Review Checklist\n\n");
    out.push_str("- Confirm player-facing wording and patch-note tone manually.\n");
    out.push_str("- Confirm every listed package has accepted handoff and playtest evidence.\n");
    out.push_str(
        "- Do not describe unimplemented gameplay beyond package titles and evidence summaries.\n",
    );

    out.push_str("\n## Reviewer Commands\n\n");
    for command in large_mod_release_notes_next_commands(&root) {
        out.push_str(&format!("- `{command}`\n"));
    }
    Ok(out)
}

pub(super) fn title_case_ascii(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

pub(super) fn large_mod_release_notes_next_commands(mod_root: &str) -> Vec<String> {
    vec![
        format!("hoi4skill large-mod-playtest-gate --mod-root {mod_root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-playtest-brief --mod-root {mod_root} --output .hoi4skill/playtest_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {mod_root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {mod_root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-release-notes --mod-root {mod_root} --output .hoi4skill/release_notes.md"),
    ]
}

pub(super) fn work_package_playtest_report_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    map: &ArgMap,
    result: &str,
    findings: &[String],
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let ok = result == "passed";
    let status = if ok { "ok" } else { "needs_review" };
    let mut summary = repeated_values(map, "summary")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if summary.is_empty() {
        summary.push(if ok {
            "package playtest passed".to_string()
        } else {
            "package playtest needs review".to_string()
        });
    }
    let evidence = repeated_values(map, "evidence")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let focus = large_mod_playtest_focus(package);
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"
        ),
        format!(
            "hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"
        ),
        format!(
            "hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"result\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package\": {},\n  \"kind\": {},\n  \"title\": {},\n  \"tester\": {},\n  \"summary\": {},\n  \"finding_count\": {},\n  \"findings\": {},\n  \"evidence\": {},\n  \"playtest_focus\": {},\n  \"validation_report\": {},\n  \"error_log_report\": {},\n  \"save_file\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(ok),
        json_str(status),
        json_str(result),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        json_optional_str(value(map, "tester")),
        json_array(&summary),
        findings.len(),
        json_array(findings),
        json_array(&evidence),
        json_array(&focus),
        json_optional_str(value(map, "validation-report")),
        json_optional_str(value(map, "error-log-report")),
        json_optional_str(value(map, "save")),
        json_array(&next_commands),
        json_array(&work_package_playtest_report_stop_conditions()),
    )
}

pub(super) fn normalize_playtest_result(raw: &str) -> Result<String, String> {
    match raw.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "passed" | "pass" | "ok" => Ok("passed".to_string()),
        "needs_review" | "review" | "failed" | "fail" | "blocked" => Ok("needs_review".to_string()),
        other => Err(format!(
            "--result expects passed or needs_review, got {other}"
        )),
    }
}

pub(super) fn work_package_playtest_report_stop_conditions() -> Vec<String> {
    vec![
        "Do not mark a playtest report passed while findings remain open.".to_string(),
        "Attach validation and error-log evidence for release-candidate playtests.".to_string(),
        "Regenerate the large-mod playtest gate after writing or editing this report.".to_string(),
    ]
}

pub(super) fn large_mod_release_bundle_artifacts() -> Vec<(String, String, bool)> {
    vec![
        (
            "ci_plan.json".to_string(),
            "coordination_report".to_string(),
            true,
        ),
        (
            "dispatch_gate.json".to_string(),
            "coordination_gate".to_string(),
            true,
        ),
        (
            "merge_gate.json".to_string(),
            "coordination_gate".to_string(),
            true,
        ),
        (
            "merge_gates/manifest.json".to_string(),
            "package_merge_gates".to_string(),
            true,
        ),
        (
            "review_queue.json".to_string(),
            "review_report".to_string(),
            true,
        ),
        (
            "risk_register.json".to_string(),
            "review_report".to_string(),
            true,
        ),
        (
            "evidence_pack.json".to_string(),
            "review_report".to_string(),
            true,
        ),
        (
            "review_brief.md".to_string(),
            "review_brief".to_string(),
            false,
        ),
        (
            "release_gate.json".to_string(),
            "release_gate".to_string(),
            true,
        ),
        (
            "dashboard.md".to_string(),
            "review_dashboard".to_string(),
            false,
        ),
        (
            "next_actions.json".to_string(),
            "review_report".to_string(),
            true,
        ),
        (
            "production_snapshot.json".to_string(),
            "production_snapshot".to_string(),
            true,
        ),
        (
            "production_brief.md".to_string(),
            "production_brief".to_string(),
            false,
        ),
        (
            "playtest_plan.json".to_string(),
            "playtest_report".to_string(),
            true,
        ),
        (
            "playtest_gate.json".to_string(),
            "playtest_gate".to_string(),
            true,
        ),
        (
            "playtest_brief.md".to_string(),
            "playtest_brief".to_string(),
            false,
        ),
        (
            "regression_plan.json".to_string(),
            "regression_plan".to_string(),
            true,
        ),
        (
            "regression_gate.json".to_string(),
            "regression_gate".to_string(),
            true,
        ),
        (
            "regression_brief.md".to_string(),
            "regression_brief".to_string(),
            false,
        ),
        (
            "release_notes.md".to_string(),
            "release_notes".to_string(),
            false,
        ),
    ]
}

pub(super) fn large_mod_release_bundle_stop_conditions() -> Vec<String> {
    vec![
        "Do not publish a release candidate while release_candidate=false.".to_string(),
        "Do not omit package handoff files from the release bundle.".to_string(),
        "Regenerate the release bundle after changing any package artifact, gate, or review report."
            .to_string(),
    ]
}

pub(super) fn work_package_review_checklist_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let summary = work_package_readiness_summary(package, mod_root);
    let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
    let handoff_exists = summary.handoff_path.exists();
    let claim_blocks_review =
        claim.claim_status == "blocked_claim" || claim.claim_status == "needs_review";
    let decision = if !summary.ready || claim_blocks_review {
        "blocked"
    } else if handoff_exists {
        "approved"
    } else {
        "ready_for_handoff"
    };
    let artifacts = work_package_readiness_artifacts(package, mod_root);
    let changed_files = artifacts
        .iter()
        .find(|artifact| artifact.label == "changed")
        .and_then(|artifact| {
            if artifact.path.exists() {
                read_utf8_lossy(&artifact.path).ok()
            } else {
                None
            }
        })
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let mut out = String::new();
    out.push_str(&format!(
        "# Work Package Review Checklist: {}\n\n",
        package.title
    ));
    out.push_str("- schema: `hoi4skill.work_package_review_checklist.v1`\n");
    out.push_str(&format!("- decision: `{decision}`\n"));
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- package_id: `{}`\n", package.id));
    out.push_str(&format!("- package_kind: `{}`\n", package.kind));
    out.push_str(&format!(
        "- claim: `{}` by `{}`\n",
        claim.claim_status,
        claim.assignee.as_deref().unwrap_or("unassigned")
    ));
    out.push_str(&format!(
        "- handoff: `{}` at `{}`\n",
        if handoff_exists { "present" } else { "missing" },
        summary.handoff_path.display()
    ));

    out.push_str("\n## Acceptance Checks\n\n");
    out.push_str("| Check | Result | Evidence | Summary |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for artifact in artifacts {
        let (result, details) = if !artifact.path.exists() {
            ("missing".to_string(), String::new())
        } else if artifact.report_like {
            match read_work_package_report_status(&artifact.path) {
                Ok(report) => (report.status, report.summary.join("; ")),
                Err(err) => ("needs_review".to_string(), err),
            }
        } else {
            ("present".to_string(), String::new())
        };
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            artifact.label,
            result,
            artifact.path.display(),
            markdown_table_cell(&details)
        ));
    }
    out.push_str(&format!(
        "| `handoff` | `{}` | `{}` | {} |\n",
        if handoff_exists { "present" } else { "missing" },
        summary.handoff_path.display(),
        markdown_table_cell(if handoff_exists {
            "handoff artifact is ready for reviewer"
        } else {
            "generate handoff before approving package"
        })
    ));
    out.push_str(&format!(
        "| `claim` | `{}` | `{}` | {} |\n",
        claim.claim_status,
        claim.claim_path.display(),
        markdown_table_cell(claim.assignee.as_deref().unwrap_or("unassigned"))
    ));

    out.push_str("\n## Changed Files\n\n");
    if changed_files.is_empty() {
        out.push_str("- No changed-file list has been written for this package yet.\n");
    } else {
        for path in changed_files {
            out.push_str(&format!("- `{path}`\n"));
        }
    }

    out.push_str("\n## Allowed Edit Surface\n\n");
    for path in work_package_boundary_allowed_prefixes(package) {
        out.push_str(&format!("- `{path}`\n"));
    }

    out.push_str("\n## Required Fixes\n\n");
    if summary.missing.is_empty()
        && summary.blocking.is_empty()
        && handoff_exists
        && !claim_blocks_review
    {
        out.push_str("- No required fixes found by the checklist.\n");
    } else {
        for label in &summary.missing {
            out.push_str(&format!("- Missing `{label}` artifact.\n"));
        }
        for label in &summary.blocking {
            out.push_str(&format!("- `{label}` artifact needs review.\n"));
        }
        if claim_blocks_review {
            out.push_str(&format!(
                "- Claim status `{}` must be resolved before approval.\n",
                claim.claim_status
            ));
        }
        if !handoff_exists {
            out.push_str("- Missing `handoff` artifact.\n");
        }
    }

    out.push_str("\n## Next Commands\n\n");
    for command in work_package_review_checklist_next_commands(package, &root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not approve while decision is `blocked` or `ready_for_handoff`.\n");
    out.push_str(
        "- Do not approve if any report row is `needs_review` or any artifact row is `missing`.\n",
    );
    out.push_str("- Do not approve changed files outside the allowed edit surface; rerun boundary with `--strict-names`.\n");
    out.push_str("- Treat this checklist as review evidence, not as permission to bypass final validation.\n");
    Ok(out)
}

pub(super) fn work_package_review_checklist_next_commands(
    package: &WorkPackage,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill work-package-review-checklist --mod-root {mod_root} --package {} --output .hoi4skill/review_checklist_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {} --changed-file .hoi4skill/changed_{}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{}.json",
            package.id, package.id, package.id
        ),
        format!(
            "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-merge-gate --mod-root {mod_root} --package {} --output .hoi4skill/merge_gate_{}.json",
            package.id, package.id
        ),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {mod_root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {mod_root} --output .hoi4skill/release_gate.json"),
    ]
}

pub(super) fn work_package_merge_gate_json(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let summary = work_package_readiness_summary(package, mod_root);
    let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
    let mut checks = Vec::new();
    let mut blocking_count = 0usize;

    for artifact in work_package_readiness_artifacts(package, mod_root) {
        let (ok, status, details) = if !artifact.path.exists() {
            (false, "missing".to_string(), String::new())
        } else if artifact.report_like {
            match read_work_package_report_status(&artifact.path) {
                Ok(report) => (
                    report.status == "ok",
                    report.status,
                    report.summary.join("; "),
                ),
                Err(err) => (false, "needs_review".to_string(), err),
            }
        } else {
            (true, "present".to_string(), String::new())
        };
        if !ok {
            blocking_count += 1;
        }
        checks.push(work_package_merge_check_json(
            artifact.label,
            ok,
            &status,
            &artifact.path,
            &details,
            &work_package_artifact_command(package, artifact.label, &root),
        ));
    }

    let handoff_ok = summary.handoff_path.exists();
    if !handoff_ok {
        blocking_count += 1;
    }
    checks.push(work_package_merge_check_json(
        "handoff",
        handoff_ok,
        if handoff_ok { "present" } else { "missing" },
        &summary.handoff_path,
        if handoff_ok {
            "handoff artifact exists"
        } else {
            "handoff artifact is required before merge"
        },
        &format!(
            "hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md",
            package.id, package.id
        ),
    ));

    let claim_blocks = claim.claim_status == "needs_review"
        || claim.claim_status == "blocked_claim"
        || (claim.claim_status == "claimed" && claim.current_state == "already_handed_off");
    if claim_blocks {
        blocking_count += 1;
    }
    let claim_status =
        if claim.claim_status == "claimed" && claim.current_state == "already_handed_off" {
            "stale_claim_after_handoff"
        } else {
            &claim.claim_status
        };
    checks.push(work_package_merge_check_json(
        "claim",
        !claim_blocks,
        claim_status,
        &claim.claim_path,
        if claim_blocks {
            "claim must be released or refreshed before merge"
        } else {
            "claim state does not block merge"
        },
        &format!(
            "hoi4skill work-package-release-claim --mod-root {root} --package {} --released-by <assignee> --reason <reason>",
            package.id
        ),
    ));

    let mergeable = blocking_count == 0;
    let decision = if mergeable { "mergeable" } else { "blocked" };
    let next_commands = vec![
        format!(
            "hoi4skill work-package-merge-gate --mod-root {root} --package {} --output .hoi4skill/merge_gate_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-review-checklist --mod-root {root} --package {} --output .hoi4skill/review_checklist_{}.md",
            package.id, package.id
        ),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_merge_gate.v1\",\n  \"mergeable\": {},\n  \"decision\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {}\n  }},\n  \"blocking_count\": {},\n  \"checks\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(mergeable),
        json_str(decision),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        blocking_count,
        checks.join(",\n"),
        json_array(&next_commands),
        json_array(&work_package_merge_gate_stop_conditions()),
    ))
}

pub(super) fn work_package_merge_check_json(
    name: &str,
    ok: bool,
    status: &str,
    evidence: &Path,
    summary: &str,
    command: &str,
) -> String {
    format!(
        "    {{\"name\": {}, \"ok\": {}, \"status\": {}, \"evidence\": {}, \"summary\": {}, \"command\": {}}}",
        json_str(name),
        json_bool(ok),
        json_str(status),
        json_str(&evidence.display().to_string()),
        json_str(summary),
        json_str(command),
    )
}

pub(super) fn work_package_merge_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not merge while mergeable is false.".to_string(),
        "Do not merge while any artifact check is missing or needs_review.".to_string(),
        "Do not merge while an active claim remains after handoff.".to_string(),
        "Do not use package merge approval as a substitute for the final large-mod release gate."
            .to_string(),
    ]
}

pub(super) fn write_work_package_merge_gates(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
    output_dir: &Path,
) -> Result<String, String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut mergeable_count = 0usize;
    let mut blocked_count = 0usize;
    let mut entries = Vec::new();
    for package in packages {
        let path = output_dir.join(format!("merge_gate_{}.json", package.id));
        let json = work_package_merge_gate_json(
            blueprint,
            package,
            packages,
            blueprint_path,
            mod_root,
            claims_dir,
        )?;
        fs::write(&path, json).map_err(|e| format!("write {}: {e}", path.display()))?;
        let summary = work_package_merge_summary(package, packages, mod_root, claims_dir);
        if summary.mergeable {
            mergeable_count += 1;
        } else {
            blocked_count += 1;
        }
        entries.push(format!(
            "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"mergeable\": {},\n      \"blocking_count\": {},\n      \"blockers\": {},\n      \"path\": {}\n    }}",
            json_str(&summary.id),
            json_str(&summary.kind),
            json_str(&summary.title),
            json_bool(summary.mergeable),
            summary.blocking_count,
            json_array(&summary.blockers),
            json_str(&path.display().to_string()),
        ));
    }
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_merge_gates.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"output_dir\": {},\n  \"package_count\": {},\n  \"mergeable_count\": {},\n  \"blocked_count\": {},\n  \"gates\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        json_str(&output_dir.display().to_string()),
        packages.len(),
        mergeable_count,
        blocked_count,
        entries.join(",\n"),
        json_array(&[
            format!("hoi4skill work-package-merge-gates --mod-root {root} --output-dir .hoi4skill/merge_gates --output .hoi4skill/merge_gates/manifest.json"),
            format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
            format!("hoi4skill large-mod-review-queue --mod-root {root} --output .hoi4skill/review_queue.json"),
        ]),
        json_array(&work_package_merge_gates_stop_conditions()),
    );
    let manifest_path = output_dir.join("manifest.json");
    fs::write(&manifest_path, &manifest)
        .map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    Ok(manifest)
}

pub(super) fn work_package_merge_gates_stop_conditions() -> Vec<String> {
    vec![
        "Do not merge packages whose generated gate has mergeable=false.".to_string(),
        "Regenerate merge gates after changing package artifacts, handoffs, or claims.".to_string(),
        "Use the large-mod merge gate to confirm the whole integration branch before release."
            .to_string(),
    ]
}

#[derive(Clone, Debug)]
pub(super) struct WorkPackageMergeSummary {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) title: String,
    pub(super) mergeable: bool,
    pub(super) blocking_count: usize,
    pub(super) blockers: Vec<String>,
    pub(super) handoff_path: PathBuf,
    pub(super) claim_status: String,
    pub(super) claim_path: PathBuf,
}

pub(super) fn work_package_merge_summary(
    package: &WorkPackage,
    packages: &[WorkPackage],
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> WorkPackageMergeSummary {
    let mut blockers = Vec::new();
    for artifact in work_package_readiness_artifacts(package, mod_root) {
        if !artifact.path.exists() {
            blockers.push(format!("missing_{}", artifact.label));
            continue;
        }
        if artifact.report_like {
            match read_work_package_report_status(&artifact.path) {
                Ok(report) => {
                    if report.status == "needs_review" {
                        blockers.push(format!("{}_needs_review", artifact.label));
                    }
                }
                Err(_) => blockers.push(format!("{}_needs_review", artifact.label)),
            }
        }
    }
    let summary = work_package_readiness_summary(package, mod_root);
    if !summary.handoff_path.exists() {
        blockers.push("missing_handoff".to_string());
    }
    let claim = work_package_claim_summary(package, packages, mod_root, claims_dir);
    let claim_status =
        if claim.claim_status == "claimed" && claim.current_state == "already_handed_off" {
            "stale_claim_after_handoff".to_string()
        } else {
            claim.claim_status.clone()
        };
    if claim_status == "needs_review"
        || claim_status == "blocked_claim"
        || claim_status == "stale_claim_after_handoff"
    {
        blockers.push(format!("claim_{claim_status}"));
    }
    blockers.sort();
    blockers.dedup();
    WorkPackageMergeSummary {
        id: package.id.clone(),
        kind: package.kind.clone(),
        title: package.title.clone(),
        mergeable: blockers.is_empty(),
        blocking_count: blockers.len(),
        blockers,
        handoff_path: summary.handoff_path,
        claim_status,
        claim_path: claim.claim_path,
    }
}

pub(super) fn large_mod_merge_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let summaries = packages
        .iter()
        .map(|package| work_package_merge_summary(package, packages, mod_root, claims_dir))
        .collect::<Vec<_>>();
    let mergeable_count = summaries.iter().filter(|summary| summary.mergeable).count();
    let blocked_count = summaries.len().saturating_sub(mergeable_count);
    let blocking_count = summaries
        .iter()
        .map(|summary| summary.blocking_count)
        .sum::<usize>();
    let package_json = summaries
        .iter()
        .map(|summary| {
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"mergeable\": {},\n      \"blocking_count\": {},\n      \"blockers\": {},\n      \"handoff\": {},\n      \"claim_status\": {},\n      \"claim_path\": {},\n      \"next_commands\": {}\n    }}",
                json_str(&summary.id),
                json_str(&summary.kind),
                json_str(&summary.title),
                json_bool(summary.mergeable),
                summary.blocking_count,
                json_array(&summary.blockers),
                json_str(&summary.handoff_path.display().to_string()),
                json_str(&summary.claim_status),
                json_str(&summary.claim_path.display().to_string()),
                json_array(&large_mod_merge_gate_package_commands(summary, &root)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let mergeable = blocked_count == 0;
    let next_commands = vec![
        format!("hoi4skill work-package-merge-gates --mod-root {root} --output-dir .hoi4skill/merge_gates --output .hoi4skill/merge_gates/manifest.json"),
        format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
        format!("hoi4skill large-mod-review-queue --mod-root {root} --output .hoi4skill/review_queue.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_merge_gate.v1\",\n  \"mergeable\": {},\n  \"decision\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"mergeable_count\": {},\n  \"blocked_count\": {},\n  \"blocking_count\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(mergeable),
        json_str(if mergeable { "mergeable" } else { "blocked" }),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        packages.len(),
        mergeable_count,
        blocked_count,
        blocking_count,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_merge_gate_stop_conditions()),
    )
}

pub(super) fn large_mod_merge_gate_package_commands(
    summary: &WorkPackageMergeSummary,
    mod_root: &str,
) -> Vec<String> {
    let mut commands = vec![format!(
        "hoi4skill work-package-merge-gate --mod-root {mod_root} --package {} --output .hoi4skill/merge_gate_{}.json",
        summary.id, summary.id
    )];
    if summary
        .blockers
        .iter()
        .any(|blocker| blocker == "missing_handoff")
    {
        commands.push(format!(
            "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
            summary.id, summary.id
        ));
    }
    if summary
        .blockers
        .iter()
        .any(|blocker| blocker.starts_with("claim_"))
    {
        commands.push(format!(
            "hoi4skill work-package-release-claim --mod-root {mod_root} --package {} --released-by <assignee> --reason <reason>",
            summary.id
        ));
    }
    commands
}

pub(super) fn large_mod_merge_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not merge the large-mod integration branch while mergeable is false.".to_string(),
        "Do not skip blocked packages; resolve every package blocker or remove the package from scope explicitly.".to_string(),
        "Do not use the large-mod merge gate as a substitute for the final release gate.".to_string(),
    ]
}

pub(super) fn large_mod_review_queue_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    claims_dir: &Path,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let mut queue = packages
        .iter()
        .map(|package| work_package_merge_summary(package, packages, mod_root, claims_dir))
        .collect::<Vec<_>>();
    queue.sort_by(|left, right| {
        review_state_rank(work_package_review_state(left))
            .cmp(&review_state_rank(work_package_review_state(right)))
            .then_with(|| left.kind.cmp(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });

    let merge_ready_count = queue
        .iter()
        .filter(|summary| work_package_review_state(summary) == "merge_ready")
        .count();
    let handoff_ready_count = queue
        .iter()
        .filter(|summary| work_package_review_state(summary) == "handoff_ready")
        .count();
    let blocked_count = queue
        .len()
        .saturating_sub(merge_ready_count + handoff_ready_count);
    let package_json = queue
        .iter()
        .enumerate()
        .map(|(idx, summary)| {
            let state = work_package_review_state(summary);
            format!(
                "{{\n      \"queue_index\": {},\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"review_state\": {},\n      \"mergeable\": {},\n      \"blocking_count\": {},\n      \"blockers\": {},\n      \"handoff\": {},\n      \"claim_status\": {},\n      \"next_commands\": {}\n    }}",
                idx + 1,
                json_str(&summary.id),
                json_str(&summary.kind),
                json_str(&summary.title),
                json_str(state),
                json_bool(summary.mergeable),
                summary.blocking_count,
                json_array(&summary.blockers),
                json_str(&summary.handoff_path.display().to_string()),
                json_str(&summary.claim_status),
                json_array(&large_mod_review_queue_package_commands(summary, &root)),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let next_commands = vec![
        format!("hoi4skill large-mod-review-queue --mod-root {root} --output .hoi4skill/review_queue.json"),
        format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_review_queue.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"claims_dir\": {},\n  \"package_count\": {},\n  \"merge_ready_count\": {},\n  \"handoff_ready_count\": {},\n  \"blocked_count\": {},\n  \"queue\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&claims_dir.display().to_string()),
        packages.len(),
        merge_ready_count,
        handoff_ready_count,
        blocked_count,
        package_json,
        json_array(&next_commands),
        json_array(&large_mod_review_queue_stop_conditions()),
    )
}

pub(super) fn work_package_review_state(summary: &WorkPackageMergeSummary) -> &'static str {
    if summary.mergeable {
        "merge_ready"
    } else if summary.blockers.len() == 1 && summary.blockers[0] == "missing_handoff" {
        "handoff_ready"
    } else if summary
        .blockers
        .iter()
        .any(|blocker| blocker.starts_with("claim_"))
    {
        "claim_blocked"
    } else if summary
        .blockers
        .iter()
        .any(|blocker| blocker.ends_with("_needs_review"))
    {
        "artifact_needs_review"
    } else if summary
        .blockers
        .iter()
        .any(|blocker| blocker.starts_with("missing_"))
    {
        "missing_artifacts"
    } else {
        "waiting"
    }
}

pub(super) fn review_state_rank(state: &str) -> usize {
    match state {
        "merge_ready" => 0,
        "handoff_ready" => 1,
        "claim_blocked" => 2,
        "artifact_needs_review" => 3,
        "missing_artifacts" => 4,
        _ => 5,
    }
}

pub(super) fn large_mod_review_queue_package_commands(
    summary: &WorkPackageMergeSummary,
    mod_root: &str,
) -> Vec<String> {
    let state = work_package_review_state(summary);
    let mut commands = vec![format!(
        "hoi4skill work-package-review-checklist --mod-root {mod_root} --package {} --output .hoi4skill/review_checklist_{}.md",
        summary.id, summary.id
    )];
    if state == "handoff_ready"
        || summary
            .blockers
            .iter()
            .any(|blocker| blocker == "missing_handoff")
    {
        commands.push(format!(
            "hoi4skill work-package-handoff --mod-root {mod_root} --package {} --output .hoi4skill/handoff_{}.md",
            summary.id, summary.id
        ));
    }
    if state == "merge_ready" {
        commands.push(format!(
            "hoi4skill work-package-merge-gate --mod-root {mod_root} --package {} --output .hoi4skill/merge_gate_{}.json",
            summary.id, summary.id
        ));
    }
    if state == "claim_blocked" {
        commands.push(format!(
            "hoi4skill work-package-release-claim --mod-root {mod_root} --package {} --released-by <assignee> --reason <reason>",
            summary.id
        ));
    }
    commands
}

pub(super) fn large_mod_review_queue_stop_conditions() -> Vec<String> {
    vec![
        "Do not spend reviewer time on missing_artifacts packages before merge_ready or handoff_ready packages."
            .to_string(),
        "Do not merge a merge_ready package without running its package merge gate.".to_string(),
        "Resolve claim_blocked packages before assigning them to reviewers.".to_string(),
    ]
}

pub(super) fn work_package_handoff_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> Result<String, String> {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let tag = package_tag(package);
    let namespace = package_namespace(package, blueprint);
    let package_token = package_token(package);
    let artifacts = work_package_readiness_artifacts(package, mod_root);
    let changed_files = artifacts
        .iter()
        .find(|artifact| artifact.label == "changed")
        .and_then(|artifact| {
            if artifact.path.exists() {
                read_utf8_lossy(&artifact.path).ok()
            } else {
                None
            }
        })
        .map(|text| {
            text.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty() && !line.starts_with('#'))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let mut out = String::new();
    out.push_str(&format!("# Work Package Handoff: {}\n\n", package.title));
    out.push_str("- schema: `hoi4skill.work_package_handoff.v1`\n");
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", root));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- package_id: `{}`\n", package.id));
    out.push_str(&format!("- package_kind: `{}`\n", package.kind));
    out.push_str(&format!("- package_token: `{}`\n", package_token));
    out.push_str(&format!("- namespace: `{}`\n", namespace));
    if let Some(tag) = tag.as_deref() {
        out.push_str(&format!("- tag_hint: `{tag}`\n"));
    }

    out.push_str("\n## Identity Terms\n\n");
    for term in work_package_identity_terms(package, blueprint) {
        out.push_str(&format!("- `{term}`\n"));
    }

    out.push_str("\n## Allowed Edit Surface\n\n");
    for path in work_package_boundary_allowed_prefixes(package) {
        out.push_str(&format!("- `{path}`\n"));
    }

    out.push_str("\n## Deliverables\n\n");
    for deliverable in &package.deliverables {
        out.push_str(&format!("- {deliverable}\n"));
    }

    out.push_str("\n## Changed Files\n\n");
    if changed_files.is_empty() {
        out.push_str("- No changed-file list has been written for this package yet.\n");
    } else {
        for path in &changed_files {
            out.push_str(&format!("- `{path}`\n"));
        }
    }

    out.push_str("\n## Package Artifacts\n\n");
    out.push_str("| Artifact | Status | Path | Summary |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for artifact in artifacts {
        let (status, summary) = if !artifact.path.exists() {
            ("missing".to_string(), String::new())
        } else if artifact.report_like {
            match read_work_package_report_status(&artifact.path) {
                Ok(report) => (report.status, report.summary.join("; ")),
                Err(err) => ("needs_review".to_string(), err),
            }
        } else {
            ("present".to_string(), String::new())
        };
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` | {} |\n",
            artifact.label,
            status,
            artifact.path.display(),
            markdown_table_cell(&summary)
        ));
    }

    out.push_str("\n## Next Commands\n\n");
    for command in work_package_handoff_next_commands(package, &root) {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not continue package generation while any package artifact is missing or needs review.\n");
    out.push_str("- Do not edit files outside the allowed edit surface unless the blueprint and literal user request expand this package.\n");
    out.push_str("- Do not create country tags, history, map data, GUI, technologies, or characters unless explicitly authorized.\n");
    out.push_str("- Before final output, run strict validation and text-alignment checks when player-visible user text is involved.\n");
    Ok(out)
}

pub(super) fn work_package_handoff_next_commands(
    package: &WorkPackage,
    mod_root: &str,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill generate-work-package --mod-root {mod_root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill asset-pack-plan --mod-root {mod_root} --package {} --output .hoi4skill/assets_{}.md",
            package.id, package.id
        ),
        format!(
            "hoi4skill check-work-package-boundary --mod-root {mod_root} --package {} --changed-file .hoi4skill/changed_{}.txt --strict-names --fail-on-violation --output .hoi4skill/boundary_{}.json",
            package.id, package.id, package.id
        ),
        format!(
            "hoi4skill work-package-status --mod-root {mod_root} --package {} --output .hoi4skill/status_{}.json",
            package.id, package.id
        ),
        format!(
            "hoi4skill work-package-readiness --mod-root {mod_root} --package {} --output .hoi4skill/readiness_{}.json",
            package.id, package.id
        ),
    ]
}

pub(super) fn markdown_table_cell(value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else {
        value.replace('|', "\\|")
    }
}

pub(super) fn changed_list_text(paths: &[String]) -> String {
    if paths.is_empty() {
        String::new()
    } else {
        format!("{}\n", paths.join("\n"))
    }
}

pub(super) fn work_package_match_for_path(
    normalized_path: &str,
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
    strict_names: bool,
) -> Option<String> {
    let allowed_by = work_package_boundary_allowed_prefixes(package)
        .into_iter()
        .find(|prefix| boundary_path_matches_prefix(normalized_path, prefix))?;
    if strict_names && !boundary_path_matches_package_identity(normalized_path, package, blueprint)
    {
        return None;
    }
    Some(allowed_by)
}

pub(super) struct WorkPackageBoundaryReport {
    pub(super) json: String,
    pub(super) ok: bool,
    pub(super) violation_count: usize,
}

pub(super) fn work_package_boundary_report(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    changed: &[String],
    strict_names: bool,
) -> WorkPackageBoundaryReport {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let allowed_prefixes = work_package_boundary_allowed_prefixes(package);
    let mut allowed_changes = Vec::new();
    let mut violations = Vec::new();
    for raw in changed {
        let normalized = normalize_boundary_path(raw, mod_root);
        let allowed_by = allowed_prefixes
            .iter()
            .find(|prefix| boundary_path_matches_prefix(&normalized, prefix))
            .cloned();
        if let Some(prefix) = allowed_by {
            if strict_names
                && !boundary_path_matches_package_identity(&normalized, package, blueprint)
            {
                violations.push(boundary_change_json(
                    raw,
                    &normalized,
                    Some(&prefix),
                    "strict_name_mismatch",
                ));
            } else {
                allowed_changes.push(boundary_change_json(
                    raw,
                    &normalized,
                    Some(&prefix),
                    "allowed",
                ));
            }
        } else {
            violations.push(boundary_change_json(
                raw,
                &normalized,
                None,
                "prefix_not_allowed",
            ));
        }
    }
    let ok = violations.is_empty();
    let next_commands = vec![
        format!(
            "hoi4skill impact {root} --changed <file> --output .hoi4skill/impact_{}.json",
            package.id
        ),
        format!(
            "hoi4skill validate {root} --changed-only --changed <file> --strict-code-index --output .hoi4skill/validation_{}.json",
            package.id
        ),
        format!(
            "hoi4skill work-package-status --mod-root {root} --package {} --output .hoi4skill/status_{}.json",
            package.id, package.id
        ),
    ];
    let violation_count = violations.len();
    let json = format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": {},\n  \"strict_names\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package\": {{\n    \"id\": {},\n    \"kind\": {},\n    \"title\": {}\n  }},\n  \"changed_count\": {},\n  \"allowed_count\": {},\n  \"violation_count\": {},\n  \"allowed_prefixes\": {},\n  \"identity_terms\": {},\n  \"allowed_changes\": [\n{}\n  ],\n  \"violations\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_condition\": {}\n}}\n",
        json_bool(ok),
        json_bool(strict_names),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&package.id),
        json_str(&package.kind),
        json_str(&package.title),
        changed.len(),
        allowed_changes.len(),
        violation_count,
        json_array(&allowed_prefixes),
        json_array(&work_package_identity_terms(package, blueprint)),
        allowed_changes.join(",\n"),
        violations.join(",\n"),
        json_array(&next_commands),
        json_str("Do not continue package generation until every changed file is inside the package boundary or the blueprint/user request explicitly expands the edit surface."),
    );
    WorkPackageBoundaryReport {
        json,
        ok,
        violation_count,
    }
}

pub(super) fn boundary_change_json(
    raw: &str,
    normalized: &str,
    allowed_by: Option<&str>,
    reason: &str,
) -> String {
    format!(
        "    {{\"path\": {}, \"normalized\": {}, \"allowed_by\": {}, \"reason\": {}}}",
        json_str(raw),
        json_str(normalized),
        json_optional_str(allowed_by),
        json_str(reason)
    )
}

pub(super) fn work_package_boundary_allowed_prefixes(package: &WorkPackage) -> Vec<String> {
    let mut prefixes = package
        .allowed_paths
        .iter()
        .map(|path| normalize_boundary_slashes(path))
        .collect::<Vec<_>>();
    prefixes.extend([
        format!(".hoi4skill/work_packages/{}.md", package.id),
        format!(".hoi4skill/plan_{}.json", package.id),
        format!(".hoi4skill/assets_{}.md", package.id),
        format!(".hoi4skill/context_{}.md", package.id),
        format!(".hoi4skill/validation_{}.json", package.id),
    ]);
    prefixes.sort();
    prefixes.dedup();
    prefixes
}

pub(super) fn normalize_boundary_path(raw: &str, mod_root: Option<&Path>) -> String {
    let mut path = normalize_boundary_slashes(raw.trim());
    if let Some(root) = mod_root {
        let root = normalize_boundary_slashes(&root.display().to_string());
        let root = root.trim_end_matches('/');
        if path == root {
            path.clear();
        } else if let Some(rest) = path.strip_prefix(&format!("{root}/")) {
            path = rest.to_string();
        }
    }
    while let Some(rest) = path.strip_prefix("./") {
        path = rest.to_string();
    }
    path.trim_start_matches('/').to_string()
}

pub(super) fn normalize_boundary_slashes(raw: &str) -> String {
    raw.replace('\\', "/")
}

pub(super) fn boundary_path_matches_prefix(path: &str, prefix: &str) -> bool {
    path == prefix || path.starts_with(&format!("{}/", prefix.trim_end_matches('/')))
}

pub(super) fn boundary_path_matches_package_identity(
    path: &str,
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
) -> bool {
    if path.starts_with(".hoi4skill/") {
        return path.contains(&package.id);
    }
    work_package_identity_terms(package, blueprint)
        .iter()
        .any(|term| boundary_path_contains_term(path, term))
}

pub(super) fn work_package_identity_terms(
    package: &WorkPackage,
    blueprint: &LargeModBlueprint,
) -> Vec<String> {
    let mut terms = vec![
        package.id.clone(),
        package_token(package),
        package_namespace(package, blueprint),
    ];
    if let Some(tag) = package_tag(package) {
        if !tag.contains('<') {
            terms.push(tag);
        }
    }
    terms.retain(|term| !term.trim().is_empty());
    terms.sort();
    terms.dedup();
    terms
}

pub(super) fn boundary_path_contains_term(path: &str, term: &str) -> bool {
    let path = path.to_ascii_lowercase();
    let term = term.to_ascii_lowercase();
    let normalized_path = normalize_boundary_identity_text(&path);
    let normalized_term = normalize_boundary_identity_text(&term);
    normalized_path
        .split('_')
        .any(|part| part == normalized_term)
        || normalized_path.contains(&format!("_{normalized_term}_"))
        || normalized_path.starts_with(&format!("{normalized_term}_"))
        || normalized_path.ends_with(&format!("_{normalized_term}"))
}

pub(super) fn normalize_boundary_identity_text(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch == '\\' || ch == '/' || ch == '.' || ch == '-' {
                '_'
            } else {
                ch
            }
        })
        .collect()
}

pub(super) fn large_mod_ci_plan_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    game_root: Option<&str>,
    strict_names: bool,
) -> String {
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let game_root = game_root.unwrap_or("<game-root>");
    let strict_flag = if strict_names { " --strict-names" } else { "" };
    let global_commands = vec![
        format!("hoi4skill build-mod-index {root} --output .hoi4skill/mod_index.json"),
        format!(
            "hoi4skill large-mod-ownership-map --mod-root {root} --output .hoi4skill/ownership_map.json"
        ),
        format!(
            "hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"
        ),
        format!(
            "hoi4skill large-mod-milestone-plan --mod-root {root} --output .hoi4skill/milestone_plan.json"
        ),
        format!(
            "hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"
        ),
        format!("hoi4skill loc-audit {root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {root} --output .hoi4skill/gfx_audit.json"),
        format!("hoi4skill logic-audit {root} --output .hoi4skill/logic_audit.json"),
        format!(
            "hoi4skill analyze-error-log --input <error.log> --mod-root {root} --output .hoi4skill/error_log_report.json"
        ),
    ];
    let package_json = packages
        .iter()
        .map(|package| {
            let commands = vec![
                format!(
                    "hoi4skill work-package-authoring-pack --mod-root {root} --package {} --output-dir .hoi4skill/authoring/{} --output .hoi4skill/authoring/{}/manifest.json",
                    package.id, package.id, package.id
                ),
                format!(
                    "hoi4skill work-package-start-brief --mod-root {root} --package {} --output .hoi4skill/start_{}.md",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill check-work-package-boundary --mod-root {root} --package {} --changed-file .hoi4skill/changed_{}.txt{strict_flag} --fail-on-violation --output .hoi4skill/boundary_{}.json",
                    package.id, package.id, package.id
                ),
                format!(
                    "hoi4skill generate-work-package --mod-root {root} --package {} --dry-run --output .hoi4skill/plan_{}.json",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill asset-pack-plan --mod-root {root} --package {} --output .hoi4skill/assets_{}.md",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill work-package-status --mod-root {root} --package {} --output .hoi4skill/status_{}.json",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill work-package-handoff --mod-root {root} --package {} --output .hoi4skill/handoff_{}.md",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill work-package-review-checklist --mod-root {root} --package {} --output .hoi4skill/review_checklist_{}.md",
                    package.id, package.id
                ),
                format!(
                    "hoi4skill work-package-merge-gate --mod-root {root} --package {} --output .hoi4skill/merge_gate_{}.json",
                    package.id, package.id
                ),
            ];
            format!(
                "{{\n      \"id\": {},\n      \"kind\": {},\n      \"title\": {},\n      \"identity_terms\": {},\n      \"commands\": {}\n    }}",
                json_str(&package.id),
                json_str(&package.kind),
                json_str(&package.title),
                json_array(&work_package_identity_terms(package, blueprint)),
                json_array(&commands),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let final_commands = vec![
        format!(
            "hoi4skill validate {root} --game-root {game_root} --strict-code-index --output .hoi4skill/validation.json"
        ),
        format!("hoi4skill work-package-status --mod-root {root} --output .hoi4skill/work_package_status.json"),
        format!("hoi4skill work-package-readiness --mod-root {root} --output .hoi4skill/readiness.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill work-package-merge-gates --mod-root {root} --output-dir .hoi4skill/merge_gates --output .hoi4skill/merge_gates/manifest.json"),
        format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-production-snapshot --mod-root {root} --output .hoi4skill/production_snapshot.json"),
        format!("hoi4skill large-mod-production-brief --mod-root {root} --output .hoi4skill/production_brief.md"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_ci_plan.v1\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"blueprint\": {},\n  \"strict_names\": {},\n  \"package_count\": {},\n  \"global_commands\": {},\n  \"package_gates\": [\n{}\n  ],\n  \"final_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(game_root),
        json_str(&blueprint_path.display().to_string()),
        json_bool(strict_names),
        packages.len(),
        json_array(&global_commands),
        package_json,
        json_array(&final_commands),
        json_array(&large_mod_ci_stop_conditions()),
    )
}

pub(super) fn large_mod_ci_stop_conditions() -> Vec<String> {
    vec![
        "Do not merge a package with boundary violations.".to_string(),
        "Do not treat a status report with needs_review as releasable.".to_string(),
        "Do not skip strict-code-index validation for final generated content.".to_string(),
        "Do not create country tags, history, map data, GUI, technologies, or characters unless the literal user request authorizes them.".to_string(),
    ]
}

pub(super) fn large_mod_release_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: Option<&Path>,
    reports: &[PathBuf],
) -> Result<String, String> {
    let report_statuses = reports
        .iter()
        .map(|path| read_work_package_report_status(path))
        .collect::<Result<Vec<_>, _>>()?;
    let required_reports = large_mod_required_release_reports();
    let missing_required_reports = large_mod_missing_release_reports(mod_root, &required_reports);
    let blocking_reports = report_statuses
        .iter()
        .filter(|report| report.status == "needs_review")
        .collect::<Vec<_>>();
    let releasable = missing_required_reports.is_empty() && blocking_reports.is_empty();
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let report_json = report_statuses
        .iter()
        .map(|report| {
            format!(
                "{{\n      \"path\": {},\n      \"schema\": {},\n      \"status\": {},\n      \"summary\": {}\n    }}",
                json_str(&report.path.display().to_string()),
                json_optional_str(report.schema.as_deref()),
                json_str(&report.status),
                json_array(&report.summary),
            )
        })
        .collect::<Vec<_>>()
        .join(",\n");
    let blocking_json = blocking_reports
        .iter()
        .map(|report| report.path.display().to_string())
        .collect::<Vec<_>>();
    let next_commands = vec![
        format!("hoi4skill large-mod-ci-plan --mod-root {root} --output .hoi4skill/ci_plan.json"),
        format!("hoi4skill resolve-mod-dependencies {root} --output .hoi4skill/mod_dependencies.json"),
        format!("hoi4skill mod-knowledge {root} --output .hoi4skill/mod_knowledge.json"),
        format!("hoi4skill large-mod-ownership-map --mod-root {root} --output .hoi4skill/ownership_map.json"),
        format!("hoi4skill large-mod-dependency-graph --mod-root {root} --output .hoi4skill/dependency_graph.json"),
        format!("hoi4skill prepare-edit-context --input <request-or-workbook> --mod-root {root} --tag <TAG> --prefix <prefix> --game-root <HOI4 root> --output .hoi4skill/edit_context.md"),
        format!("hoi4skill large-mod-milestone-plan --mod-root {root} --output .hoi4skill/milestone_plan.json"),
        format!("hoi4skill large-mod-execution-queue --mod-root {root} --output .hoi4skill/execution_queue.json"),
        format!("hoi4skill work-package-status --mod-root {root} --output .hoi4skill/work_package_status.json"),
        format!("hoi4skill work-package-readiness --mod-root {root} --output .hoi4skill/readiness.json"),
        format!("hoi4skill check-text-alignment --mod-root {root} --input <request-or-workbook> --output .hoi4skill/text_alignment.json"),
        format!("hoi4skill validate {root} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json"),
        format!("hoi4skill analyze-error-log --input <error.log> --mod-root {root} --output .hoi4skill/error_log_report.json"),
        format!("hoi4skill large-mod-dispatch-gate --mod-root {root} --output .hoi4skill/dispatch_gate.json"),
        format!("hoi4skill large-mod-merge-gate --mod-root {root} --output .hoi4skill/merge_gate.json"),
        format!("hoi4skill large-mod-regression-gate --mod-root {root} --output .hoi4skill/regression_gate.json"),
        format!("hoi4skill large-mod-regression-brief --mod-root {root} --output .hoi4skill/regression_brief.md"),
        format!("hoi4skill large-mod-playtest-gate --mod-root {root} --output .hoi4skill/playtest_gate.json"),
        format!("hoi4skill large-mod-release-gate --mod-root {root} --output .hoi4skill/release_gate.json"),
        format!("hoi4skill large-mod-next-actions --mod-root {root} --output .hoi4skill/next_actions.json"),
        format!("hoi4skill large-mod-risk-register --mod-root {root} --output .hoi4skill/risk_register.json"),
        format!("hoi4skill large-mod-dashboard --mod-root {root} --output .hoi4skill/dashboard.md"),
        format!("hoi4skill large-mod-production-snapshot --mod-root {root} --output .hoi4skill/production_snapshot.json"),
        format!("hoi4skill large-mod-production-brief --mod-root {root} --output .hoi4skill/production_brief.md"),
        format!("hoi4skill large-mod-evidence-pack --mod-root {root} --output .hoi4skill/evidence_pack.json"),
        format!("hoi4skill large-mod-review-brief --mod-root {root} --output .hoi4skill/review_brief.md"),
        format!("hoi4skill large-mod-release-bundle --mod-root {root} --output .hoi4skill/release_bundle.json"),
        format!("hoi4skill large-mod-release-brief --mod-root {root} --output .hoi4skill/release_brief.md"),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_release_gate.v1\",\n  \"releasable\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"report_count\": {},\n  \"blocking_count\": {},\n  \"missing_required_reports\": {},\n  \"blocking_reports\": {},\n  \"reports\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(releasable),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        report_statuses.len(),
        blocking_reports.len(),
        json_array(&missing_required_reports),
        json_array(&blocking_json),
        report_json,
        json_array(&next_commands),
        json_array(&large_mod_release_stop_conditions()),
    ))
}

pub(super) fn large_mod_required_release_reports() -> Vec<String> {
    vec![
        "mod_index.json".to_string(),
        "ai_context_contract.json".to_string(),
        "ownership_map.json".to_string(),
        "dependency_graph.json".to_string(),
        "loc_audit.json".to_string(),
        "text_alignment.json".to_string(),
        "gfx_audit.json".to_string(),
        "logic_audit.json".to_string(),
        "validation.json".to_string(),
        "error_log_report.json".to_string(),
        "merge_gate.json".to_string(),
        "regression_gate.json".to_string(),
        "playtest_gate.json".to_string(),
        "capability_audit.json".to_string(),
        "content_audit.json".to_string(),
        "work_package_status.json".to_string(),
        "readiness.json".to_string(),
    ]
}

pub(super) fn large_mod_missing_release_reports(
    mod_root: Option<&Path>,
    required_reports: &[String],
) -> Vec<String> {
    let Some(root) = mod_root else {
        return required_reports.to_vec();
    };
    let mut missing = required_reports
        .iter()
        .filter(|name| !root.join(".hoi4skill").join(name).exists())
        .cloned()
        .collect::<Vec<_>>();
    if mod_declares_dependencies(root) {
        let dependency_report_exists = [
            "mod_dependencies.json",
            "dependency_resolution.json",
            "resolved_dependencies.json",
        ]
        .iter()
        .any(|name| root.join(".hoi4skill").join(name).exists());
        if !dependency_report_exists {
            missing.push("mod_dependencies.json".to_string());
        }
        let knowledge_report_exists = ["mod_knowledge.json", "knowledge_base.json"]
            .iter()
            .any(|name| root.join(".hoi4skill").join(name).exists());
        if !knowledge_report_exists {
            missing.push("mod_knowledge.json".to_string());
        }
    }
    missing
}

pub(super) fn mod_declares_dependencies(root: &Path) -> bool {
    let descriptor = root.join("descriptor.mod");
    descriptor
        .exists()
        .then(|| read_utf8_lossy(&descriptor).ok())
        .flatten()
        .is_some_and(|text| !descriptor_list_values(&text, "dependencies").is_empty())
}

pub(super) fn large_mod_release_stop_conditions() -> Vec<String> {
    vec![
        "Do not release while any required report is missing.".to_string(),
        "Do not release while any report has needs_review or blocked status.".to_string(),
        "Do not release while any AI intent/report has final_code_allowed=false or can_apply=false."
            .to_string(),
        "Do not release without ai_context_contract.json proving the AI saw a verified write boundary."
            .to_string(),
        "Do not release while any work-package boundary report contains violations.".to_string(),
        "Do not release until merge_gate proves every package is mergeable.".to_string(),
        "Do not release until regression_gate reports regression_passed=true.".to_string(),
        "Do not release until playtest_gate reports every package playtest as complete.".to_string(),
        "Do not release until content_audit.json proves every package has national focus, event chain, decision, national-spirit, dynamic-modifier, and localisation output in final mod files.".to_string(),
        "Do not release until error_log_report.json proves a clean game launch/runtime log for this mod.".to_string(),
        "Do not release without final strict-code-index validation against the local game/dependency codebase.".to_string(),
        "Do not release a dependency-backed submod until mod_dependencies.json resolves every descriptor dependency.".to_string(),
    ]
}

pub(super) fn read_work_package_report_status(
    path: &Path,
) -> Result<WorkPackageReportStatus, String> {
    let text = read_utf8_lossy(path)?;
    let schema = status_json_string_field(&text, "schema");
    let mut summary = Vec::new();
    if let Some(schema) = &schema {
        summary.push(format!("schema={schema}"));
    }
    if let Some(shape_error) = status_json_shape_error(&text) {
        summary.push(shape_error);
        return Ok(WorkPackageReportStatus {
            path: path.to_path_buf(),
            schema,
            status: "needs_review".to_string(),
            summary,
        });
    }
    if schema.is_none() {
        summary.push("schema=missing".to_string());
        return Ok(WorkPackageReportStatus {
            path: path.to_path_buf(),
            schema,
            status: "needs_review".to_string(),
            summary,
        });
    }
    if let Some(schema_value) = &schema {
        if !schema_value.starts_with("hoi4skill.") {
            summary.push("schema=invalid".to_string());
            return Ok(WorkPackageReportStatus {
                path: path.to_path_buf(),
                schema,
                status: "needs_review".to_string(),
                summary,
            });
        }
    }
    if let Some(schema_value) = &schema {
        let expected_schemas = expected_work_package_report_schemas(path);
        if !expected_schemas.is_empty()
            && !expected_schemas
                .iter()
                .any(|expected| *expected == schema_value)
        {
            summary.push(format!(
                "schema_mismatch=expected:{}",
                expected_schemas.join("|")
            ));
            return Ok(WorkPackageReportStatus {
                path: path.to_path_buf(),
                schema,
                status: "needs_review".to_string(),
                summary,
            });
        }
    }
    if large_mod_is_final_validation_report(path) {
        let mut validation_evidence_missing = false;
        if schema.as_deref() != Some("hoi4skill.validation_report.v1") {
            summary
                .push("final_validation_schema=must_be_hoi4skill.validation_report.v1".to_string());
            validation_evidence_missing = true;
        }
        if !status_json_bool_field_has_value(&text, "strict_code_index", true) {
            summary.push("strict_code_index=missing_or_false".to_string());
            validation_evidence_missing = true;
        }
        if status_json_string_field(&text, "game_root").is_none() {
            summary.push("game_root=missing".to_string());
            validation_evidence_missing = true;
        }
        if validation_evidence_missing {
            return Ok(WorkPackageReportStatus {
                path: path.to_path_buf(),
                schema,
                status: "needs_review".to_string(),
                summary,
            });
        }
    }
    if large_mod_is_ai_context_contract_report(path) {
        let mut context_contract_invalid = false;
        if status_json_bool_field_has_value(&text, "strict_code_index", false) {
            summary.push("strict_code_index=false".to_string());
            context_contract_invalid = true;
        } else if !status_json_bool_field_has_value(&text, "strict_code_index", true) {
            summary.push("strict_code_index=missing".to_string());
            context_contract_invalid = true;
        }
        if status_json_bool_field_has_value(&text, "final_code_allowed_by_context", false) {
            summary.push("final_code_allowed_by_context=false".to_string());
            context_contract_invalid = true;
        } else if !status_json_bool_field_has_value(&text, "final_code_allowed_by_context", true) {
            summary.push("final_code_allowed_by_context=missing".to_string());
            context_contract_invalid = true;
        }
        if status_json_string_field(&text, "write_gate_status").as_deref()
            != Some("READY_FOR_NARROW_WRITE")
        {
            summary.push("write_gate_status=not_READY_FOR_NARROW_WRITE".to_string());
            context_contract_invalid = true;
        }
        if !status_json_array_has_items(&text, "allowed_edit_surface") {
            summary.push("allowed_edit_surface=empty_or_missing".to_string());
            context_contract_invalid = true;
        }
        if !status_json_array_has_items(&text, "verification_steps") {
            summary.push("verification_steps=empty_or_missing".to_string());
            context_contract_invalid = true;
        }
        for key in ["unknown_facts", "blocked_until_verified"] {
            if status_json_array_has_items(&text, key) {
                summary.push(format!("{key}=nonempty"));
                context_contract_invalid = true;
            }
        }
        if context_contract_invalid {
            return Ok(WorkPackageReportStatus {
                path: path.to_path_buf(),
                schema,
                status: "needs_review".to_string(),
                summary,
            });
        }
    }
    if large_mod_runtime_evidence_blocks_release(schema.as_deref(), &text, &mut summary) {
        return Ok(WorkPackageReportStatus {
            path: path.to_path_buf(),
            schema,
            status: "needs_review".to_string(),
            summary,
        });
    }
    if large_mod_required_release_report_lacks_decisive_evidence(path, &text, &mut summary) {
        return Ok(WorkPackageReportStatus {
            path: path.to_path_buf(),
            schema,
            status: "needs_review".to_string(),
            summary,
        });
    }
    let status = if report_json_needs_review(&text, &mut summary) {
        "needs_review"
    } else {
        "ok"
    };
    if summary.is_empty() {
        summary.push("no known issue counters found".to_string());
    }
    Ok(WorkPackageReportStatus {
        path: path.to_path_buf(),
        schema,
        status: status.to_string(),
        summary,
    })
}

pub(super) fn large_mod_is_final_validation_report(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name == "validation.json")
}

pub(super) fn large_mod_is_ai_context_contract_report(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| matches!(name, "ai_context_contract.json" | "context_contract.json"))
}

pub(super) fn large_mod_runtime_evidence_blocks_release(
    schema: Option<&str>,
    text: &str,
    summary: &mut Vec<String>,
) -> bool {
    if schema != Some("hoi4skill.runtime_evidence_gate.v1") {
        return false;
    }
    let mut blocks = false;
    match status_json_string_field(text, "status").as_deref() {
        Some("runtime_evidence_ready") => {}
        Some(status) => {
            summary.push(format!("runtime_evidence_status={status}"));
            blocks = true;
        }
        None => {
            summary.push("runtime_evidence_status=missing".to_string());
            blocks = true;
        }
    }
    if status_json_bool_field_has_value(text, "route_prewrite_only", true) {
        summary.push("route_prewrite_only=true".to_string());
        blocks = true;
    }
    blocks
}

pub(super) fn large_mod_required_release_report_lacks_decisive_evidence(
    path: &Path,
    text: &str,
    summary: &mut Vec<String>,
) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let mut missing = Vec::new();
    match name {
        "dependency_graph.json" => {
            require_json_i64_zero(text, "cycle_count", &mut missing);
        }
        "loc_audit.json" => {
            require_json_i64_zero(text, "missing_count", &mut missing);
        }
        "text_alignment.json" => {
            require_json_bool_true(text, "ok", &mut missing);
            require_json_i64_zero(text, "missing_count", &mut missing);
        }
        "gfx_audit.json" => {
            require_json_i64_zero(text, "missing_sprites_count", &mut missing);
        }
        "logic_audit.json" => {
            require_json_i64_zero(text, "issue_count", &mut missing);
        }
        "error_log_report.json" => {
            if status_json_i64_field(text, "diagnostics_effective").is_none()
                && status_json_i64_field(text, "new_error_count").is_none()
            {
                missing.push("diagnostics_effective_or_new_error_count=missing".to_string());
            }
        }
        "merge_gate.json" => {
            require_json_bool_true(text, "mergeable", &mut missing);
            require_json_i64_zero(text, "blocking_count", &mut missing);
        }
        "regression_gate.json" => {
            require_json_bool_true(text, "regression_passed", &mut missing);
            require_json_i64_zero(text, "blocking_count", &mut missing);
        }
        "playtest_gate.json" => {
            require_json_bool_true(text, "playtest_complete", &mut missing);
            require_json_i64_zero(text, "missing_report_count", &mut missing);
            require_json_i64_zero(text, "needs_review_count", &mut missing);
            require_json_i64_zero(text, "blocked_package_count", &mut missing);
        }
        "capability_audit.json" => {
            require_json_bool_true(text, "production_ready", &mut missing);
            require_json_i64_zero(text, "blocking_count", &mut missing);
            require_json_i64_positive(text, "selected_package_count", &mut missing);
            require_json_i64_fields_equal(
                text,
                "selected_package_count",
                "toolchain_ready_count",
                &mut missing,
            );
            require_json_i64_fields_equal(
                text,
                "selected_package_count",
                "production_ready_count",
                &mut missing,
            );
            require_json_array_contains_all(
                text,
                "required_content_lanes",
                &large_mod_content_family_ids(),
                &mut missing,
            );
        }
        "content_audit.json" => {
            require_json_bool_true(text, "content_ready", &mut missing);
            require_json_i64_zero(text, "blocking_count", &mut missing);
            require_json_i64_positive(text, "selected_package_count", &mut missing);
            require_json_i64_fields_equal(
                text,
                "selected_package_count",
                "content_ready_count",
                &mut missing,
            );
            require_json_array_contains_all(
                text,
                "required_content_families",
                &large_mod_content_family_ids(),
                &mut missing,
            );
        }
        "readiness.json" => {
            require_json_i64_zero(text, "blocked_count", &mut missing);
            require_json_i64_zero(text, "missing_package_count", &mut missing);
        }
        _ => {}
    }
    if missing.is_empty() {
        false
    } else {
        summary.extend(missing);
        true
    }
}

pub(super) fn require_json_bool_true(text: &str, key: &str, missing: &mut Vec<String>) {
    if !status_json_bool_field_has_value(text, key, true) {
        missing.push(format!("{key}=missing_or_false"));
    }
}

pub(super) fn require_json_i64_zero(text: &str, key: &str, missing: &mut Vec<String>) {
    match status_json_i64_field(text, key) {
        Some(0) => {}
        Some(value) => missing.push(format!("{key}={value}")),
        None => missing.push(format!("{key}=missing_or_nonzero")),
    }
}

pub(super) fn require_json_i64_positive(text: &str, key: &str, missing: &mut Vec<String>) {
    match status_json_i64_field(text, key) {
        Some(value) if value > 0 => {}
        Some(value) => missing.push(format!("{key}={value}")),
        None => missing.push(format!("{key}=missing_or_nonpositive")),
    }
}

pub(super) fn require_json_i64_fields_equal(
    text: &str,
    left: &str,
    right: &str,
    missing: &mut Vec<String>,
) {
    match (
        status_json_i64_field(text, left),
        status_json_i64_field(text, right),
    ) {
        (Some(left_value), Some(right_value)) if left_value == right_value => {}
        (Some(left_value), Some(right_value)) => {
            missing.push(format!("{left}!={right}:{left_value}!={right_value}"));
        }
        (None, _) => missing.push(format!("{left}=missing")),
        (_, None) => missing.push(format!("{right}=missing")),
    }
}

pub(super) fn require_json_array_contains_all(
    text: &str,
    key: &str,
    required: &[String],
    missing: &mut Vec<String>,
) {
    let values = status_json_string_array_values(text, key);
    for required_value in required {
        if !values.iter().any(|value| value == required_value) {
            missing.push(format!("{key}_missing={required_value}"));
        }
    }
}

pub(super) fn expected_work_package_report_schemas(path: &Path) -> Vec<&'static str> {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return Vec::new();
    };
    match name {
        "mod_index.json" => vec!["hoi4skill.mod_index.v1"],
        "dependency_graph.json" => vec!["hoi4skill.large_mod_dependency_graph.v1"],
        "mod_dependencies.json" | "dependency_resolution.json" | "resolved_dependencies.json" => {
            vec!["hoi4skill.mod_dependencies.v1"]
        }
        "mod_knowledge.json" | "knowledge_base.json" => vec!["hoi4skill.mod_knowledge.v1"],
        "ownership_map.json" => vec!["hoi4skill.large_mod_ownership_map.v1"],
        "loc_audit.json" => vec!["hoi4skill.loc_audit.v1"],
        "text_alignment.json" => vec!["hoi4skill.text_alignment.v1"],
        "loc_sync.json" => vec!["hoi4skill.loc_sync_report.v1"],
        "loc_token_check.json" | "localisation_token_check.json" => {
            vec!["hoi4skill.localisation_token_check.v1"]
        }
        "translation_apply.json" => vec!["hoi4skill.localisation_translate.apply.v1"],
        "ai_repair_context.json" | "validation_repair_context.json" | "repair_context.json" => {
            vec!["hoi4skill.validation_repair_context.v1"]
        }
        "ai_context_contract.json" | "context_contract.json" => {
            vec!["hoi4skill.ai_context_contract.v1"]
        }
        "placeholder_plan.json" | "author_placeholder_plan.json" => {
            vec!["hoi4skill.author_placeholder_plan.v1"]
        }
        "gfx_register.json"
        | "gfx_registration.json"
        | "gfx_report.json"
        | "register_gfx_icons.json" => vec!["hoi4skill.gfx_registration.v1"],
        "intent.json" | "intent_compile.json" | "compile_intent.json" => {
            vec!["hoi4skill.intent_compile.v1"]
        }
        "dynamic_modifier_change_plan.json" => {
            vec!["hoi4skill.dynamic_modifier_change_plan.v1"]
        }
        "ingest_report.json" => vec!["hoi4skill.work_package_request_ingest.v1"],
        "event_cards.json" => vec!["hoi4skill.event_cards.v1"],
        "feature_cards.json" => vec!["hoi4skill.feature_cards.v1"],
        "focus_layout.json" => vec!["hoi4skill.focus_layout.v1"],
        "apply_focus_layout.json" => vec!["hoi4skill.focus_layout_apply.v1"],
        "apply_event_cards.json" => vec!["hoi4skill.event_cards_apply.v1"],
        "apply_feature_cards.json" => vec!["hoi4skill.feature_cards_apply.v1"],
        "ai_output_insurance.json" => vec!["hoi4skill.ai_output_insurance.v1"],
        "repair_bundle.json" => vec!["hoi4skill.ai_repair_bundle.v1"],
        "execution_report.json" => vec!["hoi4skill.work_package_run_execution.v1"],
        "gfx_audit.json" => vec!["hoi4skill.gfx_audit.v1"],
        "logic_audit.json" => vec!["hoi4skill.logic_audit.v1"],
        "error_log_report.json" => vec!["hoi4skill.error_log_report.v1"],
        "runtime_evidence.json" | "runtime_evidence_gate.json" => {
            vec!["hoi4skill.runtime_evidence_gate.v1"]
        }
        "boundary.json" => vec!["hoi4skill.work_package_boundary.v1"],
        "validation.json" => vec!["hoi4skill.validation.v1", "hoi4skill.validation_report.v1"],
        "ci_plan.json" => vec!["hoi4skill.large_mod_ci_plan.v1"],
        "dispatch_gate.json" => vec!["hoi4skill.large_mod_dispatch_gate.v1"],
        "review_queue.json" => vec!["hoi4skill.large_mod_review_queue.v1"],
        "risk_register.json" => vec!["hoi4skill.large_mod_risk_register.v1"],
        "evidence_pack.json" => vec!["hoi4skill.large_mod_evidence_pack.v1"],
        "next_actions.json" => vec!["hoi4skill.large_mod_next_actions.v1"],
        "repair_cycle.json" => vec!["hoi4skill.large_mod_repair_cycle.v1"],
        "sample_acceptance.json" => vec!["hoi4skill.large_mod_sample_acceptance.v1"],
        "production_snapshot.json" => vec!["hoi4skill.large_mod_production_snapshot.v1"],
        "regression_plan.json" => vec!["hoi4skill.large_mod_regression_plan.v1"],
        "regression_gate.json" => vec!["hoi4skill.large_mod_regression_gate.v1"],
        "playtest_plan.json" => vec!["hoi4skill.large_mod_playtest_plan.v1"],
        "playtest_gate.json" => vec!["hoi4skill.large_mod_playtest_gate.v1"],
        "capability_audit.json" => vec!["hoi4skill.large_mod_capability_audit.v1"],
        "content_audit.json" => vec!["hoi4skill.large_mod_content_audit.v1"],
        "work_package_status.json" => vec!["hoi4skill.work_package_status.v1"],
        "readiness.json" => vec!["hoi4skill.work_package_readiness.v1"],
        "merge_gate.json" => vec![
            "hoi4skill.work_package_merge_gate.v1",
            "hoi4skill.large_mod_merge_gate.v1",
        ],
        "release_gate.json" => vec!["hoi4skill.large_mod_release_gate.v1"],
        "manifest.json"
            if path
                .parent()
                .and_then(|parent| parent.file_name())
                .and_then(|name| name.to_str())
                == Some("merge_gates") =>
        {
            vec!["hoi4skill.work_package_merge_gates.v1"]
        }
        _ if name.starts_with("plan_") => vec!["hoi4skill.generate_work_package_plan.v1"],
        _ if name.starts_with("author_intent_") => vec![
            "hoi4skill.author_intent_plan.v1",
            "hoi4skill.focus_intent_apply.v1",
            "hoi4skill.decision_intent_apply.v1",
            "hoi4skill.event_intent_apply.v1",
        ],
        _ if name.starts_with("apply_focus_") => vec!["hoi4skill.focus_layout_apply.v1"],
        _ if name.starts_with("apply_events_") => vec!["hoi4skill.event_cards_apply.v1"],
        _ if name.starts_with("apply_features_") => vec!["hoi4skill.feature_cards_apply.v1"],
        _ if name.starts_with("compile_intent_") => vec!["hoi4skill.intent_compile.v1"],
        _ if name.starts_with("ingest_") => vec!["hoi4skill.work_package_request_ingest.v1"],
        _ if name.starts_with("dynamic_modifier_change_plan_") => {
            vec!["hoi4skill.dynamic_modifier_change_plan.v1"]
        }
        _ if name.starts_with("event_cards_") => vec!["hoi4skill.event_cards.v1"],
        _ if name.starts_with("feature_cards_") => vec!["hoi4skill.feature_cards.v1"],
        _ if name.starts_with("focus_layout_") => vec!["hoi4skill.focus_layout.v1"],
        _ if name.starts_with("placeholder_plan_")
            || name.starts_with("author_placeholder_plan_") =>
        {
            vec!["hoi4skill.author_placeholder_plan.v1"]
        }
        _ if name.starts_with("translation_apply_") => {
            vec!["hoi4skill.localisation_translate.apply.v1"]
        }
        _ if name.starts_with("boundary_") => vec!["hoi4skill.work_package_boundary.v1"],
        _ if name.starts_with("status_") => vec!["hoi4skill.work_package_status.v1"],
        _ if is_gfx_registration_report_name(name) => vec!["hoi4skill.gfx_registration.v1"],
        _ if name.starts_with("validation_") => {
            vec!["hoi4skill.validation.v1", "hoi4skill.validation_report.v1"]
        }
        _ if name.starts_with("playtest_") => vec!["hoi4skill.playtest_report.v1"],
        _ if name.starts_with("capability_") => vec!["hoi4skill.large_mod_capability_audit.v1"],
        _ if name.starts_with("content_") => vec!["hoi4skill.large_mod_content_audit.v1"],
        _ if name.starts_with("ai_output_insurance_") => vec!["hoi4skill.ai_output_insurance.v1"],
        _ if name.starts_with("sample_acceptance_") => {
            vec!["hoi4skill.large_mod_sample_acceptance.v1"]
        }
        _ if name.starts_with("merge_gate_") => vec!["hoi4skill.work_package_merge_gate.v1"],
        _ => Vec::new(),
    }
}

pub(super) fn is_gfx_registration_report_name(name: &str) -> bool {
    matches!(
        name,
        "gfx_register.json"
            | "gfx_registration.json"
            | "gfx_report.json"
            | "register_gfx_icons.json"
    ) || name.starts_with("gfx_register_")
        || name.starts_with("gfx_registration_")
        || name.starts_with("register_gfx_")
}

pub(crate) fn report_json_needs_review(text: &str, summary: &mut Vec<String>) -> bool {
    let mut needs_review = false;
    for value in status_json_string_field_values(text, "status") {
        if matches!(
            value.as_str(),
            "needs_review"
                | "blocked"
                | "skipped"
                | "draft"
                | "needs_input"
                | "warnings"
                | "warning"
                | "errors"
                | "error"
                | "failed"
                | "fail"
                | "needs_repair"
                | "missing"
                | "ambiguous"
                | "unresolved"
                | "question_required"
                | "questions_required"
                | "repair_prompt_ready"
        ) {
            let item = format!("status={value}");
            if !summary.iter().any(|existing| existing == &item) {
                summary.push(item);
            }
            needs_review = true;
        }
    }
    for key in [
        "final_code_allowed",
        "final_code_allowed_by_context",
        "can_apply",
        "ok",
        "validation_ok",
        "playtest_complete",
        "regression_passed",
        "release_candidate",
        "releasable",
        "healthy",
        "ready_to_execute",
        "dispatchable",
        "mergeable",
    ] {
        if status_json_bool_field_has_value(text, key, false) {
            let item = format!("{key}=false");
            if !summary.iter().any(|existing| existing == &item) {
                summary.push(item);
            }
            needs_review = true;
        }
    }
    for key in [
        "effective_errors",
        "effective_warnings",
        "error_count",
        "warning_count",
        "errors",
        "warnings",
        "finding_count",
        "diagnostics_effective",
        "issue_count",
        "event_chain_blocking_review_count",
        "event_chain_unresolved_edge_count",
        "event_chain_ambiguous_edge_count",
        "feature_blocking_safety_count",
        "focus_blocking_safety_count",
        "missing_count",
        "orphan_count",
        "duplicate_count",
        "token_issue_count",
        "missing_report_count",
        "missing_textures_count",
        "missing_sprites_count",
        "needs_review_count",
        "orphan_sprites_count",
        "unregistered_images_count",
        "missing_in_to_count",
        "token_mismatch_count",
        "mismatch_count",
        "missing_translation_count",
        "extra_translation_count",
        "duplicate_from_count",
        "duplicate_to_count",
        "violation_count",
        "blocked_count",
        "blocked_package_count",
        "missing_package_count",
        "blocking_count",
        "unassigned_count",
        "ambiguous_count",
        "question_count",
        "questions_count",
        "asset_question_count",
        "country_question_count",
        "assets_skipped",
        "skipped_asset_count",
        "unknown_fact_count",
    ] {
        let values = status_json_i64_field_values(text, key);
        if let Some(value) = values.iter().copied().max_by_key(|value| value.abs()) {
            summary.push(format!("{key}={value}"));
            if values.iter().any(|value| *value > 0) {
                needs_review = true;
            }
        }
    }
    for key in [
        "missing_after_apply",
        "token_mismatches",
        "blockers",
        "diagnostics",
        "errors",
        "warnings",
        "questions",
        "asset_questions",
        "country_questions",
        "repair_items",
        "skipped_assets",
        "unknown_facts",
        "blocked_until_verified",
    ] {
        if status_json_array_has_items(text, key) {
            summary.push(format!("{key}=nonempty"));
            needs_review = true;
        }
    }
    needs_review
}

pub(super) fn parse_status_json_value(text: &str) -> Option<serde_json::Value> {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        return Some(value);
    }
    let trimmed = text.trim().trim_end_matches(',');
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&format!("{{{trimmed}}}")) {
        return Some(value);
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&format!("[{trimmed}]")) {
        return Some(value);
    }
    None
}

pub(super) fn walk_json_key_values<'a>(
    root: &'a serde_json::Value,
    key: &str,
    visitor: &mut impl FnMut(&'a serde_json::Value),
) {
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(root);
    while let Some(value) = queue.pop_front() {
        match value {
            serde_json::Value::Object(map) => {
                for (k, v) in map {
                    if k == key {
                        visitor(v);
                    }
                }
                for v in map.values() {
                    if matches!(
                        v,
                        serde_json::Value::Object(_) | serde_json::Value::Array(_)
                    ) {
                        queue.push_back(v);
                    }
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    if matches!(
                        item,
                        serde_json::Value::Object(_) | serde_json::Value::Array(_)
                    ) {
                        queue.push_back(item);
                    }
                }
            }
            _ => {}
        }
    }
}

pub(super) fn status_json_string_field(text: &str, key: &str) -> Option<String> {
    if let Some(found) = status_json_string_field_values(text, key)
        .into_iter()
        .next()
    {
        return Some(found);
    }
    use serde::Deserialize;
    let needle = format!("\"{key}\"");
    let mut offset = 0usize;
    while let Some(rel) = text[offset..].find(&needle) {
        let after_key = &text[offset + rel + needle.len()..];
        let after_ws = after_key.trim_start();
        if let Some(after_colon) = after_ws.strip_prefix(':') {
            let val_slice = after_colon.trim_start();
            if val_slice.starts_with('"') {
                let mut de = serde_json::Deserializer::from_str(val_slice);
                if let Ok(parsed) = String::deserialize(&mut de) {
                    return Some(parsed);
                }
            }
        }
        offset += rel + needle.len();
    }
    None
}

pub(super) fn status_json_usize_field(text: &str, key: &str) -> Option<usize> {
    status_json_i64_field(text, key).and_then(|value| usize::try_from(value).ok())
}

pub(super) fn status_json_string_field_values(text: &str, key: &str) -> Vec<String> {
    let Some(root) = parse_status_json_value(text) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    walk_json_key_values(&root, key, &mut |value| {
        if let Some(s) = value.as_str() {
            values.push(s.to_string());
        }
    });
    values
}

pub(crate) fn status_json_shape_error(text: &str) -> Option<String> {
    use serde::Deserialize;
    if text.trim().is_empty() {
        return Some("malformed_json_report=empty".to_string());
    }
    let mut de = serde_json::Deserializer::from_str(text);
    match serde_json::Value::deserialize(&mut de) {
        Ok(serde_json::Value::Object(_)) => match de.end() {
            Ok(()) => None,
            Err(_) => Some("malformed_json_report=trailing_content".to_string()),
        },
        Ok(_) => Some("malformed_json_report=expected_object".to_string()),
        Err(err) => {
            let reason = match err.classify() {
                serde_json::error::Category::Eof => {
                    if err.to_string().contains("EOF while parsing a string") {
                        "unterminated_string"
                    } else {
                        "unclosed_delimiter"
                    }
                }
                serde_json::error::Category::Syntax => {
                    let msg = err.to_string();
                    if msg.contains("trailing characters") {
                        "trailing_content"
                    } else {
                        "invalid_syntax"
                    }
                }
                _ => "invalid_syntax",
            };
            Some(format!("malformed_json_report={reason}"))
        }
    }
}

pub(super) fn status_json_i64_field(text: &str, key: &str) -> Option<i64> {
    status_json_i64_field_values(text, key).into_iter().next()
}

pub(super) fn status_json_i64_field_values(text: &str, key: &str) -> Vec<i64> {
    let Some(root) = parse_status_json_value(text) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    walk_json_key_values(&root, key, &mut |value| {
        if let Some(n) = value.as_i64() {
            values.push(n);
        }
    });
    values
}

pub(super) fn status_json_bool_field_values(text: &str, key: &str) -> Vec<bool> {
    let Some(root) = parse_status_json_value(text) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    walk_json_key_values(&root, key, &mut |value| {
        if let Some(b) = value.as_bool() {
            values.push(b);
        }
    });
    values
}

pub(super) fn status_json_bool_field_has_value(text: &str, key: &str, value: bool) -> bool {
    status_json_bool_field_values(text, key)
        .into_iter()
        .any(|candidate| candidate == value)
}

pub(super) fn status_json_top_level_bool_field_has_value(
    text: &str,
    key: &str,
    value: bool,
) -> bool {
    status_json_top_level_bool_field(text, key).is_some_and(|candidate| candidate == value)
}

pub(super) fn status_json_top_level_bool_field(text: &str, key: &str) -> Option<bool> {
    let root = parse_status_json_value(text)?;
    root.as_object()?.get(key)?.as_bool()
}

pub(super) fn status_json_array_has_items(text: &str, key: &str) -> bool {
    let Some(root) = parse_status_json_value(text) else {
        return false;
    };
    let mut non_empty = false;
    walk_json_key_values(&root, key, &mut |value| {
        if let Some(items) = value.as_array() {
            if !items.is_empty() {
                non_empty = true;
            }
        }
    });
    non_empty
}

pub(super) fn status_json_top_level_array_body(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut idx = 0usize;
    while idx < text.len() {
        let ch = text[idx..].chars().next()?;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            idx += ch.len_utf8();
            continue;
        }
        match ch {
            '"' => {
                if depth == 1 && text[idx..].starts_with(&needle) {
                    let after_key_idx = idx + needle.len();
                    let after_key = &text[after_key_idx..];
                    let colon = after_key.find(':')?;
                    let mut array_idx = after_key_idx + colon + 1;
                    while array_idx < text.len() {
                        let next = text[array_idx..].chars().next()?;
                        if next.is_whitespace() {
                            array_idx += next.len_utf8();
                        } else {
                            break;
                        }
                    }
                    if text[array_idx..].chars().next()? != '[' {
                        return None;
                    }
                    let body_start = array_idx + 1;
                    let mut array_depth = 1usize;
                    let mut body_idx = body_start;
                    let mut array_in_string = false;
                    let mut array_escaped = false;
                    while body_idx < text.len() {
                        let next = text[body_idx..].chars().next()?;
                        if array_in_string {
                            if array_escaped {
                                array_escaped = false;
                            } else if next == '\\' {
                                array_escaped = true;
                            } else if next == '"' {
                                array_in_string = false;
                            }
                            body_idx += next.len_utf8();
                            continue;
                        }
                        match next {
                            '"' => array_in_string = true,
                            '[' => array_depth += 1,
                            ']' => {
                                array_depth = array_depth.saturating_sub(1);
                                if array_depth == 0 {
                                    return Some(text[body_start..body_idx].to_string());
                                }
                            }
                            _ => {}
                        }
                        body_idx += next.len_utf8();
                    }
                    return None;
                }
                in_string = true;
            }
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        idx += ch.len_utf8();
    }
    None
}

pub(super) fn status_json_top_level_object_body(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut idx = 0usize;
    while idx < text.len() {
        let ch = text[idx..].chars().next()?;
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            idx += ch.len_utf8();
            continue;
        }
        match ch {
            '"' => {
                if depth == 1 && text[idx..].starts_with(&needle) {
                    let after_key_idx = idx + needle.len();
                    let after_key = &text[after_key_idx..];
                    let colon = after_key.find(':')?;
                    let mut object_idx = after_key_idx + colon + 1;
                    while object_idx < text.len() {
                        let next = text[object_idx..].chars().next()?;
                        if next.is_whitespace() {
                            object_idx += next.len_utf8();
                        } else {
                            break;
                        }
                    }
                    if text[object_idx..].chars().next()? != '{' {
                        return None;
                    }
                    let body_start = object_idx + 1;
                    let mut object_depth = 1usize;
                    let mut body_idx = body_start;
                    let mut object_in_string = false;
                    let mut object_escaped = false;
                    while body_idx < text.len() {
                        let next = text[body_idx..].chars().next()?;
                        if object_in_string {
                            if object_escaped {
                                object_escaped = false;
                            } else if next == '\\' {
                                object_escaped = true;
                            } else if next == '"' {
                                object_in_string = false;
                            }
                            body_idx += next.len_utf8();
                            continue;
                        }
                        match next {
                            '"' => object_in_string = true,
                            '{' => object_depth += 1,
                            '}' => {
                                object_depth = object_depth.saturating_sub(1);
                                if object_depth == 0 {
                                    return Some(text[body_start..body_idx].to_string());
                                }
                            }
                            _ => {}
                        }
                        body_idx += next.len_utf8();
                    }
                    return None;
                }
                in_string = true;
            }
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        idx += ch.len_utf8();
    }
    None
}

pub(super) fn top_level_json_string_array_values(text: &str, key: &str) -> Vec<String> {
    let Some(root) = parse_status_json_value(text) else {
        return Vec::new();
    };
    let Some(items) = root
        .as_object()
        .and_then(|obj| obj.get(key))
        .and_then(|v| v.as_array())
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| item.as_str().map(str::to_string))
        .collect()
}

pub(super) fn status_json_string_array_values(text: &str, key: &str) -> Vec<String> {
    let Some(root) = parse_status_json_value(text) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    walk_json_key_values(&root, key, &mut |value| {
        if let Some(items) = value.as_array() {
            for item in items {
                if let Some(s) = item.as_str() {
                    values.push(s.to_string());
                }
            }
        }
    });
    values
}

pub(super) fn package_token(package: &WorkPackage) -> String {
    package
        .id
        .split_once('_')
        .map(|(_, rest)| rest)
        .unwrap_or(&package.id)
        .to_string()
}

pub(super) fn package_tag(package: &WorkPackage) -> Option<String> {
    if package.kind != "country" {
        return None;
    }
    let token = package_token(package);
    let compact = token
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect::<String>();
    if compact.len() == 3 {
        Some(compact.to_ascii_uppercase())
    } else {
        Some("<TAG>".to_string())
    }
}

pub(super) fn package_namespace(package: &WorkPackage, blueprint: &LargeModBlueprint) -> String {
    let token = package_token(package);
    let acronym = slugify(&blueprint.acronym, "mod");
    match package.kind.as_str() {
        "country" | "region" | "system" => format!("{acronym}_{token}"),
        _ => format!("{acronym}_{}", slugify(&package.id, "package")),
    }
}

pub(super) fn work_package_preflight_commands(
    package: &WorkPackage,
    mod_root: &str,
    tag: Option<&str>,
    namespace: &str,
) -> Vec<String> {
    let mut commands = vec![
        format!("hoi4skill build-mod-index {mod_root} --output .hoi4skill/mod_index.json"),
        format!("hoi4skill loc-audit {mod_root} --output .hoi4skill/loc_audit.json"),
        format!("hoi4skill gfx-audit {mod_root} --output .hoi4skill/gfx_audit.json"),
    ];
    match package.kind.as_str() {
        "country" => {
            let tag = tag.unwrap_or("<TAG>");
            commands.push(format!(
                "hoi4skill feature-context {mod_root} --tag {tag} --output .hoi4skill/context_{}.md",
                package.id
            ));
            commands.push(format!(
                "hoi4skill reserve-id {mod_root} --kind focus --tag {tag} --count 40 --output .hoi4skill/ids_{}_focus.json",
                package.id
            ));
            commands.push(format!(
                "hoi4skill reserve-id {mod_root} --kind event --namespace {namespace} --count 20 --output .hoi4skill/ids_{}_events.json",
                package.id
            ));
        }
        "region" | "system" => {
            let system = package_token(package);
            commands.push(format!(
                "hoi4skill feature-context {mod_root} --system {system} --output .hoi4skill/context_{}.md",
                package.id
            ));
            commands.push(format!(
                "hoi4skill reserve-id {mod_root} --kind event --namespace {namespace} --count 20 --output .hoi4skill/ids_{}_events.json",
                package.id
            ));
        }
        _ => {}
    }
    commands.push(format!(
        "hoi4skill validate {mod_root} --changed-only --changed <planned-file> --strict-code-index --output .hoi4skill/validation_{}.json",
        package.id
    ));
    commands
}

pub(super) fn work_package_recommended_generators(
    package: &WorkPackage,
    tag: Option<&str>,
) -> Vec<String> {
    let tag = tag.unwrap_or("<TAG>");
    match package.kind.as_str() {
        "country" => vec![
            format!(
                "hoi4skill apply-focus-layout --input <layout.txt> --mod-root <mod-root> --tag {tag} --prefix <prefix> --final-check"
            ),
            format!(
                "hoi4skill apply-feature-cards --input <feature_cards.txt> --mod-root <mod-root> --tag {tag} --prefix <prefix> --final-check"
            ),
            format!(
                "hoi4skill apply-event-cards --input <event_cards.txt> --mod-root <mod-root> --tag {tag} --prefix <prefix> --final-check"
            ),
        ],
        "region" => vec![
            "hoi4skill apply-event-cards --input <regional_events.txt> --mod-root <mod-root> --tag <verified-tag> --prefix <prefix> --final-check".to_string(),
            "hoi4skill apply-feature-cards --input <regional_feature_cards.txt> --mod-root <mod-root> --tag <verified-tag> --prefix <prefix> --final-check".to_string(),
        ],
        "system" => vec![
            "hoi4skill apply-feature-cards --input <system_cards.txt> --mod-root <mod-root> --tag <verified-tag> --prefix <prefix> --final-check".to_string(),
            "hoi4skill apply-event-cards --input <system_events.txt> --mod-root <mod-root> --tag <verified-tag> --prefix <prefix> --final-check".to_string(),
        ],
        _ => Vec::new(),
    }
}

pub(super) fn work_package_planned_files(
    package: &WorkPackage,
    mod_root: &str,
    tag: Option<&str>,
    token: &str,
) -> Vec<String> {
    let tag = tag.unwrap_or("<TAG>");
    match package.kind.as_str() {
        "country" => vec![
            format!("{mod_root}/common/national_focus/{token}_{tag}_focus.txt"),
            format!("{mod_root}/common/ideas/{token}_{tag}_ideas.txt"),
            format!("{mod_root}/common/decisions/{token}_{tag}_decisions.txt"),
            format!("{mod_root}/events/{token}_{tag}_events.txt"),
            format!("{mod_root}/localisation/<language>/{token}_{tag}_l_<language>.yml"),
            format!("{mod_root}/interface/{token}_{tag}.gfx"),
            format!("{mod_root}/gfx/interface/goals/<asset>.dds"),
        ],
        "region" => vec![
            format!("{mod_root}/events/{token}_regional_events.txt"),
            format!("{mod_root}/common/decisions/{token}_regional_decisions.txt"),
            format!("{mod_root}/common/scripted_effects/{token}_regional_effects.txt"),
            format!("{mod_root}/common/scripted_triggers/{token}_regional_triggers.txt"),
            format!("{mod_root}/localisation/<language>/{token}_region_l_<language>.yml"),
        ],
        "system" => vec![
            format!("{mod_root}/common/scripted_effects/{token}_effects.txt"),
            format!("{mod_root}/common/scripted_triggers/{token}_triggers.txt"),
            format!("{mod_root}/common/on_actions/{token}_on_actions.txt"),
            format!("{mod_root}/common/decisions/{token}_decisions.txt"),
            format!("{mod_root}/localisation/<language>/{token}_system_l_<language>.yml"),
        ],
        _ => Vec::new(),
    }
}

pub(super) fn asset_pack_plan_markdown(
    blueprint: &LargeModBlueprint,
    package: &WorkPackage,
    blueprint_path: &Path,
    mod_root: Option<&Path>,
) -> String {
    let token = package_token(package);
    let tag = package_tag(package).unwrap_or_else(|| "<TAG>".to_string());
    let root = mod_root
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "<mod-root>".to_string());
    let prefix = format!(
        "{}_{}",
        slugify(&blueprint.acronym, "mod"),
        slugify(&token, "package")
    );
    let slots = asset_pack_slots(package);

    let mut out = String::new();
    out.push_str(&format!("# Asset Pack Plan: {}\n\n", package.title));
    out.push_str("- schema: `hoi4skill.asset_pack_plan.v1`\n");
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- package: `{}`\n", package.id));
    out.push_str(&format!("- kind: `{}`\n", package.kind));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str(&format!("- mod_root: `{root}`\n"));
    if package.kind == "country" {
        out.push_str(&format!("- tag_hint: `{tag}`\n"));
    }
    out.push_str(&format!("- prefix_hint: `{prefix}`\n\n"));

    out.push_str("## Asset Slots\n\n");
    for slot in slots {
        out.push_str(&format!(
            "- `{}`: {} asset(s); sprite prefix `{}`; texture path `{}`\n",
            slot.kind, slot.count, slot.sprite_prefix, slot.texture_path
        ));
    }

    out.push_str("\n## Naming Rules\n\n");
    out.push_str(&format!(
        "- Focus icon sprite: `GFX_goal_{prefix}_<english_slug>` with texture `gfx/interface/goals/{prefix}_<english_slug>.dds`\n"
    ));
    out.push_str(&format!(
        "- Idea icon sprite: `GFX_idea_{prefix}_<english_slug>` with texture `gfx/interface/ideas/{prefix}_<english_slug>.dds`\n"
    ));
    out.push_str(&format!(
        "- Event picture sprite: `GFX_report_event_{prefix}_<english_slug>` with texture `gfx/event_pictures/{prefix}_<english_slug>.dds`\n"
    ));
    out.push_str(&format!(
        "- Decision icon sprite: `GFX_decision_{prefix}_<english_slug>` with texture `gfx/interface/decisions/{prefix}_<english_slug>.dds`\n"
    ));
    out.push_str("- Filenames should be ASCII English slugs; keep Chinese descriptions in the asset request list, not in filenames.\n");

    out.push_str("\n## Expected Files\n\n");
    out.push_str(&format!("- `{root}/interface/{prefix}_goals.gfx`\n"));
    out.push_str(&format!(
        "- `{root}/interface/{prefix}_focus_idea_icons.gfx`\n"
    ));
    out.push_str(&format!(
        "- `{root}/interface/{prefix}_event_pictures.gfx`\n"
    ));
    out.push_str(&format!(
        "- `{root}/interface/{prefix}_decision_pictures.gfx`\n"
    ));
    out.push_str(&format!("- `{root}/gfx/interface/goals/*.dds`\n"));
    out.push_str(&format!("- `{root}/gfx/interface/ideas/*.dds`\n"));
    out.push_str(&format!("- `{root}/gfx/interface/decisions/*.dds`\n"));
    out.push_str(&format!("- `{root}/gfx/event_pictures/*.dds`\n"));

    out.push_str("\n## Blueprint Asset Needs\n\n");
    for need in &blueprint.asset_needs {
        out.push_str(&format!("- `{need}`\n"));
    }

    out.push_str("\n## Commands\n\n");
    out.push_str(&format!(
        "- `hoi4skill icon-preview --mod-root {root} --output .hoi4skill/icon_preview_{}`\n",
        package.id
    ));
    out.push_str(&format!(
        "- `hoi4skill register-gfx-icons --mod-root {root} --prefix {prefix} --category all --output .hoi4skill/gfx_register_{}.json`\n",
        package.id
    ));
    out.push_str(&format!(
        "- `hoi4skill gfx-audit {root} --output .hoi4skill/gfx_audit_{}.json`\n",
        package.id
    ));
    out.push_str(&format!(
        "- `hoi4skill validate {root} --changed-only --changed interface/{prefix}_goals.gfx --strict-code-index`\n"
    ));

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not create portraits, characters, GUI, technologies, or new country tags unless the literal user request authorizes them.\n");
    out.push_str("- Do not leave script references to missing `GFX_*` sprites; run `gfx-audit` before final validation.\n");
    out.push_str("- Do not use non-ASCII image filenames; register renamed assets with `register-gfx-icons`.\n");
    out.push_str("- Treat missing user-provided visual requirements as unfinished work.\n");
    out
}

pub(super) struct AssetSlot {
    pub(super) kind: &'static str,
    pub(super) count: usize,
    pub(super) sprite_prefix: &'static str,
    pub(super) texture_path: &'static str,
}

pub(super) fn asset_pack_slots(package: &WorkPackage) -> Vec<AssetSlot> {
    match package.kind.as_str() {
        "country" => vec![
            AssetSlot {
                kind: "focus_icons",
                count: 40,
                sprite_prefix: "GFX_goal",
                texture_path: "gfx/interface/goals",
            },
            AssetSlot {
                kind: "event_pictures",
                count: 12,
                sprite_prefix: "GFX_report_event",
                texture_path: "gfx/event_pictures",
            },
            AssetSlot {
                kind: "idea_icons",
                count: 8,
                sprite_prefix: "GFX_idea",
                texture_path: "gfx/interface/ideas",
            },
            AssetSlot {
                kind: "decision_icons",
                count: 8,
                sprite_prefix: "GFX_decision",
                texture_path: "gfx/interface/decisions",
            },
        ],
        "region" => vec![
            AssetSlot {
                kind: "event_pictures",
                count: 20,
                sprite_prefix: "GFX_report_event",
                texture_path: "gfx/event_pictures",
            },
            AssetSlot {
                kind: "decision_icons",
                count: 8,
                sprite_prefix: "GFX_decision",
                texture_path: "gfx/interface/decisions",
            },
        ],
        "system" => vec![
            AssetSlot {
                kind: "idea_icons",
                count: 8,
                sprite_prefix: "GFX_idea",
                texture_path: "gfx/interface/ideas",
            },
            AssetSlot {
                kind: "decision_icons",
                count: 8,
                sprite_prefix: "GFX_decision",
                texture_path: "gfx/interface/decisions",
            },
            AssetSlot {
                kind: "event_pictures",
                count: 6,
                sprite_prefix: "GFX_report_event",
                texture_path: "gfx/event_pictures",
            },
        ],
        _ => Vec::new(),
    }
}
