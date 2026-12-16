//! Gameplay-logic reachability checks for large mods.

use crate::*;

#[derive(Default)]
pub struct LogicAuditReport {
    pub source_files_scanned: usize,
    pub source_bytes_read: u64,
    pub focus_total: usize,
    pub focus_trees_total: usize,
    pub focus_roots_total: usize,
    pub event_total: usize,
    pub event_refs_total: usize,
    pub broken_focus_refs: Vec<LogicIssue>,
    pub cross_tree_focus_refs: Vec<LogicIssue>,
    pub asymmetric_mutual_exclusions: Vec<LogicIssue>,
    pub unreachable_focuses: Vec<LogicIssue>,
    pub empty_focus_trees: Vec<LogicIssue>,
    pub broken_event_refs: Vec<LogicIssue>,
    pub event_type_mismatches: Vec<LogicIssue>,
    pub potential_orphan_events: Vec<LogicIssue>,
    pub empty_event_options: Vec<LogicIssue>,
    pub event_cycle_issues: Vec<LogicIssue>,
    pub event_flag_sets_without_readers: Vec<LogicIssue>,
    pub event_flag_reads_without_local_sets: Vec<LogicIssue>,
    pub event_chain_edges: Vec<EventLogicRef>,
    pub event_entry_events: Vec<String>,
    pub event_terminal_events: Vec<String>,
    pub event_isolated_events: Vec<String>,
    pub event_cycles: Vec<Vec<String>>,
}

#[derive(Clone)]
pub struct LogicIssue {
    pub kind: String,
    pub id: String,
    pub target: Option<String>,
    pub files: Vec<String>,
    pub detail: String,
}

#[derive(Clone)]
pub struct FocusLogicNode {
    pub id: String,
    pub file: String,
    pub tree_id: String,
    pub prerequisites: Vec<String>,
    pub mutually_exclusive: Vec<String>,
    pub relative_position_id: Option<String>,
}

#[derive(Clone)]
pub struct EventLogicNode {
    pub id: String,
    pub file: String,
    pub event_type: String,
    pub is_triggered_only: bool,
    pub empty_option_indexes: Vec<usize>,
}

#[derive(Clone)]
pub struct EventLogicRef {
    pub id: String,
    pub file: String,
    pub event_type: String,
    pub source_event_id: Option<String>,
    pub context: String,
}

#[derive(Clone)]
pub struct EventFlagRef {
    pub flag: String,
    pub file: String,
    pub source_event_id: Option<String>,
    pub action: String,
}

impl LogicAuditReport {
    pub fn filter_changed(&mut self, changed_files: &[String]) {
        self.broken_focus_refs
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.cross_tree_focus_refs
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.asymmetric_mutual_exclusions
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.unreachable_focuses
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.empty_focus_trees
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.broken_event_refs
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.event_type_mismatches
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.potential_orphan_events
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.empty_event_options
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.event_cycle_issues
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.event_flag_sets_without_readers
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.event_flag_reads_without_local_sets
            .retain(|issue| logic_issue_touches_changed(issue, changed_files));
        self.event_chain_edges.retain(|edge| {
            changed_files
                .iter()
                .any(|changed| logic_file_touches_changed(&edge.file, changed))
        });
    }
}

