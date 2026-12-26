use super::*;

#[cfg(feature = "cli-workflows")]
pub fn check_localisation(path: &Path, reporter: &mut Reporter) {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            reporter.emit(
                "error",
                "localisation",
                Site::file(path),
                format!("read {}: {err}", path.display()),
            );
            return;
        }
    };
    let text = String::from_utf8_lossy(&bytes);
    check_localisation_content_for_purpose(
        path,
        &bytes,
        &text,
        ValidationPurpose::Authoring,
        reporter,
    );
}

#[cfg(feature = "cli-workflows")]
fn check_localisation_content_for_purpose(
    path: &Path,
    bytes: &[u8],
    text: &str,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    check_localisation_content_for_purpose_checked(
        &NeverCancel,
        path,
        bytes,
        text,
        purpose,
        reporter,
    )
    .expect("infallible probe");
}

pub(super) fn check_localisation_content_for_purpose_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    bytes: &[u8],
    text: &str,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    let header = source_lines(text).find(|line| {
        let trimmed = line.text.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#')
    });
    let first = header.map_or("", |line| line.text.trim());
    if first.is_empty() {
        reporter.emit(
            "warning",
            "localisation",
            Site::file(path).explain("validation_advisory", "本地化文件为空"),
            format!("{}: empty localisation file", path.display()),
        );
    } else if !(first.starts_with("l_") && first.ends_with(':')) {
        reporter.emit(
            "error",
            "localisation",
            Site::symbol(path, first)
                .at(header.expect("nonempty header").span(first))
                .explain("localisation_header_missing", "首行应为本地化语言头"),
            format!(
                "{}: first non-empty line should be a language header like l_simp_chinese:",
                path.display()
            ),
        );
    }
    if slash_path(path).contains("/localisation/") && !bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
        reporter.emit(
            "error",
            "localisation",
            Site::file(path)
                .at(SourceSpan {
                    line: 1,
                    column: 1,
                    byte_start: 0,
                    byte_end: 0,
                })
                .explain("localisation_bom_missing", "本地化文件缺少 UTF-8 BOM"),
            format!(
                "{}: localisation file has no UTF-8 BOM; HOI4 may fail to load it",
                path.display()
            ),
        );
    }
    check_mod_name_localisation_keys_checked(cancel, path, text, reporter)?;
    if !purpose.is_project_check() {
        check_localisation_tokens_checked(cancel, path, text, reporter)?;
    }
    check_yaml_duplicate_keys_checked(cancel, path, text, reporter)?;
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn check_localisation_tokens(path: &Path, text: &str, reporter: &mut Reporter) {
    check_localisation_tokens_checked(&NeverCancel, path, text, reporter)
        .expect("infallible probe");
}

fn check_localisation_tokens_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    text: &str,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    for row in source_lines(text) {
        let line = row.text;
        cancel.check()?;
        let line_no = row.number;
        let Some((key, value)) = crate::localisation_value::quoted_entry(line) else {
            continue;
        };
        visit_localisation_tokens(
            &value.decoded,
            |_, _| {},
            |range, issue| {
                let evidence = value.original(range);
                reporter.emit(
                    "error",
                    "localisation",
                    Site::symbol(path, evidence)
                        .at(row.span(evidence))
                        .explain("localisation_token_invalid", "本地化控制符或占位符无效"),
                    format!(
                        "{}:{line_no}: localisation key `{key}` has invalid HOI4 token: {}",
                        path.display(),
                        issue.message
                    ),
                );
            },
        );
    }
    Ok(())
}

pub fn check_indexed_localisation_tokens(
    path: &Path,
    text: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    check_indexed_localisation_tokens_checked(
        &NeverCancel,
        path,
        text,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        reporter,
    )
    .expect("infallible probe");
}

