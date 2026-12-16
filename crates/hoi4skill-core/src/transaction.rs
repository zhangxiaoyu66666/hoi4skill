//! P3 structured author transactions and narrow Rust-side code assembly.

use crate::*;

pub struct CodeTemplate {
    pub id: &'static str,
    pub kind: &'static str,
    pub required_fields: Vec<&'static str>,
    pub note: &'static str,
}

pub struct WriterCoverageRow {
    pub system: &'static str,
    pub command: &'static str,
    pub status: &'static str,
    pub mutation: &'static str,
    pub final_gate: &'static str,
}

pub fn writer_coverage_rows() -> Vec<WriterCoverageRow> {
    vec![
        WriterCoverageRow {
            system: "content_registry",
            command: "apply-author-transaction",
            status: "direct_writer",
            mutation: "registry_manifest",
            final_gate: "content_registry_review",
        },
        WriterCoverageRow {
            system: "history",
            command: "history-transaction-apply",
            status: "review_pack_writer",
            mutation: "patch_pack",
            final_gate: "validate --strict-code-index",
        },
        WriterCoverageRow {
            system: "state_history",
            command: "state-transaction-apply --write-overrides",
            status: "direct_writer",
            mutation: "target_state_override",
            final_gate: "validate --strict-code-index",
        },
        WriterCoverageRow {
            system: "map_supply",
            command: "supply-network-apply --write-overrides",
            status: "direct_writer",
            mutation: "target_network_override",
            final_gate: "map-release-gate",
        },
        WriterCoverageRow {
            system: "map_topology",
            command: "map-topology-gate",
            status: "manual_gate",
            mutation: "no_direct_write",
            final_gate: "manual-confirmed + map-release-gate",
        },
        WriterCoverageRow {
            system: "gui",
            command: "apply-gui-intent",
            status: "direct_writer",
            mutation: "gui_files_after_final_check",
            final_gate: "gui-runtime-evidence-contract",
        },
        WriterCoverageRow {
            system: "asset",
            command: "import-generated-icon",
            status: "direct_writer",
            mutation: "asset_manifest",
            final_gate: "validate asset references",
        },
        WriterCoverageRow {
            system: "localisation",
            command: "translate-localisation --apply",
            status: "direct_writer",
            mutation: "localisation_files",
            final_gate: "localisation-token-check",
        },
    ]
}

pub fn writer_coverage_row_json(row: &WriterCoverageRow) -> String {
    format!(
        "{{\"system\": {}, \"command\": {}, \"status\": {}, \"mutation\": {}, \"final_gate\": {}}}",
        json_str(row.system),
        json_str(row.command),
        json_str(row.status),
        json_str(row.mutation),
        json_str(row.final_gate)
    )
}

pub fn code_templates() -> Vec<CodeTemplate> {
    vec![
        CodeTemplate {
            id: "national_spirit_modifier",
            kind: "national_spirit",
            required_fields: vec!["id", "picture", "modifier", "value"],
            note: "country-scope idea modifier block",
        },
        CodeTemplate {
            id: "focus_completion_reward",
            kind: "focus",
            required_fields: vec!["id", "completion_reward"],
            note: "focus shell with completion_reward assembled from verified effects",
        },
        CodeTemplate {
            id: "country_event_option",
            kind: "event",
            required_fields: vec!["namespace", "id", "title", "desc", "option"],
            note: "country_event skeleton with registered localisation keys",
        },
        CodeTemplate {
            id: "iterator_limit_effect",
            kind: "scripted_effect",
            required_fields: vec!["iterator", "condition", "effect"],
            note: "iterator + limit + scoped effect shape",
        },
    ]
}

pub fn infer_content_kind(text: &str) -> &'static str {
    if text.contains("民族精神") {
        "national_spirit"
    } else if text.contains("事件") {
        "event"
    } else if text.contains("决议") {
        "decision"
    } else if text.contains("国策") {
        "focus"
    } else {
        "content"
    }
}

