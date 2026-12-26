//! Plan-only writers for high-value `common/*` systems.
//!
//! These commands produce structured edit plans before any low-level writer is
//! allowed to touch a Clausewitz file. The main job is to make missing symbols
//! and ambiguous targets loud instead of letting generated code silently fail.

use crate::*;

#[derive(Clone)]
pub struct SourceRoot {
    pub role: &'static str,
    pub root: PathBuf,
}

#[derive(Clone)]
pub struct SymbolMatch {
    pub role: &'static str,
    pub root: PathBuf,
    pub file: PathBuf,
    pub line: usize,
}

pub struct CommonSystemSpec {
    pub command: &'static str,
    pub common_dir: &'static str,
    pub id_args: &'static [&'static str],
    pub value_keys: &'static [&'static str],
    pub default_file_suffix: &'static str,
    pub template_rule: &'static str,
}

#[derive(Clone, Copy)]
pub struct CommonWriterRegistrySpec {
    pub system: &'static str,
    pub common_dir: &'static str,
    pub writer_status: &'static str,
    pub allowed_containers: &'static [&'static str],
    pub required_scope: &'static str,
    pub symbol_kinds: &'static [&'static str],
    pub apply_mode: &'static str,
    pub rollback_mode: &'static str,
    pub note: &'static str,
}

pub fn collect_common_definition_matches(
    roots: &[SourceRoot],
    common_dir: &str,
    id: &str,
    value_keys: &[&str],
) -> EngineResult<Vec<SymbolMatch>> {
    let mut matches = Vec::new();
    for source in roots {
        let dir = source.root.join("common").join(common_dir);
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file.extension().and_then(OsStr::to_str) != Some("txt") {
                continue;
            }
            let text = try_read_utf8_lossy(&file)?;
            for (idx, line) in text.lines().enumerate() {
                let code = line.split('#').next().unwrap_or("").trim();
                let direct_key_match = assignment_key(code) == Some(id);
                let value_match = value_keys.iter().any(|key| {
                    assignment_value(code, key)
                        .map(unquote_token)
                        .is_some_and(|value| value == id)
                });
                if direct_key_match || value_match {
                    matches.push(SymbolMatch {
                        role: source.role,
                        root: source.root.clone(),
                        file: file.clone(),
                        line: idx + 1,
                    });
                }
            }
        }
    }
    Ok(matches)
}

pub fn sanitize_common_file_stem(value: &str) -> String {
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
        "generated".to_string()
    } else {
        stem
    }
}

pub fn normalize_common_writer_system(system: &str) -> String {
    match system.to_ascii_lowercase().replace('-', "_").as_str() {
        "on_action" | "on_actions" => "on_actions".to_string(),
        "scripted_effect" | "scripted_effects" => "scripted_effects".to_string(),
        "scripted_trigger" | "scripted_triggers" => "scripted_triggers".to_string(),
        "scripted_localisation" | "scripted_localization" | "scripted_loc" => {
            "scripted_localisation".to_string()
        }
        "opinion" | "opinion_modifier" | "opinion_modifiers" => "opinion_modifiers".to_string(),
        "bookmark" | "bookmarks" => "bookmarks".to_string(),
        "game_rule" | "game_rules" | "gamerule" | "gamerules" => "game_rules".to_string(),
        "balance_of_power" | "bop" => "bop".to_string(),
        "ai_strategy" => "ai_strategy".to_string(),
        "ai_strategy_plan" | "ai_strategy_plans" => "ai_strategy_plans".to_string(),
        "character" | "characters" => "characters".to_string(),
        "country_leader" | "country_leaders" | "legacy_leader" => "country_leader".to_string(),
        "unit" | "units" => "units".to_string(),
        "technology" | "technologies" | "tech" => "technologies".to_string(),
        "mio" | "military_industrial_organization" | "military_industrial_organizations" => {
            "military_industrial_organization".to_string()
        }
        other => other.to_string(),
    }
}

pub fn common_writer_plan_changed_files(text: &str) -> Vec<String> {
    let mut files = json_string_array_field(text, "changed_files");
    if files.is_empty() {
        if let Some(target_file) = common_writer_json_string_field(text, "target_file") {
            if !target_file.trim().is_empty() && target_file != "null" {
                files.push(target_file);
            }
        }
    }
    files.sort();
    files.dedup();
    files
}

