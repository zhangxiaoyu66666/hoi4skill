//! Project-level mod symbol index.
//!
//! This is the first layer for large-mod production: it records where stable
//! symbols are defined so later commands can query and analyze impact.

use crate::*;

#[derive(Clone, Debug, serde::Serialize)]
pub struct ModSymbol {
    pub kind: String,
    pub id: String,
    pub file: String,
    pub owner: Option<String>,
    pub parent: Option<String>,
    pub title: Option<String>,
    pub extra: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct ModIndex {
    pub symbols: Vec<ModSymbol>,
    pub files_total: usize,
    pub localisation_keys_total: usize,
    pub sprite_total: usize,
}

#[cfg(feature = "cli-workflows")]
pub fn build_mod_index(root: &Path) -> EngineResult<ModIndex> {
    if !root.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: mod root does not exist",
            root.display()
        )));
    }
    if !root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "{}: mod root is not a directory",
            root.display()
        )));
    }

    build_mod_index_from(&SourceView::new(
        root,
        &FsSourceOverlay::new(root),
        &NeverCancel,
    )?)
}

/// Index symbols across the effective tree, including unsaved project files.
pub fn build_mod_index_overlay(
    source: &dyn SourceOverlay,
    cancel: &dyn CancelProbe,
) -> EngineResult<ModIndex> {
    build_mod_index_from(&SourceView::new(Path::new("."), source, cancel)?)
}

fn build_mod_index_from(view: &SourceView<'_>) -> EngineResult<ModIndex> {
    let files_total = view.files.len();
    let mut titles = BTreeMap::new();
    let mut symbols = Vec::new();
    view.chunks(
        |chunk| {
            let mut imports = ImportPaths::default();
            let mut out = Vec::new();
            let mut titles = BTreeMap::new();
            for entry in chunk {
                view.cancel.check()?;
                let p = &entry.path;
                if imports.add(view.root, p) {
                    continue;
                }
                let path = view.root.join(p);
                if p.starts_with("localisation") {
                    collect_localisation_symbols(view, &path, &mut titles, &mut out)?;
                } else if p.starts_with("interface") {
                    collect_gfx_symbols(view, &path, &mut out)?;
                } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")) {
                    if p.starts_with("common/country_tags") {
                        collect_country_tag_symbols(view, &path, &mut out)?;
                    } else if p.starts_with("common/scripted_effects") {
                        collect_direct_definition_symbols(
                            view,
                            "scripted_effect",
                            &path,
                            &mut out,
                        )?;
                    } else if p.starts_with("common/scripted_triggers") {
                        collect_direct_definition_symbols(
                            view,
                            "scripted_trigger",
                            &path,
                            &mut out,
                        )?;
                    } else if p.starts_with("common/on_actions") {
                        collect_direct_definition_symbols(view, "on_action", &path, &mut out)?;
                    }
                }
            }
            collect_imported_content_symbols(
                view,
                imports.parse(view, &BTreeMap::new())?,
                &mut out,
            )?;
            Ok((titles, out))
        },
        |(part, out)| {
            for (k, v) in part {
                view.cancel.check()?;
                titles.insert(k, v);
            }
            symbols.extend(out);
            Ok(())
        },
    )?;
    // A localisation file may occur after its consumers in another layer.
    // Event titles use their explicit key, all other imported kinds use ID.
    for symbol in &mut symbols {
        view.cancel.check()?;
        match symbol.kind.as_str() {
            "event" => {
                symbol.title = symbol
                    .title
                    .take()
                    .and_then(|key| titles.get(&key).cloned())
            }
            "focus" | "idea" | "decision_category" | "decision" => {
                symbol.title = titles.get(&symbol.id).cloned()
            }
            _ => {}
        }
    }
    view.cancel.check()?;
    symbols.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then(a.id.cmp(&b.id))
            .then(a.file.cmp(&b.file))
    });

    let localisation_keys_total = symbols
        .iter()
        .filter(|symbol| symbol.kind == "localisation")
        .count();
    let sprite_total = symbols
        .iter()
        .filter(|symbol| symbol.kind == "sprite")
        .count();

    view.cancel.check()?;
    Ok(ModIndex {
        symbols,
        files_total,
        localisation_keys_total,
        sprite_total,
    })
}

