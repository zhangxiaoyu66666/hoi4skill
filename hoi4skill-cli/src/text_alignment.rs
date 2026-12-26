use crate::*;

pub(crate) fn cmd_check_text_alignment(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let report = text_alignment_report_from_args(&mod_root, &map)?;
    let json = text_alignment_report_json(&report);
    write_or_print(&json, value(&map, "output"))?;
    if report.missing().is_empty() {
        Ok(())
    } else {
        Err("text alignment failed".to_string())
    }
}

pub(crate) fn check_text_alignment_from_validate_args(
    root: &Path,
    map: &ArgMap,
    reporter: &mut Reporter,
) -> Result<(), String> {
    if !has_text_alignment_args(map) {
        return Ok(());
    }
    let report = text_alignment_report_from_args(root, map)?;
    for item in report.missing() {
        reporter.error(format!(
            "text alignment missing user-provided text `{}` from {}",
            item.expected.text, item.expected.source
        ));
    }
    Ok(())
}

pub(crate) fn has_text_alignment_args(map: &ArgMap) -> bool {
    ["text-source", "source-file"]
        .iter()
        .any(|key| !repeated_values(map, key).is_empty())
        || !repeated_values(map, "expect-title").is_empty()
        || !repeated_values(map, "expect-text").is_empty()
}

pub(crate) fn text_alignment_report_from_args(
    mod_root: &Path,
    map: &ArgMap,
) -> Result<TextAlignmentReport, String> {
    let tag = value(map, "tag").unwrap_or("TAG");
    let prefix = value(map, "prefix").unwrap_or("mod");
    let sheet = value(map, "sheet");
    let mut expected = Vec::new();

    for key in ["text-source", "source-file", "input"] {
        for raw in repeated_values(map, key) {
            let path = normalize_path(raw)?;
            expected.extend(expected_texts_from_path(&path, sheet, tag, prefix)?);
        }
    }
    for title in repeated_values(map, "expect-title") {
        add_expected_text(
            &mut expected,
            title,
            format!("explicit --expect-title `{title}`"),
        );
    }
    for text in repeated_values(map, "expect-text") {
        add_expected_text(
            &mut expected,
            text,
            format!("explicit --expect-text `{text}`"),
        );
    }
    text_alignment_report(mod_root, expected).map_err(String::from)
}

pub(crate) fn expected_texts_from_path(
    input: &Path,
    sheet: Option<&str>,
    tag: &str,
    prefix: &str,
) -> Result<Vec<ExpectedText>, String> {
    let extension = input
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "xlsx" | "xls" | "xlsm" | "xlsb" | "ods") {
        let workflow_input = workflow_input_from_path(input, sheet, tag, prefix)?;
        let mut expected = expected_texts_from_workflow_input(
            &workflow_input.text,
            workflow_input.focus_layout.as_ref(),
        );
        for item in &mut expected {
            item.source = format!("{}:{}", input.display(), item.source);
        }
        return Ok(expected);
    }
    let text = read_utf8_lossy(input)?;
    let mut expected = expected_texts_from_workflow_input(&text, None);
    for item in &mut expected {
        item.source = format!("{}:{}", input.display(), item.source);
    }
    Ok(expected)
}
