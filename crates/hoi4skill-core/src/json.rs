//! JSON rendering helpers backed by `serde_json` for guaranteed escaping.

use std::collections::BTreeMap;

pub fn json_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

pub fn json_array(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|s| json_str(s))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

pub fn json_optional_str(value: Option<&str>) -> String {
    value.map(json_str).unwrap_or_else(|| "null".to_string())
}

pub fn json_optional_bool(value: Option<bool>) -> String {
    value.map(json_bool).unwrap_or("null").to_string()
}

pub fn json_optional_i64(value: Option<i64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

pub fn json_i64_array(values: &[i64]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_i64_object(values: &BTreeMap<String, i64>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(k, v)| format!("{}: {}", json_str(k), v))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_i64_entries(values: &BTreeMap<String, i64>) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|(k, v)| format!("{{\"key\": {}, \"value\": {}}}", json_str(k), v))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_object(values: &BTreeMap<String, String>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(k, v)| format!("{}: {}", json_str(k), json_str(v)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_string_entries(values: &BTreeMap<String, String>) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|(k, v)| format!("{{\"key\": {}, \"value\": {}}}", json_str(k), json_str(v)))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn json_raw_object(values: &BTreeMap<String, String>) -> String {
    format!(
        "{{{}}}",
        values
            .iter()
            .map(|(k, v)| format!("{}: {}", json_str(k), v))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

// Read just the first matching array, including nested reports, without
// materializing every unrelated value in a large report.
pub fn json_string_array_field(text: &str, key: &str) -> Vec<String> {
    let field = json_str(key);
    for (start, _) in text.match_indices(&field) {
        let Some(rest) = text[start + field.len()..].trim_start().strip_prefix(':') else {
            continue;
        };
        return serde_json::Deserializer::from_str(rest)
            .into_iter::<Vec<String>>()
            .next()
            .and_then(Result::ok)
            .unwrap_or_default();
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrays_keep_brackets_escapes_and_duplicates() {
        let json = r#"{"x":null, "nested":{"errors" : ["a]b","a]b","\u4e2d\""]}}"#;
        assert_eq!(
            json_string_array_field(json, "errors"),
            ["a]b", "a]b", "中\""]
        );
        assert!(json_string_array_field(json, "x").is_empty());
        assert_eq!(
            crate::parse_json_string_array_field(json, "errors").len(),
            2
        );
    }
}
