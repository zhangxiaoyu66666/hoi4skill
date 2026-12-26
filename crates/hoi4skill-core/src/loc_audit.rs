//! Project-level localisation audit for large mods.

use crate::json::page;
use crate::*;

#[derive(Default)]
pub struct LocAuditReport {
    pub languages: BTreeMap<String, i64>,
    pub files_total: usize,
    pub keys_total: usize,
    pub refs_total: usize,
    pub missing: Vec<LocIssue>,
    pub orphan: Vec<LocIssue>,
    pub duplicate: Vec<LocIssue>,
    pub token_issues: Vec<LocTokenIssue>,
}

#[derive(Clone, serde::Serialize)]
pub struct LocIssue {
    pub key: String,
    pub files: Vec<String>,
}

#[derive(Clone, serde::Serialize)]
pub struct LocTokenIssue {
    pub key: String,
    pub file: String,
    pub line: usize,
    pub issues: Vec<LocalisationTokenIssue>,
}

#[cfg(feature = "cli-workflows")]
pub struct LocSyncReport {
    pub from: String,
    pub to: String,
    pub from_files_total: usize,
    pub to_files_total: usize,
    pub from_keys_total: usize,
    pub to_keys_total: usize,
    pub common_count: usize,
    pub missing_in_to: Vec<LocIssue>,
    pub extra_in_to: Vec<LocIssue>,
    pub duplicate_from: Vec<LocIssue>,
    pub duplicate_to: Vec<LocIssue>,
    pub token_mismatches: Vec<LocTokenMismatch>,
    pub warnings: Vec<String>,
    pub suggested_commands: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
#[derive(serde::Serialize)]
pub struct LocTokenMismatch {
    pub key: String,
    pub source: LocalisationTokenEntry,
    pub translated: LocalisationTokenEntry,
    pub comparison: LocalisationTokenComparison,
}

impl LocAuditReport {
    pub fn filter_changed(&mut self, changed_files: &[String]) {
        self.missing
            .retain(|issue| loc_issue_touches_changed(issue, changed_files));
        self.orphan
            .retain(|issue| loc_issue_touches_changed(issue, changed_files));
        self.duplicate
            .retain(|issue| loc_issue_touches_changed(issue, changed_files));
        self.token_issues
            .retain(|issue| loc_token_issue_touches_changed(issue, changed_files));
    }
}

#[cfg(feature = "cli-workflows")]
pub fn audit_localisation(root: &Path) -> EngineResult<LocAuditReport> {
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

    loc_audit_overlay(&FsSourceOverlay::new(root), false, &[], &NeverCancel)
}

/// Cross-reference the entire effective tree, then restrict findings to changed paths.
pub fn loc_audit_overlay(
    source: &dyn SourceOverlay,
    changed_only: bool,
    changed: &[String],
    cancel: &dyn CancelProbe,
) -> EngineResult<LocAuditReport> {
    cancel.check()?;
    let filter = AuditFilter::new(changed_only, changed)?;
    let view = SourceView::new(Path::new("."), source, cancel)?;
    // Share paths across keys. Most keys occur once, so render path:line
    // strings only for duplicate reports.
    let mut defined = BTreeMap::<String, Vec<(usize, usize)>>::new();
    let mut paths = Vec::new();
    let mut languages = BTreeMap::<String, i64>::new();
    let mut token_issues = Vec::new();
    view.chunks(
        |chunk| {
            let mut part = Vec::new();
            for entry in chunk {
                cancel.check()?;
                if !entry.path.starts_with("localisation") || !is_localisation_yml(&entry.path) {
                    continue;
                }
                let rel = slash_path(&entry.path);
                let text = view.text(&view.root.join(&entry.path))?;
                let include_tokens = filter.matches(&rel);
                let mut keys = Vec::new();
                let mut issues = Vec::new();
                for (n, line) in text.lines().enumerate() {
                    cancel.check()?;
                    let Some(key) = localisation_key(line) else {
                        continue;
                    };
                    keys.push((key.to_owned(), n + 1));
                    if !include_tokens {
                        continue;
                    }
                    let Some((key, value)) = parse_localisation_line(line) else {
                        continue;
                    };
                    let (_, tokens) = extract_localisation_tokens(&value);
                    if !tokens.is_empty() {
                        issues.push(LocTokenIssue {
                            key,
                            file: rel.clone(),
                            line: n + 1,
                            issues: tokens,
                        });
                    }
                }
                part.push((rel, keys, issues));
            }
            Ok(part)
        },
        |part| {
            for (rel, keys, issues) in part {
                cancel.check()?;
                if let Some(language) = loc_language_from_rel(&rel) {
                    *languages.entry(language).or_default() += 1;
                }
                let id = paths.len();
                paths.push(rel);
                for (key, line) in keys {
                    cancel.check()?;
                    defined.entry(key).or_default().push((id, line));
                }
                token_issues.extend(issues);
            }
            Ok(())
        },
    )?;
    let files_total = paths.len();
    let refs = collect_project_localisation_refs(&view)?;
    let mut missing = Vec::new();
    for (key, files) in &refs {
        cancel.check()?;
        if !defined.contains_key(key) && files.iter().any(|f| filter.matches(f)) {
            missing.push(LocIssue {
                key: key.clone(),
                files: files.iter().cloned().collect(),
            });
        }
    }
    let keys_total = defined.len();
    let mut orphan = Vec::new();
    let mut duplicate = Vec::new();
    for (key, hits) in defined {
        cancel.check()?;
        if !hits.iter().any(|&(id, _)| filter.matches(&paths[id])) {
            continue;
        }
        if hits.len() > 1 {
            let mut files = Vec::with_capacity(hits.len());
            for &(id, line) in &hits {
                cancel.check()?;
                files.push(format!("{}:{line}", paths[id]));
            }
            duplicate.push(LocIssue {
                key: key.clone(),
                files,
            });
        }
        if !refs.contains_key(&key) {
            let files = hits
                .into_iter()
                .map(|(id, _)| &paths[id])
                .collect::<BTreeSet<_>>()
                .into_iter()
                .cloned()
                .collect();
            orphan.push(LocIssue { key, files });
        }
    }
    cancel.check()?;
    Ok(LocAuditReport {
        languages,
        files_total,
        keys_total,
        refs_total: refs.len(),
        missing,
        orphan,
        duplicate,
        token_issues,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn build_loc_sync_report(root: &Path, from: &str, to: &str) -> EngineResult<LocSyncReport> {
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

    let from_defs = collect_language_localisation_definitions(root, from)?;
    let to_defs = collect_language_localisation_definitions(root, to)?;
    let from_keys = from_defs.keys.keys().cloned().collect::<BTreeSet<_>>();
    let to_keys = to_defs.keys.keys().cloned().collect::<BTreeSet<_>>();
    let missing_in_to = from_keys
        .difference(&to_keys)
        .map(|key| LocIssue {
            key: key.clone(),
            files: from_defs.keys.get(key).cloned().unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let extra_in_to = to_keys
        .difference(&from_keys)
        .map(|key| LocIssue {
            key: key.clone(),
            files: to_defs.keys.get(key).cloned().unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let duplicate_from = duplicate_loc_issues(&from_defs.locations);
    let duplicate_to = duplicate_loc_issues(&to_defs.locations);
    let token_mismatches = from_keys
        .intersection(&to_keys)
        .filter_map(|key| {
            let source = from_defs.values.get(key)?;
            let translated = to_defs.values.get(key)?;
            let comparison = compare_localisation_tokens(&source.value, &translated.value);
            (!comparison.ok()).then(|| LocTokenMismatch {
                key: key.clone(),
                source: source.clone(),
                translated: translated.clone(),
                comparison,
            })
        })
        .collect::<Vec<_>>();

    let mut warnings = Vec::new();
    if from_defs.files_total == 0 {
        warnings.push(format!(
            "source language `{from}` has no localisation files"
        ));
    }
    if to_defs.files_total == 0 {
        warnings.push(format!("target language `{to}` has no localisation files"));
    }
    if !missing_in_to.is_empty() {
        warnings.push(format!(
            "{} key(s) exist in `{from}` but are missing in `{to}`",
            missing_in_to.len()
        ));
    }
    if !duplicate_from.is_empty() || !duplicate_to.is_empty() {
        warnings.push(
            "duplicate localisation keys should be resolved before translation sync".to_string(),
        );
    }
    if !token_mismatches.is_empty() {
        warnings.push(format!(
            "{} common key(s) have mismatched HOI4 localisation tokens between `{from}` and `{to}`",
            token_mismatches.len()
        ));
    }

    Ok(LocSyncReport {
        from: from.to_string(),
        to: to.to_string(),
        from_files_total: from_defs.files_total,
        to_files_total: to_defs.files_total,
        from_keys_total: from_keys.len(),
        to_keys_total: to_keys.len(),
        common_count: from_keys.intersection(&to_keys).count(),
        missing_in_to,
        extra_in_to,
        duplicate_from,
        duplicate_to,
        token_mismatches,
        warnings,
        suggested_commands: vec![
            format!("hoi4skill translate-localisation --mod-root <mod-root> --from {from} --to {to} --format prompt --output loc_sync_{from}_to_{to}.md"),
            format!("hoi4skill localisation-token-check --source <mod-root>/localisation/{from} --translated <mod-root>/localisation/{to} --strict --output loc_token_check_{from}_to_{to}.json"),
            format!("hoi4skill loc-audit <mod-root> --output loc_audit_{from}_{to}.json"),
            "hoi4skill validate <mod-root> --changed-only --strict-code-index".to_string(),
        ],
    })
}

#[cfg(feature = "cli-workflows")]
pub struct LanguageLocalisationDefinitions {
    pub files_total: usize,
    pub keys: BTreeMap<String, Vec<String>>,
    pub locations: BTreeMap<String, Vec<String>>,
    pub values: BTreeMap<String, LocalisationTokenEntry>,
}

#[cfg(feature = "cli-workflows")]
fn collect_language_localisation_definitions(
    root: &Path,
    language: &str,
) -> EngineResult<LanguageLocalisationDefinitions> {
    let language_root = root.join("localisation").join(language);
    let mut files_total = 0;
    let mut keys = BTreeMap::<String, Vec<String>>::new();
    let mut locations = BTreeMap::<String, Vec<String>>::new();
    let mut values = BTreeMap::<String, LocalisationTokenEntry>::new();
    if !language_root.exists() {
        return Ok(LanguageLocalisationDefinitions {
            files_total,
            keys,
            locations,
            values,
        });
    }
    for file in collect_files(&language_root)? {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext != "yml" && ext != "yaml" {
            continue;
        }
        files_total += 1;
        let rel = rel_slash(root, &file);
        let text = try_read_utf8_lossy(&file)?;
        for (line_idx, line) in text.lines().enumerate() {
            let line_no = line_idx + 1;
            let Some((key, value)) = parse_localisation_line(line) else {
                continue;
            };
            keys.entry(key.clone()).or_default().push(rel.clone());
            locations
                .entry(key.clone())
                .or_default()
                .push(format!("{rel}:{line_no}"));
            values.entry(key.clone()).or_insert(LocalisationTokenEntry {
                key,
                value,
                file: rel.clone(),
                line: line_no,
            });
        }
    }
    Ok(LanguageLocalisationDefinitions {
        files_total,
        keys,
        locations,
        values,
    })
}

#[cfg(feature = "cli-workflows")]
fn duplicate_loc_issues(locations: &BTreeMap<String, Vec<String>>) -> Vec<LocIssue> {
    locations
        .iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(key, files)| LocIssue {
            key: key.clone(),
            files: files.clone(),
        })
        .collect()
}

fn collect_project_localisation_refs(
    view: &SourceView<'_>,
) -> EngineResult<BTreeMap<String, BTreeSet<String>>> {
    let mut refs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    view.chunks(
        |chunk| {
            let mut refs = BTreeMap::<String, BTreeSet<String>>::new();
            let mut paths = ImportPaths::default();
            for entry in chunk {
                view.cancel.check()?;
                let file = view.root.join(&entry.path);
                let ext = file
                    .extension()
                    .and_then(OsStr::to_str)
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if !matches!(ext.as_str(), "txt" | "gui" | "gfx" | "asset") {
                    continue;
                }
                if entry.path.starts_with("common/ideas")
                    || entry.path.starts_with("common/decisions")
                {
                    paths.add(view.root, &entry.path);
                }
                let norm = slash_path(&file);
                if !norm.contains("/common/national_focus/") && !norm.contains("/events/") {
                    continue;
                }
                let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
                let mut path_refs = BTreeMap::<String, BTreeSet<PathBuf>>::new();
                collect_localisation_refs_for_purpose(
                    &file,
                    &text,
                    ValidationPurpose::Authoring,
                    &mut path_refs,
                    &mut BTreeMap::new(),
                    &mut Reporter::default(),
                );
                for (key, paths) in path_refs {
                    for path in paths {
                        refs.entry(key.clone())
                            .or_default()
                            .insert(rel_slash(view.root, &path));
                    }
                }
            }

            let imports = paths.parse(view, &BTreeMap::new())?;
            for idea in imports.ideas {
                view.cancel.check()?;
                add_loc_audit_ref(&mut refs, &idea.id, &idea.file);
                add_loc_audit_ref(&mut refs, &format!("{}_desc", idea.id), &idea.file);
            }
            for category in imports.decision_categories {
                view.cancel.check()?;
                add_loc_audit_ref(&mut refs, &category.id, &category.file);
                add_loc_audit_ref(&mut refs, &format!("{}_desc", category.id), &category.file);
            }
            for decision in imports.decisions {
                view.cancel.check()?;
                add_loc_audit_ref(&mut refs, &decision.id, &decision.file);
                add_loc_audit_ref(&mut refs, &format!("{}_desc", decision.id), &decision.file);
            }
            Ok(refs)
        },
        |part| {
            for (key, files) in part {
                view.cancel.check()?;
                refs.entry(key).or_default().extend(files);
            }
            Ok(())
        },
    )?;
    Ok(refs)
}

fn add_loc_audit_ref(refs: &mut BTreeMap<String, BTreeSet<String>>, key: &str, file: &str) {
    refs.entry(key.to_string())
        .or_default()
        .insert(file.to_string());
}

fn localisation_key(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    if trimmed.starts_with("l_") && trimmed.ends_with(':') {
        return None;
    }

    let (key, _) = trimmed.split_once(':')?;
    let key = key.trim();
    (!key.is_empty()).then_some(key)
}

pub fn loc_audit_json(
    resolved: &ModRootResolution,
    report: &LocAuditReport,
    changed_files: &[String],
    max_items: usize,
) -> String {
    #[derive(serde::Serialize)]
    struct Output<'a> {
        schema: &'static str,
        mod_root: String,
        input: String,
        input_kind: &'a str,
        files_total: usize,
        keys_total: usize,
        refs_total: usize,
        missing_count: usize,
        orphan_count: usize,
        duplicate_count: usize,
        token_issue_count: usize,
        changed_files: &'a [String],
        languages: &'a BTreeMap<String, i64>,
        missing: &'a [LocIssue],
        orphan: &'a [LocIssue],
        duplicate: &'a [LocIssue],
        token_issues: &'a [LocTokenIssue],
    }
    crate::json::report_json(&Output {
        schema: "hoi4skill.loc_audit.v1",
        mod_root: resolved.root.display().to_string(),
        input: resolved.input.display().to_string(),
        input_kind: &resolved.input_kind,
        files_total: report.files_total,
        keys_total: report.keys_total,
        refs_total: report.refs_total,
        missing_count: report.missing.len(),
        orphan_count: report.orphan.len(),
        duplicate_count: report.duplicate.len(),
        token_issue_count: report.token_issues.len(),
        changed_files,
        languages: &report.languages,
        missing: page(&report.missing, max_items),
        orphan: page(&report.orphan, max_items),
        duplicate: page(&report.duplicate, max_items),
        token_issues: page(&report.token_issues, max_items),
    }) + "\n"
}

#[cfg(feature = "cli-workflows")]
pub fn loc_sync_report_json(
    resolved: &ModRootResolution,
    report: &LocSyncReport,
    max_items: usize,
) -> String {
    #[derive(serde::Serialize)]
    struct Output<'a> {
        schema: &'static str,
        mod_root: String,
        input: String,
        input_kind: &'a str,
        from: &'a str,
        to: &'a str,
        from_files_total: usize,
        to_files_total: usize,
        from_keys_total: usize,
        to_keys_total: usize,
        common_count: usize,
        missing_in_to_count: usize,
        extra_in_to_count: usize,
        duplicate_from_count: usize,
        duplicate_to_count: usize,
        token_mismatch_count: usize,
        missing_in_to: &'a [LocIssue],
        extra_in_to: &'a [LocIssue],
        duplicate_from: &'a [LocIssue],
        duplicate_to: &'a [LocIssue],
        token_mismatches: &'a [LocTokenMismatch],
        warnings: &'a [String],
        suggested_commands: &'a [String],
    }
    crate::json::report_json(&Output {
        schema: "hoi4skill.loc_sync_report.v1",
        mod_root: resolved.root.display().to_string(),
        input: resolved.input.display().to_string(),
        input_kind: &resolved.input_kind,
        from: &report.from,
        to: &report.to,
        from_files_total: report.from_files_total,
        to_files_total: report.to_files_total,
        from_keys_total: report.from_keys_total,
        to_keys_total: report.to_keys_total,
        common_count: report.common_count,
        missing_in_to_count: report.missing_in_to.len(),
        extra_in_to_count: report.extra_in_to.len(),
        duplicate_from_count: report.duplicate_from.len(),
        duplicate_to_count: report.duplicate_to.len(),
        token_mismatch_count: report.token_mismatches.len(),
        missing_in_to: page(&report.missing_in_to, max_items),
        extra_in_to: page(&report.extra_in_to, max_items),
        duplicate_from: page(&report.duplicate_from, max_items),
        duplicate_to: page(&report.duplicate_to, max_items),
        token_mismatches: page(&report.token_mismatches, max_items),
        warnings: &report.warnings,
        suggested_commands: &report.suggested_commands,
    }) + "\n"
}

fn loc_issue_touches_changed(issue: &LocIssue, changed_files: &[String]) -> bool {
    issue.files.iter().any(|file| {
        changed_files
            .iter()
            .any(|changed| file == changed || file.starts_with(&format!("{changed}:")))
    })
}

fn loc_token_issue_touches_changed(issue: &LocTokenIssue, changed_files: &[String]) -> bool {
    changed_files
        .iter()
        .any(|changed| issue.file == *changed || issue.file.starts_with(&format!("{changed}:")))
}

fn loc_language_from_rel(rel: &str) -> Option<String> {
    let parts = rel.split('/').collect::<Vec<_>>();
    if parts.len() >= 2 && parts[0] == "localisation" {
        Some(parts[1].to_string())
    } else {
        None
    }
}