fn common_writer_json_string_field(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":");
    let start = text.find(&marker)?;
    let rest = text[start + marker.len()..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(match ch {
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
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

pub fn common_writer_rollback_markdown(input: &Path, changed_files: &[String]) -> String {
    let mut out = String::new();
    out.push_str("# Common Writer Rollback Plan\n\n");
    out.push_str(&format!("- input: `{}`\n", input.display()));
    out.push_str(
        "- action: restore changed common files from VCS or backup if any final gate fails.\n\n",
    );
    out.push_str("## Changed Files\n\n");
    for file in changed_files {
        out.push_str(&format!("- `{file}`\n"));
    }
    out
}

pub fn collect_on_action_matches(
    roots: &[SourceRoot],
    on_action: &str,
) -> EngineResult<Vec<SymbolMatch>> {
    let mut matches = Vec::new();
    for source in roots {
        let dir = source.root.join("common").join("on_actions");
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file.extension().and_then(OsStr::to_str) != Some("txt") {
                continue;
            }
            let text = try_read_utf8_lossy(&file)?;
            for (idx, line) in text.lines().enumerate() {
                let code = line.split('#').next().unwrap_or("").trim();
                if assignment_key(code) == Some(on_action) {
                    matches.push(SymbolMatch {
                        role: source.role,
                        root: source.root.clone(),
                        file: file.clone(),
                        line: idx + 1,
                    });
                }
            }
        }
    }
    Ok(matches)
}

pub fn collect_event_id_matches(
    roots: &[SourceRoot],
    event: &str,
) -> EngineResult<Vec<SymbolMatch>> {
    let mut matches = Vec::new();
    for source in roots {
        let dir = source.root.join("events");
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file.extension().and_then(OsStr::to_str) != Some("txt") {
                continue;
            }
            let text = try_read_utf8_lossy(&file)?;
            for (idx, line) in text.lines().enumerate() {
                let code = line.split('#').next().unwrap_or("").trim();
                if assignment_value(code, "id")
                    .map(unquote_token)
                    .is_some_and(|value| value == event)
                {
                    matches.push(SymbolMatch {
                        role: source.role,
                        root: source.root.clone(),
                        file: file.clone(),
                        line: idx + 1,
                    });
                }
            }
        }
    }
    Ok(matches)
}

pub fn select_on_action_match(
    matches: &[SymbolMatch],
    target_file: Option<&str>,
    target_root: &Path,
    blockers: &mut Vec<String>,
    questions: &mut Vec<String>,
) -> Option<SymbolMatch> {
    if matches.is_empty() {
        return None;
    }
    if let Some(target_file) = target_file {
        let normalized = target_file.replace('\\', "/");
        let selected = matches
            .iter()
            .find(|entry| relative_slash_path(&entry.root, &entry.file) == normalized)
            .cloned();
        if selected.is_none() {
            blockers.push(format!(
                "--target-file {target_file} does not contain the requested on_action"
            ));
        }
        return selected;
    }

    let target_matches = matches
        .iter()
        .filter(|entry| entry.root == target_root)
        .cloned()
        .collect::<Vec<_>>();
    if target_matches.len() == 1 {
        return target_matches.into_iter().next();
    }
    if target_matches.len() > 1 {
        blockers.push(
            "multiple target on_action definitions matched; pass --target-file to choose one"
                .to_string(),
        );
        return None;
    }
    if matches.len() == 1 {
        questions.push(
            "on_action exists only outside target mod; writer should create an override or patch file explicitly before applying"
                .to_string(),
        );
        return matches.first().cloned();
    }
    blockers
        .push("multiple parent/game on_action definitions matched; pass --target-file".to_string());
    None
}

fn unquote_token(value: &str) -> &str {
    value
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .trim_end_matches('{')
        .trim()
}

pub struct OnActionInsertReport<'a> {
    pub ok: bool,
    pub target_root: &'a Path,
    pub on_action: &'a str,
    pub event: &'a str,
    pub event_command: &'a str,
    pub target_file: Option<&'a str>,
    pub roots: &'a [SourceRoot],
    pub on_action_matches: &'a [SymbolMatch],
    pub event_matches: &'a [SymbolMatch],
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub questions: &'a [String],
}

