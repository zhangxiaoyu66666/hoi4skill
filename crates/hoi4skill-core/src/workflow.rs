//! One-sentence and mixed-card workflows that orchestrate generation and validation.

use crate::patch::Draft;
use crate::*;

pub struct WorkflowInput {
    pub text: String,
    pub focus_layout: Option<FocusLayout>,
}

#[derive(Clone)]
pub struct RequirementScopeContract {
    pub authorized_systems: Vec<String>,
    pub minimum_events: Option<usize>,
    pub minimum_ideas: Option<usize>,
    pub planned_files: Vec<String>,
    pub forbidden_without_explicit_request: Vec<String>,
    pub rules: Vec<String>,
}

pub fn append_explicit_request(input: &mut WorkflowInput, request: Option<&str>) {
    let Some(request) = request.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    input.text.push_str(
        "\n\n# Explicit User Requirement Contract\n\
# The following text is the user's literal scope. It may authorize additional systems, but it does not authorize unrelated systems.\n# ",
    );
    input
        .text
        .push_str(&request.lines().collect::<Vec<_>>().join("\n# "));
    input.text.push('\n');
}

pub fn workflow_dynamic_modifier_intents(text: &str) -> Vec<String> {
    let labels = [
        "动态修正",
        "dynamic_modifier",
        "dynamic modifier",
        "dynamic modifiers",
    ];
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some((key, value)) = split_field(trimmed) {
            let normalised = normalise_workflow_lane_label(key);
            if labels
                .iter()
                .any(|label| normalised == normalise_workflow_lane_label(label))
            {
                if let Some(value) = current.take() {
                    out.push(value);
                }
                let value = value.trim();
                if !value.is_empty() {
                    current = Some(value.to_string());
                }
                continue;
            }
            if workflow_line_starts_new_lane(&normalised) {
                if let Some(value) = current.take() {
                    out.push(value);
                }
                continue;
            }
        }
        if let Some(current_value) = current.as_mut() {
            if workflow_dynamic_modifier_continuation(trimmed) {
                current_value.push_str(" | ");
                current_value.push_str(trimmed);
            }
        }
    }
    if let Some(value) = current {
        out.push(value);
    }
    out.sort();
    out.dedup();
    out
}

pub fn workflow_localisation_entries(text: &str) -> Vec<String> {
    workflow_labeled_entries(text, &["本地化", "localisation", "localization", "loc"])
}

pub fn workflow_localisation_token_issues(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for entry in workflow_localisation_entries(text) {
        let Some(value) = workflow_localisation_visible_value(&entry) else {
            continue;
        };
        let compiled = compile_author_localisation_placeholders_without_index(value);
        let (_, issues) = extract_localisation_tokens(&compiled);
        for issue in issues {
            out.push(format!(
                "{}: {}: {}",
                workflow_localisation_entry_label(&entry),
                issue.kind,
                issue.message
            ));
        }
    }
    out.sort();
    out.dedup();
    out
}

fn workflow_localisation_entry_label(entry: &str) -> String {
    if let Some((key, _)) = entry.split_once('=') {
        return key.trim().trim_matches('"').trim().to_string();
    }
    if let Some((key, _)) = split_field(entry) {
        return key.trim().trim_matches('"').trim().to_string();
    }
    truncate_chars(entry.trim(), 40)
}

