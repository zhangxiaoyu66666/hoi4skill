//! P2 safety gates: registered symbols, legal conditions, scope-compatible
//! modifiers, and iterator plans.

use crate::*;

pub fn semantic_repair_error_type(query: &str, kind: Option<&str>) -> String {
    let lower = query.to_ascii_lowercase();
    if lower.contains("stale") || lower.contains("旧模板") || lower.contains("hash changed") {
        "stale_template".to_string()
    } else if lower.contains("container") || lower.contains("容器") {
        "wrong_container".to_string()
    } else if lower.contains("scope") || lower.contains("作用域") {
        "wrong_scope".to_string()
    } else if lower.contains("runtime") || lower.contains("error.log") {
        "missing_runtime_evidence".to_string()
    } else if lower.contains("sprite") || lower.contains("gfx") || lower.contains("picture") {
        "unknown_sprite".to_string()
    } else if matches!(kind, Some("modifier" | "modifiers")) || lower.contains("modifier") {
        "unknown_modifier".to_string()
    } else if matches!(kind, Some("effect" | "effects")) || lower.contains("effect") {
        "unknown_effect".to_string()
    } else if matches!(kind, Some("trigger" | "triggers")) || lower.contains("trigger") {
        "unknown_trigger".to_string()
    } else if matches!(kind, Some("tag" | "country_tag" | "country_tags")) || lower.contains("tag")
    {
        "unknown_tag".to_string()
    } else if matches!(kind, Some("state" | "province"))
        || lower.contains("state")
        || lower.contains("province")
    {
        "unknown_map_symbol".to_string()
    } else {
        "unknown_symbol".to_string()
    }
}

pub fn semantic_repair_kind_for_error(error_type: &str) -> Option<&'static str> {
    match error_type {
        "unknown_modifier" => Some("modifier"),
        "unknown_effect" => Some("effect"),
        "unknown_trigger" => Some("trigger"),
        "unknown_sprite" => Some("sprite"),
        "unknown_tag" => Some("tag"),
        "unknown_map_symbol" => Some("state"),
        _ => None,
    }
}

pub fn semantic_repair_symbol(query: &str, kind: Option<&str>) -> Option<String> {
    if let Some(value) = semantic_backticked_value(query) {
        return Some(value);
    }
    let lower = query.to_ascii_lowercase();
    for marker in [
        "unknown modifier ",
        "unknown effect ",
        "unknown trigger ",
        "unknown sprite ",
        "unknown tag ",
    ] {
        if let Some(start) = lower.find(marker) {
            return semantic_word_at(query, start + marker.len());
        }
    }
    if kind.is_some() {
        query
            .split_whitespace()
            .find(|token| {
                token
                    .chars()
                    .any(|ch| ch == '_' || ch.is_ascii_alphanumeric())
            })
            .map(|token| token.trim_matches(['`', '"', '\'', ',', ';']).to_string())
            .filter(|token| !token.is_empty())
    } else {
        None
    }
}

fn semantic_backticked_value(query: &str) -> Option<String> {
    let start = query.find('`')?;
    let rest = &query[start + 1..];
    let end = rest.find('`')?;
    Some(rest[..end].trim().to_string()).filter(|value| !value.is_empty())
}

fn semantic_word_at(query: &str, start: usize) -> Option<String> {
    query[start..]
        .split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | ';' | ':' | '：'))
        .next()
        .map(|value| value.trim_matches(['`', '"', '\'']).to_string())
        .filter(|value| !value.is_empty())
}

pub fn semantic_repair_candidates(
    index: &GameIndex,
    kind: &str,
    symbol: &str,
    limit: usize,
) -> EngineResult<Vec<String>> {
    let catalog = symbol_catalog(index, kind)?;
    let mut symbols = Vec::new();
    if catalog.contains(symbol) {
        symbols.push(symbol.to_string());
    }
    for candidate in nearest_symbols(symbol, catalog, limit) {
        if !symbols.contains(&candidate) {
            symbols.push(candidate);
        }
    }
    Ok(symbols
        .into_iter()
        .take(limit)
        .map(|candidate| {
            format!(
                "{{\"kind\": {}, \"symbol\": {}, \"source\": \"local_code_index\"}}",
                json_str(kind),
                json_str(&candidate)
            )
        })
        .collect())
}

