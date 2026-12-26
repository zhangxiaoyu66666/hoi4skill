//! Read-only script inventory. One tape cursor drives both the scope checker
//! and reference collection. Only comments, line-oriented syntax, and spelling
//! locations need the original lines. They share a single lexical pass.
use super::*;
use crate::clausewitz_ast::ScriptTape;
use std::borrow::Cow;

type Refs = BTreeMap<String, BTreeSet<FileId>>;
fn record(map: &mut Refs, key: &str, id: FileId) {
    if let Some(owners) = map.get_mut(key) {
        owners.insert(id);
    } else {
        map.insert(key.to_owned(), BTreeSet::from([id]));
    }
}

pub(super) fn scan(
    path: &Path,
    id: FileId,
    norm: &str,
    raw: &str,
    index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
    scan: &mut ValidationScan,
) -> EngineResult<bool> {
    let Some(tape) = ScriptTape::parse(raw, cancel)? else {
        return Ok(false);
    };
    let focus = norm.contains("/common/national_focus/");
    let events = norm.contains("/events/");
    let mut structure = Reporter::default();
    let mut semantic = Reporter::default();
    let mut templates = Reporter::default();
    let mut selectors = Reporter::default();
    let mut loc = Reporter::default();
    let mut event_groups: [Vec<&str>; 3] = Default::default();
    let mut lines = Vec::new();
    let mut trivia = Vec::new();
    let mut namespace_set = BTreeSet::new();
    let mut seen_event = false;
    let mut loose = BTreeMap::new();
    let mut suspicious = Reporter::default();
    let mut markers = Reporter::default();
    let mut depth = 0i64;
    let mut bad_braces = false;
    for row in source_lines(raw) {
        cancel.check()?;
        lines.push(row.start);
        let code = code_prefix(row.text, &mut depth, &mut bad_braces, cancel, |key| {
            loose.insert(key.as_ptr() as usize, key);
        })?;
        if events {
            collect_namespace(
                path,
                row.text.trim(),
                id,
                &mut seen_event,
                &mut namespace_set,
                &mut scan.namespaces,
                &mut structure,
            );
        }
        if code.contains("add_core") {
            check_suspicious_assignments(path, code, None, &mut suspicious);
        }
        if options.strict_code_index && !purpose.is_project_check() {
            check_marker(path, row, &mut markers);
        }
        // Retain slices, not a stripped copy. Tokens are filtered once the
        // whole file's definitions are known, including forward references.
        for token in reference_tokens(code) {
            if token.starts_with("GFX_") && !token.ends_with('_') {
                record(&mut scan.gfx_refs, token, id);
            }
            trivia.push(token);
        }
    }
    tape.set_lines(lines);
    if bad_braces || depth != 0 {
        let mut errors = Reporter::default();
        check_script_syntax_for_purpose(
            path,
            raw,
            &strip_comments_checked(raw.trim_start_matches('\u{feff}'), cancel)?,
            purpose,
            &mut errors,
        );
        errors.append(structure);
        structure = errors;
    }
    let mut dynamic = Reporter::default();
    super::ast_checks::walk(
        &tape,
        path,
        norm,
        index,
        options,
        purpose,
        &mut semantic,
        cancel,
        |parents, field| {
            let key = field.key;
            loose.remove(&(key.as_ptr() as usize));
            if let Some(value) = field.scalar() {
                if field.assignment(raw) {
                    scalar(scan, id, norm, key, value);
                }
                return Ok(());
            }
            if parents.contains(&key) {
                return Ok(());
            }
            if focus && key == "focus" {
                let Some(block) = field.body(raw) else {
                    return Ok(());
                };
                let block = clean(block, cancel)?;
                if let Some(name) = find_assignment_in_text(&block, "id") {
                    record(&mut scan.ids, name, id);
                    scan.local_focus_ids.insert(name.to_owned());
                    record(&mut scan.localisation_refs, name, id);
                    record(
                        if purpose.is_project_check() {
                            &mut scan.optional_localisation_refs
                        } else {
                            &mut scan.localisation_refs
                        },
                        &format!("{name}_desc"),
                        id,
                    );
                }
                if !purpose.is_project_check() {
                    let name = find_assignment_in_text(&block, "id").unwrap_or("<unknown>");
                    if is_position_fallback_focus_id(name) {
                        templates.emit("error","focus",Site::symbol(path,name),format!("{}: focus {name} uses a generated position fallback id; replace it with a semantic focus id",path.display()));
                    }
                    check_required_focus_template_fields(path, name, &block, &mut templates);
                }
                for child in ["prerequisite", "mutually_exclusive"] {
                    for (group, _) in blocks_named_slices(&block, child) {
                        visit_assignment_values(group, "focus", |value| {
                            if is_reference_identifier(value) {
                                record(&mut scan.focus_refs, value, id);
                            }
                        });
                    }
                }
                if let Some(value) = direct_assignment_value(&block, "relative_position_id")
                    .filter(|v| is_reference_identifier(v))
                {
                    record(&mut scan.focus_refs, value, id);
                }
            } else if focus && key == "focus_tree" && !purpose.is_project_check() {
                if let Some(block) = field.body(raw) {
                    check_focus_selector(path, &clean(block, cancel)?, &mut selectors);
                }
            } else if events && matches!(key, "country_event" | "news_event" | "state_event") {
                if let Some(block) = field.body(raw).filter(|b| is_event_definition_block(b)) {
                    event_groups[match key {
                        "country_event" => 0,
                        "news_event" => 1,
                        _ => 2,
                    }]
                    .push(block);
                }
            }
            if norm.contains("/common/dynamic_modifiers/")
                && ((parents.is_empty() && key != "dynamic_modifiers")
                    || parents == ["dynamic_modifiers"])
            {
                if let Some(block) = field.body(raw) {
                    let body = clean(block, cancel)?;
                    for k in direct_assignment_keys(&body) {
                        if !is_dynamic_modifier_definition_meta_key(&k)
                            && is_modifier_ref_candidate(&k)
                        {
                            record(&mut scan.game_data_refs.modifiers, &k, id);
                        }
                    }
                    if let Some(index) = index {
                        check_dynamic_modifier_definition_block_in(
                            path,
                            key,
                            &body,
                            index,
                            options,
                            &mut dynamic,
                        );
                    }
                }
            }
            if matches!(key, "add_to_variable" | "set_variable")
                && norm.contains("/common/scripted_effects/")
                && parents.first().is_some_and(|p| p.starts_with("change_"))
            {
                if let Some(block) = field.body(raw) {
                    for k in direct_assignment_keys(&clean(block, cancel)?) {
                        if is_reference_identifier(&k) {
                            record(&mut scan.game_data_refs.dynamic_modifier_variables, &k, id);
                        }
                    }
                }
            }
            collect_block(&mut scan.game_data_refs, key, raw, norm, id, cancel)
        },
    )?;
    // Mixed containers and bracket substitutions can leave textual
    // assignments without an object field. Recover only those offsets.
    let mut ends = HashMap::new();
    for (ptr, key) in loose {
        cancel.check()?;
        let offset = ptr - raw.as_ptr() as usize;
        if ends.get(key).is_some_and(|&end| offset < end) {
            continue;
        }
        let at = crate::clausewitz_script::skip_ws_and_comments(raw, offset + key.len());
        if raw.as_bytes().get(at) == Some(&b'=') {
            let p = crate::clausewitz_script::skip_ws_and_comments(raw, at + 1);
            if raw.as_bytes().get(p) != Some(&b'{') {
                let v = read_assignment_value(&raw[p..]);
                if !v.is_empty() {
                    scalar(scan, id, norm, key, v);
                }
                continue;
            }
        }
        if let Some(body) = crate::clausewitz_ast::block_at(raw, key) {
            ends.insert(
                key,
                body.as_ptr() as usize - raw.as_ptr() as usize + body.len(),
            );
            collect_block(&mut scan.game_data_refs, key, raw, norm, id, cancel)?;
        }
    }
    for block in event_groups.into_iter().flatten() {
        cancel.check()?;
        if let Some(value) = find_assignment_in_text(block, "id") {
            record(&mut scan.ids, value, id);
            warn_event_id_outside_declared_namespace(path, value, &namespace_set, &mut structure);
        }
        let body = clean(block, cancel)?;
        if let Some(pic) =
            find_assignment_in_text(&body, "picture").filter(|v| is_reference_identifier(v))
        {
            record(&mut scan.event_picture_refs, pic, id);
        }
        if !purpose.is_project_check()
            && find_assignment_in_text(&body, "is_triggered_only").is_none()
            && find_assignment_in_text(&body, "mean_time_to_happen").is_none()
        {
            loc.emit(
                "warning",
                "event",
                Site::symbol(
                    path,
                    find_assignment_in_text(&body, "id").unwrap_or("country_event"),
                ),
                format!(
                    "{}: event block should include is_triggered_only = yes or mean_time_to_happen",
                    path.display()
                ),
            );
        }
        if find_assignment_in_text(&body, "hidden") != Some("yes") {
            for key in ["title", "desc"] {
                if let Some(value) =
                    find_assignment_in_text(&body, key).filter(|v| is_localisation_key_like(v))
                {
                    record(&mut scan.localisation_refs, value, id);
                }
            }
            for (option, _) in blocks_named_slices(&body, "option") {
                if let Some(value) = find_assignment_in_text(option, "name") {
                    if is_localisation_key_like(value) {
                        record(&mut scan.localisation_refs, value, id);
                    }
                } else if !purpose.is_project_check() {
                    loc.emit(
                        "warning",
                        "event",
                        Site::symbol(path, "option"),
                        format!(
                            "{}: event option block should include name = <localisation key>",
                            path.display()
                        ),
                    );
                }
            }
        }
    }
    for report in [
        loc, semantic, selectors, templates, dynamic, suspicious, markers,
    ] {
        structure.append(report);
    }
    collect_positions(
        scan, &structure, path, &tape, raw, id, trivia, index, cancel,
    )?;
    scan.reporter.append(structure);
    Ok(true)
}

