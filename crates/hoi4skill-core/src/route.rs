//! P4 event-chain, route-guide, and asset-plan reports.

use crate::*;

pub struct EventNode {
    pub id: String,
    pub file: String,
    pub outgoing: Vec<String>,
}

pub struct EventSource {
    pub kind: String,
    pub id: String,
    pub file: String,
    pub outgoing: Vec<String>,
}

pub struct EventChainDraftNode {
    pub key: String,
    pub title: String,
    pub event_type: String,
    pub source_line: usize,
    pub option_count: usize,
    pub outgoing_raw: Vec<String>,
    pub outgoing: Vec<String>,
}

pub fn event_chain_namespace_from_text(text: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        for prefix in ["命名空间：", "命名空间:", "namespace：", "namespace:"] {
            if let Some(value) = trimmed.strip_prefix(prefix) {
                let value = value.trim();
                if !value.is_empty() {
                    return Some(slugify(value, "event_namespace"));
                }
            }
        }
    }
    None
}

pub fn event_chain_draft_nodes(text: &str) -> Vec<EventChainDraftNode> {
    let mut nodes = Vec::new();
    let mut pending_key: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(value) = event_chain_value_after_any(trimmed, &["事件键：", "事件键:"]) {
            pending_key = Some(slugify(value, "event"));
            continue;
        }
        if let Some(title) = event_chain_value_after_any(trimmed, &["事件：", "事件:"]) {
            let key = pending_key
                .take()
                .unwrap_or_else(|| slugify(title, "event"));
            nodes.push(EventChainDraftNode {
                key,
                title: title.to_string(),
                event_type: "country_event".to_string(),
                source_line: index + 1,
                option_count: 0,
                outgoing_raw: Vec::new(),
                outgoing: Vec::new(),
            });
            continue;
        }
        let Some(current) = nodes.last_mut() else {
            continue;
        };
        if let Some(value) =
            event_chain_value_after_any(trimmed, &["类型：", "类型:", "后续类型："])
        {
            current.event_type =
                if value.contains("新闻") || value.eq_ignore_ascii_case("news_event") {
                    "news_event".to_string()
                } else if value.contains("州") || value.eq_ignore_ascii_case("state_event") {
                    "state_event".to_string()
                } else {
                    "country_event".to_string()
                };
        }
        if event_chain_value_after_any(trimmed, &["选项", "option"]).is_some() {
            current.option_count += 1;
        }
        if let Some(value) = event_chain_followup_value(trimmed) {
            current.outgoing_raw.push(value.to_string());
        }
    }
    nodes
}

