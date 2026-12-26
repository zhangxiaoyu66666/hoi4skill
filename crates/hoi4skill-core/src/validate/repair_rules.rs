use super::*;

pub(super) fn validation_repair_file(message: &str) -> Option<String> {
    let (head, _) = message.split_once(": ")?;
    if looks_like_windows_path_prefix(message) || message.starts_with('/') {
        Some(head.to_string())
    } else {
        None
    }
}

pub(super) fn validation_repair_kind_symbol(message: &str) -> (Option<String>, Option<String>) {
    let kind = validation_repair_kind(message);
    let symbol = validation_repair_symbol(message, kind.as_deref());
    (kind, symbol)
}

fn validation_repair_kind(message: &str) -> Option<String> {
    if let Some(kind) = extract_check_code_symbol_kind(message) {
        return Some(kind);
    }
    if message.contains("dynamic modifier ") && message.contains("national spirit/idea reference") {
        return Some("dynamic_modifier".to_string());
    }
    for (needle, kind) in [
        ("unknown effect `", "effect"),
        ("effect-like key `", "effect"),
        ("unknown trigger `", "trigger"),
        ("trigger-like key `", "trigger"),
        ("unknown modifier `", "modifier"),
        ("modifier-like key `", "modifier"),
        ("unindexed event picture", "event_picture"),
        ("event picture ", "event_picture"),
        ("idea picture ", "resource_id"),
        ("unindexed idea", "idea"),
        ("unindexed resource", "resource"),
        ("unindexed building", "building"),
        ("uses unindexed icon", "resource_id"),
        ("uses unindexed country scope", "resource_id"),
        ("uses non-ASCII scripted localisation scope", "resource_id"),
        ("has invalid HOI4 token", "localisation_token"),
        ("unindexed event-chain country tag", "country_tag"),
    ] {
        if message.contains(needle) {
            return Some(kind.to_string());
        }
    }
    None
}

fn extract_check_code_symbol_kind(message: &str) -> Option<String> {
    let marker = "check-code-symbol --kind ";
    let start = message.find(marker)? + marker.len();
    let mut out = String::new();
    for ch in message[start..].chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
        } else {
            break;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn validation_repair_symbol(message: &str, kind: Option<&str>) -> Option<String> {
    if message.contains("dynamic modifier ") && message.contains("national spirit/idea reference") {
        return extract_word_after(message, "dynamic modifier ");
    }
    for marker in [
        "unknown effect `",
        "effect-like key `",
        "unknown trigger `",
        "trigger-like key `",
        "unknown modifier `",
        "modifier-like key `",
        "unindexed effect `",
        "unindexed trigger `",
        "unindexed modifier `",
        "unindexed idea `",
        "unindexed resource `",
        "unindexed building `",
        "uses unindexed icon `",
        "uses unindexed country scope `",
        "uses non-ASCII scripted localisation scope `",
    ] {
        if let Some(value) = extract_backticked_after(message, marker) {
            return Some(strip_localisation_symbol(&strip_author_label(&value)));
        }
    }
    if kind.is_some() {
        if let Some(value) = last_backticked_before(message, "verify it with") {
            return Some(strip_author_label(&value));
        }
        if let Some(value) = last_backticked_value(message) {
            return Some(strip_author_label(&value));
        }
    }
    if message.contains("event picture ") {
        return extract_word_after(message, "event picture ");
    }
    if message.contains("idea picture ") {
        return extract_word_after(message, "idea picture ");
    }
    None
}

fn extract_backticked_after(message: &str, marker: &str) -> Option<String> {
    let start = message.find(marker)? + marker.len();
    let rest = &message[start..];
    let end = rest.find('`')?;
    Some(rest[..end].to_string())
}

fn last_backticked_before(message: &str, before: &str) -> Option<String> {
    let end = message.find(before).unwrap_or(message.len());
    last_backticked_value(&message[..end])
}

fn last_backticked_value(message: &str) -> Option<String> {
    let mut values = Vec::new();
    let mut rest = message;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('`') else {
            break;
        };
        values.push(after[..end].to_string());
        rest = &after[end + 1..];
    }
    values.pop()
}

fn strip_author_label(value: &str) -> String {
    value
        .rsplit(['：', ':'])
        .next()
        .unwrap_or(value)
        .trim()
        .to_string()
}

fn strip_localisation_symbol(value: &str) -> String {
    value
        .trim()
        .trim_start_matches('£')
        .trim_matches(['[', ']'])
        .split('.')
        .next()
        .unwrap_or(value)
        .trim()
        .to_string()
}