pub fn audit_logic(root: &Path) -> Result<LogicAuditReport, String> {
    if !root.exists() {
        return Err(format!("{}: mod root does not exist", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("{}: mod root is not a directory", root.display()));
    }
    audit_logic_facts(collect_logic_source_facts(root)?, &NeverCancel)
        .map_err(|error| error.to_string())
}

/// Analyze the effective script graph, including inherited reference targets.
pub fn audit_logic_overlay(
    source: &dyn SourceOverlay,
    cancel: &dyn CancelProbe,
) -> EngineResult<LogicAuditReport> {
    let view = SourceView::new(Path::new("."), source, cancel)?;
    audit_logic_facts(scan_logic(&view)?, cancel)
}

fn audit_logic_facts(
    sources: LogicSourceFacts,
    cancel: &dyn CancelProbe,
) -> EngineResult<LogicAuditReport> {
    let nodes = sources.focus_nodes;
    let event_nodes = sources.event_nodes;
    let event_refs = sources.event_refs;
    let flag_refs = sources.flag_refs;
    let mut by_id = BTreeMap::<String, Vec<FocusLogicNode>>::new();
    let mut tree_ids = BTreeSet::new();
    for node in &nodes {
        cancel.check()?;
        by_id.entry(node.id.clone()).or_default().push(node.clone());
        if !node.tree_id.is_empty() {
            tree_ids.insert(node.tree_id.clone());
        }
    }

    let mut report = LogicAuditReport {
        source_files_scanned: sources.files_scanned,
        source_bytes_read: sources.bytes_read,
        focus_total: nodes.len(),
        focus_trees_total: tree_ids.len(),
        event_total: event_nodes.len(),
        event_refs_total: event_refs.len(),
        ..LogicAuditReport::default()
    };
    let mut children_by_parent = BTreeMap::<String, BTreeSet<String>>::new();
    let mut roots = BTreeSet::new();
    for node in &nodes {
        cancel.check()?;
        if node.prerequisites.is_empty() {
            roots.insert(node.id.clone());
        }
        for target in &node.prerequisites {
            cancel.check()?;
            children_by_parent
                .entry(target.clone())
                .or_default()
                .insert(node.id.clone());
            push_focus_ref_issues(
                node,
                target,
                "prerequisite",
                &by_id,
                &mut report.broken_focus_refs,
                &mut report.cross_tree_focus_refs,
            );
        }
        for target in &node.mutually_exclusive {
            cancel.check()?;
            push_focus_ref_issues(
                node,
                target,
                "mutually_exclusive",
                &by_id,
                &mut report.broken_focus_refs,
                &mut report.cross_tree_focus_refs,
            );
            if let Some(target_nodes) = by_id.get(target) {
                if !target_nodes.iter().any(|target_node| {
                    target_node
                        .mutually_exclusive
                        .iter()
                        .any(|id| id == &node.id)
                }) {
                    report.asymmetric_mutual_exclusions.push(LogicIssue {
                        kind: "asymmetric_mutual_exclusion".to_string(),
                        id: node.id.clone(),
                        target: Some(target.clone()),
                        files: vec![node.file.clone()],
                        detail: format!(
                            "focus {} declares mutually_exclusive with {}, but the reverse edge was not found",
                            node.id, target
                        ),
                    });
                }
            }
        }
        if let Some(target) = &node.relative_position_id {
            push_focus_ref_issues(
                node,
                target,
                "relative_position_id",
                &by_id,
                &mut report.broken_focus_refs,
                &mut report.cross_tree_focus_refs,
            );
        }
    }
    report.focus_roots_total = roots.len();
    for tree_id in &tree_ids {
        cancel.check()?;
        if !nodes.iter().any(|node| &node.tree_id == tree_id) {
            report.empty_focus_trees.push(LogicIssue {
                kind: "empty_focus_tree".to_string(),
                id: tree_id.clone(),
                target: None,
                files: Vec::new(),
                detail: format!("focus tree {tree_id} has no imported focus blocks"),
            });
        }
    }

    let reachable = reachable_focus_ids(&roots, &children_by_parent);
    if !nodes.is_empty() && roots.is_empty() {
        for node in &nodes {
            cancel.check()?;
            report.unreachable_focuses.push(LogicIssue {
                kind: "no_focus_root".to_string(),
                id: node.id.clone(),
                target: None,
                files: vec![node.file.clone()],
                detail: "no root focus without prerequisite was found; cycle or over-linked tree suspected"
                    .to_string(),
            });
        }
    } else {
        for node in &nodes {
            cancel.check()?;
            if !reachable.contains(&node.id) {
                report.unreachable_focuses.push(LogicIssue {
                    kind: "unreachable_focus".to_string(),
                    id: node.id.clone(),
                    target: None,
                    files: vec![node.file.clone()],
                    detail: format!(
                        "focus {} is not reachable from any focus without prerequisites",
                        node.id
                    ),
                });
            }
        }
    }
    audit_event_logic(&event_nodes, &event_refs, &flag_refs, &mut report, cancel)?;
    Ok(report)
}

fn audit_event_logic(
    event_nodes: &[EventLogicNode],
    event_refs: &[EventLogicRef],
    flag_refs: &[EventFlagRef],
    report: &mut LogicAuditReport,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    let event_ids = event_nodes
        .iter()
        .map(|event| event.id.clone())
        .collect::<BTreeSet<_>>();
    let event_by_id = event_nodes
        .iter()
        .map(|event| (event.id.clone(), event))
        .collect::<BTreeMap<_, _>>();
    let mut incoming = BTreeMap::<String, BTreeSet<String>>::new();
    for event_ref in event_refs {
        cancel.check()?;
        if !event_ids.contains(&event_ref.id) {
            report.broken_event_refs.push(LogicIssue {
                kind: "broken_event_reference".to_string(),
                id: event_ref.id.clone(),
                target: Some(event_ref.id.clone()),
                files: vec![event_ref.file.clone()],
                detail: format!(
                    "{} in {} triggers missing event id {}",
                    event_ref.event_type, event_ref.file, event_ref.id
                ),
            });
        } else {
            if let Some(target_event) = event_by_id.get(&event_ref.id) {
                if target_event.event_type != event_ref.event_type {
                    report.event_type_mismatches.push(LogicIssue {
                        kind: "event_type_mismatch".to_string(),
                        id: event_ref
                            .source_event_id
                            .clone()
                            .unwrap_or_else(|| event_ref.id.clone()),
                        target: Some(event_ref.id.clone()),
                        files: vec![event_ref.file.clone(), target_event.file.clone()],
                        detail: format!(
                            "{} in {} triggers {}, but target event {} is defined as {}",
                            event_ref.event_type,
                            event_ref.file,
                            event_ref.id,
                            event_ref.id,
                            target_event.event_type
                        ),
                    });
                }
            }
            incoming
                .entry(event_ref.id.clone())
                .or_default()
                .insert(event_ref.file.clone());
        }
    }
    let mut outgoing = BTreeMap::<String, BTreeSet<String>>::new();
    let mut adjacency = BTreeMap::<String, BTreeSet<String>>::new();
    for event_ref in event_refs {
        cancel.check()?;
        let Some(source) = event_ref.source_event_id.as_ref() else {
            continue;
        };
        if !event_ids.contains(&event_ref.id) {
            continue;
        }
        outgoing
            .entry(source.clone())
            .or_default()
            .insert(event_ref.id.clone());
        adjacency
            .entry(source.clone())
            .or_default()
            .insert(event_ref.id.clone());
        report.event_chain_edges.push(event_ref.clone());
    }
    for event in event_nodes {
        cancel.check()?;
        for option_index in &event.empty_option_indexes {
            cancel.check()?;
            report.empty_event_options.push(LogicIssue {
                kind: "empty_event_option".to_string(),
                id: event.id.clone(),
                target: Some(format!("option_{option_index}")),
                files: vec![event.file.clone()],
                detail: format!(
                    "{} {} option {} has no gameplay effect, tooltip effect, hidden effect, or follow-up event",
                    event.event_type, event.id, option_index
                ),
            });
        }
        if event.is_triggered_only && !incoming.contains_key(&event.id) {
            report.potential_orphan_events.push(LogicIssue {
                kind: "potential_orphan_event".to_string(),
                id: event.id.clone(),
                target: None,
                files: vec![event.file.clone()],
                detail: format!(
                    "{} {} is_triggered_only = yes and no local event trigger reference was found",
                    event.event_type, event.id
                ),
            });
        }
    }
    for event in event_nodes {
        cancel.check()?;
        let has_incoming = incoming.contains_key(&event.id);
        let has_outgoing = outgoing.contains_key(&event.id);
        if !has_incoming {
            report.event_entry_events.push(event.id.clone());
        }
        if !has_outgoing {
            report.event_terminal_events.push(event.id.clone());
        }
        if !has_incoming && !has_outgoing {
            report.event_isolated_events.push(event.id.clone());
        }
    }
    let adjacency = adjacency
        .into_iter()
        .map(|(source, targets)| (source, targets.into_iter().collect::<Vec<_>>()))
        .collect::<BTreeMap<_, _>>();
    report.event_cycles = find_event_chain_cycles_checked(&adjacency, cancel)?;
    for cycle in &report.event_cycles {
        cancel.check()?;
        let files = cycle
            .iter()
            .filter_map(|id| event_nodes.iter().find(|event| &event.id == id))
            .map(|event| event.file.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        report.event_cycle_issues.push(LogicIssue {
            kind: "event_chain_cycle".to_string(),
            id: cycle.first().cloned().unwrap_or_default(),
            target: cycle.get(1).cloned(),
            files,
            detail: format!(
                "event chain contains a cycle {}; add delay/conditions or break the loop before release",
                cycle.join(" -> ")
            ),
        });
    }
    audit_event_flag_lifecycle(flag_refs, report);
    cancel.check()
}

#[derive(Default)]
pub struct LogicSourceFacts {
    pub files_scanned: usize,
    pub bytes_read: u64,
    pub focus_nodes: Vec<FocusLogicNode>,
    pub event_nodes: Vec<EventLogicNode>,
    pub event_refs: Vec<EventLogicRef>,
    pub flag_refs: Vec<EventFlagRef>,
}

fn collect_logic_source_facts(root: &Path) -> Result<LogicSourceFacts, String> {
    // Keep the disk command scoped to script roots. Never enumerate gfx here.
    let fs = FsSourceOverlay::new(root);
    let mut files = Vec::new();
    for dir in HOI4_PROFILE.script_roots {
        for path in txt_files(root, dir)? {
            files.push(SourceFile {
                path: path
                    .strip_prefix(root)
                    .map_err(|e| e.to_string())?
                    .to_owned(),
                layer: SourceLayer::ProjectMod,
                bytes: 0,
            });
        }
    }
    let view = SourceView {
        root,
        source: &fs,
        files,
        cancel: &NeverCancel,
    };
    scan_logic(&view).map_err(|e| e.to_string())
}

fn scan_logic(view: &SourceView<'_>) -> EngineResult<LogicSourceFacts> {
    let mut facts = LogicSourceFacts::default();
    for relative_root in HOI4_PROFILE.script_roots {
        for file in view.txt(relative_root)? {
            let raw = view.text(&file)?;
            facts.files_scanned += 1;
            facts.bytes_read = facts.bytes_read.saturating_add(raw.len() as u64);
            let text = strip_comments_checked(&raw, view.cancel)?;
            let rel = rel_slash(view.root, &file);

            if rel.starts_with("common/national_focus/") {
                collect_focus_logic_nodes_from_text(&mut facts.focus_nodes, &rel, &text);
            }
            if rel.starts_with("events/") {
                collect_event_logic_nodes_from_text(&mut facts.event_nodes, &rel, &text);
                collect_event_logic_refs_from_event_file(&mut facts.event_refs, &rel, &text);
                collect_event_flag_refs_from_event_file(&mut facts.flag_refs, &rel, &text);
            } else {
                collect_external_event_logic_refs_from_text(&mut facts.event_refs, &rel, &text);
            }
            collect_event_flag_refs_from_text(&mut facts.flag_refs, &rel, None, "project", &text);
        }
    }

    facts
        .focus_nodes
        .sort_by(|a, b| a.tree_id.cmp(&b.tree_id).then(a.id.cmp(&b.id)));
    facts
        .event_nodes
        .sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    facts.event_refs.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.source_event_id.cmp(&b.source_event_id))
            .then(a.context.cmp(&b.context))
            .then(a.id.cmp(&b.id))
    });
    facts.event_refs.dedup_by(|a, b| {
        a.id == b.id
            && a.file == b.file
            && a.event_type == b.event_type
            && a.source_event_id == b.source_event_id
            && a.context == b.context
    });
    facts.flag_refs.sort_by(|a, b| {
        a.flag
            .cmp(&b.flag)
            .then(a.action.cmp(&b.action))
            .then(a.file.cmp(&b.file))
            .then(a.source_event_id.cmp(&b.source_event_id))
    });
    facts.flag_refs.dedup_by(|a, b| {
        a.flag == b.flag
            && a.file == b.file
            && a.source_event_id == b.source_event_id
            && a.action == b.action
    });
    Ok(facts)
}