#[cfg(feature = "cli-workflows")]
pub struct IdReservation {
    pub kind: String,
    pub namespace: Option<String>,
    pub prefix: Option<String>,
    pub count: usize,
    pub ids: Vec<String>,
    pub collisions_skipped: usize,
    pub existing_event_max: Option<i64>,
    pub notes: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
pub struct NamespaceCheckReport {
    pub ok: bool,
    pub namespaces: Vec<NamespaceCheck>,
    pub duplicate_event_ids: Vec<DuplicateEventId>,
    pub warnings: Vec<String>,
    pub suggested_commands: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
#[derive(serde::Serialize)]
pub struct NamespaceCheck {
    pub namespace: String,
    pub declared_files: Vec<String>,
    pub event_files: Vec<String>,
    pub event_count: usize,
    pub max_id: Option<i64>,
    pub next_id: Option<i64>,
    pub warnings: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
#[derive(serde::Serialize)]
pub struct DuplicateEventId {
    pub id: String,
    pub files: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
pub struct FeatureContext<'a> {
    pub tag: Option<String>,
    pub system: Option<String>,
    pub symbols: Vec<&'a ModSymbol>,
    pub references: Vec<ImpactReference>,
    pub files: Vec<String>,
    pub allowed_paths: Vec<String>,
    pub suggested_commands: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
pub fn check_event_namespaces(
    root: &Path,
    index: &ModIndex,
    namespace_filter: Option<&str>,
) -> EngineResult<NamespaceCheckReport> {
    let declared_by_file = collect_declared_event_namespaces_by_file(root)?;
    let mut declared_by_namespace = BTreeMap::<String, BTreeSet<String>>::new();
    for (file, namespaces) in &declared_by_file {
        for namespace in namespaces {
            declared_by_namespace
                .entry(namespace.clone())
                .or_default()
                .insert(file.clone());
        }
    }

    let mut events_by_namespace = BTreeMap::<String, Vec<(&ModSymbol, Option<i64>)>>::new();
    let mut files_by_event_id = BTreeMap::<String, BTreeSet<String>>::new();
    for symbol in index.symbols.iter().filter(|symbol| symbol.kind == "event") {
        if let Some((namespace, number)) = event_id_namespace_number(&symbol.id) {
            if namespace_filter.is_none_or(|filter| filter == namespace) {
                events_by_namespace
                    .entry(namespace)
                    .or_default()
                    .push((symbol, Some(number)));
            }
        } else if namespace_filter.is_none() {
            events_by_namespace
                .entry("<invalid-event-id>".to_string())
                .or_default()
                .push((symbol, None));
        }
        files_by_event_id
            .entry(symbol.id.clone())
            .or_default()
            .insert(symbol.file.clone());
    }

    if let Some(filter) = namespace_filter {
        declared_by_namespace.entry(filter.to_string()).or_default();
        events_by_namespace.entry(filter.to_string()).or_default();
    }

    let mut namespace_names = BTreeSet::new();
    namespace_names.extend(declared_by_namespace.keys().cloned());
    namespace_names.extend(events_by_namespace.keys().cloned());

    let event_id_max = active_event_id_max();
    let mut checks = Vec::new();
    let mut warnings = Vec::new();
    for namespace in namespace_names {
        if namespace_filter.is_some_and(|filter| filter != namespace) {
            continue;
        }
        let declared_files = declared_by_namespace
            .get(&namespace)
            .map(|files| files.iter().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        let events = events_by_namespace
            .get(&namespace)
            .cloned()
            .unwrap_or_default();
        let mut event_files = events
            .iter()
            .map(|(symbol, _)| symbol.file.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        event_files.sort();
        let max_id = events.iter().filter_map(|(_, number)| *number).max();
        let next_id = max_id.map(|number| number + 1);
        let mut namespace_warnings = Vec::new();
        if declared_files.is_empty() && !events.is_empty() {
            namespace_warnings.push(format!(
                "namespace {namespace} has event ids but no add_namespace declaration"
            ));
        }
        if declared_files.len() > 1 {
            namespace_warnings.push(format!(
                "namespace {namespace} is declared in multiple files"
            ));
        }
        for (symbol, _) in &events {
            let file_namespaces = declared_by_file.get(&symbol.file);
            if file_namespaces.is_none_or(|namespaces| !namespaces.contains(&namespace)) {
                namespace_warnings.push(format!(
                    "event id {} appears in {} without add_namespace = {} in the same file",
                    symbol.id, symbol.file, namespace
                ));
            }
        }
        if max_id.is_some_and(|number| number >= event_id_max) {
            namespace_warnings.push(format!(
                "namespace {namespace} has reached or exceeded event id limit {event_id_max}"
            ));
        }
        warnings.extend(namespace_warnings.iter().cloned());
        checks.push(NamespaceCheck {
            namespace,
            declared_files,
            event_files,
            event_count: events.len(),
            max_id,
            next_id,
            warnings: namespace_warnings,
        });
    }

    let duplicate_event_ids = files_by_event_id
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(id, files)| DuplicateEventId {
            id,
            files: files.into_iter().collect(),
        })
        .collect::<Vec<_>>();
    for duplicate in &duplicate_event_ids {
        warnings.push(format!(
            "event id {} is defined in multiple files",
            duplicate.id
        ));
    }

    let mut suggested_commands = vec![
        "hoi4skill build-mod-index <mod-root> --output .hoi4skill/mod_index.json".to_string(),
        "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
    ];
    if let Some(namespace) = namespace_filter {
        suggested_commands.push(format!(
            "hoi4skill reserve-id <mod-root> --kind event --namespace {namespace} --count 20"
        ));
    }
    Ok(NamespaceCheckReport {
        ok: warnings.is_empty(),
        namespaces: checks,
        duplicate_event_ids,
        warnings,
        suggested_commands,
    })
}

#[cfg(feature = "cli-workflows")]
fn collect_declared_event_namespaces_by_file(
    root: &Path,
) -> EngineResult<BTreeMap<String, BTreeSet<String>>> {
    let mut out = BTreeMap::new();
    for file in txt_files(root, "events")? {
        let text = strip_comments(&try_read_utf8_lossy(&file)?);
        let rel = rel_slash(root, &file);
        for line in text.lines() {
            let Some(namespace) = assignment_value(line.trim(), "add_namespace") else {
                continue;
            };
            out.entry(rel.clone())
                .or_insert_with(BTreeSet::new)
                .insert(namespace.to_string());
        }
    }
    Ok(out)
}

#[cfg(feature = "cli-workflows")]
pub fn build_feature_context<'a>(
    root: &Path,
    index: &'a ModIndex,
    tag: Option<&str>,
    system: Option<&str>,
    max_symbols: usize,
    max_references: usize,
) -> EngineResult<FeatureContext<'a>> {
    let mut symbols = index
        .symbols
        .iter()
        .filter(|symbol| {
            tag.is_some_and(|tag| symbol_matches_tag(symbol, tag))
                || system.is_some_and(|system| symbol_matches_system(symbol, system))
        })
        .collect::<Vec<_>>();
    symbols = dedupe_symbol_refs(symbols);
    symbols.truncate(max_symbols);