pub fn infer_content_title(text: &str, kind: &str) -> String {
    let marker = match kind {
        "national_spirit" => "民族精神",
        "event" => "事件",
        "decision" => "决议",
        "focus" => "国策",
        _ => "",
    };
    if marker.is_empty() {
        return "生成内容".to_string();
    }
    let after = text.split(marker).nth(1).unwrap_or(text);
    after
        .split(['：', ':', '\n', '，', ','])
        .find(|part| {
            let trimmed = part.trim();
            !trimmed.is_empty() && trimmed != "添加" && trimmed != "增加"
        })
        .map(|part| {
            part.trim()
                .trim_start_matches("添加")
                .trim_start_matches("增加")
                .trim()
                .to_string()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "生成内容".to_string())
}

pub fn infer_effect_text(text: &str) -> String {
    text.split("效果")
        .nth(1)
        .map(|part| part.trim_matches(['：', ':', '\n', ' ']).to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
}

pub fn render_author_transaction_json(
    kind: &str,
    id: &str,
    title: &str,
    effect_text: &str,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"kind\": {},\n  \"id\": {},\n  \"title\": {},\n  \"effect_text\": {},\n  \"operations\": {},\n  \"next_commands\": {}\n}}\n",
        json_str("hoi4skill.author_mod_intent.v1"),
        json_str("transaction_planned"),
        json_str(kind),
        json_str(id),
        json_str(title),
        json_str(effect_text),
        json_array(&[
            "register-content".to_string(),
            "code-template-recommend".to_string(),
            "assemble-code after symbol-registration-audit and scope-compat-audit pass".to_string(),
        ]),
        json_array(&[
            "hoi4skill apply-author-transaction --input <transaction.json> --execute --output .hoi4skill/content_registry.json".to_string(),
            "hoi4skill symbol-registration-audit --kind modifier --symbol <modifier> --require-passed".to_string(),
        ])
    )
}

pub fn mod_transaction_contains_raw_clausewitz(text: &str) -> bool {
    [
        "completion_reward = {",
        "ideas = {",
        "country_event = {",
        "namespace =",
        "option = {",
        "visible = {",
        "available = {",
        "effect = {",
        "state = {",
        "strategic_region = {",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

pub fn mod_transaction_normalize_system(system: &str) -> &'static str {
    match system.to_ascii_lowercase().as_str() {
        "focus" | "national_focus" => "focus",
        "event" | "events" => "event",
        "idea" | "national_spirit" | "spirit" => "idea",
        "decision" | "decisions" => "decision",
        "gui" | "interface" => "gui",
        "history" | "oob" | "country_history" | "state_history" => "history",
        "map" | "province" | "state" => "map",
        "asset" | "sprite" | "flag" | "icon" => "asset",
        "localisation" | "localization" | "loc" => "localisation",
        _ => "content",
    }
}

fn mod_transaction_system_from_schema(schema: &str) -> &'static str {
    if schema.contains("focus") {
        "focus"
    } else if schema.contains("event") || schema.contains("route") || schema.contains("on_action") {
        "event"
    } else if schema.contains("idea") || schema.contains("dynamic_modifier") {
        "idea"
    } else if schema.contains("decision") {
        "decision"
    } else if schema.contains("gui") {
        "gui"
    } else if schema.contains("history") || schema.contains("oob") || schema.contains("tech") {
        "history"
    } else if schema.contains("map")
        || schema.contains("province")
        || schema.contains("supply")
        || schema.contains("strategic_region")
    {
        "map"
    } else if schema.contains("asset") || schema.contains("icon") || schema.contains("flag") {
        "asset"
    } else if schema.contains("localisation") || schema.contains("localization") {
        "localisation"
    } else {
        "content"
    }
}

pub fn mod_transaction_systems_from_child_plan(
    schema: &str,
    text: &str,
    changed_files: &[String],
) -> Vec<&'static str> {
    let mut systems = BTreeSet::new();
    for system in mod_transaction_json_string_values(text, "system") {
        systems.insert(mod_transaction_normalize_system(&system));
    }
    for file in changed_files {
        systems.insert(mod_transaction_normalize_system(mod_transaction_file_lane(
            file,
        )));
    }
    if systems.is_empty() {
        systems.insert(mod_transaction_system_from_schema(schema));
    }
    systems.into_iter().collect()
}

pub fn mod_transaction_changed_files_for_system(
    system: &str,
    changed_files: &[String],
) -> Vec<String> {
    let mut files = changed_files
        .iter()
        .filter(|file| mod_transaction_normalize_system(mod_transaction_file_lane(file)) == system)
        .cloned()
        .collect::<Vec<_>>();
    if files.is_empty() {
        files = changed_files.to_vec();
    }
    files
}