fn collect_focus_logic_nodes_from_text(nodes: &mut Vec<FocusLogicNode>, rel: &str, text: &str) {
    let trees = direct_blocks_named(text, "focus_tree");
    if trees.is_empty() {
        collect_focus_logic_blocks(nodes, rel, "", "", &direct_blocks_named(text, "focus"));
        return;
    }
    for tree in trees {
        let tree_id = block_assignment(&tree, "id").unwrap_or_default();
        let country_tag = direct_blocks_named(&tree, "country")
            .first()
            .and_then(|block| block_assignment(block, "tag"))
            .unwrap_or_default();
        collect_focus_logic_blocks(
            nodes,
            rel,
            &tree_id,
            &country_tag,
            &direct_blocks_named(&tree, "focus"),
        );
    }
}

fn collect_focus_logic_blocks(
    nodes: &mut Vec<FocusLogicNode>,
    file: &str,
    tree_id: &str,
    _country_tag: &str,
    blocks: &[String],
) {
    for block in blocks {
        let Some(id) = block_assignment(block, "id") else {
            continue;
        };
        nodes.push(FocusLogicNode {
            id,
            file: file.to_string(),
            tree_id: tree_id.to_string(),
            prerequisites: wrapped_assignment_values(block, "prerequisite", "focus"),
            mutually_exclusive: wrapped_assignment_values(block, "mutually_exclusive", "focus"),
            relative_position_id: block_assignment(block, "relative_position_id"),
        });
    }
}

