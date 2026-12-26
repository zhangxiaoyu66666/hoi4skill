use super::*;

pub(super) const CRITICAL_EVENT_FIELDS: &[&str] = &[
    "id",
    "title",
    "desc",
    "picture",
    "is_triggered_only",
    "fire_only_once",
    "major",
    "show_major",
    "hidden",
    "trigger",
    "mean_time_to_happen",
    "immediate",
    "option",
    "after",
    "days",
    "timeout_days",
];

pub(super) const CRITICAL_FOCUS_FIELDS: &[&str] = &[
    "id",
    "icon",
    "x",
    "y",
    "cost",
    "prerequisite",
    "mutually_exclusive",
    "relative_position_id",
    "available",
    "bypass",
    "cancel_if_invalid",
    "continue_if_invalid",
    "available_if_capitulated",
    "completion_reward",
    "select_effect",
    "ai_will_do",
    "search_filters",
    "allow_branch",
    "will_lead_to_war_with",
    "historical_ai",
    "offset",
    "initial_show_position",
    "dynamic",
];

#[cfg(feature = "cli-workflows")]
pub fn check_national_focus_fields(path: &Path, text: &str, reporter: &mut Reporter) {
    check_national_focus_fields_for_purpose(path, text, ValidationPurpose::Authoring, reporter);
}

#[cfg(feature = "cli-workflows")]
pub fn check_national_focus_fields_for_purpose(
    path: &Path,
    text: &str,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
) {
    check_focus_fields(path, text, purpose, reporter, false);
}

pub(super) fn check_focus_fields(
    path: &Path,
    text: &str,
    purpose: ValidationPurpose,
    reporter: &mut Reporter,
    structured: bool,
) {
    if !purpose.is_project_check() {
        check_focus_tree_country_selectors(path, text, reporter);
    }

    if structured && purpose.is_project_check() {
        return;
    }
    for block in blocks_named(text, "focus") {
        let focus_id = block_assignment(&block, "id").unwrap_or_else(|| "<unknown>".to_string());
        if !purpose.is_project_check() && is_position_fallback_focus_id(&focus_id) {
            reporter.emit("error", "focus", Site::symbol(path, &focus_id), format!(
                "{}: focus {focus_id} uses a generated position fallback id; replace it with a semantic focus id",
                path.display()
            ));
        }
        if !purpose.is_project_check() {
            check_required_focus_template_fields(path, &focus_id, &block, reporter);
        }
        if structured {
            continue;
        }
        for key in direct_assignment_keys(&block) {
            if CRITICAL_FOCUS_FIELDS
                .iter()
                .any(|expected| key.eq_ignore_ascii_case(expected))
            {
                continue;
            }
            let expected = focus_field_alias(&key)
                .or_else(|| closest_critical_field(&key, CRITICAL_FOCUS_FIELDS));
            if let Some(expected) = expected {
                reporter.emit("error", "focus", Site::symbol(path, &key), format!(
                    "{}: focus {focus_id} uses unknown near-match field `{key}`; use the exact HOI4 field `{expected}`",
                    path.display()
                ));
            }
        }
    }
}

