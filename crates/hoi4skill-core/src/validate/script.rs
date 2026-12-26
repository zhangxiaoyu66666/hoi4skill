use super::*;

#[cfg(feature = "cli-workflows")]
pub fn check_braces(path: &Path, text: &str, reporter: &mut Reporter) {
    let cleaned = strip_comments(text);
    check_braces_cleaned(path, text, &cleaned, reporter);
}

fn check_braces_cleaned(path: &Path, text: &str, cleaned: &str, reporter: &mut Reporter) {
    let mut openings = Vec::new();
    let mut in_quote = false;
    let mut escape = false;
    let mut line = 1usize;
    let mut column = 1usize;
    for (idx, ch) in cleaned.chars().enumerate() {
        if ch == '"' && !escape {
            in_quote = !in_quote
        } else if !in_quote {
            if ch == '{' {
                openings.push((line, column))
            } else if ch == '}' && openings.pop().is_none() {
                reporter.syntax(
                    path,
                    &format!(
                        "{}: extra closing brace near character {idx}",
                        path.display()
                    ),
                    brace_span(text, line, column),
                    "}",
                    "此处多了一个右大括号",
                );
                return;
            }
        }
        escape = ch == '\\' && !escape;
        if ch == '\n' {
            line += 1;
            column = 1
        } else {
            column += 1
        }
    }
    if let Some(&(line, column)) = openings.last() {
        let depth = openings.len();
        reporter.syntax(
            path,
            &format!("{}: unbalanced braces, final depth {depth}", path.display()),
            brace_span(text, line, column),
            "{",
            "此处的左大括号缺少对应的右大括号",
        );
    }
}

// Comments are removed only at line ends. Resolve against original bytes
// so comments on previous lines, CRLF and the BOM still count in offsets.
fn brace_span(text: &str, line: usize, column: usize) -> Option<SourceSpan> {
    let source = text.trim_start_matches('\u{feff}');
    let row = source.split_inclusive('\n').nth(line - 1)?;
    let (offset, ch) = row.char_indices().nth(column - 1)?;
    let byte_start = row.as_ptr() as usize - text.as_ptr() as usize + offset;
    Some(SourceSpan {
        line,
        column,
        byte_start,
        byte_end: byte_start + ch.len_utf8(),
    })
}

pub fn check_script_syntax_for_purpose(
    path: &Path,
    text: &str,
    cleaned: &str,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    if !purpose.is_project_check() {
        check_braces_cleaned(path, text, cleaned, reporter);
        return;
    }

    let mut structural = Reporter::default();
    check_braces_cleaned(path, text, cleaned, &mut structural);
    if structural.errors.is_empty() {
        return;
    }

    if !engine_accepts_clausewitz_text(text) {
        reporter.append(structural);
    }
}

pub fn strip_comments(text: &str) -> String {
    strip_comments_checked(text, &NeverCancel).expect("infallible probe")
}

pub(crate) fn strip_comments_checked(text: &str, cancel: &dyn CancelProbe) -> EngineResult<String> {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        cancel.check()?;
        let mut in_quote = false;
        let mut escape = false;
        for ch in line.chars() {
            if ch == '"' && !escape {
                in_quote = !in_quote;
            }
            if ch == '#' && !in_quote {
                break;
            }
            out.push(ch);
            escape = ch == '\\' && !escape;
            if ch != '\\' {
                escape = false;
            }
        }
        out.push('\n');
    }
    Ok(out)
}

pub fn collect_ids_and_namespaces(
    path: &Path,
    text: &str,
    ids: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    namespaces: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    reporter: &mut Reporter,
) {
    let norm = slash_path(path);
    if norm.contains("/events/") {
        let mut local_namespaces = BTreeSet::new();
        let mut seen_event_body = false;
        for line in text.lines() {
            let trimmed = line.trim();
            if is_event_definition_line(trimmed) {
                seen_event_body = true;
            }
            if trimmed.starts_with("namespace") && trimmed.contains('=') {
                reporter.emit(
                    "error",
                    "event",
                    Site::symbol(path, "namespace"),
                    format!(
                        "{}: event namespace should use add_namespace = ..., not namespace = ...",
                        path.display()
                    ),
                );
            }
            if let Some(value) = assignment_value(trimmed, "add_namespace") {
                if seen_event_body {
                    reporter.emit("warning", "event", Site::symbol(path, value), format!(
                        "{}: add_namespace = {value} should be declared at the top level before event bodies",
                        path.display()
                    ));
                }
                local_namespaces.insert(value.to_string());
                namespaces
                    .entry(value.to_string())
                    .or_default()
                    .insert(path.to_path_buf());
            }
        }
        for block in event_blocks(text) {
            if let Some(value) = block_assignment(&block, "id") {
                ids.entry(value.to_string())
                    .or_default()
                    .insert(path.to_path_buf());
                warn_event_id_outside_declared_namespace(path, &value, &local_namespaces, reporter);
            }
        }
    }
    if norm.contains("/common/national_focus/") {
        for block in blocks_named(text, "focus") {
            if let Some(value) = block_assignment(&block, "id") {
                ids.entry(value.to_string())
                    .or_default()
                    .insert(path.to_path_buf());
            }
        }
    }
}

pub fn is_event_definition_line(line: &str) -> bool {
    ["country_event", "news_event", "state_event"]
        .iter()
        .any(|key| line.starts_with(key) && line.contains('='))
}