pub fn mod_transaction_operation_json(
    operation_id: &str,
    system: &str,
    intent_kind: &str,
    status: &str,
    changed_file: &str,
    source_kind: &str,
    source_evidence: &str,
    risk: &str,
    writer: &str,
    required_scopes: &[String],
    required_symbols: &[String],
    ok: bool,
    blocker: Option<&str>,
) -> String {
    format!(
        "    {{\"operation_id\": {}, \"lane\": {}, \"system\": {}, \"intent_kind\": {}, \"status\": {}, \"target_file\": {}, \"changed_file\": {}, \"source_kind\": {}, \"source_evidence\": {}, \"risk\": {}, \"writer\": {}, \"required_scopes\": {}, \"required_symbols\": {}, \"ok\": {}, \"blocker\": {}}}",
        json_str(operation_id),
        json_str(system),
        json_str(system),
        json_str(intent_kind),
        json_str(status),
        json_str(changed_file),
        json_str(changed_file),
        json_str(source_kind),
        json_str(source_evidence),
        json_str(risk),
        json_str(writer),
        json_array(required_scopes),
        json_array(required_symbols),
        json_bool(ok),
        json_optional_str(blocker)
    )
}

pub fn mod_transaction_required_scopes(system: &str) -> Vec<String> {
    match system {
        "focus" => vec!["focus".to_string(), "country_reward".to_string()],
        "event" => vec!["event".to_string(), "country_or_state_event".to_string()],
        "idea" => vec!["country".to_string(), "idea_container".to_string()],
        "decision" => vec!["country".to_string(), "decision_category".to_string()],
        "gui" => vec!["scripted_gui".to_string(), "interface_window".to_string()],
        "history" => vec![
            "country_history".to_string(),
            "state_history".to_string(),
            "oob".to_string(),
        ],
        "map" => vec![
            "state".to_string(),
            "province".to_string(),
            "map_file".to_string(),
        ],
        "asset" => vec!["gfx".to_string(), "sprite".to_string()],
        "localisation" => vec!["localisation_key".to_string(), "token".to_string()],
        _ => vec!["content".to_string()],
    }
}

pub fn mod_transaction_required_symbols(system: &str) -> Vec<String> {
    match system {
        "focus" => vec![
            "focus_id".to_string(),
            "effect".to_string(),
            "trigger".to_string(),
        ],
        "event" => vec![
            "event_id".to_string(),
            "effect".to_string(),
            "trigger".to_string(),
        ],
        "idea" => vec![
            "idea_id".to_string(),
            "modifier".to_string(),
            "sprite".to_string(),
        ],
        "decision" => vec![
            "decision_id".to_string(),
            "decision_category".to_string(),
            "effect".to_string(),
        ],
        "gui" => vec!["scripted_gui_id".to_string(), "window_name".to_string()],
        "history" => vec![
            "country_tag".to_string(),
            "state_id".to_string(),
            "province_id".to_string(),
            "technology".to_string(),
            "unit_type".to_string(),
        ],
        "map" => vec![
            "state_id".to_string(),
            "province_id".to_string(),
            "building".to_string(),
            "resource".to_string(),
        ],
        "asset" => vec!["sprite_id".to_string(), "texture_path".to_string()],
        "localisation" => vec!["localisation_key".to_string(), "scripted_token".to_string()],
        _ => vec!["content_id".to_string()],
    }
}

pub fn mod_transaction_dependency_edges(changed_files: &[String]) -> Vec<String> {
    let lanes = changed_files
        .iter()
        .map(|file| mod_transaction_file_lane(file))
        .collect::<BTreeSet<_>>();
    let mut edges = Vec::new();
    if lanes.contains("localisation")
        && lanes
            .iter()
            .any(|lane| ["focus", "event", "idea", "decision", "gui"].contains(lane))
    {
        edges.push("localisation -> content_text_refs".to_string());
    }
    if lanes.contains("asset")
        && lanes
            .iter()
            .any(|lane| ["focus", "idea", "decision", "event", "gui"].contains(lane))
    {
        edges.push("asset -> sprite_refs".to_string());
    }
    if lanes.contains("map") && lanes.contains("history") {
        edges.push("map/province evidence -> history/OOB placement".to_string());
    }
    if lanes.contains("gui") && lanes.contains("decision") {
        edges.push("decision route -> scripted_gui mount".to_string());
    }
    if lanes.contains("event") && lanes.contains("focus") {
        edges.push("focus completion_reward -> event trigger".to_string());
    }
    if edges.is_empty() {
        edges.push("single_lane_transaction".to_string());
    }
    edges
}

