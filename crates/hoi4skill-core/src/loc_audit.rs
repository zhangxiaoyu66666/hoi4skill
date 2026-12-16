//! Project-level localisation audit for large mods.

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

#[derive(Clone)]
pub struct LocIssue {
    pub key: String,
    pub files: Vec<String>,
}

#[derive(Clone)]
pub struct LocTokenIssue {
    pub key: String,
    pub file: String,
    pub line: usize,
    pub issues: Vec<LocalisationTokenIssue>,
}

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

pub fn audit_localisation(root: &Path) -> Result<LocAuditReport, String> {
    if !root.exists() {
        return Err(format!("{}: mod root does not exist", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("{}: mod root is not a directory", root.display()));
    }

    loc_audit_overlay(&FsSourceOverlay::new(root), false, &[], &NeverCancel)
        .map_err(|e| e.to_string())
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
    let mut defined: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut all_locations: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut languages = BTreeMap::<String, i64>::new();
    let mut files_total = 0;
    let mut token_issues = Vec::new();
    for file in view.under("localisation")? {
        if !is_localisation_yml(&file) {
            continue;
        }
        files_total += 1;
        let rel = rel_slash(view.root, &file);
        if let Some(language) = loc_language_from_rel(&rel) {
            *languages.entry(language).or_default() += 1;
        }
        let text = view.text(&file)?;
        let include_tokens = filter.matches(&rel);
        for (line_no, line) in text.lines().enumerate() {
            cancel.check()?;
            let Some(key) = localisation_key(line) else {
                continue;
            };
            defined
                .entry(key.to_string())
                .or_default()
                .insert(rel.clone());
            all_locations
                .entry(key.to_string())
                .or_default()
                .push(format!("{rel}:{}", line_no + 1));
            if !include_tokens {
                continue;
            }
            let Some((key, value)) = parse_localisation_line(line) else {
                continue;
            };
            let (_, issues) = extract_localisation_tokens(&value);
            if !issues.is_empty() {
                token_issues.push(LocTokenIssue {
                    key,
                    file: rel.clone(),
                    line: line_no + 1,
                    issues,
                });
            }
        }
    }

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
    for (key, files) in defined {
        cancel.check()?;
        if !files.iter().any(|f| filter.matches(f)) {
            continue;
        }
        if let Some(locations) = all_locations.remove(&key).filter(|v| v.len() > 1) {
            duplicate.push(LocIssue {
                key: key.clone(),
                files: locations,
            });
        }
        if !refs.contains_key(&key) {
            orphan.push(LocIssue {
                key,
                files: files.into_iter().collect(),
            });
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

pub fn build_loc_sync_report(root: &Path, from: &str, to: &str) -> Result<LocSyncReport, String> {
    if !root.exists() {
        return Err(format!("{}: mod root does not exist", root.display()));
    }
    if !root.is_dir() {
        return Err(format!("{}: mod root is not a directory", root.display()));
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

pub struct LanguageLocalisationDefinitions {
    pub files_total: usize,
    pub keys: BTreeMap<String, Vec<String>>,
    pub locations: BTreeMap<String, Vec<String>>,
    pub values: BTreeMap<String, LocalisationTokenEntry>,
}

fn collect_language_localisation_definitions(
    root: &Path,
    language: &str,
) -> Result<LanguageLocalisationDefinitions, String> {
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
        let text = read_utf8_lossy(&file)?;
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
    let mut reporter = Reporter::default();
    for entry in &view.files {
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
        let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
        let mut path_refs = BTreeMap::<String, BTreeSet<PathBuf>>::new();
        collect_localisation_refs_for_purpose(
            &file,
            &text,
            ValidationPurpose::Authoring,
            &mut path_refs,
            &mut BTreeMap::new(),
            &mut reporter,
        );
        for (key, paths) in path_refs {
            for path in paths {
                refs.entry(key.clone())
                    .or_default()
                    .insert(rel_slash(view.root, &path));
            }
        }
    }

    let localisation = BTreeMap::new();
    for idea in import_ideas_from(view, view.txt("common/ideas")?, &localisation)? {
        view.cancel.check()?;
        add_loc_audit_ref(&mut refs, &idea.id, &idea.file);
        add_loc_audit_ref(&mut refs, &format!("{}_desc", idea.id), &idea.file);
    }
    for category in import_decision_categories_from(
        view,
        view.txt("common/decisions/categories")?,
        &localisation,
    )? {
        view.cancel.check()?;
        add_loc_audit_ref(&mut refs, &category.id, &category.file);
        add_loc_audit_ref(&mut refs, &format!("{}_desc", category.id), &category.file);
    }
    for decision in import_decisions_from(view, view.txt("common/decisions")?, &localisation)? {
        view.cancel.check()?;
        add_loc_audit_ref(&mut refs, &decision.id, &decision.file);
        add_loc_audit_ref(&mut refs, &format!("{}_desc", decision.id), &decision.file);
    }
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
    format!(
        "{{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"mod_root\": {},\n  \"input\": {},\n  \"input_kind\": {},\n  \"files_total\": {},\n  \"keys_total\": {},\n  \"refs_total\": {},\n  \"missing_count\": {},\n  \"orphan_count\": {},\n  \"duplicate_count\": {},\n  \"token_issue_count\": {},\n  \"changed_files\": {},\n  \"languages\": {},\n  \"missing\": {},\n  \"orphan\": {},\n  \"duplicate\": {},\n  \"token_issues\": {}\n}}\n",
        json_str(&resolved.root.display().to_string()),
        json_str(&resolved.input.display().to_string()),
        json_str(&resolved.input_kind),
        report.files_total,
        report.keys_total,
        report.refs_total,
        report.missing.len(),
        report.orphan.len(),
        report.duplicate.len(),
        report.token_issues.len(),
        json_array(changed_files),
        json_i64_object(&report.languages),
        loc_issues_json(&report.missing, max_items),
        loc_issues_json(&report.orphan, max_items),
        loc_issues_json(&report.duplicate, max_items),
        loc_token_issues_json(&report.token_issues, max_items)
    )
}

pub fn loc_sync_report_json(
    resolved: &ModRootResolution,
    report: &LocSyncReport,
    max_items: usize,
) -> String {
    format!(
        "{{\n  \"schema\": \"hoi4skill.loc_sync_report.v1\",\n  \"mod_root\": {},\n  \"input\": {},\n  \"input_kind\": {},\n  \"from\": {},\n  \"to\": {},\n  \"from_files_total\": {},\n  \"to_files_total\": {},\n  \"from_keys_total\": {},\n  \"to_keys_total\": {},\n  \"common_count\": {},\n  \"missing_in_to_count\": {},\n  \"extra_in_to_count\": {},\n  \"duplicate_from_count\": {},\n  \"duplicate_to_count\": {},\n  \"token_mismatch_count\": {},\n  \"missing_in_to\": {},\n  \"extra_in_to\": {},\n  \"duplicate_from\": {},\n  \"duplicate_to\": {},\n  \"token_mismatches\": {},\n  \"warnings\": {},\n  \"suggested_commands\": {}\n}}\n",
        json_str(&resolved.root.display().to_string()),
        json_str(&resolved.input.display().to_string()),
        json_str(&resolved.input_kind),
        json_str(&report.from),
        json_str(&report.to),
        report.from_files_total,
        report.to_files_total,
        report.from_keys_total,
        report.to_keys_total,
        report.common_count,
        report.missing_in_to.len(),
        report.extra_in_to.len(),
        report.duplicate_from.len(),
        report.duplicate_to.len(),
        report.token_mismatches.len(),
        loc_issues_json(&report.missing_in_to, max_items),
        loc_issues_json(&report.extra_in_to, max_items),
        loc_issues_json(&report.duplicate_from, max_items),
        loc_issues_json(&report.duplicate_to, max_items),
        loc_token_mismatches_json(&report.token_mismatches, max_items),
        json_array(&report.warnings),
        json_array(&report.suggested_commands)
    )
}

fn loc_issues_json(issues: &[LocIssue], max_items: usize) -> String {
    format!(
        "[{}]",
        issues
            .iter()
            .take(max_items)
            .map(|issue| {
                format!(
                    "{{\"key\": {}, \"files\": {}}}",
                    json_str(&issue.key),
                    json_array(&issue.files)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn loc_token_issues_json(issues: &[LocTokenIssue], max_items: usize) -> String {
    format!(
        "[{}]",
        issues
            .iter()
            .take(max_items)
            .map(|issue| {
                format!(
                    "{{\"key\": {}, \"file\": {}, \"line\": {}, \"issues\": {}}}",
                    json_str(&issue.key),
                    json_str(&issue.file),
                    issue.line,
                    localisation_token_issues_json(&issue.issues)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

fn loc_token_mismatches_json(issues: &[LocTokenMismatch], max_items: usize) -> String {
    format!(
        "[{}]",
        issues
            .iter()
            .take(max_items)
            .map(|issue| {
                format!(
                    "{{\"key\": {}, \"source\": {}, \"translated\": {}, \"comparison\": {}}}",
                    json_str(&issue.key),
                    localisation_token_entry_json(&issue.source),
                    localisation_token_entry_json(&issue.translated),
                    localisation_token_comparison_json(&issue.comparison)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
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
