use super::*;

pub use crate::clausewitz_ast::SourceSpan;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: String,
    pub classification: String,
    pub category: String,
    pub code: String,
    pub subject: String,
    pub message: String,
    pub raw: String,
    pub path: Option<String>,
    pub span: Option<SourceSpan>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub symbol: Option<String>,
    pub message_zh: String,
    pub raw_evidence: String,
    pub suggestions: Vec<String>,
}

impl Diagnostic {
    // Compatibility for emitters without source tokens. Capture metadata once
    // on emission. Structured script checks provide the exact subject and span.
    pub(super) fn legacy(level: &str, raw: &str) -> Self {
        let category = validation_diagnostic_category(raw);
        let class = validation_diagnostic_classification(level, category, raw);
        let message = clean_validation_diagnostic_message(raw);
        let path = raw
            .split_once(": ")
            .map(|(p, _)| p)
            .filter(|p| p.contains(['.', '/', '\\']))
            .map(str::to_owned);
        let symbol = raw.split('\x60').nth(1).map(str::to_owned);
        Self::new(level, category, class, path, None, symbol, message, raw)
    }

    fn new(
        level: &str,
        category: &str,
        classification: &str,
        path: Option<String>,
        span: Option<SourceSpan>,
        symbol: Option<String>,
        message: String,
        raw: &str,
    ) -> Self {
        let severity = if level == "error" && is_review(classification) {
            "warning"
        } else {
            level
        };
        let kind = match category {
            "syntax" => "脚本语法错误",
            "trigger" => "请检查触发条件",
            "effect" => "请检查效果和作用域",
            "gfx" => "请检查图像引用",
            "localisation" => "请检查本地化",
            "country_tag" => "请检查国家代码",
            "variable" => "请检查变量",
            "idea" => "请检查民族精神",
            "trait" => "请检查特质",
            "reference" => "请检查引用",
            _ => "请检查此处的定义",
        };
        let subject = validation_diagnostic_subject(&message);
        let message_zh = format!("{kind}「{}」", symbol.as_deref().unwrap_or(&subject));
        Self {
            severity: severity.into(),
            classification: classification.into(),
            category: category.into(),
            code: validation_diagnostic_code(classification, category).into(),
            subject,
            message,
            raw: raw.into(),
            path,
            span,
            line: span.map(|s| s.line),
            column: span.map(|s| s.column),
            symbol,
            message_zh,
            raw_evidence: raw.into(),
            suggestions: Vec::new(),
        }
    }
}