fn workflow_labeled_entries(text: &str, labels: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = split_field(trimmed) else {
            continue;
        };
        let normalised = normalise_workflow_lane_label(key);
        if labels
            .iter()
            .any(|label| normalised == normalise_workflow_lane_label(label))
        {
            let value = value.trim();
            if !value.is_empty() {
                out.push(value.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

fn normalise_workflow_lane_label(value: &str) -> String {
    value
        .trim()
        .trim_matches('`')
        .trim()
        .chars()
        .filter(|ch| !matches!(ch, ' ' | '\t' | '_' | '-' | ':' | '：'))
        .collect::<String>()
        .to_ascii_lowercase()
}

fn workflow_line_starts_new_lane(normalised_label: &str) -> bool {
    [
        "国策",
        "focus",
        "事件",
        "event",
        "决议",
        "decision",
        "民族精神",
        "nationalspirit",
        "idea",
        "本地化",
        "localisation",
        "localization",
        "loc",
    ]
    .iter()
    .any(|label| normalised_label == normalise_workflow_lane_label(label))
}

fn workflow_dynamic_modifier_continuation(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.starts_with("custom_effect_tooltip")
        || lower.starts_with("set_temp_variable")
        || lower.starts_with("change_")
        || lower.starts_with("描述：")
        || lower.starts_with("描述:")
        || lower.starts_with("effect:")
        || lower.starts_with("效果：")
        || lower.starts_with("效果:")
}

pub const FEATURE_CARD_HEADERS: &[&str] = &[
    "决议",
    "民族精神",
    "科技",
    "独有科技",
    "特殊科技",
    "特殊GUI",
    "特殊 GUI",
    "GUI",
    "界面",
    "脚本效果",
    "scripted_effect",
    "scripted effect",
    "脚本触发",
    "scripted_trigger",
    "scripted trigger",
    "州效果",
    "州编辑",
    "州改动",
    "省份效果",
    "地区效果",
    "state_effect",
    "state edit",
    "state_edit",
];

pub fn feature_card_type(kind: &str) -> Option<&'static str> {
    match kind {
        "决议" => Some("decision"),
        "民族精神" => Some("idea"),
        "科技" | "独有科技" | "特殊科技" => Some("technology"),
        "特殊GUI" | "特殊 GUI" | "GUI" | "界面" => Some("gui"),
        "脚本效果" | "scripted_effect" | "scripted effect" => Some("scripted_effect"),
        "脚本触发" | "scripted_trigger" | "scripted trigger" => Some("scripted_trigger"),
        "州效果" | "州编辑" | "州改动" | "省份效果" | "地区效果" | "state_effect"
        | "state edit" | "state_edit" => Some("state_effect"),
        _ => None,
    }
}

pub fn is_feature_card_header(kind: &str) -> bool {
    feature_card_type(kind).is_some()
}

pub fn is_technology_card(kind: &str) -> bool {
    feature_card_type(kind) == Some("technology")
}

pub fn is_gui_card(kind: &str) -> bool {
    feature_card_type(kind) == Some("gui")
}

pub fn is_scripted_effect_card(kind: &str) -> bool {
    feature_card_type(kind) == Some("scripted_effect")
}

pub fn is_scripted_trigger_card(kind: &str) -> bool {
    feature_card_type(kind) == Some("scripted_trigger")
}

pub fn is_state_effect_card(kind: &str) -> bool {
    feature_card_type(kind) == Some("state_effect")
}

pub fn target_localisation_file_name(tag: &str) -> String {
    let tag = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();
    format!("{tag}_l_simp_chinese.yml")
}

pub fn target_localisation_relative_path(tag: &str) -> String {
    format!(
        "localisation/simp_chinese/{}",
        target_localisation_file_name(tag)
    )
}

pub fn target_localisation_path(root: &Path, tag: &str) -> PathBuf {
    root.join("localisation")
        .join("simp_chinese")
        .join(target_localisation_file_name(tag))
}

pub fn infer_mod_localisation_language(mod_root: &Path) -> &'static str {
    let mut draft = Draft::disk(mod_root);
    infer_mod_localisation_language_in(&mut draft, mod_root)
}

pub(crate) fn infer_mod_localisation_language_in(
    draft: &mut Draft<'_>,
    mod_root: &Path,
) -> &'static str {
    let loc_dir = mod_root.join("localisation");
    if draft.is_dir(&loc_dir.join("simp_chinese")) || !draft.is_dir(&loc_dir) {
        return "simp_chinese";
    }
    for lang in [
        "english", "japanese", "russian", "german", "french", "spanish", "braz_por", "polish",
    ] {
        if draft.is_dir(&loc_dir.join(lang)) {
            return lang;
        }
    }
    "simp_chinese"
}

pub fn mod_declares_dependencies(mod_root: &Path) -> bool {
    let mut draft = Draft::disk(mod_root);
    mod_declares_dependencies_in(&mut draft, mod_root)
}

pub(crate) fn mod_declares_dependencies_in(draft: &mut Draft<'_>, mod_root: &Path) -> bool {
    let descriptor = mod_root.join("descriptor.mod");
    let Ok(text) = draft.text(&descriptor) else {
        return false;
    };
    !descriptor_list_values(&text, "dependencies").is_empty()
}

pub fn resolve_safe_localisation_path(
    mod_root: &Path,
    tag: &str,
    prefix: Option<&str>,
    game_index: Option<&GameIndex>,
) -> PathBuf {
    let mut draft = Draft::disk(mod_root);
    resolve_safe_localisation_path_in(&mut draft, mod_root, tag, prefix, game_index)
}

pub(crate) fn resolve_safe_localisation_path_in(
    draft: &mut Draft<'_>,
    mod_root: &Path,
    tag: &str,
    prefix: Option<&str>,
    game_index: Option<&GameIndex>,
) -> PathBuf {
    let lang = infer_mod_localisation_language_in(draft, mod_root);
    let tag_upper = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();
    let base_name = format!("{tag_upper}_l_{lang}.yml");
    let clean_prefix = prefix
        .map(|p| sanitize_identifier_part(p, ""))
        .filter(|p| !p.is_empty());
    let lang_dir = mod_root.join("localisation").join(lang);

    if let Some(ref pfx) = clean_prefix {
        let prefixed = lang_dir.join(format!("{pfx}_{base_name}"));
        if draft.exists(&prefixed) {
            return prefixed;
        }
    }

    let direct_target = lang_dir.join(&base_name);
    if draft.exists(&direct_target) {
        return direct_target;
    }

    let mod_root_norm = slash_path(mod_root).to_ascii_lowercase();
    let lower_layer_has_same_file = draft.inherited(&direct_target)
        || draft.is_disk()
            && game_index.is_some_and(|index| {
                index.indexed_roots.iter().any(|root| {
                    let root_norm = slash_path(root).to_ascii_lowercase();
                    if root_norm == mod_root_norm {
                        return false;
                    }
                    let candidate_dir = root.join("localisation").join(lang);
                    if candidate_dir.join(&base_name).is_file() {
                        return true;
                    }
                    fs::read_dir(&candidate_dir)
                        .ok()
                        .into_iter()
                        .flatten()
                        .flatten()
                        .any(|entry| {
                            entry
                                .file_name()
                                .to_str()
                                .is_some_and(|name| name.eq_ignore_ascii_case(&base_name))
                        })
                })
            });

    if mod_declares_dependencies_in(draft, mod_root) || lower_layer_has_same_file {
        let safe_prefix = clean_prefix.unwrap_or_else(|| {
            mod_root
                .file_name()
                .and_then(OsStr::to_str)
                .map(|name| sanitize_identifier_part(name, "submod"))
                .unwrap_or_else(|| "submod".to_string())
        });
        return lang_dir.join(format!("{safe_prefix}_{base_name}"));
    }

    direct_target
}

pub fn localisation_language_header_for_path(path: &Path) -> String {
    let norm = slash_path(path);
    if let Some(after) = norm.split("/localisation/").nth(1) {
        if let Some(lang) = after.split('/').next() {
            if !lang.is_empty() && lang != "replace" {
                return format!("l_{lang}:");
            }
        }
    }
    "l_simp_chinese:".to_string()
}

pub fn focus_node_safety_blockers_for_layout(layout: &FocusLayout) -> Vec<String> {
    layout
        .focuses
        .iter()
        .flat_map(focus_node_safety_blockers)
        .collect()
}

pub fn requirement_scope_contract(
    text: &str,
    has_focus_layout: bool,
    tag: &str,
    prefix: &str,
) -> RequirementScopeContract {
    let lower = text.to_ascii_lowercase();
    let wants_focus = has_focus_layout || text.contains("国策") || lower.contains("focus");
    let wants_events = text.contains("事件") || lower.contains("event");
    let wants_ideas =
        text.contains("民族精神") || lower.contains("national spirit") || lower.contains("idea");
    let wants_country_creation = request_explicitly_creates_country_tag(text);
    let wants_country_history = contains_any(text, &["国家历史", "history/countries", "开局政治"]);
    let wants_units = contains_any(
        text,
        &["初始军队", "初始部队", "部队编制", "history/units", "oob"],
    );
    let wants_characters = contains_any(
        text,
        &["创建领袖", "创建领导人", "创建人物", "common/characters"],
    );
    let wants_english = contains_any(text, &["英文本地化", "英文翻译", "localisation/english"]);
    let wants_states = contains_any(text, &["history/states", "州历史", "修改州", "修改省份"]);
    let wants_decisions = text.contains("决议") || lower.contains("decision");
    let wants_technology = text.contains("科技") || lower.contains("technology");
    let wants_gui = lower.contains("gui") || text.contains("特殊界面");

    let mut authorized_systems = Vec::new();
    let mut planned_files = Vec::new();
    if text.contains("mod") || text.contains("MOD") || text.contains("模组") {
        authorized_systems.push("new_mod_descriptor".to_string());
        planned_files.push("descriptor.mod (and launcher-side .mod when requested)".to_string());
    }
    if wants_focus {
        authorized_systems.push("national_focus".to_string());
        planned_files.push(format!("common/national_focus/{prefix}_focus.txt"));
    }
    if wants_ideas {
        authorized_systems.push("national_spirits".to_string());
        planned_files.push(format!("common/ideas/{prefix}_ideas.txt"));
    }
    if wants_events {
        authorized_systems.push("events".to_string());
        planned_files.push(format!("events/{prefix}_events.txt"));
    }
    if wants_focus || wants_ideas || wants_events {
        authorized_systems.push("simplified_chinese_localisation".to_string());
        planned_files.push(format!(
            "localisation/simp_chinese/{}_l_simp_chinese.yml",
            tag.to_ascii_uppercase()
        ));
    }
    for (wanted, system, file) in [
        (
            wants_country_creation,
            "country_definition",
            "common/country_tags and common/countries",
        ),
        (
            wants_country_history,
            "country_history",
            "history/countries",
        ),
        (wants_units, "initial_units", "history/units"),
        (wants_characters, "characters", "common/characters"),
        (
            wants_english,
            "english_localisation",
            "localisation/english",
        ),
        (wants_states, "state_history", "history/states"),
        (wants_decisions, "decisions", "common/decisions"),
        (wants_technology, "technologies", "common/technologies"),
        (
            wants_gui,
            "custom_gui",
            "common/scripted_guis and interface",
        ),
    ] {
        if wanted {
            authorized_systems.push(system.to_string());
            planned_files.push(file.to_string());
        }
    }

    let mut forbidden_without_explicit_request = Vec::new();
    for (wanted, path) in [
        (
            wants_country_creation,
            "common/country_tags and common/countries (do not redefine an existing vanilla tag)",
        ),
        (wants_country_history, "history/countries"),
        (wants_units, "history/units"),
        (wants_characters, "common/characters"),
        (wants_english, "localisation/english"),
        (wants_states, "history/states"),
        (wants_decisions, "common/decisions"),
        (wants_technology, "common/technologies"),
        (wants_gui, "common/scripted_guis and interface/*.gui"),
    ] {
        if !wanted {
            forbidden_without_explicit_request.push(path.to_string());
        }
    }

    authorized_systems.sort();
    authorized_systems.dedup();
    planned_files.sort();
    planned_files.dedup();
    forbidden_without_explicit_request.sort();
    forbidden_without_explicit_request.dedup();

    RequirementScopeContract {
        authorized_systems,
        minimum_events: requested_minimum(text, &["事件", "event", "events"]),
        minimum_ideas: requested_minimum(
            text,
            &[
                "民族精神",
                "national spirit",
                "national spirits",
                "idea",
                "ideas",
            ],
        ),
        planned_files,
        forbidden_without_explicit_request,
        rules: vec![
            "A new mod authorizes a new folder, not every HOI4 subsystem.".to_string(),
            "Create only files required by explicit requirements or unavoidable runtime wiring."
                .to_string(),
            "Do not create empty placeholder files or speculative country/history/unit/character files."
                .to_string(),
            "Do not rename, paraphrase, add, remove, or aesthetically rearrange spreadsheet focuses."
                .to_string(),
            "Every referenced sprite, modifier, technology, equipment, sub-unit, state, and province must be locally observed or game/dependency indexed."
                .to_string(),
            "Warnings about unresolved game resources are unfinished work; do not report validation success until indexed validation is clean."
                .to_string(),
            "LLMs must submit structured focus, decision, event, and national-spirit inputs to Rust generators; they must not handwrite common/national_focus, common/decisions, common/ideas, or events scripts unless the user explicitly requests direct manual Clausewitz/file editing."
                .to_string(),
            "General requests such as create a mod, make it complete, fix it, or add content are not permission for manual script editing; only the user's explicit request to handwrite or directly edit those script files is an exception."
                .to_string(),
            "Without that explicit user exception, if a requested field is not supported by the generator, extend the generator first instead of bypassing it with manual Clausewitz code."
                .to_string(),
        ],
    }
}

fn requested_minimum(text: &str, nouns: &[&str]) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    for noun in nouns {
        let noun = noun.to_ascii_lowercase();
        let Some(position) = lower.find(&noun) else {
            continue;
        };
        let before = lower[..position]
            .chars()
            .rev()
            .take(16)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();
        let after = lower[position + noun.len()..]
            .chars()
            .take(24)
            .collect::<String>();
        let after_digits = after
            .split(|ch: char| !ch.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<usize>().ok())
            .collect::<Vec<_>>();
        if let Some(value) = after_digits.first() {
            return Some(*value);
        }
        let before_digits = before
            .split(|ch: char| !ch.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<usize>().ok())
            .collect::<Vec<_>>();
        if let Some(value) = before_digits.last() {
            return Some(*value);
        }
    }
    None
}

