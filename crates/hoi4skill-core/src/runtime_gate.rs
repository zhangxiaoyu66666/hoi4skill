//! P15 runtime error-log regression and playable acceptance gates.

use crate::*;

/// Raw lines in CLI baseline order, including repeated diagnostics.
pub fn runtime_error_baseline(text: &str) -> Vec<String> {
    analyze_error_log(text, None)
        .into_iter()
        .map(|d| d.raw)
        .collect()
}

/// Compare post-run text against a baseline. An empty changed list includes all paths.
pub fn runtime_error_regression(
    text: &str,
    baseline_raw: &[String],
    mod_root: Option<&Path>,
    changed: &[String],
) -> Vec<ErrorLogDiagnostic> {
    let baseline = baseline_raw.iter().collect::<BTreeSet<_>>();
    let mut diagnostics = analyze_error_log(text, mod_root);
    diagnostics.retain(|d| {
        !baseline.contains(&d.raw)
            && (changed.is_empty() || diagnostic_runtime_touches_changed(d, changed))
    });
    diagnostics
}

pub fn diagnostic_runtime_touches_changed(
    diagnostic: &ErrorLogDiagnostic,
    changed_files: &[String],
) -> bool {
    let haystack = format!(
        "{}\n{}\n{}",
        diagnostic.raw,
        diagnostic.file.as_deref().unwrap_or(""),
        diagnostic.resolved_file.as_deref().unwrap_or("")
    )
    .replace('\\', "/")
    .to_ascii_lowercase();
    changed_files.iter().any(|file| {
        let file = file.replace('\\', "/").to_ascii_lowercase();
        haystack.contains(&file)
    })
}