    let ids = symbols
        .iter()
        .map(|symbol| symbol.id.clone())
        .collect::<Vec<_>>();
    let references = collect_symbol_references(root, &ids, max_references)?;
    let mut files = BTreeSet::new();
    for symbol in &symbols {
        files.insert(symbol.file.clone());
    }
    for reference in &references {
        files.insert(reference.file.clone());
    }
    let files = files.into_iter().collect::<Vec<_>>();
    let allowed_paths = feature_allowed_paths(tag, system);
    let suggested_commands = feature_suggested_commands(tag, system);
    Ok(FeatureContext {
        tag: tag.map(str::to_string),
        system: system.map(str::to_string),
        symbols,
        references,
        files,
        allowed_paths,
        suggested_commands,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn reserve_ids(
    index: &ModIndex,
    kind: &str,
    namespace: Option<&str>,
    prefix: Option<&str>,
    tag: Option<&str>,
    count: usize,
) -> EngineResult<IdReservation> {
    let existing = index
        .symbols
        .iter()
        .map(|symbol| symbol.id.clone())
        .collect::<BTreeSet<_>>();
    match kind {
        "event" => reserve_event_ids(index, namespace, prefix, count, &existing),
        "focus" | "idea" | "decision" | "decision_category" | "scripted_effect"
        | "scripted_trigger" | "on_action" => {
            reserve_prefixed_ids(kind, prefix.or(tag), count, &existing)
        }
        _ => Err(EngineError::Analysis(format!(
            "unsupported --kind {kind}; expected event, focus, idea, decision, decision_category, scripted_effect, scripted_trigger, or on_action"
        ))),
    }
}

#[cfg(feature = "cli-workflows")]
fn reserve_event_ids(
    index: &ModIndex,
    namespace: Option<&str>,
    prefix: Option<&str>,
    count: usize,
    existing: &BTreeSet<String>,
) -> EngineResult<IdReservation> {
    let namespace = namespace
        .or(prefix)
        .map(normalize_namespace)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "event id reservation requires --namespace".to_string())?;
    let existing_event_max = index
        .symbols
        .iter()
        .filter(|symbol| symbol.kind == "event")
        .filter_map(|symbol| event_id_namespace_number(&symbol.id))
        .filter(|(event_namespace, _)| event_namespace == &namespace)
        .map(|(_, number)| number)
        .max();
    let mut ids = Vec::new();
    let mut collisions_skipped = 0;
    let mut next = existing_event_max.unwrap_or(0) + 1;
    while ids.len() < count {
        let id = format!("{namespace}.{next}");
        if existing.contains(&id) {
            collisions_skipped += 1;
        } else {
            ids.push(id);
        }
        next += 1;
    }
    Ok(IdReservation {
        kind: "event".to_string(),
        namespace: Some(namespace),
        prefix: None,
        count,
        ids,
        collisions_skipped,
        existing_event_max,
        notes: vec![
            "Event IDs are suggestions only; add_namespace must exist in the target event file before use.".to_string(),
            "Run hoi4skill validate with --strict-code-index after writing events.".to_string(),
        ],
    })
}

#[cfg(feature = "cli-workflows")]
fn reserve_prefixed_ids(
    kind: &str,
    prefix: Option<&str>,
    count: usize,
    existing: &BTreeSet<String>,
) -> EngineResult<IdReservation> {
    let prefix = prefix
        .map(normalize_id_prefix)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{kind} id reservation requires --prefix or --tag"))?;
    let stem = match kind {
        "focus" => "focus",
        "idea" => "idea",
        "decision" => "decision",
        "decision_category" => "category",
        "scripted_effect" => "effect",
        "scripted_trigger" => "trigger",
        "on_action" => "on_action",
        _ => kind,
    };
    let mut ids = Vec::new();
    let mut collisions_skipped = 0;
    let mut next = 1usize;
    while ids.len() < count {
        let id = format!("{prefix}_{stem}_{next:03}");
        if existing.contains(&id) || ids.contains(&id) {
            collisions_skipped += 1;
        } else {
            ids.push(id);
        }
        next += 1;
    }
    Ok(IdReservation {
        kind: kind.to_string(),
        namespace: None,
        prefix: Some(prefix),
        count,
        ids,
        collisions_skipped,
        existing_event_max: None,
        notes: vec![
            "IDs are suggestions only; keep them inside the work package allowed edit surface.".to_string(),
            "Run hoi4skill build-mod-index again before writing if other contributors changed the mod.".to_string(),
        ],
    })
}

#[cfg(feature = "cli-workflows")]
fn symbol_matches_tag(symbol: &ModSymbol, tag: &str) -> bool {
    let tag_upper = tag.to_ascii_uppercase();
    let tag_lower = tag.to_ascii_lowercase();
    symbol.owner.as_deref().is_some_and(|owner| {
        owner.eq_ignore_ascii_case(&tag_upper) || owner.eq_ignore_ascii_case(&tag_lower)
    }) || symbol.id.starts_with(&format!("{tag_upper}_"))
        || symbol.id.starts_with(&format!("{tag_lower}_"))
        || symbol.file.to_ascii_lowercase().contains(&tag_lower)
}

#[cfg(feature = "cli-workflows")]
fn symbol_matches_system(symbol: &ModSymbol, system: &str) -> bool {
    let needle = normalize_search_text(system);
    [
        Some(symbol.id.as_str()),
        Some(symbol.file.as_str()),
        symbol.owner.as_deref(),
        symbol.parent.as_deref(),
        symbol.title.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|value| normalize_search_text(value).contains(&needle))
}

#[cfg(feature = "cli-workflows")]
fn normalize_search_text(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

#[cfg(feature = "cli-workflows")]
fn feature_allowed_paths(tag: Option<&str>, system: Option<&str>) -> Vec<String> {
    if tag.is_some() {
        vec![
            "common/national_focus".to_string(),
            "events".to_string(),
            "common/ideas".to_string(),
            "common/decisions".to_string(),
            "common/scripted_effects".to_string(),
            "common/scripted_triggers".to_string(),
            "interface".to_string(),
            "gfx/interface".to_string(),
            "localisation".to_string(),
        ]
    } else if system.is_some() {
        vec![
            "common/scripted_effects".to_string(),
            "common/scripted_triggers".to_string(),
            "common/on_actions".to_string(),
            "common/decisions".to_string(),
            "events".to_string(),
            "localisation".to_string(),
        ]
    } else {
        Vec::new()
    }
}

#[cfg(feature = "cli-workflows")]
fn feature_suggested_commands(tag: Option<&str>, system: Option<&str>) -> Vec<String> {
    let mut commands = vec![
        "hoi4skill build-mod-index <mod-root> --output mod_index.json".to_string(),
        "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
    ];
    if let Some(tag) = tag {
        commands.push(format!(
            "hoi4skill reserve-id <mod-root> --kind focus --tag {tag} --count 10"
        ));
        commands.push(format!(
            "hoi4skill impact <mod-root> --changed common/national_focus/{tag}.txt"
        ));
    }
    if let Some(system) = system {
        commands.push(format!(
            "hoi4skill query-symbol <mod-root> --symbol {system} --contains"
        ));
        commands.push(format!(
            "hoi4skill impact <mod-root> --symbol <{system}_symbol>"
        ));
    }
    commands
}

pub struct ImpactReport<'a> {
    pub query_symbol: Option<String>,
    pub changed_file: Option<String>,
    pub seed_symbols: Vec<&'a ModSymbol>,
    pub related_symbols: Vec<&'a ModSymbol>,
    pub references: Vec<ImpactReference>,
    pub affected_files: Vec<String>,
    pub validation_steps: Vec<String>,
}

#[derive(serde::Serialize)]
pub struct ImpactReference {
    pub symbol: String,
    pub file: String,
    pub matches: usize,
    pub relation: String,
}

#[cfg(feature = "cli-workflows")]
pub fn build_impact_report<'a>(
    root: &Path,
    index: &'a ModIndex,
    symbol: Option<&str>,
    changed: Option<&str>,
    max_symbols: usize,
    max_references: usize,
) -> EngineResult<ImpactReport<'a>> {
    let fs = FsSourceOverlay::new(root);
    let view = SourceView::new(root, &fs, &NeverCancel)?;
    impact_from(&view, index, symbol, changed, max_symbols, max_references)
}

/// Use the ModIndex from the same source generation. Returned symbols borrow it.
pub fn impact_overlay<'a>(
    source: &dyn SourceOverlay,
    index: &'a ModIndex,
    symbol: Option<&str>,
    changed: Option<&str>,
    max_symbols: usize,
    max_references: usize,
    cancel: &dyn CancelProbe,
) -> EngineResult<ImpactReport<'a>> {
    let view = SourceView::new(Path::new("."), source, cancel)?;
    impact_from(&view, index, symbol, changed, max_symbols, max_references)
}
fn impact_from<'a>(
    view: &SourceView<'_>,
    index: &'a ModIndex,
    symbol: Option<&str>,
    changed: Option<&str>,
    max_symbols: usize,
    max_references: usize,
) -> EngineResult<ImpactReport<'a>> {
    let changed_file = changed
        .map(|raw| normalize_changed_file(view.root, raw))
        .transpose()?;
    let mut seed_symbols = Vec::<&ModSymbol>::new();

    for (match_id, query) in [(true, symbol), (false, changed_file.as_deref())] {
        let Some(query) = query else {
            continue;
        };
        let start = seed_symbols.len();
        for candidate in &index.symbols {
            view.cancel.check()?;
            if seed_symbols.len() - start == max_symbols {
                break;
            }
            let value = if match_id {
                &candidate.id
            } else {
                &candidate.file
            };
            if value == query {
                seed_symbols.push(candidate);
            }
        }
    }
    seed_symbols = dedupe_symbol_refs(seed_symbols);
    seed_symbols.truncate(max_symbols);

    let mut related_symbols = Vec::new();
    let mut seen = BTreeSet::new();
    'seeds: for seed in &seed_symbols {
        for candidate in &index.symbols {
            view.cancel.check()?;
            if candidate.id != seed.id
                && (candidate.file == seed.file
                    || same_optional(&candidate.owner, &seed.owner)
                    || same_optional(&candidate.parent, &seed.parent))
                && seen.insert((&candidate.kind, &candidate.id, &candidate.file))
            {
                related_symbols.push(candidate);
                if related_symbols.len() == max_symbols {
                    break 'seeds;
                }
            }
        }
    }

    let symbol_ids = seed_symbols
        .iter()
        .map(|symbol| symbol.id.clone())
        .collect::<Vec<_>>();
    let references = collect_references_from(view, &symbol_ids, max_references)?;
    let mut affected_files = BTreeSet::new();
    for seed in &seed_symbols {
        affected_files.insert(seed.file.clone());
    }
    for related in &related_symbols {
        affected_files.insert(related.file.clone());
    }
    for reference in &references {
        affected_files.insert(reference.file.clone());
    }
    if let Some(changed_file) = &changed_file {
        affected_files.insert(changed_file.clone());
    }
    let affected_files = affected_files.into_iter().collect::<Vec<_>>();
    let validation_steps = impact_validation_steps(&affected_files);
    view.cancel.check()?;
    Ok(ImpactReport {
        query_symbol: symbol.map(str::to_string),
        changed_file,
        seed_symbols,
        related_symbols,
        references,
        affected_files,
        validation_steps,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn query_mod_symbols<'a>(
    symbols: &'a [ModSymbol],
    query: &str,
    kind_filter: Option<&str>,
    contains: bool,
    max_results: usize,
) -> Vec<&'a ModSymbol> {
    let query_lower = query.to_ascii_lowercase();
    symbols
        .iter()
        .filter(|symbol| {
            kind_filter.is_none_or(|kind| symbol.kind == kind)
                && if contains {
                    symbol.id.to_ascii_lowercase().contains(&query_lower)
                        || symbol
                            .title
                            .as_deref()
                            .is_some_and(|title| title.to_ascii_lowercase().contains(&query_lower))
                } else {
                    symbol.id == query
                }
        })
        .take(max_results)
        .collect()
}