pub fn semantic_repair_blockers(
    kind: Option<&str>,
    symbol: Option<&str>,
    candidates: &[String],
) -> Vec<String> {
    let mut blockers = Vec::new();
    if kind.is_none() {
        blockers.push(
            "could not infer symbol kind; pass --kind or run validate-repair-context".to_string(),
        );
    }
    if symbol.is_none() {
        blockers
            .push("could not infer symbol; pass --symbol or quote the unknown token".to_string());
    }
    if kind.is_some() && symbol.is_some() && candidates.is_empty() {
        blockers.push(
            "no local indexed candidates found; ask user or refresh knowledge/index before writing"
                .to_string(),
        );
    }
    blockers
}

pub fn semantic_repair_next_commands(kind: Option<&str>, symbol: Option<&str>) -> Vec<String> {
    let mut commands = Vec::new();
    if let (Some(kind), Some(symbol)) = (kind, symbol) {
        commands.push(format!(
            "hoi4skill symbol-registration-audit --kind {kind} --symbol {symbol} --game-root <HOI4 root> --require-passed"
        ));
    }
    commands.push(
        "hoi4skill validate-repair-context <mod> --game-root <HOI4 root> --strict-code-index --output .hoi4skill/ai_repair_context.json"
            .to_string(),
    );
    commands
}

pub struct WeakAiRegressionCase {
    pub id: &'static str,
    pub lane: &'static str,
    pub bad_input: &'static str,
    pub expected_blocker: &'static str,
    pub repair_gate: &'static str,
}

pub fn weak_ai_regression_cases() -> Vec<WeakAiRegressionCase> {
    vec![
        WeakAiRegressionCase {
            id: "unknown_modifier_typo",
            lane: "symbol",
            bad_input: "political_p_gain = 0.05",
            expected_blocker: "modifier is not registered; suggest indexed political_power_gain only if present",
            repair_gate: "symbol-registration-audit + validate-repair-context",
        },
        WeakAiRegressionCase {
            id: "wrong_container_mio_modifier",
            lane: "scope_container",
            bad_input: "MIO or state scoped modifier placed in national spirit",
            expected_blocker: "scope/container mismatch",
            repair_gate: "scope-container-contract + scope-compat-audit",
        },
        WeakAiRegressionCase {
            id: "fixed_tag_instead_of_iterator",
            lane: "iterator",
            bad_input: "CHI = { create_wargoal = { target = PRC type = annex_everything } }",
            expected_blocker: "conditional batch request must use iterator + limit when user asked all matching countries",
            repair_gate: "iterator-effect-plan",
        },
        WeakAiRegressionCase {
            id: "guessed_state_or_province",
            lane: "map_history",
            bad_input: "Jiangxi = owner PRC without indexed state/province evidence",
            expected_blocker: "place name must resolve to indexed state/province candidates or ask the user",
            repair_gate: "map-intent-plan + province-query",
        },
        WeakAiRegressionCase {
            id: "broken_localisation_token",
            lane: "localisation",
            bad_input: "translated [ROOT.GetNameDef] or color token changed",
            expected_blocker: "token preservation diff",
            repair_gate: "localisation-token-check",
        },
        WeakAiRegressionCase {
            id: "missing_flag_triplet",
            lane: "asset",
            bad_input: "country/cosmetic flag referenced without normal medium small tga assets",
            expected_blocker: "flag triplet missing",
            repair_gate: "flag-image-import + gfx-audit",
        },
        WeakAiRegressionCase {
            id: "dead_event_route",
            lane: "route",
            bad_input: "event id exists but no focus/decision/on_action/event source reaches it",
            expected_blocker: "dead event or missing incoming route",
            repair_gate: "event-chain-graph + route-blocker-audit",
        },
        WeakAiRegressionCase {
            id: "gui_missing_mount",
            lane: "gui",
            bad_input: "interface window generated without scripted_gui/decision/open route evidence",
            expected_blocker: "GUI mount/open evidence missing",
            repair_gate: "gui-runtime-evidence-contract",
        },
        WeakAiRegressionCase {
            id: "map_topology_without_evidence",
            lane: "map",
            bad_input: "new province or adjacency without definition/bmp/adjacency evidence",
            expected_blocker: "topology manual review blocker",
            repair_gate: "map-topology-gate + map-release-gate",
        },
        WeakAiRegressionCase {
            id: "stale_parent_template",
            lane: "knowledge",
            bad_input: "old parent-mod template reused after dependency hash changed",
            expected_blocker: "stale knowledge/template hash",
            repair_gate: "knowledge-delta-refresh + stale-plan-gate",
        },
    ]
}