pub fn requirement_scope_contract_json(scope: &RequirementScopeContract) -> String {
    format!(
        "{{\"minimal_modification\": true, \"authorized_systems\": {}, \"minimums\": {{\"events\": {}, \"national_spirits\": {}}}, \"planned_files\": {}, \"forbidden_without_explicit_request\": {}, \"rules\": {}}}",
        json_array(&scope.authorized_systems),
        scope
            .minimum_events
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        scope
            .minimum_ideas
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_array(&scope.planned_files),
        json_array(&scope.forbidden_without_explicit_request),
        json_array(&scope.rules)
    )
}

pub fn focus_layout_json(layout: &FocusLayout, tag: &str, prefix: &str) -> String {
    let focus_blocking_safety_count = layout
        .focuses
        .iter()
        .flat_map(focus_node_safety_blockers)
        .count();
    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"schema\": \"hoi4skill.focus_layout.v1\",\n");
    out.push_str(&format!("  \"tag\": {},\n", json_str(tag)));
    out.push_str(&format!("  \"prefix\": {},\n", json_str(prefix)));
    out.push_str(&format!(
        "  \"focus_blocking_safety_count\": {},\n",
        focus_blocking_safety_count
    ));
    out.push_str(&format!("  \"tree_id\": {},\n", json_str(&layout.tree_id)));
    out.push_str(&format!(
        "  \"safety\": {},\n",
        focus_layout_safety_json(layout)
    ));
    out.push_str("  \"rows\": [\n");
    for (i, row) in layout.rows.iter().enumerate() {
        comma(&mut out, i, "    ");
        out.push_str(&format!(
            "{{\"y\": {}, \"tokens\": {}, \"focuses\": {}}}",
            row.y,
            json_array(&row.tokens),
            json_array(&row.focus_ids)
        ));
    }
    out.push_str("\n  ],\n  \"focuses\": [\n");
    for (i, f) in layout.focuses.iter().enumerate() {
        comma(&mut out, i, "    ");
        out.push_str(&format!(
            "{{\"title\": {}, \"id\": {}, \"icon\": {}, \"x\": {}, \"y\": {}, \"worksheet_x\": {}, \"worksheet_y\": {}, \"relative_position_id\": {}, \"row\": {}, \"column\": {}, \"prerequisite\": {}, \"mutually_exclusive\": {}, \"completion_reward\": {}, \"safety\": {}}}",
            json_str(&f.title),
            json_str(&f.id),
            json_optional_str(f.icon.as_deref()),
            f.relative_x.unwrap_or(f.x),
            f.relative_y.unwrap_or(f.y),
            f.x,
            f.y,
            json_optional_str(f.relative_position_id.as_deref()),
            f.row,
            f.column,
            json_array(&f.prerequisite),
            json_array(&f.mutually_exclusive),
            json_array(&f.completion_reward),
            focus_node_safety_json(f)
        ));
    }
    out.push_str("\n  ],\n  \"mutually_exclusive\": [\n");
    for (i, (left, right, row)) in layout.mutuals.iter().enumerate() {
        comma(&mut out, i, "    ");
        out.push_str(&format!(
            "{{\"left\": {}, \"right\": {}, \"row\": {}}}",
            json_str(left),
            json_str(right),
            row
        ));
    }
    out.push_str("\n  ]\n}\n");
    out
}

