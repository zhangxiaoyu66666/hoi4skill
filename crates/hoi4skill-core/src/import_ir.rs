//! Best-effort import of existing HOI4 mod content into a report IR.

use crate::*;

#[derive(Clone, serde::Serialize)]
#[serde(tag = "type", rename = "focus")]
pub struct ImportedFocus {
    pub file: String,
    pub tree_id: String,
    pub country_tag: String,
    pub id: String,
    pub icon: Option<String>,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub cost: Option<i64>,
    pub title: Option<String>,
    pub desc: Option<String>,
    pub prerequisites: Vec<String>,
    pub mutually_exclusive: Vec<String>,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "type", rename = "event")]
pub struct ImportedEvent {
    pub file: String,
    pub event_type: String,
    pub id: String,
    pub namespace: Option<String>,
    pub number: Option<i64>,
    pub title_key: Option<String>,
    pub desc_key: Option<String>,
    pub title: Option<String>,
    pub desc: Option<String>,
    pub picture: Option<String>,
    pub options: Vec<ImportedEventOption>,
}

#[derive(Clone, serde::Serialize)]
pub struct ImportedEventOption {
    pub name_key: Option<String>,
    pub name: Option<String>,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "type", rename = "idea")]
pub struct ImportedIdea {
    pub file: String,
    pub category: String,
    pub id: String,
    pub picture: Option<String>,
    pub title: Option<String>,
    pub desc: Option<String>,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "type", rename = "decision_category")]
pub struct ImportedDecisionCategory {
    pub file: String,
    pub id: String,
    pub icon: Option<String>,
    pub title: Option<String>,
    pub desc: Option<String>,
}

#[derive(Clone, serde::Serialize)]
#[serde(tag = "type", rename = "decision")]
pub struct ImportedDecision {
    pub file: String,
    pub category: String,
    pub id: String,
    pub icon: Option<String>,
    pub cost: Option<i64>,
    pub title: Option<String>,
    pub desc: Option<String>,
}

#[cfg(feature = "cli-workflows")]
pub fn import_mod_ir_json(resolved: &ModRootResolution, max_items: usize) -> EngineResult<String> {
    import_mod_ir_json_with_options(resolved, max_items, true)
}

#[cfg(feature = "cli-workflows")]
pub fn import_mod_ir_json_with_options(
    resolved: &ModRootResolution,
    max_items: usize,
    include_localisation: bool,
) -> EngineResult<String> {
    let root = &resolved.root;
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

    let ir = import_mod_ir_overlay(
        &FsSourceOverlay::new(root),
        max_items,
        include_localisation,
        &NeverCancel,
    )?;
    Ok(ir.to_json(resolved))
}

/// Counts cover the complete import, even when the returned sections are capped.
pub struct ImportedModIr {
    pub max_items: usize,
    pub include_localisation: bool,
    pub localisation_entries: BTreeMap<String, String>,
    pub localisation_total: usize,
    pub focuses: Vec<ImportedFocus>,
    pub focuses_total: usize,
    pub events: Vec<ImportedEvent>,
    pub events_total: usize,
    pub ideas: Vec<ImportedIdea>,
    pub ideas_total: usize,
    pub decision_categories: Vec<ImportedDecisionCategory>,
    pub decision_categories_total: usize,
    pub decisions: Vec<ImportedDecision>,
    pub decisions_total: usize,
}

pub(crate) fn collect_focus_localisation_from(
    view: &SourceView<'_>,
) -> EngineResult<BTreeMap<String, String>> {
    let mut localisation = BTreeMap::new();
    view.chunks(
        |chunk| {
            let mut part = BTreeMap::new();
            for f in chunk {
                view.cancel.check()?;
                if f.path.starts_with("localisation")
                    && f.path.to_string_lossy().ends_with("simp_chinese.yml")
                {
                    collect_localisation_map_checked(
                        &view.text(&view.root.join(&f.path))?,
                        &mut part,
                        view.cancel,
                    )?;
                }
            }
            Ok(part)
        },
        |part| {
            for (k, v) in part {
                view.cancel.check()?;
                localisation.insert(k, v);
            }
            Ok(())
        },
    )?;
    Ok(localisation)
}