fn is_review(classification: &str) -> bool {
    matches!(
        classification,
        "confirmed_missing" | "unresolved_reference" | "tooling_gap"
    )
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Reporter {
    pub diagnostics: Vec<Diagnostic>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[cfg(feature = "cli-workflows")]
pub fn downgrade_non_blocking_project_diagnostics(
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    let mut blocking = Vec::with_capacity(errors.len());
    for message in errors.drain(..) {
        let category = validation_diagnostic_category(&message);
        let classification = validation_diagnostic_classification("error", category, &message);
        if matches!(
            classification,
            "confirmed_missing" | "unresolved_reference" | "tooling_gap"
        ) {
            warnings.push(message);
        } else {
            blocking.push(message);
        }
    }
    *errors = blocking;
}

#[cfg(feature = "cli-workflows")]
pub fn validation_diagnostic_json(severity: &str, raw: &str) -> String {
    crate::json::report_json(&Diagnostic::legacy(severity, raw))
}

fn validation_diagnostic_category(message: &str) -> &'static str {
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

fn validation_diagnostic_classification(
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

fn clean_validation_diagnostic_message(message: &str) -> String {
    message
        .replacen("[confirmed_missing] ", "", 1)
        .replacen("[parser_gap] ", "", 1)
}

fn validation_diagnostic_code(classification: &str, category: &str) -> &'static str {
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

fn validation_diagnostic_subject(message: &str) -> String {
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

impl Reporter {
    pub fn downgrade_non_blocking(&mut self) {
        let review: BTreeSet<_> = self
            .diagnostics
            .iter()
            .filter(|d| is_review(&d.classification))
            .map(|d| d.raw.as_str())
            .collect();
        let (warnings, errors) = self
            .errors
            .drain(..)
            .partition::<Vec<_>, _>(|text| review.contains(text.as_str()));
        self.warnings.extend(warnings);
        self.errors = errors;
    }

    pub(super) fn syntax(
        &mut self,
        path: &Path,
        raw: &str,
        span: Option<SourceSpan>,
        evidence: &str,
        zh: &str,
    ) {
        let mut issue = Diagnostic::new(
            "error",
            "syntax",
            "confirmed_error",
            Some(path.display().to_string()),
            span,
            None,
            raw.to_string(),
            raw,
        );
        issue.message_zh = zh.into();
        issue.raw_evidence = evidence.into();
        self.record("error", issue);
    }

    fn record(&mut self, level: &str, issue: Diagnostic) {
        if level == "error" {
            self.errors.push(issue.raw.clone())
        } else {
            self.warnings.push(issue.raw.clone())
        }
        self.diagnostics.push(issue);
    }
    pub fn error(&mut self, msg: String) {
        self.record("error", Diagnostic::legacy("error", &msg))
    }
    pub fn warn(&mut self, msg: String) {
        self.record("warning", Diagnostic::legacy("warning", &msg))
    }

    pub(super) fn script(
        &mut self,
        level: &str,
        category: &str,
        class: &str,
        path: &Path,
        field: &crate::clausewitz_ast::ClausewitzField,
        detail: String,
        zh: String,
        suggestions: Vec<String>,
    ) {
        let raw = format!("{}: {detail}", path.display());
        let mut issue = Diagnostic::new(
            level,
            category,
            class,
            Some(path.display().to_string()),
            field.span,
            Some(field.key.clone()),
            raw.clone(),
            &raw,
        );
        issue.message_zh = zh;
        issue.raw_evidence = field.key.clone();
        issue.suggestions = suggestions;
        self.record(level, issue);
    }
    pub fn append(&mut self, other: Self) {
        self.errors.extend(other.errors);
        self.warnings.extend(other.warnings);
        self.diagnostics.extend(other.diagnostics);
    }
    pub fn deduplicate(&mut self) {
        let mut errors = BTreeSet::new();
        self.errors.retain(|message| errors.insert(message.clone()));
        let mut warnings = BTreeSet::new();
        self.warnings
            .retain(|message| warnings.insert(message.clone()));
        let mut seen = BTreeSet::new();
        self.diagnostics.retain(|d| {
            seen.insert((
                d.raw.clone(),
                d.severity.clone(),
                d.span.map(|s| s.byte_start),
            ))
        });
    }
    /// Hosts can filter the two v1 vectors directly. Keep all distinct source
    /// locations for each retained message, even after string deduplication.
    pub fn effective_diagnostics(&self) -> Vec<&Diagnostic> {
        let mut messages: BTreeMap<&str, Vec<&Diagnostic>> = BTreeMap::new();
        for d in &self.diagnostics {
            messages.entry(&d.raw).or_default().push(d)
        }
        let mut out = Vec::new();
        for text in self.errors.iter().chain(&self.warnings) {
            if let Some(issues) = messages.remove(text.as_str()) {
                out.extend(issues)
            }
        }
        out
    }
    pub fn filtered(&self, errors: Vec<String>, warnings: Vec<String>) -> Self {
        let keep: BTreeSet<_> = errors.iter().chain(&warnings).collect();
        let diagnostics = self
            .diagnostics
            .iter()
            .filter(|d| keep.contains(&d.raw))
            .cloned()
            .collect();
        Self {
            errors,
            warnings,
            diagnostics,
        }
    }
}