fn clean<'a>(block: &'a str, cancel: &dyn CancelProbe) -> EngineResult<Cow<'a, str>> {
    if block.contains('#') {
        Ok(Cow::Owned(strip_comments_checked(block, cancel)?))
    } else {
        Ok(Cow::Borrowed(block))
    }
}

fn scalar(scan: &mut ValidationScan, id: FileId, norm: &str, key: &str, v: &str) {
    if COUNTRY_FIELDS.contains(&key) && looks_like_tag(v) {
        record(&mut scan.tag_refs, v, id);
    }
    if matches!(key, "ruling_party" | "ideology") && is_identifier_like(v) {
        record(&mut scan.game_data_refs.ideologies, v, id);
    }
    if !is_reference_identifier(v) {
        return;
    }
    let data = &mut scan.game_data_refs;
    match key {
        "picture" if norm.contains("/common/ideas/") => record(&mut scan.idea_picture_refs, v, id),
        "add_trait"
        | "remove_trait"
        | "add_unit_leader_trait"
        | "remove_unit_leader_trait"
        | "add_country_leader_trait"
        | "remove_country_leader_trait" => record(&mut data.traits, v, id),
        _ if IDEA_FIELDS.contains(&key) => record(&mut data.ideas, v, id),
        _ if DYNAMIC_FIELDS.contains(&key) => record(&mut data.dynamic_modifiers, v, id),
        _ => {}
    }
}