pub fn on_action_insert_plan_json(report: OnActionInsertReport<'_>) -> String {
    json::with_newline(json::report_object! {
        "blockers" => report.blockers,
        "event" => report.event,
        "event_command" => report.event_command,
        "event_matches" => json::embedded(&symbol_matches_json(report.event_matches)),
        "ok" => report.ok,
        "on_action" => report.on_action,
        "on_action_matches" => json::embedded(&symbol_matches_json(report.on_action_matches)),
        "operations" => report.operations,
        "questions" => report.questions,
        "rules" => [
            "do not invent on_action ids; missing id is a blocker".to_string(), "do not invent event ids; missing event is a blocker".to_string(), "this command is plan-only and must be followed by final validate before writing".to_string(),
        ],
        "schema" => "hoi4skill.on_action_insert_plan.v1",
        "source_roots" => json::embedded(&source_roots_json(report.roots)),
        "status" => if report.ok { "on_action_insert_plan_ready" } else { "on_action_insert_plan_blocked" },
        "target_file" => report.target_file,
        "target_root" => report.target_root.to_string_lossy(),
    })
}

pub struct CommonDefinitionReport<'a> {
    pub ok: bool,
    pub command: &'a str,
    pub common_dir: &'a str,
    pub target_root: &'a Path,
    pub id: &'a str,
    pub target_file: &'a str,
    pub roots: &'a [SourceRoot],
    pub matches: &'a [SymbolMatch],
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub template_rule: &'a str,
}

pub fn common_definition_plan_json(report: CommonDefinitionReport<'_>) -> String {
    json::with_newline(json::report_object! {
        "blockers" => report.blockers,
        "changed_files" => [report.target_file.to_string()],
        "command" => report.command,
        "common_dir" => report.common_dir,
        "id" => report.id,
        "matches" => json::embedded(&symbol_matches_json(report.matches)),
        "ok" => report.ok,
        "operations" => report.operations,
        "rules" => [
            "existing definitions are blockers unless --allow-existing is explicit".to_string(), "target files must stay inside the expected common directory".to_string(), report.template_rule.to_string(),
        ],
        "schema" => "hoi4skill.common_definition_plan.v1",
        "source_roots" => json::embedded(&source_roots_json(report.roots)),
        "status" => if report.ok { "common_definition_plan_ready" } else { "common_definition_plan_blocked" },
        "target_file" => report.target_file,
        "target_root" => report.target_root.to_string_lossy(),
    })
}

pub struct CommonWriterRegistryRow {
    pub spec: CommonWriterRegistrySpec,
    pub observations: Vec<String>,
}