pub(super) fn check_indexed_localisation_tokens_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    text: &str,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    if !options.strict_code_index {
        return Ok(());
    }
    let Some(index) = game_index else {
        return Ok(());
    };
    for row in source_lines(text) {
        let line = row.text;
        cancel.check()?;
        if !line.contains('£') && !line.contains('[') {
            continue;
        }
        let line_no = row.number;
        let Some((key, value)) = crate::localisation_value::quoted_entry(line) else {
            continue;
        };
        visit_localisation_tokens(
            &value.decoded,
            |range, token| {
                let evidence = value.original(range);
                let site = Site::symbol(path, evidence).at(row.span(evidence));
                if token.kind == "icon" {
                    let icon = token.text.trim_start_matches('£');
                    let value = icon.split('|').next().unwrap_or(icon);
                    if !index.sprites.contains(value)
                        && !index.sprites.contains(&format!("GFX_{value}"))
                    {
                        reporter.emit("error", "localisation", site.explain("localisation_reference_missing", "本地化图标未在索引中注册"), format!(
                        "{}:{line_no}: localisation key `{key}` uses unindexed icon `{}`; register the sprite or ask the user for the correct icon before final localisation",
                        path.display(),
                        token.text
                    ));
                    }
                } else if token.kind == "scripted_loc" {
                    if let Some(scope) = scripted_localisation_scope(&token.text) {
                        if !scope.is_ascii() {
                            reporter.emit("error", "localisation", site.explain("localisation_scope_invalid", "脚本本地化作用域必须使用 ASCII 字符"), format!(
                            "{}:{line_no}: localisation key `{key}` uses non-ASCII scripted localisation scope `{scope}` in `{}`; compile author placeholders to `[TAG.GetName]`/`[TAG.GetLeader]`/`[TAG.GetFlag]` before final localisation",
                            path.display(),
                            token.text
                        ));
                        } else if looks_like_tag(scope)
                            && !index.country_tags.contains(scope)
                            && !is_dynamic_tag_ref(scope)
                        {
                            reporter.emit("error", "localisation", site.explain("country_tag_missing", "脚本本地化引用了未收录的国家代码"), format!(
                            "{}:{line_no}: localisation key `{key}` uses unindexed country scope `{scope}` in `{}`; verify the tag/cosmetic alias before final localisation",
                            path.display(),
                            token.text
                        ));
                        }
                    }
                }
            },
            |_, _| {},
        );
    }
    Ok(())
}

fn scripted_localisation_scope(token: &str) -> Option<&str> {
    let inner = token.strip_prefix('[')?.strip_suffix(']')?;
    if inner.starts_with('?') {
        return None;
    }
    let (scope, method) = inner.split_once('.')?;
    if !scripted_localisation_country_method(method) {
        return None;
    }
    let scope = scope.trim();
    if is_builtin_scripted_localisation_scope(scope) {
        None
    } else {
        Some(scope)
    }
}

fn scripted_localisation_country_method(method: &str) -> bool {
    let method = method.split('|').next().unwrap_or(method).trim();
    matches!(
        method,
        "GetName"
            | "GetNameDef"
            | "GetNameWithFlag"
            | "GetAdjective"
            | "GetLeader"
            | "GetFlag"
            | "GetRulingIdeology"
            | "GetRulingParty"
            | "GetCommunistParty"
            | "GetDemocraticParty"
            | "GetFascistParty"
            | "GetNeutralParty"
    )
}

fn is_builtin_scripted_localisation_scope(scope: &str) -> bool {
    matches!(
        scope.to_ascii_uppercase().as_str(),
        "ROOT" | "FROM" | "PREV" | "THIS"
    ) || matches!(
        scope,
        "owner" | "controller" | "capital_scope" | "overlord" | "faction_leader"
    )
}

#[cfg(feature = "cli-workflows")]
pub fn check_mod_name_localisation_keys(path: &Path, text: &str, reporter: &mut Reporter) {
    check_mod_name_localisation_keys_checked(&NeverCancel, path, text, reporter)
        .expect("infallible probe");
}