pub fn focus_layout_safety_json(layout: &FocusLayout) -> String {
    let blockers = layout
        .focuses
        .iter()
        .flat_map(focus_node_safety_blockers)
        .collect::<Vec<_>>();
    focus_safety_json_from_blockers(&blockers)
}

pub fn focus_node_safety_json(focus: &FocusNode) -> String {
    let blockers = focus_node_safety_blockers(focus);
    focus_safety_json_from_blockers(&blockers)
}

pub fn focus_node_safety_blockers(focus: &FocusNode) -> Vec<String> {
    let mut blockers = Vec::new();
    for line in &focus.completion_reward {
        if let Some(marker) = unresolved_generation_marker(line) {
            blockers.push(format!(
                "focus `{}` completion_reward contains unresolved marker `{marker}`: {}",
                focus.title, line
            ));
        } else if line.contains('<') || line.contains('>') {
            blockers.push(format!(
                "focus `{}` completion_reward contains unresolved placeholder: {}",
                focus.title, line
            ));
        }
    }
    blockers
}

pub fn focus_safety_json_from_blockers(blockers: &[String]) -> String {
    let status = if blockers.is_empty() {
        "verified_shape"
    } else {
        "blocked"
    };
    format!(
        "{{\"status\": {}, \"final_code_allowed\": {}, \"blockers\": {}}}",
        json_str(status),
        json_bool(blockers.is_empty()),
        json_array(blockers)
    )
}