#[cfg(feature = "cli-workflows")]
fn collect_symbol_references(
    root: &Path,
    symbols: &[String],
    max_references: usize,
) -> EngineResult<Vec<ImpactReference>> {
    let fs = FsSourceOverlay::new(root);
    let view = SourceView::new(root, &fs, &NeverCancel)?;
    collect_references_from(&view, symbols, max_references)
}

fn collect_references_from(
    view: &SourceView<'_>,
    symbols: &[String],
    max_references: usize,
) -> EngineResult<Vec<ImpactReference>> {
    if symbols.is_empty() {
        return Ok(Vec::new());
    }
    let mut references = Vec::new();

    // Only commit errors before the first N matches in file order. A
    // speculative read from a later chunk must not change a limited query.
    let limit = max_references.max(1);
    let done = std::sync::atomic::AtomicBool::new(false);
    view.chunks(
        |chunk| {
            let mut references = Vec::new();
            if done.load(std::sync::atomic::Ordering::Relaxed) {
                return Ok((references, None));
            }
            for entry in chunk {
                view.cancel.check()?;
                let file = view.root.join(&entry.path);
                if !is_text_index_file(&file) {
                    continue;
                }

                let text = match view.text(&file) {
                    Ok(text) => text,
                    Err(e) => return Ok((references, Some(e))),
                };
                let rel = rel_slash(view.root, &file);
                for symbol in symbols {
                    view.cancel.check()?;
                    let mut matches = 0;
                    for _ in text.matches(symbol) {
                        if matches % 1024 == 0 {
                            view.cancel.check()?;
                        }
                        matches += 1;
                    }
                    if matches == 0 {
                        continue;
                    }
                    references.push(ImpactReference {
                        symbol: symbol.clone(),
                        file: rel.clone(),
                        matches,
                        relation: "text_reference".to_string(),
                    });
                    if references.len() >= limit {
                        return Ok((references, None));
                    }
                }
            }

            Ok((references, None))
        },
        |(part, error)| {
            references.extend(part.into_iter().take(limit - references.len()));
            if references.len() >= limit {
                done.store(true, std::sync::atomic::Ordering::Relaxed);
            } else if let Some(err) = error {
                return Err(err);
            }
            view.cancel.check()
        },
    )?;
    Ok(references)
}