pub fn check_focus_tree_country_selectors(path: &Path, text: &str, reporter: &mut Reporter) {
    for tree in blocks_named(text, "focus_tree") {
        let tree_id = block_assignment(&tree, "id").unwrap_or_else(|| "<unknown>".to_string());
        if block_assignment(&tree, "default_focus").is_some() {
            reporter.emit(
                "error",
                "focus",
                Site::symbol(path, "default_focus"),
                format!(
                    "{}: focus_tree {tree_id} uses unsupported `default_focus`; remove it",
                    path.display()
                ),
            );
        }

        let scalar_country = direct_assignment_value(&tree, "country")
            .filter(|value| *value != "{")
            .map(str::to_string);
        if let Some(value) = scalar_country {
            reporter.emit("error", "focus", Site::symbol(path, "country"), format!(
                "{}: focus_tree {tree_id} must use `country = {{ factor = 0 modifier = {{ add = 10 tag = <TAG> }} }}`; scalar `country = {value}` is not loadable",
                path.display()
            ));
            continue;
        }

        let countries = blocks_named(&tree, "country");
        if countries.len() != 1 {
            reporter.emit("error", "focus", Site::symbol(path, &tree_id), format!(
                "{}: focus_tree {tree_id} must use exactly one `country = {{ factor = 0 modifier = {{ add = 10 tag = <TAG> }} }}` selector",
                path.display()
            ));
            continue;
        }

        let country = &countries[0];
        let modifiers = blocks_named(country, "modifier");
        let factor = block_assignment(country, "factor");
        let add = modifiers
            .first()
            .and_then(|modifier| block_assignment(modifier, "add"));
        let tag = modifiers
            .first()
            .and_then(|modifier| block_assignment(modifier, "tag"));
        if factor.as_deref() != Some("0")
            || modifiers.len() != 1
            || add.as_deref() != Some("10")
            || !tag.as_deref().is_some_and(looks_like_tag)
        {
            reporter.emit("error", "focus", Site::symbol(path, "country"), format!(
                "{}: focus_tree {tree_id} has an invalid country selector; use exactly `country = {{ factor = 0 modifier = {{ add = 10 tag = <TAG> }} }}`",
                path.display()
            ));
        }
        check_focus_tree_position_anchor(path, &tree_id, &tree, reporter);
    }
}

pub fn check_focus_tree_position_anchor(
    path: &Path,
    tree_id: &str,
    tree: &str,
    reporter: &mut Reporter,
) {
    let focuses = blocks_named(tree, "focus");
    let roots = focuses
        .iter()
        .filter(|focus| blocks_named(focus, "prerequisite").is_empty())
        .filter_map(|focus| block_assignment(focus, "id"))
        .collect::<Vec<_>>();
    if roots.len() != 1 {
        return;
    }
    let opening_id = &roots[0];
    for focus in focuses {
        let Some(focus_id) = block_assignment(&focus, "id") else {
            continue;
        };
        let relative_id = direct_assignment_value(&focus, "relative_position_id");
        if focus_id == *opening_id {
            if let Some(relative_id) = relative_id {
                reporter.emit("error", "focus", Site::symbol(path, relative_id), format!(
                    "{}: focus_tree {tree_id} opening focus {opening_id} must use its own absolute x/y and must not set relative_position_id = {relative_id}",
                    path.display()
                ));
            }
            continue;
        }
        match relative_id {
            Some(relative_id) if relative_id == opening_id => {}
            Some(relative_id) => reporter.emit("error", "focus", Site::symbol(path, relative_id), format!(
                "{}: focus_tree {tree_id} focus {focus_id} uses relative_position_id = {relative_id}; keep prerequisite links for progression, but anchor every later focus to opening focus {opening_id} and calculate x/y relative to that opening focus",
                path.display()
            )),
            None => reporter.emit("error", "focus", Site::symbol(path, &focus_id), format!(
                "{}: focus_tree {tree_id} focus {focus_id} is missing relative_position_id; anchor every later focus to opening focus {opening_id}",
                path.display()
            )),
        }
    }
}

pub fn check_required_focus_template_fields(
    path: &Path,
    focus_id: &str,
    block: &str,
    reporter: &mut Reporter,
) {
    for key in ["icon", "x", "y", "cost", "completion_reward"] {
        if direct_assignment_value(block, key).is_none() {
            reporter.emit(
                "error",
                "focus",
                Site::symbol(path, focus_id).explain("focus_field_required", "国策缺少必填字段"),
                format!(
                    "{}: focus {focus_id} is missing required template field `{key}`",
                    path.display()
                ),
            );
        }
    }
    for key in [
        "ai_will_do",
        "available",
        "bypass",
        "cancel_if_invalid",
        "continue_if_invalid",
        "available_if_capitulated",
    ] {
        if direct_assignment_value(block, key).is_none() {
            reporter.emit(
                "warning",
                "focus",
                Site::symbol(path, focus_id)
                    .explain("validation_advisory", "国策缺少建议填写的字段"),
                format!(
                    "{}: focus {focus_id} is missing recommended generated-template field `{key}`",
                    path.display()
                ),
            );
        }
    }
}