fn collect_block(
    data: &mut GameDataRefs<FileId>,
    key: &str,
    raw: &str,
    norm: &str,
    id: FileId,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    if !block_key(key) {
        return Ok(());
    }
    let Some(body) = crate::clausewitz_ast::block_at(raw, key) else {
        return Ok(());
    };
    let block = clean(body, cancel)?;
    let value = |k| find_assignment_in_text(&block, k);
    let ident = |k| value(k).filter(|v| is_reference_identifier(v));
    match key {
        "add_building_construction" => {
            if let Some(building) = value("type") {
                record(&mut data.buildings, building, id);
                if let Some(level) = value("level").and_then(|v| v.parse().ok()) {
                    data.building_levels.push(BuildingLevelRef {
                        building: building.to_owned(),
                        level,
                        path: id,
                    });
                }
            }
        }
        "add_resource" => {
            if let Some(v) = value("type") {
                record(&mut data.resources, v, id);
            }
        }
        "advisor" => {
            if let Some(slot) =
                direct_assignment_value(&block, "slot").filter(|s| is_reference_identifier(s))
            {
                data.advisor_slots.insert(slot.to_owned());
            }
        }
        "traits" | "categories" if key == "traits" || norm.contains("/common/technologies/") => {
            let refs = if key == "traits" {
                &mut data.traits
            } else {
                &mut data.technology_categories
            };
            for v in reference_tokens(&block) {
                cancel.check()?;
                if is_reference_identifier(v) {
                    record(refs, v, id);
                }
            }
        }
        "add_equipment_to_stockpile" | "create_equipment_variant" | "add_equipment_production" => {
            if let Some(v) = ident("type") {
                record(&mut data.equipment, v, id);
            }
        }
        "equipment" if !norm.contains("/common/units/equipment/") => {
            if let Some(v) =
                direct_assignment_value(&block, "type").filter(|s| is_reference_identifier(s))
            {
                record(&mut data.equipment, v, id);
            }
            let nested = direct_block_slices(&block);
            for k in direct_assignment_keys(&block) {
                if !nested.iter().any(|(child, _, _)| *child == k)
                    && !is_equipment_block_metadata_key(&k)
                    && is_reference_identifier(&k)
                {
                    record(&mut data.equipment, &k, id);
                }
            }
            for (k, child, _) in nested {
                if is_reference_identifier(k)
                    && ["owner", "creator", "version_name"]
                        .iter()
                        .any(|field| direct_assignment_value(child, field).is_some())
                {
                    record(&mut data.equipment, k, id);
                }
            }
        }
        "regiments" | "support" | "set_technology" => {
            let tech = key == "set_technology";
            for k in direct_block_keys(&block) {
                if (!tech || !is_set_technology_metadata_key(&k)) && is_reference_identifier(&k) {
                    record(
                        if tech {
                            &mut data.technologies
                        } else {
                            &mut data.sub_units
                        },
                        &k,
                        id,
                    );
                }
            }
        }
        "create_wargoal" => {
            if let Some(v) = ident("type") {
                record(&mut data.wargoal_types, v, id);
            }
        }
        "modifier" => {
            let keys = direct_assignment_keys(&block);
            if !keys.iter().any(|k| matches!(k.as_str(), "base" | "factor")) {
                let nested = direct_block_slices(&block);
                let conditional = keys.iter().any(|k| k == "add");
                for k in keys {
                    if !nested.iter().any(|(child, _, _)| *child == k)
                        && (!conditional || is_likely_modifier_assignment_key(&k))
                        && is_modifier_ref_candidate(&k)
                    {
                        record(&mut data.modifiers, &k, id);
                    }
                }
            }
        }
        "swap_ideas" => {
            for k in SWAP_FIELDS {
                if let Some(v) = ident(k) {
                    record(&mut data.ideas, v, id);
                }
            }
        }
        _ if DYNAMIC_FIELDS.contains(&key) => {
            if let Some(v) = ident("modifier") {
                record(&mut data.dynamic_modifiers, v, id);
            }
        }
        _ => {}
    }
    Ok(())
}