fn event_chain_value_after_any<'a>(line: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    for prefix in prefixes {
        if let Some(value) = line.strip_prefix(prefix) {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

fn event_chain_followup_value(line: &str) -> Option<&str> {
    if !(line.contains("后续事件") || line.contains("随机后续事件") || line.contains("follow-up"))
    {
        return None;
    }
    line.split_once('：')
        .or_else(|| line.split_once(':'))
        .map(|(_, value)| value.trim())
        .filter(|value| !value.is_empty())
}

pub fn event_chain_resolve_edges(nodes: &mut [EventChainDraftNode], blockers: &mut Vec<String>) {
    let mut names = BTreeMap::new();
    for node in nodes.iter() {
        names.insert(node.key.clone(), node.key.clone());
        names.insert(node.title.clone(), node.key.clone());
        let title_slug = slugify(&node.title, "event");
        if title_slug != "event" {
            names.insert(title_slug, node.key.clone());
        }
    }
    for node in nodes.iter_mut() {
        for raw in &node.outgoing_raw {
            let raw_slug = slugify(raw, "event");
            let lookup = names
                .get(raw)
                .or_else(|| {
                    (raw_slug != "event")
                        .then(|| names.get(&raw_slug))
                        .flatten()
                })
                .cloned();
            if let Some(target) = lookup {
                if !node.outgoing.iter().any(|existing| existing == &target) {
                    node.outgoing.push(target);
                }
            } else {
                blockers.push(format!(
                    "event `{}` references missing follow-up event `{}`",
                    node.title, raw
                ));
            }
        }
    }
}

pub fn event_chain_dead_node_blockers(nodes: &[EventChainDraftNode], blockers: &mut Vec<String>) {
    let incoming = nodes
        .iter()
        .flat_map(|node| node.outgoing.iter().cloned())
        .collect::<BTreeSet<_>>();
    for node in nodes.iter().skip(1) {
        if !incoming.contains(&node.key) {
            blockers.push(format!(
                "event `{}` has no incoming trigger edge",
                node.title
            ));
        }
    }
}

pub fn event_chain_cycle_blockers(nodes: &[EventChainDraftNode], blockers: &mut Vec<String>) {
    let outgoing = nodes
        .iter()
        .map(|node| (node.key.as_str(), node.outgoing.clone()))
        .collect::<BTreeMap<_, _>>();
    for node in nodes {
        let mut seen = BTreeSet::new();
        let mut stack = node.outgoing.clone();
        while let Some(next) = stack.pop() {
            if next == node.key {
                blockers.push(format!("event chain contains cycle at `{}`", node.title));
                break;
            }
            if !seen.insert(next.clone()) {
                continue;
            }
            if let Some(children) = outgoing.get(next.as_str()) {
                stack.extend(children.iter().cloned());
            }
        }
    }
    blockers.sort();
    blockers.dedup();
}

pub fn render_event_chain_author_plan_json(
    ok: bool,
    namespace: Option<&str>,
    nodes: &[EventChainDraftNode],
    questions: &[String],
    blockers: &[String],
) -> String {
    let edge_count = nodes.iter().map(|node| node.outgoing.len()).sum::<usize>();
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.event_chain_author_plan.v1"),
    );
    map.insert("ok".to_string(), json_bool(ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if ok {
            "event_chain_author_plan_ready"
        } else {
            "blocked"
        }),
    );
    map.insert("direct_write".to_string(), json_bool(false).to_string());
    map.insert("namespace".to_string(), json_optional_str(namespace));
    map.insert("node_count".to_string(), nodes.len().to_string());
    map.insert("edge_count".to_string(), edge_count.to_string());
    map.insert("nodes".to_string(), event_chain_draft_nodes_json(nodes));
    map.insert(
        "logic_checks".to_string(),
        json_array(&[
            "namespace_required".to_string(),
            "all_followup_events_must_exist".to_string(),
            "non_entry_events_need_incoming_edge".to_string(),
            "cycles_are_blockers_until_user_confirms_loop_design".to_string(),
        ]),
    );
    map.insert("questions".to_string(), json_array(questions));
    map.insert("blocker_count".to_string(), blockers.len().to_string());
    map.insert("blockers".to_string(), json_array(blockers));
    map.insert(
        "next_commands".to_string(),
        json_array(&[
            "hoi4skill apply-event-cards --input event_chain_cards.md --game-root <hoi4> --final-check".to_string(),
            "hoi4skill event-chain-graph --mod-root <target> --output .hoi4skill/event_chain_graph.json".to_string(),
            "hoi4skill route-blocker-audit --mod-root <target> --event <event.id> --require-passed".to_string(),
        ]),
    );
    map.insert(
        "rules".to_string(),
        json_array(&[
            "event-chain-author-plan is plan-only and never writes event files".to_string(),
            "AI prose must be converted into node/edge cards before Clausewitz writers run"
                .to_string(),
            "dead events, missing follow-ups, and unconfirmed cycles block apply".to_string(),
        ]),
    );
    json_raw_object(&map)
}

