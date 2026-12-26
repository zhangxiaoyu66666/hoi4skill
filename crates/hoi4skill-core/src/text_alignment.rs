//! Simple text-preservation checks between user input and generated mod output.

use crate::*;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ExpectedText {
    pub text: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TextHit {
    pub value: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAlignmentItem {
    pub expected: ExpectedText,
    pub matches: Vec<TextHit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextAlignmentReport {
    pub mod_root: PathBuf,
    pub expected: Vec<TextAlignmentItem>,
}

impl TextAlignmentReport {
    pub fn missing(&self) -> Vec<&TextAlignmentItem> {
        self.expected
            .iter()
            .filter(|item| item.matches.is_empty())
            .collect()
    }

    pub fn matched_count(&self) -> usize {
        self.expected
            .iter()
            .filter(|item| !item.matches.is_empty())
            .count()
    }
}

#[cfg(feature = "cli-workflows")]
pub fn text_alignment_report(
    mod_root: &Path,
    expected: Vec<ExpectedText>,
) -> EngineResult<TextAlignmentReport> {
    let actual = collect_mod_alignment_texts(mod_root)?;
    match_texts(mod_root, expected, actual, &NeverCancel)
}

/// Match against project output only. A parent's text cannot satisfy a missing
/// project translation.
pub fn text_alignment_overlay(
    source: &dyn SourceOverlay,
    expected: Vec<ExpectedText>,
    cancel: &dyn CancelProbe,
) -> EngineResult<TextAlignmentReport> {
    let view = SourceView::new(Path::new("."), source, cancel)?;
    match_texts(view.root, expected, alignment_texts(&view)?, cancel)
}

fn match_texts(
    mod_root: &Path,
    expected: Vec<ExpectedText>,
    actual: BTreeMap<String, Vec<TextHit>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<TextAlignmentReport> {
    let mut items = Vec::new();
    for expected in dedupe_expected_texts(expected) {
        cancel.check()?;
        let key = normalize_text_for_alignment(&expected.text);
        let matches = actual.get(&key).cloned().unwrap_or_default();
        items.push(TextAlignmentItem { expected, matches });
    }
    Ok(TextAlignmentReport {
        mod_root: mod_root.to_path_buf(),
        expected: items,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn expected_texts_from_workflow_input(
    text: &str,
    focus_layout: Option<&FocusLayout>,
) -> Vec<ExpectedText> {
    let mut out = Vec::new();
    if let Some(layout) = focus_layout {
        for focus in &layout.focuses {
            add_expected_text(&mut out, &focus.title, "layout:focus".to_string());
        }
    } else {
        let focus_text = extract_focus_layout_text(text);
        if !focus_text.trim().is_empty() {
            let layout = parse_focus_layout_with_rewards(&focus_text, "TAG", "text_check");
            for focus in &layout.focuses {
                add_expected_text(&mut out, &focus.title, "layout:focus".to_string());
            }
        }
    }

    let feature_text = extract_card_text(text, FEATURE_CARD_HEADERS);
    for card in parse_cards(&feature_text, FEATURE_CARD_HEADERS) {
        if is_player_visible_card_kind(&card.kind) && !is_author_instruction_text(&card.title) {
            add_expected_text(&mut out, &card.title, format!("card:{}", card.kind));
        }
    }
    let event_text = extract_card_text(text, &["事件"]);
    for card in parse_cards(&event_text, &["事件"]) {
        add_expected_text(&mut out, &card.title, "card:事件".to_string());
        collect_option_text_expectations(&card, &mut out);
    }
    collect_localisation_text_expectations(text, &mut out);
    collect_field_text_expectations(text, &mut out);
    dedupe_expected_texts(out)
}

#[cfg(feature = "cli-workflows")]
pub fn collect_option_text_expectations(card: &Card, out: &mut Vec<ExpectedText>) {
    for (key, value) in &card.fields {
        if (key.starts_with("选项")
            && !key.contains("效果")
            && !key.to_ascii_lowercase().contains("ai")
            && !is_event_option_non_visible_field_key(key))
            || is_event_option_tooltip_field_key(key)
        {
            add_expected_text(out, value, format!("field:{key}"));
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn is_event_option_tooltip_field_key(key: &str) -> bool {
    let tooltip_tails = ["提示", "效果提示", "自定义提示", "工具提示", "tooltip"];
    if tooltip_tails.iter().any(|tail| {
        key.strip_prefix("选项")
            .and_then(|rest| rest.strip_suffix(tail))
            .is_some_and(|suffix| !suffix.trim().is_empty())
    }) {
        return true;
    }
    [
        "提示",
        "效果提示",
        "自定义提示",
        "工具提示",
        "选项提示",
        "tooltip",
        "custom_effect_tooltip",
    ]
    .iter()
    .any(|prefix| {
        key.strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.trim().is_empty())
    })
}

#[cfg(feature = "cli-workflows")]
pub fn is_event_option_non_visible_field_key(key: &str) -> bool {
    [
        "条件",
        "触发条件",
        "可见条件",
        "显示条件",
        "可选条件",
        "后续事件",
        "后续类型",
        "后续事件类型",
        "下一事件",
        "下一事件类型",
        "延迟",
        "延迟天数",
        "后续延迟",
    ]
    .iter()
    .any(|marker| key.contains(marker))
}

#[cfg(feature = "cli-workflows")]
pub fn collect_field_text_expectations(text: &str, out: &mut Vec<ExpectedText>) {
    for line in text.lines() {
        let trimmed = line.trim();
        let Some((key, value)) = split_field(trimmed) else {
            continue;
        };
        if is_expected_text_field_key(key) && !is_author_instruction_text(value) {
            add_expected_text(out, value, format!("field:{key}"));
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn collect_localisation_text_expectations(text: &str, out: &mut Vec<ExpectedText>) {
    for entry in workflow_localisation_entries(text) {
        if let Some(value) = workflow_localisation_visible_value(&entry) {
            add_expected_text(out, value, "localisation_entry".to_string());
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn workflow_localisation_visible_value(entry: &str) -> Option<&str> {
    let entry = entry.trim();
    if entry.is_empty() {
        return None;
    }
    if let Some((key, value)) = entry.split_once('=') {
        if looks_like_localisation_key(key) {
            return non_empty_trimmed(value);
        }
    }
    if let Some((key, value)) = split_field(entry) {
        if looks_like_localisation_key(key) {
            return non_empty_trimmed(value);
        }
    }
    non_empty_trimmed(entry)
}

#[cfg(feature = "cli-workflows")]
fn non_empty_trimmed(value: &str) -> Option<&str> {
    let value = value.trim().trim_matches('"').trim();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

#[cfg(feature = "cli-workflows")]
fn looks_like_localisation_key(value: &str) -> bool {
    let value = value.trim().trim_matches('"').trim();
    if value.is_empty() || value.chars().any(char::is_whitespace) {
        return false;
    }
    value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}

#[cfg(feature = "cli-workflows")]
pub fn is_player_visible_card_kind(kind: &str) -> bool {
    matches!(
        feature_card_type(kind),
        Some("decision" | "idea" | "technology" | "gui")
    )
}

#[cfg(feature = "cli-workflows")]
fn is_author_instruction_text(value: &str) -> bool {
    contains_any(value, &["替换为", "效果为", "增加民族精神", "移除民族精神"])
}

#[cfg(feature = "cli-workflows")]
pub fn is_expected_text_field_key(key: &str) -> bool {
    matches!(
        key,
        "国策"
            | "国策名"
            | "国策名称"
            | "focus"
            | "focus_name"
            | "focus name"
            | "事件"
            | "事件名"
            | "事件名称"
            | "event"
            | "event_name"
            | "event name"
            | "民族精神"
            | "民族精神名"
            | "民族精神名称"
            | "national_spirit"
            | "national spirit"
            | "决议"
            | "决议名"
            | "决议名称"
            | "decision"
            | "decision_name"
            | "decision name"
            | "标题"
            | "title"
    )
}

#[cfg(feature = "cli-workflows")]
pub fn add_expected_text(out: &mut Vec<ExpectedText>, raw: &str, source: String) {
    let mut text = raw.trim().trim_matches('"').trim().to_string();
    if let Some(first_line) = text.lines().next() {
        text = first_line.trim().to_string();
    }
    let (title, _) = parse_focus_token(&text);
    let text = title.trim();
    if !is_alignment_text_candidate(text) {
        return;
    }
    out.push(ExpectedText {
        text: text.to_string(),
        source,
    });
}

#[cfg(feature = "cli-workflows")]
pub fn is_alignment_text_candidate(text: &str) -> bool {
    let text = text.trim();
    if text.is_empty() || text == "互斥" {
        return false;
    }
    let chars = text.chars().count();
    (2..=80).contains(&chars)
}

pub fn dedupe_expected_texts(values: Vec<ExpectedText>) -> Vec<ExpectedText> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for value in values {
        let key = normalize_text_for_alignment(&value.text);
        if key.is_empty() || !seen.insert(key) {
            continue;
        }
        out.push(value);
    }
    out
}

#[cfg(feature = "cli-workflows")]
pub fn collect_mod_alignment_texts(
    mod_root: &Path,
) -> EngineResult<BTreeMap<String, Vec<TextHit>>> {
    if !mod_root.exists() {
        return Err(EngineError::Analysis(format!(
            "{}: path does not exist",
            mod_root.display()
        )));
    }
    let fs = FsSourceOverlay::new(mod_root);
    let view = SourceView::new(mod_root, &fs, &NeverCancel)?;
    alignment_texts(&view)
}

fn alignment_texts(view: &SourceView<'_>) -> EngineResult<BTreeMap<String, Vec<TextHit>>> {
    let mut out = BTreeMap::new();
    let mod_root = view.root;
    view.chunks(
        |chunk| {
            let mut out = BTreeMap::new();
            for item in chunk {
                view.cancel.check()?;
                if item.layer != SourceLayer::ProjectMod {
                    continue;
                }
                let file = mod_root.join(&item.path);
                let ext = file
                    .extension()
                    .and_then(OsStr::to_str)
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let rel = relative_slash_path(mod_root, &file);
                if matches!(ext.as_str(), "yml" | "yaml")
                    && slash_path(&file).contains("/localisation/")
                {
                    for (key, value) in localisation_entries_with_values(&view.text(&file)?) {
                        view.cancel.check()?;
                        add_actual_hit(&mut out, &value, format!("{rel}:{key}"));
                    }
                } else if matches!(ext.as_str(), "txt" | "gui" | "gfx" | "asset" | "mod") {
                    let text = strip_comments_checked(&view.text(&file)?, view.cancel)?;
                    for key in ["id", "name"] {
                        for value in assignment_values_in_text(&text, key) {
                            view.cancel.check()?;
                            add_actual_hit(&mut out, &value, format!("{rel}:{key}"));
                        }
                    }
                }
            }

            Ok(out)
        },
        |part| {
            for (key, mut values) in part {
                view.cancel.check()?;
                out.entry(key).or_insert_with(Vec::new).append(&mut values);
            }
            Ok(())
        },
    )?;
    Ok(out)
}

pub fn add_actual_hit(values: &mut BTreeMap<String, Vec<TextHit>>, raw: &str, source: String) {
    let value = raw.trim().trim_matches('"').trim();
    let key = normalize_text_for_alignment(value);
    if key.is_empty() {
        return;
    }
    values.entry(key).or_default().push(TextHit {
        value: value.to_string(),
        source,
    });
}

pub fn localisation_entries_with_values(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start_matches('\u{feff}').trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("l_") {
            continue;
        }
        let Some((key, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = parse_localisation_line_value(rest);
        if !value.trim().is_empty() {
            out.push((key.to_string(), value));
        }
    }
    out
}

pub fn parse_localisation_line_value(rest: &str) -> String {
    let mut value = rest.trim_start();
    if let Some(after_zero) = value.strip_prefix('0') {
        value = after_zero.trim_start();
    }
    if let Some(after_quote) = value.strip_prefix('"') {
        let mut out = String::new();
        let mut escape = false;
        for ch in after_quote.chars() {
            if ch == '"' && !escape {
                break;
            }
            if escape {
                out.push(ch);
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        value.to_string()
    }
}

pub fn normalize_text_for_alignment(value: &str) -> String {
    normalize_text_alignment_markup(value)
        .trim_start_matches('\u{feff}')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

fn normalize_text_alignment_markup(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '§' {
            chars.next();
            continue;
        }
        if ch == '【' {
            let mut inner = String::new();
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '】' {
                    closed = true;
                    break;
                }
                inner.push(next);
            }
            if closed {
                if let Some((prefix, text)) = inner.split_once('：') {
                    if is_alignment_colour_label(prefix) {
                        out.push_str(text);
                    } else {
                        out.push('【');
                        out.push_str(&inner);
                        out.push('】');
                    }
                } else {
                    out.push('【');
                    out.push_str(&inner);
                    out.push('】');
                }
                continue;
            }
            out.push('【');
            out.push_str(&inner);
            continue;
        }
        out.push(ch);
    }
    out
}

fn is_alignment_colour_label(value: &str) -> bool {
    matches!(
        value.trim(),
        "红色" | "黄色" | "绿色" | "蓝色" | "白色" | "灰色" | "橙色" | "紫色" | "黑色"
    )
}

#[cfg(feature = "cli-workflows")]
#[derive(serde::Serialize)]
struct AlignmentItem<'a> {
    text: &'a str,
    source: &'a str,
    matched: bool,
    matches: &'a [TextHit],
}

#[cfg(feature = "cli-workflows")]
fn alignment_item(item: &TextAlignmentItem) -> AlignmentItem<'_> {
    AlignmentItem {
        text: &item.expected.text,
        source: &item.expected.source,
        matched: !item.matches.is_empty(),
        matches: &item.matches,
    }
}

#[cfg(feature = "cli-workflows")]
pub fn text_alignment_report_json(report: &TextAlignmentReport) -> String {
    let expected = report
        .expected
        .iter()
        .map(alignment_item)
        .collect::<Vec<_>>();
    let missing = report
        .expected
        .iter()
        .filter(|item| item.matches.is_empty())
        .map(|item| &item.expected)
        .collect::<Vec<_>>();
    json::with_newline(json::report_object! {
        "schema" => "hoi4skill.text_alignment.v1",
        "mod_root" => report.mod_root.to_string_lossy(),
        "ok" => missing.is_empty(),
        "expected_count" => expected.len(),
        "matched_count" => expected.len() - missing.len(),
        "missing_count" => missing.len(),
        "expected" => expected,
        "missing" => missing,
    })
}

#[cfg(feature = "cli-workflows")]
pub fn text_alignment_item_json(item: &TextAlignmentItem) -> String {
    json::report_json(&alignment_item(item))
}