pub fn common_writer_registry_specs() -> Vec<CommonWriterRegistrySpec> {
    vec![
        CommonWriterRegistrySpec {
            system: "on_actions",
            common_dir: "on_actions",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/on_actions"],
            required_scope: "event_dispatch",
            symbol_kinds: &["on_action", "event_id"],
            apply_mode: "review_pack_then_schema_writer",
            rollback_mode: "changed_file_manifest",
            note: "registered on_actions and event ids are required before insertion",
        },
        CommonWriterRegistrySpec {
            system: "scripted_effects",
            common_dir: "scripted_effects",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/scripted_effects"],
            required_scope: "effect_scope_declared_by_indexed_template",
            symbol_kinds: &["effect", "scripted_effect", "modifier", "variable"],
            apply_mode: "review_pack_then_scope_gate",
            rollback_mode: "changed_file_manifest",
            note: "effects may be shared only when the local code evidence proves compatible scopes",
        },
        CommonWriterRegistrySpec {
            system: "scripted_triggers",
            common_dir: "scripted_triggers",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/scripted_triggers"],
            required_scope: "trigger_scope_declared_by_indexed_template",
            symbol_kinds: &["trigger", "scripted_trigger"],
            apply_mode: "review_pack_then_scope_gate",
            rollback_mode: "changed_file_manifest",
            note: "trigger syntax must come from the local trigger index",
        },
        CommonWriterRegistrySpec {
            system: "scripted_localisation",
            common_dir: "scripted_localisation",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/scripted_localisation", "localisation"],
            required_scope: "localisation_token_scope",
            symbol_kinds: &["scripted_localisation", "loc_key", "token"],
            apply_mode: "review_pack_then_token_gate",
            rollback_mode: "changed_file_manifest",
            note: "scripted localisation must preserve ROOT/FROM variables, color tokens, and icon tokens",
        },
        CommonWriterRegistrySpec {
            system: "opinion_modifiers",
            common_dir: "opinion_modifiers",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/opinion_modifiers"],
            required_scope: "country_relation",
            symbol_kinds: &["opinion_modifier", "tag"],
            apply_mode: "review_pack_then_schema_writer",
            rollback_mode: "changed_file_manifest",
            note: "opinion modifiers must be used only by country-scope diplomacy effects",
        },
        CommonWriterRegistrySpec {
            system: "bookmarks",
            common_dir: "bookmarks",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/bookmarks"],
            required_scope: "start_date",
            symbol_kinds: &["bookmark", "tag", "history", "portrait", "loc_key"],
            apply_mode: "review_pack_then_scenario_gate",
            rollback_mode: "changed_file_manifest",
            note: "bookmarks require matching history, localisation, and start-date evidence",
        },
        CommonWriterRegistrySpec {
            system: "game_rules",
            common_dir: "game_rules",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/game_rules"],
            required_scope: "global_rule",
            symbol_kinds: &["game_rule", "loc_key", "trigger"],
            apply_mode: "review_pack_then_schema_writer",
            rollback_mode: "changed_file_manifest",
            note: "game rule ids must be indexed before focus/event/decision triggers reference them",
        },
        CommonWriterRegistrySpec {
            system: "bop",
            common_dir: "bop",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/bop"],
            required_scope: "country_balance_of_power",
            symbol_kinds: &["bop", "bop_side", "modifier", "loc_key"],
            apply_mode: "review_pack_then_schema_writer",
            rollback_mode: "changed_file_manifest",
            note: "BOP sides, ranges, modifiers, and decision/event mutation points must be connected",
        },
        CommonWriterRegistrySpec {
            system: "ai_strategy",
            common_dir: "ai_strategy",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/ai_strategy"],
            required_scope: "country_ai",
            symbol_kinds: &["ai_strategy", "tag", "trigger"],
            apply_mode: "review_pack_then_route_gate",
            rollback_mode: "changed_file_manifest",
            note: "AI strategy must be tied to route logic and indexed strategy types",
        },
        CommonWriterRegistrySpec {
            system: "ai_strategy_plans",
            common_dir: "ai_strategy_plans",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/ai_strategy_plans"],
            required_scope: "country_ai",
            symbol_kinds: &["ai_strategy_plan", "tag", "trigger"],
            apply_mode: "review_pack_then_route_gate",
            rollback_mode: "changed_file_manifest",
            note: "strategy plans cannot invent route ids or target tags",
        },
        CommonWriterRegistrySpec {
            system: "characters",
            common_dir: "characters",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/characters", "history/countries"],
            required_scope: "country_character",
            symbol_kinds: &["character", "portrait", "trait", "ideology", "loc_key"],
            apply_mode: "review_pack_then_scenario_gate",
            rollback_mode: "changed_file_manifest",
            note: "characters must be recruited from history only when the user authorizes leader/history edits",
        },
        CommonWriterRegistrySpec {
            system: "country_leader",
            common_dir: "country_leader",
            writer_status: "legacy_plan_only",
            allowed_containers: &["common/country_leader"],
            required_scope: "legacy_country_leader",
            symbol_kinds: &["leader", "ideology", "trait", "portrait", "loc_key"],
            apply_mode: "review_pack_then_dependency_style_gate",
            rollback_mode: "changed_file_manifest",
            note: "legacy leader syntax must match the dependency style; modern character syntax is preferred when indexed",
        },
        CommonWriterRegistrySpec {
            system: "units",
            common_dir: "units",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/units", "history/units"],
            required_scope: "unit_taxonomy",
            symbol_kinds: &["unit", "sub_unit", "equipment", "division_template"],
            apply_mode: "review_pack_then_unit_taxonomy_gate",
            rollback_mode: "changed_file_manifest",
            note: "parent-mod unit aliases must come from unit-taxonomy-build, not hard-coded names",
        },
        CommonWriterRegistrySpec {
            system: "technologies",
            common_dir: "technologies",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/technologies", "history/countries"],
            required_scope: "technology_tree",
            symbol_kinds: &["technology", "equipment", "folder", "category"],
            apply_mode: "review_pack_then_technology_gate",
            rollback_mode: "changed_file_manifest",
            note: "technology ids must be indexed before history grants or focus rewards reference them",
        },
        CommonWriterRegistrySpec {
            system: "military_industrial_organization",
            common_dir: "military_industrial_organization",
            writer_status: "implemented_plan_only",
            allowed_containers: &["common/military_industrial_organization"],
            required_scope: "mio",
            symbol_kinds: &["mio", "mio_policy", "mio_trait", "modifier"],
            apply_mode: "review_pack_then_mio_scope_gate",
            rollback_mode: "changed_file_manifest",
            note: "MIO modifiers must not be routed into national spirits, states, or whole-country history",
        },
    ]
}