fn collect_event_logic_nodes_from_text(nodes: &mut Vec<EventLogicNode>, rel: &str, text: &str) {
    for event_type in ["country_event", "news_event", "state_event"] {
        for block in direct_blocks_named(text, event_type) {
            let Some(id) = block_assignment(&block, "id") else {
                continue;
            };
            nodes.push(EventLogicNode {
                id,
                file: rel.to_string(),
                event_type: event_type.to_string(),
                is_triggered_only: block_assignment(&block, "is_triggered_only")
                    .is_some_and(|value| value.eq_ignore_ascii_case("yes")),
                empty_option_indexes: empty_event_option_indexes(&block),
            });
        }
    }
}

fn empty_event_option_indexes(event_block: &str) -> Vec<usize> {
    direct_blocks_named(event_block, "option")
        .iter()
        .enumerate()
        .filter_map(|(idx, option)| (!event_option_has_result(option)).then_some(idx + 1))
        .collect()
}

fn event_option_has_result(option: &str) -> bool {
    for key in direct_block_keys(option) {
        if !is_event_option_meta_key(&key) {
            return true;
        }
        if matches!(key.as_str(), "hidden_effect" | "effect_tooltip" | "tooltip")
            && direct_blocks_named(option, &key)
                .iter()
                .any(|block| !block.trim().is_empty())
        {
            return true;
        }
    }
    direct_assignment_keys(option)
        .into_iter()
        .any(|key| !is_event_option_meta_key(&key))
}

