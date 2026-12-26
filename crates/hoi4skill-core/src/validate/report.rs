use super::*;

pub struct ValidationReport {
    pub mod_root: PathBuf,
    pub game_root: Option<PathBuf>,
    pub dependency_mods: Vec<PathBuf>,
    pub strict_code_index: bool,
    pub total_errors: usize,
    pub total_warnings: usize,
    pub baseline_errors: usize,
    pub baseline_warnings: usize,
    pub changed_files: Vec<String>,
    pub layered_scan: Option<LayeredScanReport>,
    pub effective_reporter: Reporter,
}

#[derive(serde::Serialize)]
struct ValidationView<'a> {
    schema: &'static str,
    ok: bool,
    status: &'static str,
    mod_root: String,
    game_root: Option<String>,
    dependency_mods: Vec<String>,
    strict_code_index: bool,
    layered_scan: Option<crate::layered_sources::LayeredReportView<'a>>,
    total_errors: usize,
    total_warnings: usize,
    effective_errors: usize,
    effective_warnings: usize,
    baseline_errors_filtered: usize,
    baseline_warnings_filtered: usize,
    changed_files: &'a [String],
    error_groups: Vec<IssueGroup>,
    warning_groups: Vec<IssueGroup>,
    diagnostics: Vec<&'a Diagnostic>,
    errors: &'a [String],
    warnings: &'a [String],
}

impl serde::Serialize for ValidationReport {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let reporter = &self.effective_reporter;
        let ok = reporter.errors.is_empty();
        ValidationView {
            schema: "hoi4skill.validation_report.v1",
            ok,
            status: if !ok {
                "errors"
            } else if reporter.warnings.is_empty() {
                "ok"
            } else {
                "warnings"
            },
            mod_root: self.mod_root.display().to_string(),
            game_root: self.game_root.as_ref().map(|p| p.display().to_string()),
            dependency_mods: self
                .dependency_mods
                .iter()
                .map(|p| p.display().to_string())
                .collect(),
            strict_code_index: self.strict_code_index,
            layered_scan: self.layered_scan.as_ref().map(LayeredScanReport::view),
            total_errors: self.total_errors,
            total_warnings: self.total_warnings,
            effective_errors: reporter.errors.len(),
            effective_warnings: reporter.warnings.len(),
            baseline_errors_filtered: self.baseline_errors,
            baseline_warnings_filtered: self.baseline_warnings,
            changed_files: &self.changed_files,
            error_groups: issue_groups(&reporter.errors, 40),
            warning_groups: issue_groups(&reporter.warnings, 40),
            diagnostics: reporter.effective_diagnostics(),
            errors: &reporter.errors,
            warnings: &reporter.warnings,
        }
        .serialize(serializer)
    }
}

pub fn validation_report_json(report: &ValidationReport) -> String {
    crate::json::report_json(report) + "\n"
}

#[derive(serde::Serialize)]
struct IssueGroup {
    count: usize,
    message: String,
    examples: Vec<String>,
}
fn issue_groups(messages: &[String], max_groups: usize) -> Vec<IssueGroup> {
    let mut groups: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    for message in messages {
        let key = validation_issue_group_key(message);
        let entry = groups.entry(key).or_insert_with(|| (0, Vec::new()));
        entry.0 += 1;
        if entry.1.len() < 5 {
            entry.1.push(message.clone());
        }
    }
    let mut groups = groups.into_iter().collect::<Vec<_>>();
    groups.sort_by(|(_, left), (_, right)| right.0.cmp(&left.0));
    groups.truncate(max_groups);
    groups
        .into_iter()
        .map(|(message, (count, examples))| IssueGroup {
            message,
            count,
            examples,
        })
        .collect()
}

fn validation_issue_group_key(message: &str) -> String {
    let Some((_, rest)) = message.split_once(": ") else {
        return message.to_string();
    };
    if looks_like_windows_path_prefix(message) || message.starts_with('/') {
        rest.to_string()
    } else {
        message.to_string()
    }
}

pub fn looks_like_windows_path_prefix(message: &str) -> bool {
    let bytes = message.as_bytes();
    bytes.len() > 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic()
}

#[cfg(feature = "cli-workflows")]
pub fn read_validation_baseline(path: &Path) -> EngineResult<(BTreeSet<String>, BTreeSet<String>)> {
    let text = try_read_utf8_lossy(path)?;
    Ok((
        parse_json_string_array_field(&text, "errors"),
        parse_json_string_array_field(&text, "warnings"),
    ))
}

#[cfg(any(test, feature = "cli-workflows"))]
pub fn parse_json_string_array_field(text: &str, key: &str) -> BTreeSet<String> {
    json_string_array_field(text, key).into_iter().collect()
}

#[cfg(feature = "cli-workflows")]
pub fn validation_normalize_changed_path(root: &Path, raw: &str) -> String {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        relative_slash_path(root, &path)
    } else {
        slash_path(&path)
    }
}

#[cfg(feature = "cli-workflows")]
pub fn validation_changed_list_path(root: &Path, raw: &str) -> EngineResult<PathBuf> {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        normalize_path(raw)
    } else {
        Ok(root.join(path))
    }
}

pub fn validation_message_mentions_changed(
    root: &Path,
    msg: &str,
    changed_files: &[String],
) -> bool {
    let msg_slash = msg.replace('\\', "/");
    changed_files.iter().any(|changed| {
        let changed_slash = changed.replace('\\', "/");
        let absolute = slash_path(&root.join(changed));
        msg.contains(changed) || msg_slash.contains(&changed_slash) || msg_slash.contains(&absolute)
    })
}

#[cfg(test)]
mod validation_diagnostic_model_tests {
    use super::*;

    #[test]
    fn report_model_downgrades_unresolved_and_tooling_gap_to_review_warnings() {
        let mut reporter = Reporter::default();
        reporter.emit(
            "error",
            "country_tag",
            Site::default(),
            "country tag SOS is referenced but not present in game index".to_string(),
        );
        reporter.emit(
            "error",
            "gfx",
            Site::default(),
            "[parser_gap] GFX key GFX_dynamic is referenced but not defined".to_string(),
        );
        reporter.emit(
            "error",
            "localisation",
            Site::default(),
            "[confirmed_missing] localisation key TST_missing is referenced but not defined"
                .to_string(),
        );
        let json = crate::json::report_json(&reporter.effective_diagnostics());
        assert!(json
            .contains("\"severity\": \"warning\", \"classification\": \"unresolved_reference\""));
        assert!(json.contains("\"severity\": \"warning\", \"classification\": \"tooling_gap\""));
        assert!(
            json.contains("\"severity\": \"warning\", \"classification\": \"confirmed_missing\"")
        );
    }

    #[test]
    fn project_check_treats_generated_focus_description_as_optional() {
        let path = Path::new("M:/mod/common/national_focus/test.txt");
        let mut required = BTreeMap::new();
        let mut optional = BTreeMap::new();
        let mut reporter = Reporter::default();
        collect_localisation_refs_for_purpose(
            path,
            "focus = { id = TST_focus }",
            ValidationPurpose::ProjectCheck,
            &mut required,
            &mut optional,
            &mut reporter,
        );
        assert!(required.contains_key("TST_focus"));
        assert!(optional.contains_key("TST_focus_desc"));

        let report = report_localisation_refs(
            &required,
            &optional,
            &BTreeSet::from(["TST_focus".to_string()]),
            None,
            None,
            ValidationOptions::default(),
        );
        assert!(report.errors.is_empty());
        assert!(report
            .warnings
            .iter()
            .any(|message| message.contains("optional localisation key TST_focus_desc")));
    }
}