pub fn common_writer_registry_row(
    spec: &CommonWriterRegistrySpec,
    roots: &[SourceRoot],
) -> EngineResult<CommonWriterRegistryRow> {
    let mut observations = Vec::new();
    for root in roots {
        let dir = root.root.join("common").join(spec.common_dir);
        if !dir.is_dir() {
            observations.push(format!("{}:missing", root.role));
            continue;
        }
        let file_count = collect_files(&dir)?
            .into_iter()
            .filter(|path| path.extension().and_then(OsStr::to_str) == Some("txt"))
            .count();
        observations.push(format!("{}:{}_txt_files", root.role, file_count));
    }
    Ok(CommonWriterRegistryRow {
        spec: *spec,
        observations,
    })
}

pub fn common_writer_registry_json(
    roots: &[SourceRoot],
    rows: &[CommonWriterRegistryRow],
    blockers: &[String],
    ok: bool,
) -> String {
    json::with_newline(json::report_object! {
        "blockers" => blockers,
        "ok" => ok,
        "rules" => [
            "registry stores writer contracts and source-layer observations, not game or parent-mod source code",
            "unknown, ambiguous, or unsupported common systems must stop at review pack",
            "shared symbols require local evidence for every allowed container before apply",
        ],
        "schema" => "hoi4skill.common_writer_registry.v1",
        "source_roots" => json::embedded(&source_roots_json(roots)),
        "status" => if ok { "common_writer_registry_ready" } else { "common_writer_registry_blocked" },
        "systems" => json::embedded_rows(&rows.iter().map(common_writer_registry_row_json).collect::<Vec<_>>()),
    })
}

fn common_writer_registry_row_json(row: &CommonWriterRegistryRow) -> String {
    json::report_object! {
        "system" => row.spec.system,
        "common_dir" => row.spec.common_dir,
        "writer_status" => row.spec.writer_status,
        "allowed_containers" => row.spec.allowed_containers.iter().map(|value| value.to_string()).collect::<Vec<_>>(),
        "required_scope" => row.spec.required_scope,
        "symbol_kinds" => row.spec.symbol_kinds.iter().map(|value| value.to_string()).collect::<Vec<_>>(),
        "apply_mode" => row.spec.apply_mode,
        "rollback_mode" => row.spec.rollback_mode,
        "source_observations" => row.observations,
        "note" => row.spec.note,
    }
}

fn source_roots_json(roots: &[SourceRoot]) -> String {
    json::report_json(
        &roots
            .iter()
            .map(|entry| {
                json::record!({
                    "role": entry.role,
                    "root": entry.root.to_string_lossy(),
                })
            })
            .collect::<Vec<_>>(),
    )
}

fn symbol_matches_json(matches: &[SymbolMatch]) -> String {
    json::report_json(
        &matches
            .iter()
            .map(|entry| {
                json::record!({
                    "role": entry.role,
                    "root": entry.root.to_string_lossy(),
                    "file": entry.file.to_string_lossy(),
                    "relative_file": relative_slash_path(&entry.root, &entry.file),
                    "line": entry.line,
                })
            })
            .collect::<Vec<_>>(),
    )
}