pub fn extract_card_text(text: &str, allowed: &[&str]) -> String {
    let mut out = String::new();
    let mut active = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((key, _)) = split_field(trimmed) {
            if allowed.contains(&key) {
                active = true;
            } else if is_workflow_card_header(key) {
                active = false;
            }
        }
        if active {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

pub fn extract_focus_layout_text(text: &str) -> String {
    let mut out = String::new();
    let mut active = false;
    let mut saw_marker = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((key, value)) = split_field(trimmed) {
            if matches!(key, "国策树" | "国策布局" | "国策路线" | "国策草图") {
                active = true;
                saw_marker = true;
                if !value.trim().is_empty() {
                    out.push_str(value.trim());
                    out.push('\n');
                }
                continue;
            }
            if active && is_workflow_card_header(key) {
                active = false;
            }
            if active && is_focus_layout_explanatory_field(key, value) {
                continue;
            }
        }
        if active && !is_focus_layout_noise_line(trimmed) {
            out.push_str(line);
            out.push('\n');
        }
    }
    if saw_marker {
        return out;
    }
    if !has_workflow_card_header(text) && looks_like_focus_layout(text) {
        text.to_string()
    } else {
        String::new()
    }
}

pub fn is_focus_layout_explanatory_field(key: &str, value: &str) -> bool {
    let key = key.trim();
    if matches!(
        key,
        "说明" | "注释" | "备注" | "注意" | "解释" | "输出" | "代码"
    ) {
        return true;
    }
    let value = value.trim();
    value.is_empty()
        && matches!(
            key,
            "下面" | "以下" | "如下" | "国策树代码" | "国策布局说明"
        )
}

pub fn is_focus_layout_noise_line(trimmed: &str) -> bool {
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with("```") || trimmed == "~~~" || trimmed.starts_with("~~~") {
        return true;
    }
    if trimmed.starts_with('#') && !is_focus_layout_reward_comment(trimmed) {
        return true;
    }
    if contains_any(
        trimmed,
        &[
            "下面是按",
            "下面是你要的",
            "下面是国策",
            "以下是按",
            "以下是你要的",
            "以下是国策",
            "如你所说",
            "我将为",
            "我会为",
        ],
    ) && !trimmed.contains('|')
        && split_focus_line(trimmed).len() <= 1
    {
        return true;
    }
    false
}

pub fn is_focus_layout_reward_comment(trimmed: &str) -> bool {
    let Some(comment) = trimmed.trim_start().strip_prefix('#') else {
        return false;
    };
    let comment = comment.trim_start();
    comment.starts_with("completion_reward:")
        || comment.starts_with("completion_reward：")
        || comment.starts_with("国策效果:")
        || comment.starts_with("国策效果：")
}

pub fn is_workflow_card_header(key: &str) -> bool {
    is_feature_card_header(key)
        || matches!(
            normalise_workflow_lane_label(key).as_str(),
            "事件"
                | "event"
                | "动态修正"
                | "dynamicmodifier"
                | "本地化"
                | "localisation"
                | "localization"
                | "loc"
        )
}

pub fn has_workflow_card_header(text: &str) -> bool {
    text.lines().any(|line| {
        split_field(line.trim())
            .map(|(key, _)| is_workflow_card_header(key))
            .unwrap_or(false)
    })
}

pub fn looks_like_focus_layout(text: &str) -> bool {
    let mut non_empty = 0usize;
    let mut structured = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if split_field(trimmed).is_some() {
            return false;
        }
        non_empty += 1;
        let tokens = split_focus_line(trimmed);
        if tokens.len() > 1 || tokens.iter().any(|token| is_mutual_token(token)) {
            structured = true;
        }
    }
    non_empty >= 2 && structured
}