#[derive(Default)]
pub(crate) struct ImportPaths {
    focuses: Vec<PathBuf>,
    events: Vec<PathBuf>,
    ideas: Vec<PathBuf>,
    categories: Vec<PathBuf>,
    decisions: Vec<PathBuf>,
}
#[derive(Default)]
pub(crate) struct Imports {
    pub focuses: Vec<ImportedFocus>,
    pub events: Vec<ImportedEvent>,
    pub ideas: Vec<ImportedIdea>,
    pub decision_categories: Vec<ImportedDecisionCategory>,
    pub decisions: Vec<ImportedDecision>,
}
impl ImportPaths {
    pub(crate) fn add(&mut self, root: &Path, path: &Path) -> bool {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
        {
            return false;
        }
        let bucket = if path.starts_with("common/national_focus") {
            &mut self.focuses
        } else if path.starts_with("events") {
            &mut self.events
        } else if path.starts_with("common/ideas") {
            &mut self.ideas
        } else if path.starts_with("common/decisions/categories") {
            &mut self.categories
        } else if path.starts_with("common/decisions") {
            &mut self.decisions
        } else {
            return false;
        };
        bucket.push(root.join(path));
        true
    }
    pub(crate) fn parse(
        self,
        view: &SourceView<'_>,
        loc: &BTreeMap<String, String>,
    ) -> EngineResult<Imports> {
        Ok(Imports {
            focuses: import_focuses_from(view, self.focuses, loc)?,
            events: import_events_from(view, self.events, loc)?,
            ideas: import_ideas_from(view, self.ideas, loc)?,
            decision_categories: import_decision_categories_from(view, self.categories, loc)?,
            decisions: import_decisions_from(view, self.decisions, loc)?,
        })
    }
}

/// Read a single effective snapshot. Disabled localisation is never opened.
pub fn import_mod_ir_overlay(
    source: &dyn SourceOverlay,
    max_items: usize,
    include_localisation: bool,
    cancel: &dyn CancelProbe,
) -> EngineResult<ImportedModIr> {
    let mut dirs = vec![
        "common/national_focus",
        "events",
        "common/ideas",
        "common/decisions",
    ];
    if include_localisation {
        dirs.push("localisation");
    }
    let view = SourceView::in_dirs(Path::new("."), source, &dirs, cancel)?;
    let localisation = if include_localisation {
        collect_focus_localisation_from(&view)?
    } else {
        BTreeMap::new()
    };
    let mut all = Imports::default();
    view.chunks(
        |chunk| {
            let mut paths = ImportPaths::default();
            for f in chunk {
                cancel.check()?;
                paths.add(view.root, &f.path);
            }
            paths.parse(&view, &localisation)
        },
        |mut part| {
            cancel.check()?;
            all.focuses.append(&mut part.focuses);
            all.events.append(&mut part.events);
            all.ideas.append(&mut part.ideas);
            all.decision_categories
                .append(&mut part.decision_categories);
            all.decisions.append(&mut part.decisions);
            Ok(())
        },
    )?;
    let Imports {
        mut focuses,
        mut events,
        mut ideas,
        mut decision_categories,
        mut decisions,
    } = all;
    focuses.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    events.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    ideas.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.category.cmp(&b.category))
            .then(a.id.cmp(&b.id))
    });
    decision_categories.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    decisions.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.category.cmp(&b.category))
            .then(a.id.cmp(&b.id))
    });
    let localisation_total = localisation.len();
    let localisation_entries = localisation.into_iter().take(max_items).collect();
    let focuses_total = focuses.len();
    let events_total = events.len();
    let ideas_total = ideas.len();
    let decision_categories_total = decision_categories.len();
    let decisions_total = decisions.len();
    focuses.truncate(max_items);
    events.truncate(max_items);
    ideas.truncate(max_items);
    decision_categories.truncate(max_items);
    decisions.truncate(max_items);

    cancel.check()?;
    Ok(ImportedModIr {
        max_items,
        include_localisation,
        localisation_entries,
        localisation_total,
        focuses,
        focuses_total,
        events,
        events_total,
        ideas,
        ideas_total,
        decision_categories,
        decision_categories_total,
        decisions,
        decisions_total,
    })
}