fn collect_imported_content_symbols(
    view: &SourceView<'_>,
    imports: Imports,
    out: &mut Vec<ModSymbol>,
) -> EngineResult<()> {
    for focus in imports.focuses {
        view.cancel.check()?;
        let mut extra = BTreeMap::new();
        if let Some(icon) = focus.icon {
            extra.insert("icon".to_string(), icon);
        }
        if !focus.tree_id.is_empty() {
            extra.insert("tree_id".to_string(), focus.tree_id.clone());
        }
        out.push(ModSymbol {
            kind: "focus".to_string(),
            id: focus.id,
            file: focus.file,
            owner: none_if_empty(focus.country_tag),
            parent: none_if_empty(focus.tree_id),
            title: focus.title,
            extra,
        });
    }
    for event in imports.events {
        view.cancel.check()?;
        let mut extra = BTreeMap::new();
        extra.insert("event_type".to_string(), event.event_type);
        if let Some(number) = event.number {
            extra.insert("number".to_string(), number.to_string());
        }
        if let Some(picture) = event.picture {
            extra.insert("picture".to_string(), picture);
        }
        out.push(ModSymbol {
            kind: "event".to_string(),
            id: event.id,
            file: event.file,
            owner: event.namespace.clone(),
            parent: event.namespace,
            title: event.title_key,
            extra,
        });
    }
    for idea in imports.ideas {
        view.cancel.check()?;
        let mut extra = BTreeMap::new();
        if let Some(picture) = idea.picture {
            extra.insert("picture".to_string(), picture);
        }
        out.push(ModSymbol {
            kind: "idea".to_string(),
            id: idea.id,
            file: idea.file,
            owner: Some(idea.category.clone()),
            parent: Some(idea.category),
            title: idea.title,
            extra,
        });
    }
    for category in imports.decision_categories {
        view.cancel.check()?;
        let mut extra = BTreeMap::new();
        if let Some(icon) = category.icon {
            extra.insert("icon".to_string(), icon);
        }
        out.push(ModSymbol {
            kind: "decision_category".to_string(),
            id: category.id,
            file: category.file,
            owner: None,
            parent: None,
            title: category.title,
            extra,
        });
    }
    for decision in imports.decisions {
        view.cancel.check()?;
        let mut extra = BTreeMap::new();
        if let Some(icon) = decision.icon {
            extra.insert("icon".to_string(), icon);
        }
        if let Some(cost) = decision.cost {
            extra.insert("cost".to_string(), cost.to_string());
        }
        out.push(ModSymbol {
            kind: "decision".to_string(),
            id: decision.id,
            file: decision.file,
            owner: Some(decision.category.clone()),
            parent: Some(decision.category),
            title: decision.title,
            extra,
        });
    }
    Ok(())
}