fn check_mod_name_localisation_keys_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    text: &str,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    for row in source_lines(text) {
        let line = row.text;
        cancel.check()?;
        let line_no = row.number;
        let line = line.trim_start_matches('\u{feff}');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut content = line.trim_start();
        if let Some(rest) = content.strip_prefix("- ") {
            content = rest.trim_start();
        }
        let Some(colon) = content.find(':') else {
            continue;
        };
        let key = content[..colon].trim().trim_matches('"').trim_matches('\'');
        if key.ends_with("_mod_name") {
            reporter.emit("warning", "localisation", Site::symbol(path,key).at(row.span(key)).explain("localisation_mod_name", "请在描述文件中设置模组名称"), format!(
                "{}: localisation key `{key}` at line {line_no} looks like a mod display name; write mod names in descriptor.mod and the launcher .mod file instead of l_simp_chinese",
                path.display()
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn check_yaml_duplicate_keys(path: &Path, text: &str, reporter: &mut Reporter) {
    check_yaml_duplicate_keys_checked(&NeverCancel, path, text, reporter)
        .expect("infallible probe");
}

pub(super) fn check_yaml_duplicate_keys_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    text: &str,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    let mut sequence_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut block_scalar_indent: Option<usize> = None;
    for row in source_lines(text) {
        let line = row.text;
        cancel.check()?;
        let line_no = row.number;
        let line = line.trim_start_matches('\u{feff}');
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.chars().take_while(|c| c.is_whitespace()).count();
        if let Some(block_indent) = block_scalar_indent {
            if indent > block_indent {
                continue;
            }
            block_scalar_indent = None;
        }
        let mut content = line.trim_start();
        let is_sequence_item = content.starts_with("- ");
        if let Some(rest) = content.strip_prefix("- ") {
            content = rest.trim_start();
        }
        let Some(colon) = content.find(':') else {
            continue;
        };
        let key = content[..colon].trim().trim_matches('"').trim_matches('\'');
        let value_after_colon = content[colon + 1..].trim();
        if key.is_empty() || key.starts_with('#') {
            continue;
        }
        while stack.last().is_some_and(|(level, _)| *level >= indent) {
            stack.pop();
        }
        if is_sequence_item {
            let parent_key = stack
                .iter()
                .map(|(_, key)| key.as_str())
                .collect::<Vec<_>>()
                .join(".");
            let sequence_key = format!("{parent_key}@{indent}");
            let index = sequence_counts.entry(sequence_key).or_insert(0);
            stack.push((indent, format!("[{}]", *index)));
            *index += 1;
        }
        let mut full_key = stack
            .iter()
            .map(|(_, key)| key.as_str())
            .collect::<Vec<_>>()
            .join(".");
        if full_key.is_empty() {
            full_key.push_str(key);
        } else {
            full_key.push('.');
            full_key.push_str(key);
        }
        if let Some(first_line) = seen.insert(full_key.clone(), line_no) {
            reporter.emit("warning", "localisation", Site::symbol(path,key).at(row.span(key)).explain("localisation_duplicate_key", "同一层级重复定义了本地化键"), format!(
                "{}: duplicate YAML key `{full_key}` at line {line_no} (first seen at line {first_line})",
                path.display()
            ));
        }
        if value_after_colon.starts_with('|') || value_after_colon.starts_with('>') {
            block_scalar_indent = Some(indent);
        } else if value_after_colon.is_empty() {
            stack.push((indent, key.to_string()));
        }
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn check_jsonl_duplicate_keys(path: &Path, text: &str, reporter: &mut Reporter) {
    check_jsonl_duplicate_keys_checked(&NeverCancel, path, text, reporter)
        .expect("infallible probe");
}

pub(super) fn check_jsonl_duplicate_keys_checked(
    cancel: &dyn CancelProbe,
    path: &Path,
    text: &str,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    for row in source_lines(text) {
        let line = row.text;
        cancel.check()?;
        let line_no = row.number;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for key in jsonl_top_level_keys(trimmed) {
            if let Some(first_index) = seen.insert(key.clone(), line_no) {
                reporter.emit("warning", "general", Site::symbol(path,&key).at(row.span(trimmed)).explain("jsonl_duplicate_key", "同一行重复定义了 JSON 字段"), format!(
                    "{}: duplicate JSONL key `{key}` at line {line_no} (first seen at line {first_index})",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

pub fn jsonl_top_level_keys(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut keys = Vec::new();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    let mut expect_key = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch == '"' && !escape {
            if !in_quote && depth == 1 && expect_key {
                let start = i + 1;
                i += 1;
                let mut string_escape = false;
                while i < bytes.len() {
                    let inner = bytes[i] as char;
                    if inner == '"' && !string_escape {
                        break;
                    }
                    string_escape = inner == '\\' && !string_escape;
                    if inner != '\\' {
                        string_escape = false;
                    }
                    i += 1;
                }
                if i >= bytes.len() {
                    break;
                }
                let key = &line[start..i];
                let mut j = i + 1;
                while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b':' {
                    keys.push(key.to_string());
                    expect_key = false;
                }
            } else {
                in_quote = !in_quote;
            }
            i += 1;
            continue;
        }
        if in_quote {
            escape = ch == '\\' && !escape;
            if ch != '\\' {
                escape = false;
            }
            i += 1;
            continue;
        }
        escape = false;
        match ch {
            '{' => {
                depth += 1;
                if depth == 1 {
                    expect_key = true;
                }
            }
            '}' => {
                depth = (depth - 1).max(0);
                expect_key = false;
            }
            ',' if depth == 1 => expect_key = true,
            _ => {}
        }
        i += 1;
    }
    keys
}