fn extract_word_after(message: &str, marker: &str) -> Option<String> {
    let start = message.find(marker)? + marker.len();
    let value = message[start..]
        .split(|ch: char| ch.is_whitespace() || matches!(ch, ';' | ',' | '`'))
        .next()
        .unwrap_or("")
        .trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(super) fn validation_code_matches_json(matches: &[CodeSymbolMatch]) -> String {
    format!(
        "[{}]",
        matches
            .iter()
            .map(|item| {
                format!(
                    "{{\"category\": {}, \"kind\": {}, \"symbol\": {}}}",
                    json_str(item.category),
                    json_str(item.kind),
                    json_str(&item.symbol)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(super) fn validation_repair_queries(
    message: &str,
    symbol: Option<&str>,
    candidates: &[CodeSymbolMatch],
) -> Vec<String> {
    let mut queries = Vec::new();
    if let Some(symbol) = symbol {
        push_validation_repair_query(&mut queries, symbol);
    }
    for candidate in candidates.iter().take(5) {
        push_validation_repair_query(&mut queries, &candidate.symbol);
    }
    push_validation_repair_query(&mut queries, message);
    queries
}

fn push_validation_repair_query(out: &mut Vec<String>, raw: &str) {
    let query = raw
        .trim()
        .trim_matches('`')
        .replace(['\r', '\n', '\t'], " ");
    let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
    if query.len() < 3 {
        return;
    }
    let query = truncate_chars(&query, 220);
    if !out.iter().any(|existing| existing == &query) {
        out.push(query);
    }
}

pub(super) fn validation_repair_code_examples(
    libraries: &[PathBuf],
    queries: &[String],
    max_examples: usize,
) -> Vec<ClausewitzExample> {
    if libraries.is_empty() || max_examples == 0 {
        return Vec::new();
    }
    let mut examples = Vec::new();
    for query in queries {
        if let Ok(found) = query_clausewitz_libraries(libraries, query, None, max_examples) {
            for example in found {
                if !examples.iter().any(|existing: &ClausewitzExample| {
                    existing.system == example.system
                        && existing.symbol == example.symbol
                        && existing.source == example.source
                }) {
                    examples.push(example);
                }
                if examples.len() >= max_examples {
                    return examples;
                }
            }
        }
    }
    examples
}

pub(super) fn validation_clausewitz_examples_json(examples: &[ClausewitzExample]) -> String {
    format!(
        "[{}]",
        examples
            .iter()
            .map(|example| {
                format!(
                    "{{\"system\": {}, \"symbol\": {}, \"source\": {}, \"code\": {}}}",
                    json_str(&example.system),
                    json_str(&example.symbol),
                    json_str(&example.source),
                    json_str(&truncate_chars(&example.code, 4_000))
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(super) fn validation_repair_category(message: &str, kind: Option<&str>) -> String {
    if message.contains("unresolved generated code marker") || message.contains("TODO") {
        "unresolved_ai_placeholder".to_string()
    } else if message.contains("dynamic modifier ")
        && message.contains("national spirit/idea reference")
    {
        "dynamic_modifier_misuse".to_string()
    } else if message.contains("localisation key")
        && (message.contains("invalid HOI4 token")
            || message.contains("uses unindexed icon")
            || message.contains("uses unindexed country scope")
            || message.contains("uses non-ASCII scripted localisation scope"))
    {
        "localisation_token_mapping".to_string()
    } else if message.contains("text alignment") {
        "text_alignment".to_string()
    } else if message.contains("request-scope violation") {
        "request_scope_violation".to_string()
    } else if message.contains("dynamic_modifier") {
        "dynamic_modifier_code".to_string()
    } else if kind.is_some() {
        "unindexed_code_symbol".to_string()
    } else {
        "validation_error".to_string()
    }
}

pub(super) fn validation_repair_required_action(message: &str) -> String {
    if message.contains("unresolved generated code marker") || message.contains("TODO") {
        "Replace the placeholder with a CLI-compiled intent, an indexed symbol, or an explicit user-approved mapping; rerun strict validation.".to_string()
    } else if message.contains("dynamic modifier ")
        && message.contains("national spirit/idea reference")
    {
        "Replace the national-spirit reference with dynamic modifier code: use add_dynamic_modifier/remove_dynamic_modifier/has_dynamic_modifier when appropriate, or regenerate the effect through compile-intent/plan-dynamic-modifier-change so it uses the verified dynamic_modifier_scripted_effect_protocol.".to_string()
    } else if message.contains("uses unindexed icon") {
        "Resolve the localisation icon through author-placeholder-plan/register-gfx-icons, or ask the user for the existing GFX sprite before writing final localisation.".to_string()
    } else if message.contains("uses unindexed country scope")
        || message.contains("uses non-ASCII scripted localisation scope")
    {
        "Resolve the country/cosmetic alias to an indexed tag with author-placeholder-plan or ask the user for the exact scripted localisation token.".to_string()
    } else if message.contains("has invalid HOI4 token") {
        "Fix or compile the localisation control token, preserving player-visible text, then rerun strict validation.".to_string()
    } else if message.contains("text alignment") {
        "Restore or localise the exact user-provided player-visible text, then rerun validate with the same text source.".to_string()
    } else if message.contains("request-scope violation") {
        "Remove the unauthorized generated system or ask the user to explicitly authorize that system before generating it.".to_string()
    } else if message.contains("unknown") || message.contains("unindexed") {
        "Replace the symbol with an indexed candidate, generate the missing declared asset/system through a dedicated CLI command, or ask the user for an explicit mapping.".to_string()
    } else {
        "Fix the reported file without inventing syntax, then rerun strict validation and this repair-context command.".to_string()
    }
}

pub(super) fn validation_repair_do_not_fix_by(message: &str, kind: Option<&str>) -> Vec<String> {
    let mut rules = vec![
        "do not invent a Clausewitz key that is absent from the code index".to_string(),
        "do not silence the error by deleting user-requested player-visible content".to_string(),
        "do not skip final validation or downgrade strict-code-index".to_string(),
    ];
    if message.contains("dynamic_modifier") || kind == Some("dynamic_modifier") {
        rules.push("do not convert a dynamic modifier into a national spirit unless the user explicitly requests that design change".to_string());
    }
    if kind == Some("event_picture") || kind == Some("resource_id") {
        rules.push("do not substitute a random GFX sprite; use an indexed picture or ask for the intended asset".to_string());
    }
    if message.contains("localisation key") {
        rules.push("do not leave raw author placeholders or non-ASCII scripted localisation scopes in final .yml files".to_string());
        rules.push(
            "do not replace missing icons or country scopes by deleting player-visible prose"
                .to_string(),
        );
    }
    rules
}

pub(super) fn validation_repair_commands(
    kind: Option<&str>,
    symbol: Option<&str>,
    mod_root: Option<&Path>,
    game_root: Option<&Path>,
    dependency_mods: &[PathBuf],
) -> Vec<String> {
    let mut commands = Vec::new();
    let mod_arg = mod_root
        .map(validation_command_path_arg)
        .unwrap_or_else(|| "<mod-root>".to_string());
    let game_arg = game_root
        .map(validation_command_path_arg)
        .unwrap_or_else(|| "<HOI4 root>".to_string());
    let dependency_args = validation_repair_dependency_args(dependency_mods);
    if let (Some(kind), Some(symbol)) = (kind, symbol) {
        if kind != "localisation_token" {
            commands.push(format!(
                "hoi4skill check-code-symbol --game-root {game_arg}{dependency_args} --kind {kind} --symbol {symbol}"
            ));
            commands.push(format!(
                "hoi4skill query-clausewitz-library --query {symbol} --system {kind}"
            ));
        }
    }
    commands.push(format!(
        "hoi4skill validate {mod_arg} --game-root {game_arg}{dependency_args} --strict-code-index"
    ));
    commands
}

pub(super) fn validation_repair_questions(message: &str, symbol: Option<&str>) -> Vec<String> {
    if message.contains("dynamic modifier ") && message.contains("national spirit/idea reference") {
        let dynamic_modifier = symbol.unwrap_or("<dynamic_modifier>");
        return vec![format!(
            "Should `{dynamic_modifier}` be applied as a dynamic modifier, changed through its scripted-effect helper protocol, or replaced by a deliberately new national spirit approved by the user?"
        )];
    }
    if message.contains("uses unindexed icon") {
        let icon = symbol.unwrap_or("<icon>");
        return vec![format!(
            "Does localisation icon `{icon}` already have an existing GFX sprite? If yes, provide the exact sprite name; if not, approve adding/registering the asset before final localisation."
        )];
    }
    if message.contains("uses unindexed country scope") {
        let tag = symbol.unwrap_or("<TAG>");
        return vec![format!(
            "Which indexed country or cosmetic tag should `{tag}` refer to? Provide `[TAG.GetName]`, `[TAG.GetLeader]`, or `[TAG.GetFlag]` explicitly if needed."
        )];
    }
    if message.contains("uses non-ASCII scripted localisation scope") {
        let scope = symbol.unwrap_or("<scope>");
        return vec![format!(
            "The scope `{scope}` is not valid final HOI4 scripted localisation. Which indexed tag/cosmetic alias should this author placeholder compile to?"
        )];
    }
    if message.contains("has invalid HOI4 token") {
        return vec![
            "Should this text be compiled from author placeholders with author-placeholder-plan, or should the HOI4 control token be edited directly?".to_string(),
        ];
    }
    Vec::new()
}