pub fn focus_field_alias(actual: &str) -> Option<&'static str> {
    match actual {
        "mutual_exclusion" | "mutual_exclusive" | "mutually_exclusion" | "mutually_exclusives" => {
            Some("mutually_exclusive")
        }
        "relative_position" | "relative_positioning_id" => Some("relative_position_id"),
        _ => None,
    }
}

pub fn check_event_fields(path: &Path, text: &str, reporter: &mut Reporter) {
    for block in event_blocks(text) {
        let event_id = block_assignment(&block, "id").unwrap_or_else(|| "<unknown>".to_string());
        for key in direct_assignment_keys(&block) {
            if CRITICAL_EVENT_FIELDS
                .iter()
                .any(|expected| key.eq_ignore_ascii_case(expected))
            {
                continue;
            }
            if let Some(expected) = closest_critical_field(&key, CRITICAL_EVENT_FIELDS) {
                reporter.emit("error", "event", Site::symbol(path, &key), format!(
                    "{}: event {event_id} uses unknown near-match field `{key}`; use the exact HOI4 field `{expected}`",
                    path.display()
                ));
            }
        }
    }
}

pub fn closest_critical_field<'a>(actual: &str, expected_fields: &'a [&str]) -> Option<&'a str> {
    expected_fields
        .iter()
        .copied()
        .filter_map(|expected| {
            let distance = edit_distance(actual, expected);
            let threshold = if expected.len() <= 5 {
                1
            } else if expected.len() >= 16 {
                3
            } else {
                2
            };
            (distance <= threshold).then_some((distance, expected))
        })
        .min_by_key(|(distance, expected)| (*distance, expected.len()))
        .map(|(_, expected)| expected)
}

pub fn edit_distance(left: &str, right: &str) -> usize {
    let right_chars = right.chars().collect::<Vec<_>>();
    let mut previous = (0..=right_chars.len()).collect::<Vec<_>>();
    for (left_index, left_char) in left.chars().enumerate() {
        let mut current = Vec::with_capacity(right_chars.len() + 1);
        current.push(left_index + 1);
        for (right_index, right_char) in right_chars.iter().enumerate() {
            let substitution = previous[right_index] + usize::from(left_char != *right_char);
            let insertion = current[right_index] + 1;
            let deletion = previous[right_index + 1] + 1;
            current.push(substitution.min(insertion).min(deletion));
        }
        previous = current;
    }
    previous[right_chars.len()]
}

pub fn direct_assignment_keys(block: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes = block.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_quote = false;
    let mut escape = false;
    while i < bytes.len() {
        let ch = bytes[i] as char;
        if in_quote {
            if ch == '"' && !escape {
                in_quote = false;
            }
            if escape {
                escape = false;
            } else {
                escape = ch == '\\';
            }
            i += 1;
            continue;
        }
        if ch == '"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if ch == '{' {
            depth += 1;
            i += 1;
            continue;
        }
        if ch == '}' {
            depth = (depth - 1).max(0);
            i += 1;
            continue;
        }
        if depth == 0 && is_identifier_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_identifier_byte(bytes[i]) {
                i += 1;
            }
            let key = &block[start..i];
            let mut j = i;
            while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                keys.push(key.to_string());
                j += 1;
                while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && bytes[j] == b'{' {
                    if let Some((_, end)) = braced_content_at(block, j) {
                        i = end + 1;
                        continue;
                    }
                }
                if j < bytes.len() && bytes[j] == b'"' {
                    if let Some(end) = quoted_value_end(block, j) {
                        i = end;
                        continue;
                    }
                }
                while j < bytes.len()
                    && !(bytes[j] as char).is_whitespace()
                    && bytes[j] != b'{'
                    && bytes[j] != b'}'
                {
                    j += 1;
                }
                i = j;
                continue;
            }
            continue;
        }
        i += 1;
    }
    keys
}
