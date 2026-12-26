//! JSON rendering helpers backed by `serde_json` for guaranteed escaping.

use std::collections::BTreeMap;

pub fn json_str(s: &str) -> String {
    report_json(s)
}

pub fn json_array(values: &[String]) -> String {
    report_json(values)
}

pub fn json_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

pub fn json_optional_str(value: Option<&str>) -> String {
    report_json(&value)
}

pub fn json_optional_bool(value: Option<bool>) -> String {
    report_json(&value)
}

pub fn json_optional_i64(value: Option<i64>) -> String {
    report_json(&value)
}

pub fn json_i64_array(values: &[i64]) -> String {
    report_json(values)
}

pub fn json_i64_object(values: &BTreeMap<String, i64>) -> String {
    report_json(values)
}

#[derive(serde::Serialize)]
pub(crate) struct Entry<'a, T> {
    key: &'a str,
    value: &'a T,
}

pub(crate) fn entries<T>(values: &BTreeMap<String, T>) -> Vec<Entry<'_, T>> {
    values
        .iter()
        .map(|(key, value)| Entry { key, value })
        .collect()
}

pub fn json_i64_entries(values: &BTreeMap<String, i64>) -> String {
    report_json(&entries(values))
}

pub fn json_object(values: &BTreeMap<String, String>) -> String {
    report_json(values)
}

pub fn json_string_entries(values: &BTreeMap<String, String>) -> String {
    report_json(&entries(values))
}

// Workflow reports can embed independent, already serialized subreports.
// Keep field order and numeric spelling, validate each document before embedding,
// and escape any plain text returned by an external producer.
#[derive(serde::Serialize)]
#[serde(untagged)]
pub(crate) enum ReportPart<'a> {
    Report(&'a serde_json::value::RawValue),
    Text(&'a str),
}

pub(crate) fn embedded(text: &str) -> ReportPart<'_> {
    serde_json::from_str(text)
        .map(ReportPart::Report)
        .unwrap_or(ReportPart::Text(text))
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn embedded_rows<T: AsRef<str>>(rows: &[T]) -> Vec<ReportPart<'_>> {
    rows.iter().map(|row| embedded(row.as_ref())).collect()
}

pub fn json_raw_object(values: &BTreeMap<String, String>) -> String {
    let fields = values
        .iter()
        .map(|(key, text)| (key, embedded(text)))
        .collect::<BTreeMap<_, _>>();
    report_json(&fields)
}