fn is_event_option_meta_key(key: &str) -> bool {
    matches!(
        key,
        "name"
            | "trigger"
            | "ai_chance"
            | "hidden_effect"
            | "effect_tooltip"
            | "tooltip"
            | "original_recipient_only"
            | "show_as_tooltip"
            | "custom_effect_tooltip"
    )
}

fn direct_assignment_keys(block: &str) -> Vec<String> {
    let bytes = block.as_bytes();
    let mut keys = Vec::new();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            if escape {
                escape = false;
            } else {
                escape = ch == '\\';
            }
            i += 1;
            continue;
        }
        if ch == '"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if ch == '{' {
            depth += 1;
            i += 1;
            continue;
        }
        if ch == '}' {
            depth = (depth - 1).max(0);
            i += 1;
            continue;
        }
        if depth == 0 && is_identifier_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_identifier_byte(bytes[i]) {
                i += 1;
            }
            let key = &block[start..i];
            let mut j = i;
            while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                    j += 1;
                }
                if j >= bytes.len() || bytes[j] != b'{' {
                    keys.push(key.to_string());
                }
            }
            continue;
        }
        i += 1;
    }
    keys
}

fn collect_external_event_logic_refs_from_text(
    refs: &mut Vec<EventLogicRef>,
    rel: &str,
    text: &str,
) {
    for event_type in ["country_event", "news_event", "state_event"] {
        for block in blocks_named(text, event_type) {
            let Some(id) = block_assignment(&block, "id") else {
                continue;
            };
            if looks_like_event_definition_block(&block) {
                continue;
            }
            refs.push(EventLogicRef {
                id,
                file: rel.to_string(),
                event_type: event_type.to_string(),
                source_event_id: None,
                context: "external".to_string(),
            });
        }
    }
}

fn collect_event_flag_refs_from_event_file(refs: &mut Vec<EventFlagRef>, file: &str, text: &str) {
    for event_type in ["country_event", "news_event", "state_event"] {
        for block in direct_blocks_named(text, event_type) {
            let Some(source_id) = block_assignment(&block, "id") else {
                continue;
            };
            collect_event_flag_refs_from_text(refs, file, Some(&source_id), "event", &block);
        }
    }
}

fn collect_event_flag_refs_from_text(
    refs: &mut Vec<EventFlagRef>,
    file: &str,
    source_event_id: Option<&str>,
    context: &str,
    text: &str,
) {
    for (key, action) in [
        ("set_country_flag", "set"),
        ("set_global_flag", "set"),
        ("has_country_flag", "read"),
        ("has_global_flag", "read"),
        ("clr_country_flag", "clear"),
        ("clr_global_flag", "clear"),
    ] {
        for flag in assignment_values_in_text(text, key) {
            if !is_event_lifecycle_flag(&flag) {
                continue;
            }
            refs.push(EventFlagRef {
                flag,
                file: file.to_string(),
                source_event_id: source_event_id.map(str::to_string),
                action: format!("{context}:{action}:{key}"),
            });
        }
    }
}