fn mod_transaction_file_lane(file: &str) -> &'static str {
    let normalized = file.replace('\\', "/").to_ascii_lowercase();
    if normalized.starts_with("common/national_focus/") {
        "focus"
    } else if normalized.starts_with("events/") {
        "event"
    } else if normalized.starts_with("common/ideas/") {
        "idea"
    } else if normalized.starts_with("common/decisions/") {
        "decision"
    } else if normalized.starts_with("gfx/")
        || normalized.contains("sprite")
        || normalized.contains("flag")
        || normalized.ends_with(".gfx")
    {
        "asset"
    } else if normalized.starts_with("interface/")
        || normalized.starts_with("common/scripted_guis/")
        || normalized.ends_with(".gui")
    {
        "gui"
    } else if normalized.starts_with("history/") {
        "history"
    } else if normalized.starts_with("map/") || normalized.starts_with("history/states/") {
        "map"
    } else if normalized.starts_with("localisation/") || normalized.starts_with("localization/") {
        "localisation"
    } else {
        "content"
    }
}

fn mod_transaction_json_string_values(text: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\":");
    let mut out = Vec::new();
    let mut offset = 0;
    while let Some(start) = text[offset..].find(&marker) {
        let value_start = offset + start + marker.len();
        let rest = text[value_start..].trim_start();
        if let Some(rest) = rest.strip_prefix('"') {
            let mut value = String::new();
            let mut escaped = false;
            for ch in rest.chars() {
                if escaped {
                    value.push(match ch {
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
                    out.push(value);
                    break;
                } else {
                    value.push(ch);
                }
            }
        }
        offset = value_start;
    }
    out.sort();
    out.dedup();
    out
}

pub fn mod_transaction_rollback_record_json_array(changed_files: &[String]) -> String {
    changed_files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            format!(
                "    {{\"id\": {}, \"target_file\": {}, \"strategy\": {}, \"required_before_write\": true}}",
                json_str(&format!("rollback_{:03}", index + 1)),
                json_str(file),
                json_str("backup_or_vcs_restore")
            )
        })
        .collect::<Vec<_>>()
        .join(",\n")
}

pub fn mod_transaction_review_pack_contract_json() -> String {
    let mut map = BTreeMap::new();
    map.insert(
        "required_fields".to_string(),
        json_array(&[
            "operations".to_string(),
            "dependency_graph".to_string(),
            "changed_files".to_string(),
            "created_files".to_string(),
            "deleted_files".to_string(),
            "rollback_records".to_string(),
            "questions".to_string(),
            "blockers".to_string(),
            "final_gates".to_string(),
        ]),
    );
    map.insert(
        "apply_requirements".to_string(),
        json_array(&[
            "--execute".to_string(),
            "--final-check".to_string(),
            "--atomic".to_string(),
            "--require-passed".to_string(),
        ]),
    );
    map.insert(
        "writer_boundary".to_string(),
        json_str("writers consume ModTransaction operations and may not bypass review pack"),
    );
    json_raw_object(&map)
}

pub fn mod_transaction_review_pack_json(
    output_dir: &Path,
    changed_path: &Path,
    rollback_path: &Path,
) -> String {
    let mut map = BTreeMap::new();
    map.insert(
        "output_dir".to_string(),
        json_str(&output_dir.display().to_string()),
    );
    map.insert(
        "changed_files_report".to_string(),
        json_str(&changed_path.display().to_string()),
    );
    map.insert(
        "rollback_plan".to_string(),
        json_str(&rollback_path.display().to_string()),
    );
    map.insert(
        "ready_for_downstream_writers".to_string(),
        json_bool(true).to_string(),
    );
    map.insert(
        "rules".to_string(),
        json_array(&[
            "review pack is generated before downstream writer mutation".to_string(),
            "rollback plan must be preserved with the apply report".to_string(),
            "changed_files are the only repair/apply surface for follow-up agents".to_string(),
        ]),
    );
    json_raw_object(&map)
}

pub fn mod_transaction_intent_source(
    input: Option<&Path>,
    has_text: bool,
    has_child_plans: bool,
) -> String {
    if let Some(input) = input {
        input
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("file")
            .to_string()
    } else if has_text {
        "text".to_string()
    } else if has_child_plans {
        "child_plans".to_string()
    } else {
        "unknown".to_string()
    }
}

pub fn mod_transaction_evidence(
    mod_root: &Path,
    game_root: Option<&Path>,
    dependency_roots: &[PathBuf],
    input_path: Option<&Path>,
    child_plans: &[PathBuf],
) -> Vec<String> {
    let mut out = vec![format!("target:{}", mod_root.display())];
    if let Some(game_root) = game_root {
        out.push(format!("game:{}", game_root.display()));
    }
    for root in dependency_roots {
        out.push(format!("parent:{}", root.display()));
    }
    if let Some(input_path) = input_path {
        out.push(format!("intent_source:{}", input_path.display()));
    }
    for child in child_plans {
        out.push(format!("child_plan:{}", child.display()));
    }
    out
}