pub fn weak_ai_regression_case_json(case: &WeakAiRegressionCase) -> String {
    format!(
        "    {{\"id\": {}, \"lane\": {}, \"bad_input\": {}, \"expected_blocker\": {}, \"repair_gate\": {}}}",
        json_str(case.id),
        json_str(case.lane),
        json_str(case.bad_input),
        json_str(case.expected_blocker),
        json_str(case.repair_gate)
    )
}

pub struct SymbolAuditRow {
    pub symbol: String,
    pub kind: String,
    pub ok: bool,
    pub suggestions: Vec<String>,
}

pub fn symbol_catalog<'a>(index: &'a GameIndex, kind: &str) -> EngineResult<&'a BTreeSet<String>> {
    match kind {
        "effect" | "effects" => Ok(&index.effects),
        "trigger" | "triggers" | "condition" | "conditions" => Ok(&index.triggers),
        "modifier" | "modifiers" => Ok(&index.modifiers),
        "sprite" | "sprites" => Ok(&index.sprites),
        "tag" | "country_tag" | "country_tags" => Ok(&index.country_tags),
        "technology" | "technologies" => Ok(&index.technologies),
        "idea" | "ideas" | "national_spirit" => Ok(&index.ideas),
        "dynamic_modifier" | "dynamic_modifiers" => Ok(&index.dynamic_modifiers),
        _ => Err(EngineError::Analysis(format!(
            "unknown --kind {kind}; expected effect, trigger, modifier, sprite, tag, technology, idea, or dynamic_modifier"
        ))),
    }
}

pub fn symbol_audit_row(symbol: &str, kind: &str, catalog: &BTreeSet<String>) -> SymbolAuditRow {
    SymbolAuditRow {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
        ok: catalog.contains(symbol),
        suggestions: nearest_symbols(symbol, catalog, 5),
    }
}

fn nearest_symbols(symbol: &str, catalog: &BTreeSet<String>, limit: usize) -> Vec<String> {
    let mut scored = catalog
        .iter()
        .map(|candidate| (levenshtein(symbol, candidate), candidate.clone()))
        .collect::<Vec<_>>();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    scored
        .into_iter()
        .take(limit)
        .filter(|(distance, _)| *distance <= symbol.len().max(6))
        .map(|(_, candidate)| candidate)
        .collect()
}

fn levenshtein(a: &str, b: &str) -> usize {
    let mut costs = (0..=b.len()).collect::<Vec<_>>();
    for (i, ca) in a.chars().enumerate() {
        let mut last = i;
        costs[0] = i + 1;
        for (j, cb) in b.chars().enumerate() {
            let old = costs[j + 1];
            costs[j + 1] = if ca == cb {
                last
            } else {
                1 + last.min(old).min(costs[j])
            };
            last = old;
        }
    }
    costs[b.len()]
}