fn event_chain_draft_nodes_json(nodes: &[EventChainDraftNode]) -> String {
    format!(
        "[{}]",
        nodes
            .iter()
            .map(|node| {
                let mut map = BTreeMap::new();
                map.insert("key".to_string(), json_str(&node.key));
                map.insert("title".to_string(), json_str(&node.title));
                map.insert("event_type".to_string(), json_str(&node.event_type));
                map.insert("source_line".to_string(), node.source_line.to_string());
                map.insert("option_count".to_string(), node.option_count.to_string());
                map.insert("outgoing_raw".to_string(), json_array(&node.outgoing_raw));
                map.insert("outgoing".to_string(), json_array(&node.outgoing));
                json_raw_object(&map)
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn route_transaction_systems(text: &str, changed_files: &[String]) -> BTreeSet<String> {
    let mut systems = BTreeSet::new();
    for system in json_string_values(text, "system") {
        systems.insert(system);
    }
    for file in changed_files {
        let normalized = file.replace('\\', "/").to_ascii_lowercase();
        let system = if normalized.starts_with("common/national_focus/") {
            "focus"
        } else if normalized.starts_with("events/") {
            "event"
        } else if normalized.starts_with("common/decisions/") {
            "decision"
        } else if normalized.starts_with("common/on_actions/") {
            "on_action"
        } else {
            continue;
        };
        systems.insert(system.to_string());
    }
    systems
}

fn json_string_values(text: &str, key: &str) -> Vec<String> {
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

pub fn scan_event_nodes(root: &Path) -> Result<Vec<EventNode>, String> {
    event_chain_graph_overlay(&FsSourceOverlay::new(root), usize::MAX, &NeverCancel)
        .map(|graph| graph.nodes)
        .map_err(|e| e.to_string())
}

pub struct EventChainGraph {
    pub node_count: usize,
    pub edge_count: usize,
    pub nodes: Vec<EventNode>,
}

/// Keep full counts and outgoing IDs even if a destination is outside the returned page.
pub fn event_chain_graph_overlay(
    source: &dyn SourceOverlay,
    max_items: usize,
    cancel: &dyn CancelProbe,
) -> EngineResult<EventChainGraph> {
    let view = SourceView::in_dirs(Path::new("."), source, &["events"], cancel)?;
    let mut nodes = Vec::new();
    let mut seen = BTreeSet::new();
    for file in view.txt("events")? {
        let text = strip_comments_checked(&view.text(&file)?, cancel)?;
        for (kind, block) in direct_child_blocks(&text) {
            cancel.check()?;
            if !matches!(
                kind.as_str(),
                "country_event" | "news_event" | "state_event"
            ) {
                continue;
            }
            let Some(id) = block_assignment(&block, "id") else {
                continue;
            };
            if id.contains('.') && seen.insert(id.clone()) {
                nodes.push(EventNode {
                    id,
                    file: relative_slash_path(view.root, &file),
                    outgoing: extract_event_calls_checked(&block, cancel)?,
                });
            }
        }
    }
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let node_count = nodes.len();
    let edge_count = nodes.iter().map(|node| node.outgoing.len()).sum();
    nodes.truncate(max_items);
    cancel.check()?;
    Ok(EventChainGraph {
        node_count,
        edge_count,
        nodes,
    })
}

pub fn scan_event_sources(root: &Path) -> Result<Vec<EventSource>, String> {
    let mut sources = Vec::new();
    for node in scan_event_nodes(root)? {
        sources.push(EventSource {
            kind: "event".to_string(),
            id: node.id,
            file: node.file,
            outgoing: node.outgoing,
        });
    }
    sources.extend(scan_generic_event_sources(
        root,
        "common/national_focus",
        "focus",
    )?);
    sources.extend(scan_generic_event_sources(
        root,
        "common/decisions",
        "decision",
    )?);
    sources.extend(scan_generic_event_sources(
        root,
        "common/scripted_effects",
        "scripted_effect",
    )?);
    sources.extend(scan_on_action_sources(root)?);
    sources.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.id.cmp(&b.id))
            .then_with(|| a.file.cmp(&b.file))
    });
    Ok(sources)
}

fn scan_generic_event_sources(
    root: &Path,
    relative_dir: &str,
    kind: &str,
) -> Result<Vec<EventSource>, String> {
    let mut sources = Vec::new();
    let dir = root.join(relative_dir.replace('/', "\\"));
    if !dir.exists() {
        return Ok(sources);
    }
    for file in collect_files(&dir)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
            continue;
        }
        let text = read_utf8_lossy(&file)?;
        let outgoing = extract_event_calls(&text);
        if outgoing.is_empty() {
            continue;
        }
        let ids = extract_route_source_ids(&text, kind);
        let id = ids
            .first()
            .cloned()
            .unwrap_or_else(|| relative_slash_path(root, &file));
        sources.push(EventSource {
            kind: kind.to_string(),
            id,
            file: relative_slash_path(root, &file),
            outgoing,
        });
    }
    Ok(sources)
}

pub fn scan_on_action_sources(root: &Path) -> Result<Vec<EventSource>, String> {
    let mut sources = Vec::new();
    let dir = root.join("common").join("on_actions");
    if !dir.exists() {
        return Ok(sources);
    }
    for file in collect_files(&dir)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
            continue;
        }
        let text = read_utf8_lossy(&file)?;
        let names = collect_on_action_names(&text);
        let outgoing = extract_event_calls(&text);
        if names.is_empty() && outgoing.is_empty() {
            continue;
        }
        for name in names {
            sources.push(EventSource {
                kind: "on_action".to_string(),
                id: name,
                file: relative_slash_path(root, &file),
                outgoing: outgoing.clone(),
            });
        }
    }
    Ok(sources)
}

fn extract_event_calls(text: &str) -> Vec<String> {
    extract_event_calls_checked(text, &NeverCancel).expect("infallible probe")
}

fn extract_event_calls_checked(text: &str, cancel: &dyn CancelProbe) -> EngineResult<Vec<String>> {
    let mut calls = Vec::new();
    for marker in ["country_event", "news_event", "state_event"] {
        let needle = format!("{marker} =");
        let mut rest = text;
        while let Some(pos) = rest.find(&needle) {
            cancel.check()?;
            rest = &rest[pos + needle.len()..];
            if let Some(id_pos) = rest.find("id") {
                let after_id = &rest[id_pos + 2..];
                if let Some(eq) = after_id.find('=') {
                    let id = take_route_identifier(&after_id[eq + 1..]);
                    if id.contains('.') && !calls.iter().any(|existing| existing == &id) {
                        calls.push(id);
                    }
                }
            }
        }
    }
    Ok(calls)
}

