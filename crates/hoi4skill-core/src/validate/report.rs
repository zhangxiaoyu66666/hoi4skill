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

pub fn validation_report_json(report: &ValidationReport) -> String {
    let dependency_mods = report
        .dependency_mods
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": {},\n  \"status\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"dependency_mods\": {},\n  \"strict_code_index\": {},\n  \"layered_scan\": {},\n  \"total_errors\": {},\n  \"total_warnings\": {},\n  \"effective_errors\": {},\n  \"effective_warnings\": {},\n  \"baseline_errors_filtered\": {},\n  \"baseline_warnings_filtered\": {},\n  \"changed_files\": {},\n  \"error_groups\": {},\n  \"warning_groups\": {},\n  \"diagnostics\": {},\n  \"errors\": {},\n  \"warnings\": {}\n}}\n",
        json_bool(report.effective_reporter.errors.is_empty()),
        if report.effective_reporter.errors.is_empty() {
            if report.effective_reporter.warnings.is_empty() {
                json_str("ok")
            } else {
                json_str("warnings")
            }
        } else {
            json_str("errors")
        },
        json_str(&report.mod_root.display().to_string()),
        report
            .game_root
            .as_ref()
            .map(|path| json_str(&path.display().to_string()))
            .unwrap_or_else(|| "null".to_string()),
        json_array(&dependency_mods),
        json_bool(report.strict_code_index),
        report
            .layered_scan
            .as_ref()
            .map(layered_scan_report_json)
            .unwrap_or_else(|| "null".to_string()),
        report.total_errors,
        report.total_warnings,
        report.effective_reporter.errors.len(),
        report.effective_reporter.warnings.len(),
        report.baseline_errors,
        report.baseline_warnings,
        json_array(&report.changed_files),
        validation_issue_groups_json(&report.effective_reporter.errors, 40),
        validation_issue_groups_json(&report.effective_reporter.warnings, 40),
        validation_diagnostics_json(&report.effective_reporter),
        json_array(&report.effective_reporter.errors),
        json_array(&report.effective_reporter.warnings)
    )
}

fn validation_diagnostics_json(reporter: &Reporter) -> String {
    crate::json::report_json(&reporter.effective_diagnostics())
}

fn validation_issue_groups_json(messages: &[String], max_groups: usize) -> String {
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
    format!(
        "[{}]",
        groups
            .into_iter()
            .map(|(message, (count, examples))| {
                format!(
                    "{{\"count\": {}, \"message\": {}, \"examples\": {}}}",
                    count,
                    json_str(&message),
                    json_array(&examples)
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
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

pub fn read_validation_baseline(
    path: &Path,
) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let text = read_utf8_lossy(path)?;
    Ok((
        parse_json_string_array_field(&text, "errors"),
        parse_json_string_array_field(&text, "warnings"),
    ))
}

pub fn parse_json_string_array_field(text: &str, key: &str) -> BTreeSet<String> {
    json_string_array_field(text, key).into_iter().collect()
}

pub fn validation_normalize_changed_path(root: &Path, raw: &str) -> String {
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        relative_slash_path(root, &path)
    } else {
        slash_path(&path)
    }
}

pub fn validation_changed_list_path(root: &Path, raw: &str) -> Result<PathBuf, String> {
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
        reporter.error("country tag SOS is referenced but not present in game index".to_string());
        reporter
            .error("[parser_gap] GFX key GFX_dynamic is referenced but not defined".to_string());
        reporter.error(
            "[confirmed_missing] localisation key TST_missing is referenced but not defined"
                .to_string(),
        );
        let json = validation_diagnostics_json(&reporter);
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