fn collect_namespace(
    path: &Path,
    line: &str,
    id: FileId,
    seen: &mut bool,
    local: &mut BTreeSet<String>,
    map: &mut Refs,
    out: &mut Reporter,
) {
    *seen |= is_event_definition_line(line);
    if line.starts_with("namespace") && line.contains('=') {
        out.emit(
            "error",
            "event",
            Site::symbol(path, "namespace"),
            format!(
                "{}: event namespace should use add_namespace = ..., not namespace = ...",
                path.display()
            ),
        );
    }
    if let Some(value) = assignment_value(line, "add_namespace") {
        if *seen {
            out.emit("warning","event",Site::symbol(path,value),format!("{}: add_namespace = {value} should be declared at the top level before event bodies",path.display()));
        }
        local.insert(value.to_owned());
        record(map, value, id);
    }
}

fn code_prefix<'a>(
    line: &'a str,
    depth: &mut i64,
    bad: &mut bool,
    cancel: &dyn CancelProbe,
    mut loose: impl FnMut(&'a str),
) -> EngineResult<&'a str> {
    let mut quoted = false;
    let mut escaped = false;
    for (i, &ch) in line.as_bytes().iter().enumerate() {
        if i > 0 && i % 65536 == 0 {
            cancel.check()?;
        }
        if ch == b'"' && !escaped {
            quoted = !quoted;
        }
        if !quoted {
            if ch == b'=' || ch == b'{' {
                let left = line[..i].trim_end();
                let key = left
                    .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .next()
                    .unwrap_or_default();
                if !key.is_empty()
                    && (COUNTRY_FIELDS.contains(&key)
                        || IDEA_FIELDS.contains(&key)
                        || DYNAMIC_FIELDS.contains(&key)
                        || matches!(
                            key,
                            "picture"
                                | "ideology"
                                | "ruling_party"
                                | "add_trait"
                                | "remove_trait"
                                | "add_unit_leader_trait"
                                | "remove_unit_leader_trait"
                                | "add_country_leader_trait"
                                | "remove_country_leader_trait"
                        )
                        || block_key(key))
                {
                    loose(key);
                }
            }
            match ch {
                b'#' => return Ok(&line[..i]),
                b'{' => *depth += 1,
                b'}' => {
                    *depth -= 1;
                    *bad |= *depth < 0;
                }
                _ => {}
            }
        }
        escaped = ch == b'\\' && !escaped;
    }
    Ok(line)
}