pub fn json_optional_raw(value: Option<&str>) -> String {
    value
        .map(|raw| raw.trim().to_string())
        .unwrap_or_else(|| "null".to_string())
}

pub fn localisation_item_spec(raw: &str) -> (String, String) {
    if let Some((id, title)) = raw.split_once('=') {
        (
            sanitize_localisation_key(id.trim(), "key"),
            title.trim().to_string(),
        )
    } else {
        let id = sanitize_localisation_key(raw.trim(), "key");
        (id, "TODO".to_string())
    }
}

pub fn sanitize_localisation_key(value: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut last_us = false;
    for ch in value.trim().chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | ':') {
            out.push(ch);
            last_us = false;
        } else if !out.is_empty() && !last_us {
            out.push('_');
            last_us = true;
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}

pub fn push_localisation_title_desc_section(
    out: &mut String,
    items: &[(String, String)],
    kind: &str,
) {
    if items.is_empty() {
        out.push_str(&format!("  # TODO: add {kind} localisation keys here\n"));
        return;
    }
    for (key, title) in items {
        out.push_str(&format!(
            "  {}:0 \"{}\"\n",
            sanitize_localisation_key(key, kind),
            title.replace('"', "\\\"")
        ));
        out.push_str(&format!(
            "  {}_desc:0 \"{}描述\"\n",
            sanitize_localisation_key(key, kind),
            title.replace('"', "\\\"")
        ));
    }
}

pub fn request_explicitly_creates_country_tag(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    contains_any(
        text,
        &[
            "创建新国家",
            "创建一个新国家",
            "新建国家",
            "新建一个国家",
            "建立新国家",
            "建立一个新国家",
            "创建国家TAG",
            "创建国家tag",
            "新建TAG",
            "新建tag",
            "创建新TAG",
            "创建新tag",
            "建立新TAG",
            "建立新tag",
            "建立一个新TAG",
            "建立一个新tag",
            "自定义TAG",
            "自定义tag",
        ],
    ) || lower.contains("create a new country")
        || lower.contains("create new country")
        || lower.contains("create a new tag")
        || lower.contains("create new tag")
}
