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
    pub(super) fn new(level: &str, category: &str, site: Site<'_>, raw: String) -> Self {
        let classification = site
            .class
            .unwrap_or_else(|| validation_diagnostic_classification(level, category, &raw));
        let path = site.path.map(|path| path.display().to_string());
        let span = site.span;
        let symbol = site.symbol.map(str::to_owned);
        let message = clean_validation_diagnostic_message(&raw);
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
            "focus" => "请检查国策字段",
            "event" => "请检查事件定义",
            "variable" => "请检查变量",
            "idea" => "请检查民族精神",
            "trait" => "请检查特质",
            "reference" => "请检查引用",
            _ => "请检查此处的定义",
        };
        let subject = validation_diagnostic_subject(&message);
        let (code, message_zh) = match site.detail {
            Some((code, zh)) => (code, zh.to_owned()),
            None => (
                validation_diagnostic_code(classification, category),
                format!("{kind}「{}」", symbol.as_deref().unwrap_or(&subject)),
            ),
        };
        let raw_evidence = site.evidence.or(site.symbol).unwrap_or(&raw).to_owned();
        Self {
            severity: severity.into(),
            classification: classification.into(),
            category: category.into(),
            code: code.into(),
            subject,
            message,
            raw,
            path,
            span,
            line: span.map(|s| s.line),
            column: span.map(|s| s.column),
            symbol,
            message_zh,
            raw_evidence,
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
    pub(super) diagnostics: Vec<Diagnostic>,
    pub errors: Messages,
    pub warnings: Messages,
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
    crate::json::report_json(&text_diagnostic(severity, raw))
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
            .0
            .drain(..)
            .partition::<Vec<_>, _>(|text| review.contains(text.as_str()));
        self.warnings.0.extend(warnings);
        self.errors.0 = errors;
    }

    // The v1 summary remains one entry for a group of paths. Each path
    // produces a separate diagnostic so the editor can select a real file.
    pub(super) fn for_paths(
        &mut self,
        level: &str,
        category: &str,
        symbol: &str,
        paths: &[&Path],
        raw: String,
    ) {
        let Some(first) = paths.first() else { return };
        self.emit(level, category, Site::symbol(first, symbol), raw);
        let first_idx = self.diagnostics.len() - 1;
        for path in paths.iter().skip(1) {
            let mut item = self.diagnostics[first_idx].clone();
            item.path = Some(path.display().to_string());
            self.diagnostics.push(item);
        }
    }

    pub(super) fn emit(&mut self, level: &str, category: &str, site: Site<'_>, raw: String) {
        self.record(level, Diagnostic::new(level, category, site, raw));
    }

    pub(super) fn syntax(
        &mut self,
        path: &Path,
        raw: &str,
        span: Option<SourceSpan>,
        evidence: &str,
        zh: &str,
    ) {
        self.emit(
            "error",
            "syntax",
            Site {
                span,
                evidence: Some(evidence),
                class: Some("confirmed_error"),
                ..Site::file(path)
            }
            .explain("syntax_invalid", zh),
            raw.into(),
        );
    }

    fn record(&mut self, level: &str, issue: Diagnostic) {
        if level == "error" {
            self.errors.0.push(issue.raw.clone())
        } else {
            self.warnings.0.push(issue.raw.clone())
        }
        self.diagnostics.push(issue);
    }
    pub fn error(&mut self, msg: String) {
        self.record_text("error", msg)
    }
    pub fn warn(&mut self, msg: String) {
        self.record_text("warning", msg)
    }
    fn record_text(&mut self, level: &str, msg: String) {
        self.record(level, text_diagnostic(level, &msg))
    }

    pub(super) fn script(
        &mut self,
        level: &str,
        category: &str,
        class: &str,
        path: &Path,
        field: crate::clausewitz_ast::Field<'_>,
        detail: String,
        zh: String,
        suggestions: Vec<String>,
    ) {
        let raw = format!("{}: {detail}", path.display());
        let mut issue = Diagnostic::new(
            level,
            category,
            Site {
                span: field.span(),
                class: Some(class),
                ..Site::symbol(path, field.key)
            },
            raw,
        );
        issue.message_zh = zh;
        issue.suggestions = suggestions;
        self.record(level, issue);
    }
    pub fn append(&mut self, other: Self) {
        self.errors.0.extend(other.errors);
        self.warnings.0.extend(other.warnings);
        self.diagnostics.extend(other.diagnostics);
    }
    pub fn deduplicate(&mut self) {
        self.deduplicate_checked(&NeverCancel)
            .expect("infallible probe")
    }
    pub(super) fn deduplicate_checked(&mut self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        // Borrow message text while selecting the first occurrence, then
        // release the set before moving elements. Never iterate hash order.
        fn first_occurrences<K: Eq + std::hash::Hash>(
            keys: impl ExactSizeIterator<Item = K>,
            cancel: &dyn CancelProbe,
        ) -> EngineResult<Vec<bool>> {
            let mut seen = std::collections::HashSet::with_capacity(keys.len());
            let mut first = Vec::with_capacity(keys.len());
            for key in keys {
                cancel.check()?;
                first.push(seen.insert(key));
            }
            Ok(first)
        }
        for text in [&mut self.errors, &mut self.warnings] {
            let mut keep = first_occurrences(text.iter(), cancel)?.into_iter();
            text.retain(|_| keep.next().unwrap());
        }
        let mut keep = first_occurrences(
            self.diagnostics
                .iter()
                .map(|d| (&d.raw, &d.severity, &d.path, d.span.map(|s| s.byte_start))),
            cancel,
        )?
        .into_iter();
        self.diagnostics.retain(|_| keep.next().unwrap());
        cancel.check()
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
        let valid = |requested: Vec<String>, view: &Messages| {
            let known: BTreeSet<_> = view.iter().collect();
            Messages(
                requested
                    .into_iter()
                    .filter(|text| known.contains(text))
                    .collect(),
            )
        };
        let errors = valid(errors, &self.errors);
        let warnings = valid(warnings, &self.warnings);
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