pub fn warn_event_id_outside_declared_namespace(
    path: &Path,
    event_id: &str,
    local_namespaces: &BTreeSet<String>,
    reporter: &mut Reporter,
) {
    let Some((namespace, number)) = event_id_namespace_number(event_id) else {
        reporter.emit(
            "warning",
            "event",
            Site::symbol(path, event_id),
            format!(
                "{}: event id {event_id} should be written as <namespace>.<number>",
                path.display()
            ),
        );
        return;
    };
    let event_id_max = active_event_id_max();
    if !(1..=event_id_max).contains(&number) {
        reporter.emit("warning", "event", Site::symbol(path, event_id), format!(
            "{}: event id {event_id} uses number {number}; HOI4 event IDs should use 1..={event_id_max} inside the namespace",
            path.display()
        ));
    }
    if local_namespaces.contains(&namespace) {
        return;
    }
    if local_namespaces.is_empty() {
        reporter.emit("warning", "event", Site::symbol(path, event_id), format!(
            "{}: event id {event_id} must be preceded by add_namespace = {namespace} in the same event file",
            path.display()
        ));
    } else {
        reporter.emit(
            "warning",
            "event",
            Site::symbol(path, event_id),
            format!(
                "{}: event id {event_id} uses namespace {namespace}, but this file declares {}",
                path.display(),
                local_namespaces
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
    }
}

pub fn collect_localisation_keys(text: &str, keys: &mut BTreeSet<String>) {
    for line in text.lines() {
        let trimmed = line.trim_start_matches('\u{feff}').trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("l_") && trimmed.ends_with(':') {
            continue;
        }
        if let Some(idx) = trimmed.find(':') {
            let key = trimmed[..idx].trim();
            if !key.is_empty() {
                keys.insert(key.to_string());
            }
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_localisation_refs(
    path: &Path,
    text: &str,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    reporter: &mut Reporter,
) {
    let cleaned = strip_comments(text);
    let mut optional_refs = BTreeMap::new();
    collect_localisation_refs_for_purpose(
        path,
        &cleaned,
        ValidationPurpose::Authoring,
        refs,
        &mut optional_refs,
        reporter,
    );
}

pub(crate) fn collect_localisation_refs_for_purpose(
    path: &Path,
    text: &str,
    purpose: ValidationPurpose,
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    optional_refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    reporter: &mut Reporter,
) {
    let norm = slash_path(path);
    if norm.contains("/common/national_focus/") {
        for block in blocks_named(text, "focus") {
            if let Some(id) = block_assignment(&block, "id") {
                add_localisation_ref(refs, &id, path);
                if purpose.is_project_check() {
                    add_localisation_ref(optional_refs, &format!("{id}_desc"), path);
                } else {
                    add_localisation_ref(refs, &format!("{id}_desc"), path);
                }
            }
        }
    }

    if norm.contains("/events/") {
        for block in event_blocks(text) {
            if !purpose.is_project_check()
                && block_assignment(&block, "is_triggered_only").is_none()
                && block_assignment(&block, "mean_time_to_happen").is_none()
            {
                reporter.emit(
                    "warning",
                    "event",
                    Site::symbol(
                        path,
                        block_assignment(&block, "id")
                            .as_deref()
                            .unwrap_or("country_event"),
                    ),
                    format!(
                    "{}: event block should include is_triggered_only = yes or mean_time_to_happen",
                    path.display()
                ),
                );
            }
            let hidden = block_assignment(&block, "hidden").is_some_and(|value| value == "yes");
            if !hidden {
                for key in ["title", "desc"] {
                    if let Some(value) = block_assignment(&block, key) {
                        add_localisation_ref_if_key(refs, &value, path);
                    }
                }
                for option in blocks_named(&block, "option") {
                    if let Some(name) = block_assignment(&option, "name") {
                        add_localisation_ref_if_key(refs, &name, path);
                    } else if !purpose.is_project_check() {
                        reporter.emit(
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
    }
}

pub fn add_localisation_ref(
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    key: &str,
    path: &Path,
) {
    refs.entry(key.to_string())
        .or_default()
        .insert(path.to_path_buf());
}

pub fn add_localisation_ref_if_key(
    refs: &mut BTreeMap<String, BTreeSet<PathBuf>>,
    value: &str,
    path: &Path,
) {
    if is_localisation_key_like(value) {
        add_localisation_ref(refs, value, path);
    }
}

pub fn is_localisation_key_like(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'))
        && value.chars().any(|c| matches!(c, '_' | '.' | ':' | '-'))
}

pub fn event_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    for key in ["country_event", "news_event", "state_event"] {
        blocks.extend(
            blocks_named(text, key)
                .into_iter()
                .filter(|block| is_event_definition_block(block)),
        );
    }
    blocks
}

pub(super) const EVENT_DEFINITION_FIELDS: [&str; 9] = [
    "title",
    "desc",
    "picture",
    "is_triggered_only",
    "fire_only_once",
    "mean_time_to_happen",
    "immediate",
    "option",
    "trigger",
];

pub fn is_event_definition_block(block: &str) -> bool {
    EVENT_DEFINITION_FIELDS
        .iter()
        .any(|key| block_assignment(block, key).is_some() || !blocks_named(block, key).is_empty())
        || direct_assignment_keys(block).into_iter().any(|key| {
            !matches!(key.as_str(), "id" | "days")
                && closest_critical_field(&key, &EVENT_DEFINITION_FIELDS).is_some()
        })
}