/// Extract nested string fields from complete JSON records, including JSONL.
/// A quoted key inside a diagnostic or other string must not count as a field.
pub(crate) fn string_values(text: &str, key: &str) -> Vec<String> {
    fn visit(value: serde_json::Value, key: &str, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(fields) => {
                for (field, value) in fields {
                    if field == key {
                        if let serde_json::Value::String(text) = value {
                            out.push(text);
                            continue;
                        }
                    }
                    visit(value, key, out);
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    visit(item, key, out);
                }
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    let records = serde_json::Deserializer::from_str(text.trim_start_matches('\u{feff}'))
        .into_iter::<serde_json::Value>();
    for record in records {
        let Ok(record) = record else { break };
        visit(record, key, &mut out);
    }
    out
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

// Keep v1 inline separators consumed by older workflow evidence readers.
#[derive(Default)]
pub(crate) struct ReportFormatter {
    multiline_rows: bool,
    entry_separator: Option<&'static [u8]>,
    array_depth: usize,
}
impl serde_json::ser::Formatter for ReportFormatter {
    fn begin_object_key<W: std::io::Write + ?Sized>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }
    fn begin_object_value<W: std::io::Write + ?Sized>(&mut self, w: &mut W) -> std::io::Result<()> {
        w.write_all(b": ")
    }
    fn begin_array<W: std::io::Write + ?Sized>(&mut self, w: &mut W) -> std::io::Result<()> {
        self.array_depth += 1;
        if self.entry_separator.is_some() && self.array_depth == 1 {
            return Ok(());
        }
        if self.multiline_rows && self.array_depth == 1 {
            w.write_all(b"[\n")
        } else {
            w.write_all(b"[")
        }
    }
    fn end_array<W: std::io::Write + ?Sized>(&mut self, w: &mut W) -> std::io::Result<()> {
        self.array_depth -= 1;
        if self.entry_separator.is_some() && self.array_depth == 0 {
            return Ok(());
        }
        if self.multiline_rows && self.array_depth == 0 {
            w.write_all(b"\n  ]")
        } else {
            w.write_all(b"]")
        }
    }
    fn begin_array_value<W: std::io::Write + ?Sized>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if let (Some(separator), 1) = (self.entry_separator, self.array_depth) {
            return if first {
                Ok(())
            } else {
                w.write_all(separator)
            };
        }
        if self.multiline_rows && self.array_depth == 1 {
            w.write_all(if first { b"    " } else { b",\n    " })
        } else if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }
}

// Emit one v1 object in declaration order. Some CLI consumers read fields in
// order. Serialize borrowed data directly, without cloning a whole Value tree.
macro_rules! report_object {
    ($($key:expr => $value:expr),* $(,)?) => {{
        $crate::json::encode_report(|serializer| {
            use serde::ser::SerializeMap as _;
            let mut object = serde::Serializer::serialize_map(serializer, None)?;
            $(object.serialize_entry(&$key, &$value)?;)*
            object.end()
        })
    }};
}
pub(crate) use report_object;

// A complete subreport stays ordered even if a downstream crate uses a
// different map implementation for serde_json::Value. Only internal output
// from our own serializer is accepted here.
pub(crate) type Record = Box<serde_json::value::RawValue>;

pub(crate) fn encoded_record(text: String) -> Record {
    serde_json::value::RawValue::from_string(text).expect("serialized report is valid JSON")
}

macro_rules! record {
    ({ $($key:literal : $value:expr),* $(,)? }) => {
        $crate::json::encoded_record($crate::json::report_object! { $($key => $value),* })
    };
}
pub(crate) use record;

// These public CLI helpers return just the entries. Their callers own the
// array brackets. Nested arrays still use the normal v1 formatter.
#[cfg(feature = "cli-workflows")]
pub(crate) fn report_entries(rows: &[Record], newline: bool) -> String {
    let format = ReportFormatter {
        entry_separator: Some(if newline { b",\n" } else { b", " }),
        ..Default::default()
    };
    encode_with(format, |serializer| {
        serde::Serialize::serialize(rows, serializer)
    })
}

// Keep v1's fixed decimal precision without rounding through a second float.
pub(crate) fn decimal(value: f64, precision: usize) -> Option<Record> {
    value
        .is_finite()
        .then(|| encoded_record(format!("{value:.precision$}")))
}

pub(crate) fn multiline_rows<T: serde::Serialize>(rows: &[T]) -> Record {
    let format = ReportFormatter {
        multiline_rows: true,
        ..Default::default()
    };
    encoded_record(encode_with(format, |serializer| {
        serde::Serialize::serialize(rows, serializer)
    }))
}

pub(crate) fn report_json<T: serde::Serialize + ?Sized>(value: &T) -> String {
    encode_report(|serializer| value.serialize(serializer))
}

pub(crate) fn encode_report(
    encode: impl FnOnce(
        &mut serde_json::Serializer<&mut Vec<u8>, ReportFormatter>,
    ) -> serde_json::Result<()>,
) -> String {
    encode_with(ReportFormatter::default(), encode)
}

fn encode_with(
    formatter: ReportFormatter,
    encode: impl FnOnce(
        &mut serde_json::Serializer<&mut Vec<u8>, ReportFormatter>,
    ) -> serde_json::Result<()>,
) -> String {
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, formatter);
    encode(&mut serializer).expect("report has string keys and a memory buffer");
    String::from_utf8(bytes).expect("serde_json writes UTF-8")
}

pub(crate) fn display_path<S: serde::Serializer>(
    value: &std::path::Path,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&value.to_string_lossy())
}

pub(crate) fn display_optional_path<S: serde::Serializer>(
    value: &Option<std::path::PathBuf>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(path) => display_path(path, serializer),
        None => serializer.serialize_none(),
    }
}

pub(crate) fn with_newline(mut text: String) -> String {
    text.push('\n');
    text
}

pub(crate) fn page<T>(items: &[T], max: usize) -> &[T] {
    &items[..items.len().min(max)]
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