pub fn render_symbol_registration_audit_json(
    kind: &str,
    rows: &[SymbolAuditRow],
    missing_count: usize,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"kind\": {},\n  \"symbol_count\": {},\n  \"missing_count\": {},\n  \"symbols\": [{}]\n}}\n",
        json_str("hoi4skill.symbol_registration_audit.v1"),
        json_bool(missing_count == 0),
        json_str(if missing_count == 0 { "registered" } else { "missing_symbols" }),
        json_str(kind),
        rows.len(),
        missing_count,
        render_symbol_rows(rows)
    )
}

pub fn render_condition_plan_json(
    rows: &[SymbolAuditRow],
    missing_count: usize,
    context: Option<&str>,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"context\": {},\n  \"legal_contexts\": {},\n  \"missing_count\": {},\n  \"conditions\": [{}]\n}}\n",
        json_str("hoi4skill.condition_plan.v1"),
        json_bool(missing_count == 0),
        json_str(if missing_count == 0 { "conditions_registered" } else { "missing_conditions" }),
        json_optional_str(context),
        json_array(&["trigger".to_string(), "available".to_string(), "visible".to_string(), "limit".to_string()]),
        missing_count,
        render_symbol_rows(rows)
    )
}

fn render_symbol_rows(rows: &[SymbolAuditRow]) -> String {
    rows.iter()
        .map(|row| {
            format!(
                "{{\"symbol\": {}, \"kind\": {}, \"registered\": {}, \"suggestions\": {}}}",
                json_str(&row.symbol),
                json_str(&row.kind),
                json_bool(row.ok),
                json_array(&row.suggestions)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn classify_modifier_scope(modifier: &str) -> &'static str {
    let lower = modifier.to_ascii_lowercase();
    if lower.contains("mio") {
        "mio"
    } else if lower.contains("state")
        || lower.contains("local_")
        || lower.contains("resources")
        || lower.contains("resource")
        || lower.contains("compliance")
        || lower.contains("resistance")
        || lower.contains("building")
    {
        "state"
    } else if lower.contains("stability")
        || lower.contains("political_power")
        || lower.contains("war_support")
        || lower.contains("justify_war_goal")
        || lower.contains("research")
        || lower.contains("production")
        || lower.contains("consumer_goods")
    {
        "country_tag"
    } else {
        "shared"
    }
}

pub fn modifier_scope_compatible(
    scope_class: &str,
    container: &str,
    allow_ambiguous: bool,
) -> bool {
    let container = container.to_ascii_lowercase();
    match scope_class {
        "country_tag" => matches!(
            container.as_str(),
            "national_spirit" | "idea" | "dynamic_modifier" | "country" | "country_effect" | "tag"
        ),
        "state" => matches!(
            container.as_str(),
            "state" | "state_modifier" | "state_effect"
        ),
        "mio" => matches!(
            container.as_str(),
            "mio" | "military_industrial_organization"
        ),
        "shared" => allow_ambiguous || !container.is_empty(),
        _ => false,
    }
}

pub fn scope_rule(scope_class: &str) -> &'static str {
    match scope_class {
        "country_tag" => "country/tag-wide modifier; allowed in national spirits, dynamic modifiers, and country-scope effects",
        "state" => "state/province/local modifier; keep in state-scoped containers and effects",
        "mio" => "MIO modifier; keep in military industrial organization containers",
        "shared" => "ambiguous/shared modifier; require evidence or allow-ambiguous before final write",
        _ => "unknown scope class",
    }
}

pub fn scope_catalog_rules() -> Vec<String> {
    vec![
        "MIO modifiers stay in MIO containers".to_string(),
        "state/province/local modifiers stay in state-scoped containers".to_string(),
        "country/tag-wide modifiers may be used by national spirits and dynamic modifiers"
            .to_string(),
        "ambiguous shared modifiers require evidence before final write".to_string(),
    ]
}

pub fn known_iterator(iterator: &str) -> bool {
    matches!(
        iterator,
        "every_country"
            | "every_other_country"
            | "every_enemy_country"
            | "every_ally_country"
            | "every_state"
            | "every_owned_state"
            | "every_controlled_state"
            | "every_core_state"
            | "every_neighbor_state"
    )
}
