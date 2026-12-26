//! CLI adapters for composing already serialized v1 fragments.
use std::collections::BTreeMap;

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

// Workflow reports can embed independent, already serialized subreports.
// Keep field order and numeric spelling, validate each document before embedding,
// and escape any plain text returned by an external producer.
#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum ReportPart<'a> {
    Report(&'a serde_json::value::RawValue),
    Text(&'a str),
}

pub fn embedded(text: &str) -> ReportPart<'_> {
    serde_json::from_str(text)
        .map(ReportPart::Report)
        .unwrap_or(ReportPart::Text(text))
}

pub fn embedded_rows<T: AsRef<str>>(rows: &[T]) -> Vec<ReportPart<'_>> {
    rows.iter().map(|row| embedded(row.as_ref())).collect()
}