fn collect_localisation_symbols(
    view: &SourceView<'_>,
    file: &Path,
    titles: &mut BTreeMap<String, String>,
    out: &mut Vec<ModSymbol>,
) -> EngineResult<()> {
    view.cancel.check()?;
    let ext = file
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "yml" && ext != "yaml" {
        return Ok(());
    }
    let text = view.text(file)?;
    let mut keys = BTreeSet::new();
    let translated = file.to_string_lossy().ends_with("simp_chinese.yml");
    for line in text.lines() {
        view.cancel.check()?;
        collect_localisation_keys(line, &mut keys);
        if translated {
            if let Some((k, v)) = parse_localisation_line(line) {
                titles.insert(k, v);
            }
        }
    }
    let rel = rel_slash(view.root, file);
    let language = localisation_language_from_path(&rel);
    for key in keys {
        view.cancel.check()?;
        out.push(ModSymbol {
            kind: "localisation".to_string(),
            id: key,
            file: rel.clone(),
            owner: language.clone(),
            parent: language.clone(),
            title: None,
            extra: BTreeMap::new(),
        });
    }
    Ok(())
}

fn collect_gfx_symbols(
    view: &SourceView<'_>,
    file: &Path,
    out: &mut Vec<ModSymbol>,
) -> EngineResult<()> {
    view.cancel.check()?;
    if file.extension().and_then(OsStr::to_str).unwrap_or("") != "gfx" {
        return Ok(());
    }
    let text = view.text(file)?;
    let mut sprites = BTreeSet::new();
    collect_sprite_names(&text, &mut sprites);
    let rel = rel_slash(view.root, file);
    for sprite in sprites {
        view.cancel.check()?;
        out.push(ModSymbol {
            kind: "sprite".to_string(),
            id: sprite,
            file: rel.clone(),
            owner: None,
            parent: None,
            title: None,
            extra: BTreeMap::new(),
        });
    }
    Ok(())
}

