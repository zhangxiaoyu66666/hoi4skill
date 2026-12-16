use crate::*;

pub(crate) fn cmd_event_chain_graph(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let max_items = parse_usize_option(&map, "max-items", usize::MAX)?;
    let graph = event_chain_graph_overlay(&FsSourceOverlay::new(&root), max_items, &NeverCancel)
        .map_err(|e| e.to_string())?;
    let json = graph.to_json(&root);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_route_guide(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let start = require_value(&map, "start")?;
    let nodes = scan_event_nodes(&root)?;
    let steps = reachable_event_steps(&nodes, &start, parse_usize_option(&map, "max-steps", 40)?);
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"start\": {},\n  \"step_count\": {},\n  \"steps\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.route_guide.v1"),
        json_bool(!steps.is_empty()),
        json_str(if steps.is_empty() { "start_not_found" } else { "route_ready" }),
        json_str(&root.display().to_string()),
        json_str(&start),
        steps.len(),
        json_array(&steps),
        json_str("route guide is evidence from existing event references; do not invent missing event choices")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && steps.is_empty() {
        return Err(format!(
            "route start `{start}` was not found in indexed events"
        ));
    }
    Ok(())
}

pub(crate) fn cmd_transaction_route_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = read_utf8_lossy(&input)?;
    let changed_files = json_string_array_field(&text, "changed_files");
    let systems = route_transaction_systems(&text, &changed_files);
    let has_focus = systems.contains("focus");
    let has_event = systems.contains("event");
    let has_decision = systems.contains("decision");
    let needs_route = has_focus || has_event || has_decision;
    let dependency_graph = json_string_array_field(&text, "dependency_graph");
    let has_declared_route_edge = dependency_graph.iter().any(|edge| {
        edge.contains("focus completion_reward -> event trigger")
            || edge.contains("decision route ->")
            || edge.contains("event")
    });
    let mut blockers = Vec::new();
    if !text.contains("\"schema\": \"hoi4skill.mod_transaction_plan.v1\"") {
        blockers.push("input is not a mod-transaction-plan report".to_string());
    }
    if needs_route && !has_declared_route_edge {
        blockers.push(
            "focus/event/decision transaction lacks a declared route dependency edge".to_string(),
        );
    }
    if needs_route && changed_files.is_empty() {
        blockers.push("route transaction plan needs changed_files evidence".to_string());
    }
    let ok = blockers.is_empty();
    let status = if ok && needs_route {
        "route_plan_ready"
    } else if ok {
        "route_not_required"
    } else {
        "blocked"
    };
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"needs_route\": {},\n  \"systems\": {},\n  \"changed_files\": {},\n  \"dependency_graph\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.transaction_route_plan.v1"),
        json_bool(ok),
        json_str(status),
        json_str(&input.display().to_string()),
        json_bool(needs_route),
        json_array(&systems.into_iter().collect::<Vec<_>>()),
        json_array(&changed_files),
        json_array(&dependency_graph),
        json_array(&blockers),
        json_array(&[
            "After writers apply, run event-chain-graph and route-blocker-audit against the generated event ids.".to_string(),
            "Do not treat transaction-route-plan as playable runtime evidence; it is pre-write route topology evidence only.".to_string(),
        ]),
        json_str("A transaction that touches focus/event/decision content must declare route dependencies before runtime-evidence-gate can proceed.")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_event_chain_author_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let text = if let Some(text) = value(&map, "text").or_else(|| value(&map, "request")) {
        text.to_string()
    } else if let Some(input) = value(&map, "input") {
        read_text_document(&normalize_path(input)?)?
    } else {
        return Err("event-chain-author-plan requires --text, --request, or --input".to_string());
    };
    let namespace = value(&map, "namespace")
        .map(str::to_string)
        .or_else(|| event_chain_namespace_from_text(&text));
    let mut nodes = event_chain_draft_nodes(&text);
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if namespace.is_none() {
        questions.push("Provide event namespace before writing event ids.".to_string());
    }
    if nodes.is_empty() {
        blockers.push("event-chain author plan found no event nodes".to_string());
    }
    event_chain_resolve_edges(&mut nodes, &mut blockers);
    event_chain_dead_node_blockers(&nodes, &mut blockers);
    event_chain_cycle_blockers(&nodes, &mut blockers);
    let ok = blockers.is_empty();
    let json = render_event_chain_author_plan_json(
        ok,
        namespace.as_deref(),
        &nodes,
        &questions,
        &blockers,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_trigger_source_graph(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let target = require_value(&map, "event").or_else(|_| require_value(&map, "target-event"))?;
    let nodes = scan_event_nodes(&root)?;
    let sources = scan_event_sources(&root)?;
    let incoming = sources
        .iter()
        .filter(|source| source.outgoing.iter().any(|id| id == &target))
        .collect::<Vec<_>>();
    let target_exists = nodes.iter().any(|node| node.id == target);
    let mut blockers = Vec::new();
    if !target_exists {
        blockers.push(format!(
            "target event `{target}` is not defined in scanned events"
        ));
    }
    if incoming.is_empty() {
        blockers.push(format!(
            "target event `{target}` has no scanned trigger source"
        ));
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"target_event\": {},\n  \"target_exists\": {},\n  \"incoming_count\": {},\n  \"incoming_sources\": [{}],\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.trigger_source_graph.v1"),
        json_bool(ok),
        json_str(if ok { "trigger_sources_ready" } else { "blocked" }),
        json_str(&root.display().to_string()),
        json_str(&target),
        json_bool(target_exists),
        incoming.len(),
        render_event_source_refs(&incoming),
        json_array(&blockers),
        json_str("trigger sources come only from scanned event/focus/decision/on_action/scripted_effect calls; no route is invented when no evidence exists")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_on_action_graph(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let sources = scan_on_action_sources(&root)?;
    let rows = sources.iter().collect::<Vec<_>>();
    let ok = !rows.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"on_action_count\": {},\n  \"on_actions\": [{}],\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.on_action_graph.v1"),
        json_bool(ok),
        json_str(if ok { "on_action_graph_ready" } else { "no_on_actions_found" }),
        json_str(&root.display().to_string()),
        rows.len(),
        render_event_source_refs(&rows),
        json_str("on_action graph lists indexed on_action entry points and event calls found under common/on_actions")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err("no on_actions found".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_dead_event_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let nodes = scan_event_nodes(&root)?;
    let sources = scan_event_sources(&root)?;
    let incoming_ids = sources
        .iter()
        .flat_map(|source| source.outgoing.iter().cloned())
        .collect::<BTreeSet<_>>();
    let dead = nodes
        .iter()
        .filter(|node| !incoming_ids.contains(&node.id))
        .map(|node| {
            format!(
                "{{\"id\": {}, \"file\": {}, \"outgoing_count\": {}}}",
                json_str(&node.id),
                json_str(&node.file),
                node.outgoing.len()
            )
        })
        .collect::<Vec<_>>();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"mod_root\": {},\n  \"event_count\": {},\n  \"dead_event_count\": {},\n  \"dead_events\": [{}],\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.dead_event_audit.v1"),
        json_str(if dead.is_empty() { "no_dead_events_found" } else { "dead_events_reported" }),
        json_str(&root.display().to_string()),
        nodes.len(),
        dead.len(),
        dead.join(", "),
        json_str("dead-event audit reports missing incoming evidence; later authoring must either add a trigger path or mark the event intentionally external")
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_route_blocker_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let target = require_value(&map, "target-event").or_else(|_| require_value(&map, "event"))?;
    let nodes = scan_event_nodes(&root)?;
    let sources = scan_event_sources(&root)?;
    let incoming = sources
        .iter()
        .filter(|source| source.outgoing.iter().any(|id| id == &target))
        .collect::<Vec<_>>();
    let target_node = nodes.iter().find(|node| node.id == target);
    let index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|game_root| build_game_index_with_mod_paths(&game_root, &[]))
        .transpose()?;
    let unknown_triggers = if let Some(node) = target_node {
        let file = root.join(node.file.replace('/', "\\"));
        let text = read_utf8_lossy(&file)?;
        index
            .as_ref()
            .map(|index| unindexed_trigger_keys(&text, index))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let mut blockers = Vec::new();
    if target_node.is_none() {
        blockers.push(format!("target event `{target}` is not defined"));
    }
    if incoming.is_empty() {
        blockers.push(format!(
            "target event `{target}` has no incoming route evidence"
        ));
    }
    for trigger in &unknown_triggers {
        blockers.push(format!("trigger `{trigger}` is not indexed"));
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"target_event\": {},\n  \"incoming_count\": {},\n  \"incoming_sources\": [{}],\n  \"unknown_triggers\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.route_blocker_audit.v1"),
        json_bool(ok),
        json_str(if ok { "route_clear" } else { "blocked" }),
        json_str(&root.display().to_string()),
        json_str(&target),
        incoming.len(),
        render_event_source_refs(&incoming),
        json_array(&unknown_triggers),
        json_array(&blockers),
        json_str("route blocker audit reports missing definitions, missing incoming routes, and unindexed trigger keys before AI explains or rewrites a chain")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_icon_generate_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let id = require_value(&map, "id")?;
    let kind = value(&map, "kind").unwrap_or("focus");
    let prompt = value(&map, "prompt").unwrap_or(&id);
    let sprite = value(&map, "sprite")
        .map(str::to_string)
        .unwrap_or_else(|| format!("GFX_{}_{}", kind, slugify(&id, "icon")));
    let texturefile = value(&map, "texturefile")
        .map(str::to_string)
        .unwrap_or_else(|| format!("gfx/interface/goals/{}.dds", slugify(&id, "icon")));
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"id\": {},\n  \"kind\": {},\n  \"sprite\": {},\n  \"texturefile\": {},\n  \"prompt\": {},\n  \"next_commands\": {}\n}}\n",
        json_str("hoi4skill.icon_generate_plan.v1"),
        json_str("icon_plan_ready"),
        json_str(&id),
        json_str(kind),
        json_str(&sprite),
        json_str(&texturefile),
        json_str(prompt),
        json_array(&[format!("hoi4skill import-generated-icon --sprite {sprite} --texturefile {texturefile} --mod-root <mod> --execute")])
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_import_generated_icon(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let root = required_mod_root_for_route(&map)?;
    let sprite = require_value(&map, "sprite")?;
    let texturefile = require_value(&map, "texturefile")?;
    let gfx_file = value(&map, "gfx-file").unwrap_or("interface/generated_icons.gfx");
    let target = root.join(gfx_file.replace('/', "\\"));
    let code = format!(
        "spriteTypes = {{\n  spriteType = {{\n    name = \"{sprite}\"\n    texturefile = \"{texturefile}\"\n  }}\n}}\n"
    );
    let mut artifacts = Vec::new();
    if map.flags.contains("execute") {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(&target, code).map_err(|e| format!("write {}: {e}", target.display()))?;
        artifacts.push(target.display().to_string());
    }
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": true,\n  \"status\": {},\n  \"sprite\": {},\n  \"texturefile\": {},\n  \"gfx_file\": {},\n  \"artifacts\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.import_generated_icon.v1"),
        json_str(if map.flags.contains("execute") { "icon_registered" } else { "plan_only" }),
        json_str(&sprite),
        json_str(&texturefile),
        json_str(gfx_file),
        json_array(&artifacts),
        json_str("register the sprite before focus/idea/event code references it")
    );
    write_or_print(&json, value(&map, "output"))
}

fn required_mod_root_for_route(map: &ArgMap) -> Result<PathBuf, String> {
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root".to_string())?;
    Ok(resolve_mod_root(&normalize_path(&input)?)?.root)
}
