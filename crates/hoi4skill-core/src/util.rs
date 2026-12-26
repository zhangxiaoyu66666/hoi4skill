//! Small formatting and identifier helpers shared by the crate.

use crate::*;

pub fn slugify(value: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut last_us = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_us = false;
        } else if !last_us {
            out.push('_');
            last_us = true;
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}

pub fn hoi4_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "/").replace('"', "\\\""))
}

#[derive(serde::Serialize)]
pub(crate) struct SuggestionView<'a> {
    kind: &'a str,
    code: &'a str,
    source: &'a str,
    effect_strategy: &'static str,
    note: &'a str,
}

pub(crate) fn suggestion_views(values: &[Suggestion]) -> Vec<SuggestionView<'_>> {
    values
        .iter()
        .map(|s| SuggestionView {
            kind: &s.kind,
            code: &s.code,
            source: &s.source,
            effect_strategy: suggestion_effect_strategy(s),
            note: &s.note,
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub fn suggestions_json(values: &[Suggestion]) -> String {
    json::report_json(&suggestion_views(values))
}

#[cfg(feature = "cli-workflows")]
pub fn suggestions_safety_json(values: &[Suggestion]) -> String {
    suggestions_safety_json_with_extra_blockers(values, &[])
}

#[cfg(feature = "cli-workflows")]
pub fn suggestions_safety_json_with_extra_blockers(
    values: &[Suggestion],
    extra_blockers: &[String],
) -> String {
    json::report_json(&suggestion_safety(values, extra_blockers))
}

#[derive(serde::Serialize)]
pub(crate) struct SuggestionSafety {
    status: &'static str,
    final_code_allowed: bool,
    requires_mapping: bool,
    has_placeholder: bool,
    pub(crate) blockers: Vec<String>,
}

impl SuggestionSafety {
    pub(crate) fn extend(&mut self, other: &Self) {
        self.requires_mapping |= other.requires_mapping;
        self.has_placeholder |= other.has_placeholder;
        if !other.final_code_allowed {
            self.status = other.status;
            self.final_code_allowed = false;
            self.blockers.extend_from_slice(&other.blockers);
        }
    }
}

pub(crate) fn suggestion_safety(
    values: &[Suggestion],
    extra_blockers: &[String],
) -> SuggestionSafety {
    let mut blockers = suggestions_safety_blockers(values);
    blockers.extend(extra_blockers.iter().cloned());
    let requires_mapping = values.iter().any(|suggestion| {
        suggestion.kind == "raw_effect"
            || suggestion.kind == "raw_trigger"
            || suggestion
                .note
                .contains("Needs Codex mapping before final code")
    });
    let has_placeholder = values
        .iter()
        .any(|suggestion| suggestion.code.contains('<') || suggestion.code.contains('>'));
    let status = if blockers.is_empty() {
        "verified_shape"
    } else {
        "blocked"
    };
    SuggestionSafety {
        status,
        final_code_allowed: blockers.is_empty(),
        requires_mapping,
        has_placeholder,
        blockers,
    }
}

pub fn suggestions_safety_blockers(values: &[Suggestion]) -> Vec<String> {
    let mut blockers = Vec::new();
    for suggestion in values {
        if suggestion.kind == "raw_effect" || suggestion.kind == "raw_trigger" {
            blockers.push(format!(
                "{} `{}` must be mapped to a verified code-catalog entry",
                suggestion.kind, suggestion.source
            ));
        }
        if suggestion.code.contains('<') || suggestion.code.contains('>') {
            blockers.push(format!(
                "`{}` contains unresolved placeholder code `{}`",
                suggestion.source, suggestion.code
            ));
        }
        if suggestion
            .note
            .contains("Needs Codex mapping before final code")
        {
            blockers.push(format!(
                "`{}` needs Codex mapping before final code",
                suggestion.source
            ));
        }
    }
    blockers
}

#[cfg(feature = "cli-workflows")]
pub fn apply_writer_report_json(
    schema: &str,
    input: &Path,
    mod_root: &Path,
    tag: &str,
    prefix: &str,
    count_key: &str,
    count: usize,
    changed_files: &[PathBuf],
) -> String {
    let changed = changed_files
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    json::report_object! {
        "schema" => schema,
        "ok" => true,
        "input" => input.to_string_lossy(),
        "mod_root" => mod_root.to_string_lossy(),
        "tag" => tag,
        "prefix" => prefix,
        count_key => count,
        "changed_file_count" => changed.len(),
        "changed_files" => changed,
    }
}

#[cfg(feature = "cli-workflows")]
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(feature = "cli-workflows")]
pub fn comma(out: &mut String, idx: usize, indent: &str) {
    if idx > 0 {
        out.push_str(",\n");
    }
    out.push_str(indent);
}

#[cfg(feature = "cli-workflows")]
pub fn markdown_fence(info: &str, text: &str) -> String {
    format!("````{info}\n{text}\n````\n")
}

#[cfg(feature = "cli-workflows")]
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in text.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("\n... <truncated> ...");
            return out;
        }
        out.push(ch);
    }
    out
}