pub fn mod_transaction_json_string_array(text: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\": [");
    let Some(start) = text.find(&marker) else {
        return Vec::new();
    };
    let rest = &text[start + marker.len()..];
    let Some(end) = rest.find(']') else {
        return Vec::new();
    };
    rest[..end]
        .split(',')
        .filter_map(|raw| {
            let trimmed = raw.trim().trim_matches('"');
            (!trimmed.is_empty()).then(|| trimmed.replace("\\\"", "\"").replace("\\\\", "\\"))
        })
        .collect()
}

pub fn mod_transaction_rollback_markdown(input: &Path, changed_files: &[String]) -> String {
    let mut out = String::new();
    out.push_str("# Mod Transaction Rollback Plan\n\n");
    out.push_str(&format!("- input: `{}`\n", input.display()));
    out.push_str("- action: restore changed files from VCS or backup if any final gate fails.\n\n");
    out.push_str("## Changed Files\n\n");
    for file in changed_files {
        out.push_str(&format!("- `{file}`\n"));
    }
    out
}

pub fn render_author_one_shot_plan_json(
    request: &str,
    kind: &str,
    id: &str,
    title: &str,
    effect_text: &str,
    transaction: &str,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"direct_write\": false,\n  \"request\": {},\n  \"transaction_plan\": {},\n  \"registered_items\": [{{\"kind\": {}, \"id\": {}, \"title\": {}, \"effect_text\": {}}}],\n  \"questions\": [],\n  \"blockers\": [],\n  \"next_commands\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.author_one_shot_plan.v1"),
        json_str("transaction_plan_ready"),
        json_str(request),
        transaction,
        json_str(kind),
        json_str(id),
        json_str(title),
        json_str(effect_text),
        json_array(&[
            "hoi4skill apply-author-transaction --input <plan.transaction_plan> --execute --final-check".to_string(),
            "hoi4skill validate <mod-root> --game-root <HOI4 root> --strict-code-index".to_string(),
        ]),
        json_str("author-one-shot never writes final game files; every ID must be registered and applied through reviewable transaction gates")
    )
}

pub fn render_content_registry_json(
    kind: &str,
    id: &str,
    title: &str,
    effect_text: &str,
    status: &str,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"records\": [{{\"kind\": {}, \"id\": {}, \"title\": {}, \"effect_text\": {}}}],\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.content_registry.v1"),
        json_str(status),
        json_str(kind),
        json_str(id),
        json_str(title),
        json_str(effect_text),
        json_str("registered content may be referenced by later writers; unregistered IDs must not be assembled into final code")
    )
}

pub fn render_code_templates(templates: &[CodeTemplate]) -> String {
    templates
        .iter()
        .map(|template| {
            let fields = template
                .required_fields
                .iter()
                .map(|field| (*field).to_string())
                .collect::<Vec<_>>();
            format!(
                "{{\"id\": {}, \"kind\": {}, \"required_fields\": {}, \"note\": {}}}",
                json_str(template.id),
                json_str(template.kind),
                json_array(&fields),
                json_str(template.note)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn json_field(text: &str, field: &str) -> Option<String> {
    let pattern = format!("\"{field}\"");
    let pos = text.find(&pattern)?;
    parse_json_string_after_transaction_colon(&text[pos + pattern.len()..])
}

fn parse_json_string_after_transaction_colon(text: &str) -> Option<String> {
    let colon = text.find(':')?;
    let mut chars = text[colon + 1..].chars().peekable();
    while matches!(chars.peek(), Some(ch) if ch.is_whitespace()) {
        chars.next();
    }
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for ch in chars {
        if escaped {
            out.push(ch);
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

pub fn transaction_modifier_scope(modifier: &str) -> &'static str {
    let lower = modifier.to_ascii_lowercase();
    if lower.contains("mio") {
        "mio"
    } else if lower.contains("state") || lower.contains("resource") || lower.contains("local_") {
        "state"
    } else if lower.contains("political_power")
        || lower.contains("stability")
        || lower.contains("war_support")
        || lower.contains("justify_war_goal")
    {
        "country_tag"
    } else {
        "shared"
    }
}

pub fn transaction_modifier_scope_compatible(scope: &str, container: &str) -> bool {
    matches!(
        (scope, container),
        ("country_tag", "national_spirit") | ("shared", _)
    )
}