impl ImportedModIr {
    pub fn to_json(&self, resolved: &ModRootResolution) -> String {
        let Self {
            max_items,
            include_localisation,
            localisation_entries,
            localisation_total,
            focuses,
            focuses_total,
            events,
            events_total,
            ideas,
            ideas_total,
            decision_categories,
            decision_categories_total,
            decisions,
            decisions_total,
        } = self;
        #[derive(serde::Serialize)]
        struct Localisation<'a> {
            included: bool,
            language: &'static str,
            keys_total: usize,
            keys_returned: usize,
            entries: &'a BTreeMap<String, String>,
        }
        let localisation = Localisation {
            included: *include_localisation,
            language: "simp_chinese",
            keys_total: *localisation_total,
            keys_returned: localisation_entries.len(),
            entries: localisation_entries,
        };
        let counts = serde_json::json!({
            "focuses_total": focuses_total,
            "focuses_returned": focuses.len(),
            "events_total": events_total,
            "events_returned": events.len(),
            "ideas_total": ideas_total,
            "ideas_returned": ideas.len(),
            "decision_categories_total": decision_categories_total,
            "decision_categories_returned": decision_categories.len(),
            "decisions_total": decisions_total,
            "decisions_returned": decisions.len(),
            "localisation_keys_total": localisation_total,
            "localisation_keys_returned": localisation_entries.len(),
        });
        json::report_object! {
            "mod_root" => resolved.root.to_string_lossy(),
            "input" => resolved.input.to_string_lossy(),
            "input_kind" => resolved.input_kind,
            "schema" => "hoi4skill.imported_mod_ir.v1",
            "max_items_per_section" => max_items,
            "focuses" => focuses,
            "events" => events,
            "ideas" => ideas,
            "decision_categories" => decision_categories,
            "decisions" => decisions,
            "localisation" => localisation,
            "counts" => counts,
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn import_focuses(
    root: &Path,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedFocus>> {
    let fs = FsSourceOverlay::new(root);
    let paths = txt_files(root, "common/national_focus")?;
    let view = SourceView {
        root,
        source: &fs,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    import_focuses_from(&view, paths, localisation)
}

pub(crate) fn import_focuses_from(
    view: &SourceView<'_>,
    paths: Vec<PathBuf>,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedFocus>> {
    let root = view.root;
    let mut out = Vec::new();
    for file in paths {
        view.cancel.check()?;
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        let rel = rel_slash(root, &file);
        let trees = direct_blocks_named(&text, "focus_tree");
        if trees.is_empty() {
            import_focus_blocks_checked(
                &mut out,
                &rel,
                "",
                "",
                &direct_blocks_named(&text, "focus"),
                localisation,
                view.cancel,
            )?;
            continue;
        }
        for tree in trees {
            view.cancel.check()?;
            let tree_id = block_assignment(&tree, "id").unwrap_or_default();
            let country_tag = direct_blocks_named(&tree, "country")
                .first()
                .and_then(|block| block_assignment(block, "tag"))
                .unwrap_or_default();
            let focus_blocks = direct_blocks_named(&tree, "focus");
            import_focus_blocks_checked(
                &mut out,
                &rel,
                &tree_id,
                &country_tag,
                &focus_blocks,
                localisation,
                view.cancel,
            )?;
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    Ok(out)
}

#[cfg(feature = "cli-workflows")]
pub fn import_focus_blocks(
    out: &mut Vec<ImportedFocus>,
    file: &str,
    tree_id: &str,
    country_tag: &str,
    blocks: &[String],
    localisation: &BTreeMap<String, String>,
) {
    import_focus_blocks_checked(
        out,
        file,
        tree_id,
        country_tag,
        blocks,
        localisation,
        &NeverCancel,
    )
    .expect("infallible probe")
}

fn import_focus_blocks_checked(
    out: &mut Vec<ImportedFocus>,
    file: &str,
    tree_id: &str,
    country_tag: &str,
    blocks: &[String],
    localisation: &BTreeMap<String, String>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    for block in blocks {
        cancel.check()?;
        let Some(id) = block_assignment(block, "id") else {
            continue;
        };
        out.push(ImportedFocus {
            file: file.to_string(),
            tree_id: tree_id.to_string(),
            country_tag: country_tag.to_string(),
            icon: block_assignment(block, "icon"),
            x: direct_i64_assignment(block, "x"),
            y: direct_i64_assignment(block, "y"),
            cost: direct_i64_assignment(block, "cost"),
            title: localisation.get(&id).cloned(),
            desc: localisation.get(&format!("{id}_desc")).cloned(),
            prerequisites: wrapped_assignment_values(block, "prerequisite", "focus"),
            mutually_exclusive: wrapped_assignment_values(block, "mutually_exclusive", "focus"),
            id,
        });
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn import_events(
    root: &Path,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedEvent>> {
    let fs = FsSourceOverlay::new(root);
    let paths = txt_files(root, "events")?;
    let view = SourceView {
        root,
        source: &fs,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    import_events_from(&view, paths, localisation)
}

pub(crate) fn import_events_from(
    view: &SourceView<'_>,
    paths: Vec<PathBuf>,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedEvent>> {
    let root = view.root;
    let mut out = Vec::new();
    for file in paths {
        view.cancel.check()?;
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        let rel = rel_slash(root, &file);
        for kind in ["country_event", "news_event", "state_event"] {
            view.cancel.check()?;
            for block in direct_blocks_named(&text, kind) {
                view.cancel.check()?;
                let Some(id) = block_assignment(&block, "id") else {
                    continue;
                };
                let (namespace, number) = event_id_namespace_number(&id)
                    .map(|(namespace, number)| (Some(namespace), Some(number)))
                    .unwrap_or((None, None));
                let title_key = block_assignment(&block, "title");
                let desc_key = block_assignment(&block, "desc");
                let options = direct_blocks_named(&block, "option")
                    .into_iter()
                    .map(|option| {
                        let name_key = block_assignment(&option, "name");
                        let name = name_key
                            .as_deref()
                            .and_then(|key| localisation.get(key))
                            .cloned();
                        ImportedEventOption { name_key, name }
                    })
                    .collect::<Vec<_>>();
                out.push(ImportedEvent {
                    file: rel.clone(),
                    event_type: kind.to_string(),
                    namespace,
                    number,
                    title: title_key
                        .as_deref()
                        .and_then(|key| localisation.get(key))
                        .cloned(),
                    desc: desc_key
                        .as_deref()
                        .and_then(|key| localisation.get(key))
                        .cloned(),
                    picture: block_assignment(&block, "picture"),
                    title_key,
                    desc_key,
                    options,
                    id,
                });
            }
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    Ok(out)
}

#[cfg(feature = "cli-workflows")]
pub fn import_ideas(
    root: &Path,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedIdea>> {
    let fs = FsSourceOverlay::new(root);
    let paths = txt_files(root, "common/ideas")?;
    let view = SourceView {
        root,
        source: &fs,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    import_ideas_from(&view, paths, localisation)
}

pub(crate) fn import_ideas_from(
    view: &SourceView<'_>,
    paths: Vec<PathBuf>,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedIdea>> {
    let root = view.root;
    let mut out = Vec::new();
    for file in paths {
        view.cancel.check()?;
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        let rel = rel_slash(root, &file);
        for ideas_block in direct_blocks_named(&text, "ideas") {
            view.cancel.check()?;
            for (category, category_block) in direct_child_blocks(&ideas_block) {
                view.cancel.check()?;
                if !is_identifier_like(&category) || is_import_definition_field(&category) {
                    continue;
                }
                for (id, idea_block) in direct_child_blocks(&category_block) {
                    view.cancel.check()?;
                    if !is_identifier_like(&id) || is_import_definition_field(&id) {
                        continue;
                    }
                    out.push(ImportedIdea {
                        file: rel.clone(),
                        category: category.clone(),
                        title: localisation.get(&id).cloned(),
                        desc: localisation.get(&format!("{id}_desc")).cloned(),
                        picture: block_assignment(&idea_block, "picture"),
                        id,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.category.cmp(&b.category))
            .then(a.id.cmp(&b.id))
    });
    Ok(out)
}

#[cfg(feature = "cli-workflows")]
pub fn import_decision_categories(
    root: &Path,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedDecisionCategory>> {
    let fs = FsSourceOverlay::new(root);
    let paths = txt_files(root, "common/decisions/categories")?;
    let view = SourceView {
        root,
        source: &fs,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    import_decision_categories_from(&view, paths, localisation)
}

pub(crate) fn import_decision_categories_from(
    view: &SourceView<'_>,
    paths: Vec<PathBuf>,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedDecisionCategory>> {
    let root = view.root;
    let mut out = Vec::new();
    for file in paths {
        view.cancel.check()?;
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        let rel = rel_slash(root, &file);
        for (id, block) in direct_child_blocks(&text) {
            view.cancel.check()?;
            if !is_identifier_like(&id) || is_import_definition_field(&id) {
                continue;
            }
            out.push(ImportedDecisionCategory {
                file: rel.clone(),
                title: localisation.get(&id).cloned(),
                desc: localisation.get(&format!("{id}_desc")).cloned(),
                icon: block_assignment(&block, "icon"),
                id,
            });
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file).then(a.id.cmp(&b.id)));
    Ok(out)
}

#[cfg(feature = "cli-workflows")]
pub fn import_decisions(
    root: &Path,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedDecision>> {
    let fs = FsSourceOverlay::new(root);
    let paths = txt_files(root, "common/decisions")?;
    let view = SourceView {
        root,
        source: &fs,
        cancel: &NeverCancel,
        files: Vec::new(),
    };
    import_decisions_from(&view, paths, localisation)
}

pub(crate) fn import_decisions_from(
    view: &SourceView<'_>,
    paths: Vec<PathBuf>,
    localisation: &BTreeMap<String, String>,
) -> EngineResult<Vec<ImportedDecision>> {
    let root = view.root;
    let mut out = Vec::new();
    for file in paths {
        view.cancel.check()?;
        let rel = rel_slash(root, &file);
        if rel.contains("common/decisions/categories/") {
            continue;
        }
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        for (category, category_block) in direct_child_blocks(&text) {
            view.cancel.check()?;
            if !is_identifier_like(&category) || is_import_definition_field(&category) {
                continue;
            }
            for (id, block) in direct_child_blocks(&category_block) {
                view.cancel.check()?;
                if !is_identifier_like(&id) || is_import_definition_field(&id) {
                    continue;
                }
                out.push(ImportedDecision {
                    file: rel.clone(),
                    category: category.clone(),
                    title: localisation.get(&id).cloned(),
                    desc: localisation.get(&format!("{id}_desc")).cloned(),
                    icon: block_assignment(&block, "icon"),
                    cost: direct_i64_assignment(&block, "cost"),
                    id,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        a.file
            .cmp(&b.file)
            .then(a.category.cmp(&b.category))
            .then(a.id.cmp(&b.id))
    });
    Ok(out)
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn txt_files(root: &Path, rel_dir: &str) -> EngineResult<Vec<PathBuf>> {
    let dir = root.join(rel_dir.replace('/', "\\"));
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files = collect_files(&dir)?
        .into_iter()
        .filter(|file| file.extension().and_then(OsStr::to_str).unwrap_or("") == "txt")
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

pub fn direct_i64_assignment(block: &str, key: &str) -> Option<i64> {
    block_assignment(block, key).and_then(|value| value.parse::<i64>().ok())
}

pub fn wrapped_assignment_values(block: &str, wrapper: &str, key: &str) -> Vec<String> {
    let mut values = BTreeSet::new();
    for wrapped in direct_blocks_named(block, wrapper) {
        for value in assignment_values_in_text(&wrapped, key) {
            values.insert(value);
        }
    }
    values.into_iter().collect()
}

pub fn is_import_definition_field(key: &str) -> bool {
    is_common_definition_field(key)
        || matches!(
            key,
            "allowed"
                | "available"
                | "visible"
                | "complete_effect"
                | "remove_effect"
                | "cancel_effect"
                | "target_trigger"
                | "targets"
                | "days_remove"
                | "days_re_enable"
                | "fire_only_once"
                | "fixed_random_seed"
                | "ai_will_do"
                | "modifier"
                | "allowed_civil_war"
                | "picture"
                | "rule"
                | "show_ideas"
                | "default"
                | "cancel_if_not_visible"
                | "state_target"
                | "highlight_states"
        )
}

#[cfg(feature = "cli-workflows")]
pub fn imported_focuses_json(values: &[ImportedFocus]) -> String {
    json::report_json(values)
}

#[cfg(feature = "cli-workflows")]
pub fn imported_events_json(values: &[ImportedEvent]) -> String {
    json::report_json(values)
}

#[cfg(feature = "cli-workflows")]
pub fn imported_event_options_json(values: &[ImportedEventOption]) -> String {
    json::report_json(values)
}

#[cfg(feature = "cli-workflows")]
pub fn imported_ideas_json(values: &[ImportedIdea]) -> String {
    json::report_json(values)
}

#[cfg(feature = "cli-workflows")]
pub fn imported_decision_categories_json(values: &[ImportedDecisionCategory]) -> String {
    json::report_json(values)
}

#[cfg(feature = "cli-workflows")]
pub fn imported_decisions_json(values: &[ImportedDecision]) -> String {
    json::report_json(values)
}
