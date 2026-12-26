//! Classification for v1 messages. Only the CLI and IR adapters that receive
//! already formatted text need to infer a path and symbol from it.
use super::*;

pub(super) fn text_diagnostic(level: &str, raw: &str) -> Diagnostic {
    let site = Site {
        path: raw
            .split_once(": ")
            .map(|(path, _)| path)
            .filter(|p| p.contains(['.', '/', '\\']))
            .map(Path::new),
        symbol: raw.split('\x60').nth(1),
        evidence: Some(raw),
        ..Site::default()
    };
    Diagnostic::new(level, validation_diagnostic_category(raw), site, raw.into())
}

pub(super) fn validation_diagnostic_category(message: &str) -> &'static str {
    let value = message.to_ascii_lowercase();
    if value.contains("brace") || value.contains("syntax") || value.contains("parse") {
        "syntax"
    } else if value.contains("country tag") || value.contains("country scope") {
        "country_tag"
    } else if value.contains("localisation key")
        || value.contains("localization key")
        || value.contains("localisation file")
        || value.contains("localization file")
        || value.contains("yaml")
        || value.contains("utf-8 bom")
    {
        "localisation"
    } else if value.contains("gfx") || value.contains("sprite") || value.contains("picture") {
        "gfx"
    } else if value.contains("dynamic modifier variable") || value.contains("variable") {
        "variable"
    } else if value.contains("idea") || value.contains("national spirit") {
        "idea"
    } else if value.contains("trait") {
        "trait"
    } else if value.contains("trigger") {
        "trigger"
    } else if value.contains("effect") {
        "effect"
    } else if value.contains("not present")
        || value.contains("not defined")
        || value.contains("unknown")
        || value.contains("missing")
    {
        "reference"
    } else {
        "general"
    }
}

pub(super) fn validation_diagnostic_classification(
    severity: &str,
    category: &str,
    message: &str,
) -> &'static str {
    let value = message.to_ascii_lowercase();
    if value.contains("[parser_gap]") {
        return "tooling_gap";
    }
    if value.contains("[confirmed_missing]") {
        return "confirmed_missing";
    }
    let unresolved_reference = matches!(
        category,
        "localisation"
            | "country_tag"
            | "gfx"
            | "variable"
            | "idea"
            | "trait"
            | "effect"
            | "trigger"
            | "reference"
    ) && (value.contains("not present")
        || value.contains("not defined")
        || value.contains("unknown")
        || value.contains("missing")
        || value.contains("unindexed")
        || value.contains("requires a registered"));
    if unresolved_reference {
        "unresolved_reference"
    } else if severity != "error" {
        "advisory"
    } else {
        "confirmed_error"
    }
}

pub(super) fn clean_validation_diagnostic_message(message: &str) -> String {
    message
        .replacen("[confirmed_missing] ", "", 1)
        .replacen("[parser_gap] ", "", 1)
}

pub(super) fn validation_diagnostic_code(classification: &str, category: &str) -> &'static str {
    if classification == "tooling_gap" {
        return "checker_coverage_gap";
    }
    if classification == "advisory" {
        return "validation_advisory";
    }
    if classification == "confirmed_error" && category == "syntax" {
        return "syntax_invalid";
    }
    if matches!(classification, "confirmed_missing" | "unresolved_reference") {
        return match category {
            "localisation" => "localisation_reference_missing",
            "country_tag" => "country_tag_missing",
            "gfx" => "gfx_reference_missing",
            "variable" => "variable_reference_missing",
            "idea" => "idea_reference_missing",
            "trait" => "trait_reference_missing",
            "effect" => "effect_reference_missing",
            "trigger" => "trigger_reference_missing",
            _ => "definition_reference_missing",
        };
    }
    "validation_error"
}

pub(super) fn validation_diagnostic_subject(message: &str) -> String {
    if let Some((_, rest)) = message.split_once('`') {
        if let Some((subject, _)) = rest.split_once('`') {
            if !subject.trim().is_empty() {
                return subject.trim().to_string();
            }
        }
    }
    for prefix in [
        "country tag ",
        "localisation key ",
        "localization key ",
        "GFX key ",
        "idea picture ",
        "event picture ",
        "dynamic modifier variable ",
        "variable ",
        "idea ",
        "trait ",
        "effect ",
        "trigger ",
        "ideology ",
        "technology ",
        "equipment type ",
        "building type ",
        "resource ",
    ] {
        let Some((_, rest)) = message.split_once(prefix) else {
            continue;
        };
        let end = [
            " is referenced",
            " is not present",
            " is not defined",
            " requires ",
            " uses ",
            ": ",
        ]
        .iter()
        .filter_map(|marker| rest.find(marker))
        .min()
        .unwrap_or(rest.len());
        let subject = rest[..end].trim().trim_matches(['\'', '"']);
        if !subject.is_empty() && !subject.contains('/') && !subject.contains('\\') {
            return subject.to_string();
        }
    }
    String::new()
}