fn collect_country_tag_symbols(
    view: &SourceView<'_>,
    file: &Path,
    out: &mut Vec<ModSymbol>,
) -> EngineResult<()> {
    view.cancel.check()?;
    let text = strip_comments_checked(&view.text(file)?, view.cancel)?;
    let rel = rel_slash(view.root, file);
    for line in text.lines() {
        view.cancel.check()?;
        let Some(tag) = assignment_key(line) else {
            continue;
        };
        if !looks_like_tag(tag) {
            continue;
        }
        out.push(ModSymbol {
            kind: "country_tag".to_string(),
            id: tag.to_string(),
            file: rel.clone(),
            owner: None,
            parent: None,
            title: None,
            extra: BTreeMap::new(),
        });
    }
    Ok(())
}

fn collect_direct_definition_symbols(
    view: &SourceView<'_>,
    kind: &str,
    file: &Path,
    out: &mut Vec<ModSymbol>,
) -> EngineResult<()> {
    view.cancel.check()?;
    let text = strip_comments_checked(&view.text(file)?, view.cancel)?;
    let rel = rel_slash(view.root, file);
    for (id, _) in direct_child_blocks(&text) {
        view.cancel.check()?;
        if !is_identifier_like(&id) || is_import_definition_field(&id) {
            continue;
        }
        out.push(ModSymbol {
            kind: kind.to_string(),
            id,
            file: rel.clone(),
            owner: None,
            parent: None,
            title: None,
            extra: BTreeMap::new(),
        });
    }
    Ok(())
}

mod report;
pub use report::*;