fn collect_positions(
    scan: &mut ValidationScan,
    out: &Reporter,
    path: &Path,
    tape: &ScriptTape<'_>,
    raw: &str,
    id: FileId,
    tokens: Vec<&str>,
    index: Option<&ValidationIndex<'_>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    let extra = out
        .diagnostics
        .iter()
        .filter(|d| d.span.is_none())
        .filter_map(|d| d.symbol.as_deref())
        .collect::<std::collections::HashSet<_>>();
    let d = &scan.game_data_refs;
    let mut sites = Vec::new();
    let mut wanted = HashMap::new();
    for value in tokens {
        cancel.check()?;
        let has = |r: &Refs| r.get(value).is_some_and(|owners| owners.contains(&id));
        let needed = *wanted.entry(value).or_insert_with(|| {
            if extra.contains(value)
                || [
                    &scan.ids,
                    &scan.namespaces,
                    &scan.idea_picture_refs,
                    &scan.event_picture_refs,
                    &d.buildings,
                    &d.resources,
                    &d.ideologies,
                    &d.traits,
                    &d.equipment,
                    &d.technologies,
                    &d.technology_categories,
                    &d.sub_units,
                    &d.wargoal_types,
                    &d.modifiers,
                    &d.dynamic_modifier_variables,
                ]
                .into_iter()
                .any(has)
            {
                return true;
            }
            if (has(&scan.localisation_refs) || has(&scan.optional_localisation_refs))
                && !index.is_some_and(|i| i.has_localisation(value))
            {
                return true;
            }
            [
                (&scan.gfx_refs, index.map(|i| &i.sprites)),
                (&scan.tag_refs, index.map(|i| &i.country_tags)),
                (&scan.focus_refs, index.map(|i| &i.focus_ids)),
                (&d.ideas, index.map(|i| &i.ideas)),
                (&d.dynamic_modifiers, index.map(|i| &i.dynamic_modifiers)),
            ]
            .into_iter()
            .any(|(r, known)| has(r) && !known.is_some_and(|k| k.contains(value)))
        });
        if !needed {
            continue;
        }
        let pos = value.as_ptr() as usize - raw.as_ptr() as usize;
        if let Some(field) = assigned_field(raw[..pos].rsplit('\n').next().unwrap_or_default()) {
            if (has(&scan.tag_refs) && !COUNTRY_FIELDS.contains(&field))
                || (has(&scan.focus_refs) && !FOCUS_FIELDS.contains(&field))
                || (has(&d.ideas) && !IDEA_FIELDS.contains(&field) && !SWAP_FIELDS.contains(&field))
                || (has(&d.dynamic_modifiers)
                    && field != "modifier"
                    && !DYNAMIC_FIELDS.contains(&field))
            {
                continue;
            }
        }
        if let Some(span) = tape.span(value) {
            sites.push((Box::<str>::from(value), span));
        }
    }
    if !sites.is_empty() {
        sites.sort_by(|a, b| a.0.cmp(&b.0));
        scan.sites.insert(path.to_owned(), sites);
    }
    Ok(())
}

fn block_key(key: &str) -> bool {
    matches!(
        key,
        "add_building_construction"
            | "add_resource"
            | "advisor"
            | "traits"
            | "add_equipment_to_stockpile"
            | "create_equipment_variant"
            | "add_equipment_production"
            | "equipment"
            | "set_technology"
            | "categories"
            | "regiments"
            | "support"
            | "create_wargoal"
            | "modifier"
            | "swap_ideas"
    ) || DYNAMIC_FIELDS.contains(&key)
}
