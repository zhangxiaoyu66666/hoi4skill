//! Read v1 fields in document order, including JSONL and duplicate keys.
//! RawValue keeps each field tied to its original object and lets callers
//! borrow subreports without copying or reformatting the rest of the input.

use serde::de::{Deserialize, MapAccess, Visitor};
use serde_json::value::RawValue;

struct Object<'a>(Vec<(String, &'a RawValue)>);

impl<'de> Deserialize<'de> for Object<'de> {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Fields;
        impl<'de> Visitor<'de> for Fields {
            type Value = Object<'de>;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut fields = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    fields.push(entry);
                }
                Ok(Object(fields))
            }
        }
        de.deserialize_map(Fields)
    }
}

pub(crate) struct Field<'a> {
    #[cfg(feature = "cli-workflows")]
    pub object: &'a str,
    pub value: &'a str,
}

enum Pending<'a> {
    Container(&'a RawValue),
    Match(Field<'a>),
}

// Keep the stack on the heap, including for unusually deep user input.
// Each container is opened only when the caller reaches it.
pub(crate) fn fields<'a, 'k>(
    text: &'a str,
    key: &'k str,
) -> impl Iterator<Item = Field<'a>> + use<'a, 'k> {
    let mut records = serde_json::Deserializer::from_str(text.trim_start_matches('\u{feff}'))
        .into_iter::<&RawValue>()
        .map_while(Result::ok);
    let mut stack = Vec::new();
    std::iter::from_fn(move || loop {
        let current = stack
            .pop()
            .or_else(|| records.next().map(Pending::Container))?;
        let raw = match current {
            Pending::Match(field) => return Some(field),
            Pending::Container(raw) => raw.get(),
        };
        if raw.starts_with('{') {
            let Object(entries) = serde_json::from_str(raw).ok()?;
            for (name, value) in entries.into_iter().rev() {
                if value.get().starts_with(['{', '[']) {
                    stack.push(Pending::Container(value));
                }
                if name == key {
                    stack.push(Pending::Match(Field {
                        #[cfg(feature = "cli-workflows")]
                        object: raw,
                        value: value.get(),
                    }));
                }
            }
        } else if raw.starts_with('[') {
            let rows: Vec<&RawValue> = serde_json::from_str(raw).ok()?;
            stack.extend(
                rows.into_iter()
                    .rev()
                    .filter(|row| row.get().starts_with(['{', '[']))
                    .map(Pending::Container),
            );
        }
    })
}

pub(crate) fn field<'a, T: Deserialize<'a>>(text: &'a str, key: &str) -> Option<T> {
    let raw = fields(text, key).next()?.value;
    serde_json::from_str(raw).ok()
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn string_values(text: &str, key: &str) -> Vec<String> {
    fields(text, key)
        .filter_map(|field| serde_json::from_str(field.value).ok())
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn matching_object<'a>(text: &'a str, key: &str, expected: &str) -> Option<&'a str> {
    fields(text, key).find_map(|field| {
        let value: String = serde_json::from_str(field.value).ok()?;
        (value == expected).then_some(field.object)
    })
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn nonempty_strings(text: &str, key: &str) -> Vec<String> {
    super::json_string_array_field(text, key)
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn rows<'a, T: Deserialize<'a>>(text: &'a str, key: &str) -> Vec<T> {
    field::<Vec<&RawValue>>(text, key)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| serde_json::from_str(row.get()).ok())
        .collect()
}

// Some CLI gates receive an object or array body without its delimiters.
// Only accept those fragments if Serde can decode the entire enclosing value.
#[cfg(feature = "cli-workflows")]
pub(crate) fn parse_status_json_value(text: &str) -> Option<serde_json::Value> {
    if let Ok(value) =
        serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
    {
        return Some(value);
    }
    let trimmed = text.trim().trim_end_matches(',');
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&format!("{{{trimmed}}}")) {
        return Some(value);
    }
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&format!("[{trimmed}]")) {
        return Some(value);
    }
    None
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn top_field<'a, T: Deserialize<'a>>(text: &'a str, key: &str) -> Option<T> {
    let Object(entries) = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let (_, raw) = entries.into_iter().find(|(name, _)| name == key)?;
    serde_json::from_str(raw.get()).ok()
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn has_value<T>(text: &str, key: &str, expected: T) -> bool
where
    serde_json::Value: PartialEq<T>,
{
    fields(text, key).any(|field| {
        serde_json::from_str::<serde_json::Value>(field.value).is_ok_and(|value| value == expected)
    })
}

#[cfg(feature = "cli-workflows")]
pub(crate) fn has_field(text: &str, key: &str) -> bool {
    fields(text, key).next().is_some()
}