fn is_event_lifecycle_flag(flag: &str) -> bool {
    !flag.is_empty()
        && flag.len() <= 128
        && flag
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn audit_event_flag_lifecycle(flag_refs: &[EventFlagRef], report: &mut LogicAuditReport) {
    let mut sets = BTreeMap::<String, Vec<&EventFlagRef>>::new();
    let mut consumers = BTreeMap::<String, Vec<&EventFlagRef>>::new();
    let mut event_reads = BTreeMap::<String, Vec<&EventFlagRef>>::new();
    for flag_ref in flag_refs {
        if flag_ref.action.contains(":set:") {
            sets.entry(flag_ref.flag.clone())
                .or_default()
                .push(flag_ref);
        } else if flag_ref.action.contains(":read:") || flag_ref.action.contains(":clear:") {
            consumers
                .entry(flag_ref.flag.clone())
                .or_default()
                .push(flag_ref);
            if flag_ref.source_event_id.is_some() && flag_ref.action.contains(":read:") {
                event_reads
                    .entry(flag_ref.flag.clone())
                    .or_default()
                    .push(flag_ref);
            }
        }
    }
    for (flag, set_refs) in &sets {
        let event_sets = set_refs
            .iter()
            .copied()
            .filter(|flag_ref| flag_ref.source_event_id.is_some())
            .collect::<Vec<_>>();
        if event_sets.is_empty() || consumers.contains_key(flag) {
            continue;
        }
        let files = event_sets
            .iter()
            .map(|flag_ref| flag_ref.file.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let ids = event_sets
            .iter()
            .filter_map(|flag_ref| flag_ref.source_event_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        report.event_flag_sets_without_readers.push(LogicIssue {
            kind: "event_flag_set_without_reader".to_string(),
            id: ids
                .first()
                .cloned()
                .unwrap_or_else(|| "<event>".to_string()),
            target: Some(flag.clone()),
            files,
            detail: format!(
                "event chain sets flag `{flag}`, but no has_* or clr_* reference to that flag was found in the local mod"
            ),
        });
    }
    for (flag, read_refs) in &event_reads {
        if sets.contains_key(flag) {
            continue;
        }
        let files = read_refs
            .iter()
            .map(|flag_ref| flag_ref.file.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let ids = read_refs
            .iter()
            .filter_map(|flag_ref| flag_ref.source_event_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        report.event_flag_reads_without_local_sets.push(LogicIssue {
            kind: "event_flag_read_without_local_set".to_string(),
            id: ids
                .first()
                .cloned()
                .unwrap_or_else(|| "<event>".to_string()),
            target: Some(flag.clone()),
            files,
            detail: format!(
                "event chain reads flag `{flag}`, but no local set_country_flag/set_global_flag writer was found"
            ),
        });
    }
}

fn collect_event_logic_refs_from_event_file(refs: &mut Vec<EventLogicRef>, file: &str, text: &str) {
    for source_type in ["country_event", "news_event", "state_event"] {
        for block in direct_blocks_named(text, source_type) {
            let Some(source_id) = block_assignment(&block, "id") else {
                continue;
            };
            collect_event_logic_refs_from_context(
                refs,
                file,
                Some(&source_id),
                "immediate",
                &direct_blocks_named(&block, "immediate").join("\n"),
            );
            collect_event_logic_refs_from_context(
                refs,
                file,
                Some(&source_id),
                "event hidden_effect",
                &direct_blocks_named(&block, "hidden_effect").join("\n"),
            );
            for after in direct_blocks_named(&block, "after") {
                collect_direct_event_logic_refs_from_context(
                    refs,
                    file,
                    Some(&source_id),
                    "after",
                    &after,
                );
                collect_event_logic_refs_from_context(
                    refs,
                    file,
                    Some(&source_id),
                    "after hidden_effect",
                    &direct_blocks_named(&after, "hidden_effect").join("\n"),
                );
            }
            for option in direct_blocks_named(&block, "option") {
                collect_direct_event_logic_refs_from_context(
                    refs,
                    file,
                    Some(&source_id),
                    "option",
                    &option,
                );
                collect_event_logic_refs_from_context(
                    refs,
                    file,
                    Some(&source_id),
                    "option hidden_effect",
                    &direct_blocks_named(&option, "hidden_effect").join("\n"),
                );
                collect_event_logic_refs_from_context(
                    refs,
                    file,
                    Some(&source_id),
                    "option effect_tooltip",
                    &direct_blocks_named(&option, "effect_tooltip").join("\n"),
                );
            }
        }
    }
}

fn collect_direct_event_logic_refs_from_context(
    refs: &mut Vec<EventLogicRef>,
    file: &str,
    source_event_id: Option<&str>,
    context: &str,
    text: &str,
) {
    if text.trim().is_empty() {
        return;
    }
    for event_type in ["country_event", "news_event", "state_event"] {
        for block in direct_blocks_named(text, event_type) {
            let Some(id) = block_assignment(&block, "id") else {
                continue;
            };
            if looks_like_event_definition_block(&block) {
                continue;
            }
            refs.push(EventLogicRef {
                id,
                file: file.to_string(),
                event_type: event_type.to_string(),
                source_event_id: source_event_id.map(str::to_string),
                context: context.to_string(),
            });
        }
    }
}

fn collect_event_logic_refs_from_context(
    refs: &mut Vec<EventLogicRef>,
    file: &str,
    source_event_id: Option<&str>,
    context: &str,
    text: &str,
) {
    if text.trim().is_empty() {
        return;
    }
    for event_type in ["country_event", "news_event", "state_event"] {
        for block in blocks_named(text, event_type) {
            let Some(id) = block_assignment(&block, "id") else {
                continue;
            };
            if looks_like_event_definition_block(&block) {
                continue;
            }
            refs.push(EventLogicRef {
                id,
                file: file.to_string(),
                event_type: event_type.to_string(),
                source_event_id: source_event_id.map(str::to_string),
                context: context.to_string(),
            });
        }
    }
}

fn looks_like_event_definition_block(block: &str) -> bool {
    block_assignment(block, "title").is_some()
        || block_assignment(block, "desc").is_some()
        || block_assignment(block, "is_triggered_only").is_some()
        || !direct_blocks_named(block, "option").is_empty()
}

fn push_focus_ref_issues(
    node: &FocusLogicNode,
    target: &str,
    relation: &str,
    by_id: &BTreeMap<String, Vec<FocusLogicNode>>,
    broken: &mut Vec<LogicIssue>,
    cross_tree: &mut Vec<LogicIssue>,
) {
    let Some(target_nodes) = by_id.get(target) else {
        broken.push(LogicIssue {
            kind: "broken_focus_reference".to_string(),
            id: node.id.clone(),
            target: Some(target.to_string()),
            files: vec![node.file.clone()],
            detail: format!(
                "focus {} has {} reference to missing focus {}",
                node.id, relation, target
            ),
        });
        return;
    };
    if !node.tree_id.is_empty()
        && target_nodes
            .iter()
            .all(|target_node| target_node.tree_id != node.tree_id)
    {
        cross_tree.push(LogicIssue {
            kind: "cross_tree_focus_reference".to_string(),
            id: node.id.clone(),
            target: Some(target.to_string()),
            files: vec![node.file.clone()],
            detail: format!(
                "focus {} has {} reference to {} outside focus tree {}",
                node.id, relation, target, node.tree_id
            ),
        });
    }
}

fn reachable_focus_ids(
    roots: &BTreeSet<String>,
    children_by_parent: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut reachable = BTreeSet::new();
    let mut queue = roots.iter().cloned().collect::<Vec<_>>();
    while let Some(id) = queue.pop() {
        if !reachable.insert(id.clone()) {
            continue;
        }
        if let Some(children) = children_by_parent.get(&id) {
            queue.extend(children.iter().cloned());
        }
    }
    reachable
}

pub fn logic_audit_json(
    resolved: &ModRootResolution,
    report: &LogicAuditReport,
    changed_files: &[String],
    max_items: usize,
) -> String {
    let issue_count = report.broken_focus_refs.len()
        + report.cross_tree_focus_refs.len()
        + report.asymmetric_mutual_exclusions.len()
        + report.unreachable_focuses.len()
        + report.empty_focus_trees.len()
        + report.broken_event_refs.len()
        + report.event_type_mismatches.len()
        + report.potential_orphan_events.len()
        + report.empty_event_options.len()
        + report.event_cycle_issues.len()
        + report.event_flag_sets_without_readers.len()
        + report.event_flag_reads_without_local_sets.len();
    format!(
        "{{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"mod_root\": {},\n  \"input\": {},\n  \"input_kind\": {},\n  \"ok\": {},\n  \"source_files_scanned\": {},\n  \"source_bytes_read\": {},\n  \"focus_total\": {},\n  \"focus_trees_total\": {},\n  \"focus_roots_total\": {},\n  \"event_total\": {},\n  \"event_refs_total\": {},\n  \"event_chain_edge_count\": {},\n  \"event_chain_entry_count\": {},\n  \"event_chain_terminal_count\": {},\n  \"event_chain_isolated_count\": {},\n  \"event_chain_cycle_count\": {},\n  \"issue_count\": {},\n  \"changed_files\": {},\n  \"broken_focus_refs_count\": {},\n  \"cross_tree_focus_refs_count\": {},\n  \"asymmetric_mutual_exclusions_count\": {},\n  \"unreachable_focuses_count\": {},\n  \"empty_focus_trees_count\": {},\n  \"broken_event_refs_count\": {},\n  \"event_type_mismatches_count\": {},\n  \"potential_orphan_events_count\": {},\n  \"empty_event_options_count\": {},\n  \"event_cycle_issues_count\": {},\n  \"event_flag_sets_without_readers_count\": {},\n  \"event_flag_reads_without_local_sets_count\": {},\n  \"broken_focus_refs\": {},\n  \"cross_tree_focus_refs\": {},\n  \"asymmetric_mutual_exclusions\": {},\n  \"unreachable_focuses\": {},\n  \"empty_focus_trees\": {},\n  \"broken_event_refs\": {},\n  \"event_type_mismatches\": {},\n  \"potential_orphan_events\": {},\n  \"empty_event_options\": {},\n  \"event_cycle_issues\": {},\n  \"event_flag_sets_without_readers\": {},\n  \"event_flag_reads_without_local_sets\": {},\n  \"event_chain_edges\": {},\n  \"event_chain_entry_events\": {},\n  \"event_chain_terminal_events\": {},\n  \"event_chain_isolated_events\": {},\n  \"event_chain_cycles\": {},\n  \"suggested_commands\": {}\n}}\n",
        json_str(&resolved.root.display().to_string()),
        json_str(&resolved.input.display().to_string()),
        json_str(&resolved.input_kind),
        json_bool(issue_count == 0),
        report.source_files_scanned,
        report.source_bytes_read,
        report.focus_total,
        report.focus_trees_total,
        report.focus_roots_total,
        report.event_total,
        report.event_refs_total,
        report.event_chain_edges.len(),
        report.event_entry_events.len(),
        report.event_terminal_events.len(),
        report.event_isolated_events.len(),
        report.event_cycles.len(),
        issue_count,
        json_array(changed_files),
        report.broken_focus_refs.len(),
        report.cross_tree_focus_refs.len(),
        report.asymmetric_mutual_exclusions.len(),
        report.unreachable_focuses.len(),
        report.empty_focus_trees.len(),
        report.broken_event_refs.len(),
        report.event_type_mismatches.len(),
        report.potential_orphan_events.len(),
        report.empty_event_options.len(),
        report.event_cycle_issues.len(),
        report.event_flag_sets_without_readers.len(),
        report.event_flag_reads_without_local_sets.len(),
        logic_issues_json(&report.broken_focus_refs, max_items),
        logic_issues_json(&report.cross_tree_focus_refs, max_items),
        logic_issues_json(&report.asymmetric_mutual_exclusions, max_items),
        logic_issues_json(&report.unreachable_focuses, max_items),
        logic_issues_json(&report.empty_focus_trees, max_items),
        logic_issues_json(&report.broken_event_refs, max_items),
        logic_issues_json(&report.event_type_mismatches, max_items),
        logic_issues_json(&report.potential_orphan_events, max_items),
        logic_issues_json(&report.empty_event_options, max_items),
        logic_issues_json(&report.event_cycle_issues, max_items),
        logic_issues_json(&report.event_flag_sets_without_readers, max_items),
        logic_issues_json(&report.event_flag_reads_without_local_sets, max_items),
        event_logic_refs_json(&report.event_chain_edges, max_items),
        json_array(&report.event_entry_events),
        json_array(&report.event_terminal_events),
        json_array(&report.event_isolated_events),
        event_cycles_json(&report.event_cycles, max_items),
        json_array(&logic_audit_suggested_commands(changed_files))
    )
}

fn logic_issues_json(issues: &[LogicIssue], max_items: usize) -> String {
    format!(
        "[{}]",
        issues
            .iter()
            .take(max_items)
            .map(|issue| {
                format!(
                    "{{\"kind\": {}, \"id\": {}, \"target\": {}, \"files\": {}, \"detail\": {}}}",
                    json_str(&issue.kind),
                    json_str(&issue.id),
                    json_optional_str(issue.target.as_deref()),
                    json_array(&issue.files),
                    json_str(&issue.detail)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn event_logic_refs_json(refs: &[EventLogicRef], max_items: usize) -> String {
    format!(
        "[{}]",
        refs.iter()
            .take(max_items)
            .map(|event_ref| {
                format!(
                    "{{\"source_event_id\": {}, \"target_event_id\": {}, \"event_type\": {}, \"context\": {}, \"file\": {}}}",
                    json_optional_str(event_ref.source_event_id.as_deref()),
                    json_str(&event_ref.id),
                    json_str(&event_ref.event_type),
                    json_str(&event_ref.context),
                    json_str(&event_ref.file)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn event_cycles_json(cycles: &[Vec<String>], max_items: usize) -> String {
    format!(
        "[{}]",
        cycles
            .iter()
            .take(max_items)
            .map(|cycle| json_array(cycle))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn logic_audit_suggested_commands(changed_files: &[String]) -> Vec<String> {
    let mut commands = vec![
        "hoi4skill build-mod-index <mod-root> --output .hoi4skill/mod_index.json".to_string(),
        "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
    ];
    for changed in changed_files.iter().take(4) {
        commands.push(format!(
            "hoi4skill impact <mod-root> --changed {changed} --output .hoi4skill/impact_logic.json"
        ));
    }
    commands
}

fn logic_issue_touches_changed(issue: &LogicIssue, changed_files: &[String]) -> bool {
    issue.files.iter().any(|file| {
        changed_files
            .iter()
            .any(|changed| logic_file_touches_changed(file, changed))
    })
}

fn logic_file_touches_changed(file: &str, changed: &str) -> bool {
    file == changed || file.starts_with(changed) || changed.starts_with(file)
}

#[cfg(test)]
mod logic_source_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("hoi4skill-{name}-{stamp}"))
    }

    #[test]
    fn logic_source_scan_reads_only_profile_script_roots_once() {
        let root = temp_root("logic-source-roots");
        fs::create_dir_all(root.join("common/national_focus")).unwrap();
        fs::create_dir_all(root.join("events")).unwrap();
        fs::create_dir_all(root.join("history/countries")).unwrap();
        fs::create_dir_all(root.join("gfx/cache")).unwrap();
        fs::write(
            root.join("common/national_focus/test.txt"),
            "focus_tree = { id = test focus = { id = TEST_focus } }",
        )
        .unwrap();
        fs::write(
            root.join("events/test.txt"),
            "country_event = { id = test.1 option = { country_event = { id = test.2 } } }",
        )
        .unwrap();
        fs::write(
            root.join("history/countries/TEST.txt"),
            "1936.1.1 = { country_event = { id = test.1 } }",
        )
        .unwrap();
        fs::write(
            root.join("gfx/cache/not_gameplay.txt"),
            "country_event = { id = should.not_be_scanned }",
        )
        .unwrap();

        let facts = collect_logic_source_facts(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(facts.files_scanned, 3);
        assert_eq!(facts.focus_nodes.len(), 1);
        assert_eq!(facts.event_nodes.len(), 1);
        assert!(facts.event_refs.iter().any(|item| item.id == "test.1"));
        assert!(facts.event_refs.iter().any(|item| item.id == "test.2"));
        assert!(!facts
            .event_refs
            .iter()
            .any(|item| item.id == "should.not_be_scanned"));
    }
}