#[cfg(feature = "cli-workflows")]
pub fn feature_context_markdown(
    resolved: &ModRootResolution,
    context: &FeatureContext<'_>,
) -> String {
    let mut out = String::new();
    out.push_str("# HOI4 Feature Context\n\n");
    out.push_str(&format!("- mod_root: `{}`\n", resolved.root.display()));
    if let Some(tag) = &context.tag {
        out.push_str(&format!("- tag: `{tag}`\n"));
    }
    if let Some(system) = &context.system {
        out.push_str(&format!("- system: `{system}`\n"));
    }
    out.push_str(&format!("- symbols: `{}`\n", context.symbols.len()));
    out.push_str(&format!("- references: `{}`\n", context.references.len()));
    out.push('\n');

    out.push_str("## Allowed Edit Surface\n\n");
    for path in &context.allowed_paths {
        out.push_str(&format!("- `{path}`\n"));
    }
    out.push_str("\n## Relevant Symbols\n\n");
    if context.symbols.is_empty() {
        out.push_str("- No indexed symbols matched this context.\n");
    } else {
        for symbol in &context.symbols {
            out.push_str(&format!(
                "- `{}` `{}` in `{}`",
                symbol.kind, symbol.id, symbol.file
            ));
            if let Some(owner) = &symbol.owner {
                out.push_str(&format!(" owner=`{owner}`"));
            }
            if let Some(title) = &symbol.title {
                out.push_str(" title=");
                out.push_str(&json::report_json(title));
            }
            out.push('\n');
        }
    }

    out.push_str("\n## Referenced Files\n\n");
    if context.files.is_empty() {
        out.push_str("- No files found.\n");
    } else {
        for file in &context.files {
            out.push_str(&format!("- `{file}`\n"));
        }
    }

    out.push_str("\n## Text References\n\n");
    if context.references.is_empty() {
        out.push_str("- No text references found for matched symbols.\n");
    } else {
        for reference in &context.references {
            out.push_str(&format!(
                "- `{}` in `{}` matches `{}` time(s)\n",
                reference.symbol, reference.file, reference.matches
            ));
        }
    }

    out.push_str("\n## Suggested Commands\n\n");
    for command in &context.suggested_commands {
        out.push_str(&format!("- `{command}`\n"));
    }

    out.push_str("\n## Stop Conditions\n\n");
    out.push_str("- Do not create country tags, country history, state history, map data, GUI, technologies, or extra systems unless the literal request or blueprint authorizes them.\n");
    out.push_str("- Before writing gameplay script, run local game/dependency evidence commands and final validation.\n");
    out.push_str("- Missing user-provided player-visible text is unfinished work; run text alignment checks when applicable.\n");
    out
}

fn normalize_changed_file(root: &Path, raw: &str) -> EngineResult<String> {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        Ok(relative_slash_path(root, &path))
    } else {
        Ok(slash_path(&path))
    }
}

fn dedupe_symbol_refs(symbols: Vec<&ModSymbol>) -> Vec<&ModSymbol> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for symbol in symbols {
        let key = format!("{}\0{}\0{}", symbol.kind, symbol.id, symbol.file);
        if seen.insert(key) {
            out.push(symbol);
        }
    }
    out
}

fn same_optional(left: &Option<String>, right: &Option<String>) -> bool {
    left.is_some() && left == right
}

fn is_text_index_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "txt" | "yml" | "yaml" | "gfx" | "gui" | "csv"
    )
}

fn impact_validation_steps(affected_files: &[String]) -> Vec<String> {
    let mut steps = vec![
        "hoi4skill build-mod-index <mod-root> --output mod_index.json".to_string(),
        "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
    ];
    if affected_files
        .iter()
        .any(|file| file.starts_with("events/"))
    {
        steps.push(
            "launch HOI4 once and run hoi4skill analyze-error-log --changed-only".to_string(),
        );
    }
    if affected_files
        .iter()
        .any(|file| file.starts_with("interface/") || file.starts_with("gfx/"))
    {
        steps.push(
            "run hoi4skill gfx-audit when available or validate sprite references".to_string(),
        );
    }
    if affected_files
        .iter()
        .any(|file| file.starts_with("localisation/"))
    {
        steps.push(
            "run hoi4skill validate --text-source when user-provided player text exists"
                .to_string(),
        );
    }
    steps
}

#[cfg(feature = "cli-workflows")]
pub fn normalize_namespace(value: &str) -> String {
    slugify(value, "")
}

#[cfg(feature = "cli-workflows")]
fn normalize_id_prefix(value: &str) -> String {
    let mut out = String::new();
    let mut last_us = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_us = false;
        } else if !last_us {
            out.push('_');
            last_us = true;
        }
    }
    out.trim_matches('_').to_string()
}

fn none_if_empty(value: String) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn localisation_language_from_path(rel: &str) -> Option<String> {
    let parts = rel.split('/').collect::<Vec<_>>();
    if parts.len() >= 2 && parts[0] == "localisation" {
        Some(parts[1].to_string())
    } else {
        None
    }
}