fn extract_route_source_ids(text: &str, kind: &str) -> Vec<String> {
    let stripped = strip_comments(text);
    let block_names = match kind {
        "focus" => vec!["focus"],
        "decision" => vec!["decision"],
        "scripted_effect" => Vec::new(),
        _ => Vec::new(),
    };
    let mut ids = Vec::new();
    for block_name in block_names {
        for block in blocks_named(&stripped, block_name) {
            if let Some(id) = block_assignment(&block, "id") {
                ids.push(id.trim_matches('"').to_string());
            }
        }
    }
    if kind == "scripted_effect" {
        ids.extend(collect_direct_entries(&stripped));
    }
    ids.sort();
    ids.dedup();
    ids
}

fn collect_on_action_names(text: &str) -> Vec<String> {
    let mut names = collect_direct_entries(&strip_comments(text));
    names.retain(|name| name.starts_with("on_"));
    names.sort();
    names.dedup();
    names
}

fn collect_direct_entries(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(key) = assignment_key(line) else {
            continue;
        };
        if is_route_container_key(key) {
            continue;
        }
        if is_identifier_like(key) {
            out.push(key.to_string());
        }
    }
    out
}

fn take_route_identifier(text: &str) -> String {
    text.trim_start()
        .trim_start_matches('"')
        .chars()
        .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '.')
        .collect()
}

pub fn render_event_source_refs(sources: &[&EventSource]) -> String {
    sources
        .iter()
        .map(|source| {
            format!(
                "{{\"kind\": {}, \"id\": {}, \"file\": {}, \"outgoing\": {}}}",
                json_str(&source.kind),
                json_str(&source.id),
                json_str(&source.file),
                json_array(&source.outgoing)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn unindexed_trigger_keys(text: &str, index: &GameIndex) -> Vec<String> {
    if index.triggers.is_empty() {
        return Vec::new();
    }
    let mut unknown = BTreeSet::new();
    for block in blocks_named(&strip_comments(text), "trigger") {
        for line in block.lines() {
            let Some(key) = assignment_key(line) else {
                continue;
            };
            if is_route_container_key(key) || is_common_trigger_operator(key) {
                continue;
            }
            if !index.triggers.contains(key) {
                unknown.insert(key.to_string());
            }
        }
    }
    unknown.into_iter().collect()
}

fn is_route_container_key(key: &str) -> bool {
    matches!(
        key,
        "id" | "title"
            | "desc"
            | "picture"
            | "option"
            | "immediate"
            | "hidden_effect"
            | "trigger"
            | "complete_effect"
            | "completion_reward"
            | "available"
            | "visible"
            | "days"
            | "random_days"
            | "ai_chance"
            | "name"
    )
}

fn is_common_trigger_operator(key: &str) -> bool {
    matches!(
        key,
        "AND" | "OR" | "NOT" | "limit" | "ROOT" | "FROM" | "PREV" | "THIS" | "owner" | "controller"
    )
}

pub fn reachable_event_steps(nodes: &[EventNode], start: &str, max_steps: usize) -> Vec<String> {
    let by_id = nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect::<BTreeMap<_, _>>();
    if !by_id.contains_key(start) {
        return Vec::new();
    }
    let mut seen = BTreeSet::new();
    let mut queue = vec![start.to_string()];
    let mut steps = Vec::new();
    while let Some(id) = queue.pop() {
        if !seen.insert(id.clone()) || steps.len() >= max_steps {
            continue;
        }
        if let Some(node) = by_id.get(id.as_str()) {
            steps.push(format!(
                "{} -> [{}] ({})",
                node.id,
                node.outgoing.join(", "),
                node.file
            ));
            for next in &node.outgoing {
                queue.push(next.clone());
            }
        }
    }
    steps
}

pub fn render_event_chain_graph_json(root: &Path, nodes: &[EventNode]) -> String {
    let edges = nodes.iter().map(|node| node.outgoing.len()).sum::<usize>();
    render_graph(root, nodes, nodes.len(), edges)
}

impl EventChainGraph {
    pub fn to_json(&self, root: &Path) -> String {
        render_graph(root, &self.nodes, self.node_count, self.edge_count)
    }
}

fn render_graph(root: &Path, nodes: &[EventNode], node_count: usize, edges: usize) -> String {
    let rows = nodes
        .iter()
        .map(|node| {
            format!(
                "{{\"id\": {}, \"file\": {}, \"outgoing\": {}}}",
                json_str(&node.id),
                json_str(&node.file),
                json_array(&node.outgoing)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"mod_root\": {},\n  \"node_count\": {},\n  \"edge_count\": {},\n  \"nodes\": [{}]\n}}\n",
        json_str("hoi4skill.event_chain_graph.v1"),
        json_str("graph_ready"),
        json_str(&root.display().to_string()),
        node_count,
        edges,
        rows
    )
}
