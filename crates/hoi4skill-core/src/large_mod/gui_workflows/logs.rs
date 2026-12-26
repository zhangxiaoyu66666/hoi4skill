//! Compare optional runtime logs without keeping their text in the report.
use super::*;

pub(super) const GUI_ERROR_KEYWORDS: [&str; 8] = [
    "could not find spritetype",
    "unknown window type",
    "failed to create window",
    "could not find gui",
    "invalid scripted gui",
    "unknown trigger",
    "unknown effect",
    "missing localisation",
];

// A click can have an empty baseline. State probes require two files. Leave
// the decision to the caller and discard the baseline after the comparison.
pub(super) fn compare_logs(before: Option<&Path>, after: Option<&Path>) -> (String, bool) {
    compare_with(before, after, try_read_utf8_lossy)
}

fn compare_with(
    before: Option<&Path>,
    after: Option<&Path>,
    read: impl Fn(&Path) -> EngineResult<String>,
) -> (String, bool) {
    let text = |path: Option<&Path>| path.and_then(|p| read(p).ok()).unwrap_or_default();
    if before == after {
        return (text(after), false);
    }
    let previous = text(before);
    let current = text(after);
    let changed = previous != current;
    (current, changed)
}

pub(super) fn lowercase_log(mut text: String) -> String {
    if text.is_ascii() {
        text.make_ascii_lowercase();
        text
    } else {
        text.to_lowercase()
    }
}

pub(super) fn gui_error_free(lower: &str) -> bool {
    !GUI_ERROR_KEYWORDS
        .iter()
        .any(|keyword| lower.contains(keyword))
}

pub(super) struct StateLogEvidence<'a> {
    pub(super) before_log_exists: bool,
    pub(super) after_log_exists: bool,
    pub(super) log_pair_ready: bool,
    pub(super) log_changed: bool,
    pub(super) expected_token_hits: Vec<&'a String>,
    pub(super) after_log_gui_error_free: bool,
}

pub(super) fn state_log_evidence<'a>(
    before: Option<&Path>,
    after: Option<&Path>,
    tokens: &'a [String],
) -> StateLogEvidence<'a> {
    let (mut current, changed) = compare_logs(before, after);
    let before_log_exists = before.is_some_and(Path::is_file);
    let after_log_exists = after.is_some_and(Path::is_file);
    let log_pair_ready = before_log_exists && after_log_exists;
    // Token matches are case sensitive. Only fold the log after recording them.
    let expected_token_hits = tokens
        .iter()
        .filter(|token| !token.trim().is_empty() && current.contains(token.as_str()))
        .collect();
    current.make_ascii_lowercase();
    StateLogEvidence {
        before_log_exists,
        after_log_exists,
        log_pair_ready,
        log_changed: log_pair_ready && changed,
        expected_token_hits,
        after_log_gui_error_free: gui_error_free(&current),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn same_log_is_read_once_per_request_and_new_content_is_visible_next_time() {
        let calls = Cell::new(0);
        let path = Some(Path::new("snapshot.log"));
        let read = |_: &Path| {
            calls.set(calls.get() + 1);
            Ok(format!("revision {}", calls.get()))
        };
        assert_eq!(compare_with(path, path, read), ("revision 1".into(), false));
        assert_eq!(calls.get(), 1);
        assert_eq!(compare_with(path, path, read), ("revision 2".into(), false));
        assert_eq!(calls.get(), 2);
        assert_eq!(compare_with(None, None, read), (String::new(), false));
        assert_eq!(calls.get(), 2);
        assert_eq!(compare_with(None, path, read), ("revision 3".into(), true));
        assert_eq!(
            compare_with(path, Some(Path::new("other.log")), read),
            ("revision 5".into(), true)
        );
    }
}
