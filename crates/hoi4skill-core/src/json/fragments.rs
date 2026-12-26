//! CLI adapters for composing already serialized v1 fragments.
use super::report_json;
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
