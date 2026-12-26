//! Persistent, project-wide terminology constraints for localisation translation.
//!
//! A glossary is stored once per Mod and shared by every translation batch. The
//! prompt renderer uses only terms relevant to the current batch, while the
//! apply path validates every effective target value before writing any file.

use crate::*;

pub const LOCALISATION_GLOSSARY_SCHEMA: &str = "hoi4skill.localisation_glossary.v1";
pub const DEFAULT_LOCALISATION_GLOSSARY: &str = ".hoi4skill/localisation_glossary.json";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LocalisationGlossaryEntry {
    pub from: String,
    pub to: String,
    pub source: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LocalisationGlossary {
    #[serde(default = "localisation_glossary_schema")]
    pub schema: String,
    #[serde(default)]
    pub entries: Vec<LocalisationGlossaryEntry>,
}

impl Default for LocalisationGlossary {
    fn default() -> Self {
        Self {
            schema: localisation_glossary_schema(),
            entries: Vec::new(),
        }
    }
}

fn localisation_glossary_schema() -> String {
    LOCALISATION_GLOSSARY_SCHEMA.to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalisationGlossaryViolation {
    pub key: String,
    pub source_file: String,
    pub source_term: String,
    pub required_target: String,
    pub actual_target: String,
}

pub fn load_localisation_glossary(path: Option<&Path>) -> EngineResult<LocalisationGlossary> {
    let Some(path) = path else {
        return Ok(LocalisationGlossary::default());
    };
    if !path.exists() {
        return Ok(LocalisationGlossary::default());
    }
    let text = try_read_utf8_lossy(path)?;
    let mut glossary: LocalisationGlossary = serde_json::from_str(&text)
        .map_err(|error| format!("parse localisation glossary {}: {error}", path.display()))?;
    if glossary.schema != LOCALISATION_GLOSSARY_SCHEMA {
        return Err(EngineError::Analysis(format!(
            "unsupported localisation glossary schema `{}` in {}; expected `{LOCALISATION_GLOSSARY_SCHEMA}`",
            glossary.schema,
            path.display()
        )));
    }
    canonicalise_localisation_glossary(&mut glossary)?;
    Ok(glossary)
}

pub fn write_localisation_glossary(
    path: &Path,
    glossary: &LocalisationGlossary,
) -> EngineResult<()> {
    let mut glossary = glossary.clone();
    canonicalise_localisation_glossary(&mut glossary)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    let mut text = serde_json::to_string_pretty(&glossary)
        .map_err(|error| format!("serialize localisation glossary: {error}"))?;
    text.push('\n');
    crate::io_util::write_bytes(path, text)
}

pub fn canonicalise_localisation_glossary(glossary: &mut LocalisationGlossary) -> EngineResult<()> {
    let mut canonical = BTreeMap::<(String, String, String), LocalisationGlossaryEntry>::new();
    for mut entry in std::mem::take(&mut glossary.entries) {
        entry.from = normalise_localisation_language(&entry.from)?;
        entry.to = normalise_localisation_language(&entry.to)?;
        entry.source = entry.source.trim().to_string();
        entry.target = entry.target.trim().to_string();
        entry.note = entry.note.trim().to_string();
        if entry.source.is_empty() || entry.target.is_empty() {
            return Err(EngineError::Analysis(
                "localisation glossary source and target terms cannot be empty".to_string(),
            ));
        }
        let key = (entry.from.clone(), entry.to.clone(), entry.source.clone());
        if let Some(previous) = canonical.get(&key) {
            if previous.target != entry.target {
                return Err(EngineError::Analysis(format!(
                    "conflicting glossary translations for `{}` ({} -> {}): `{}` and `{}`",
                    entry.source, entry.from, entry.to, previous.target, entry.target
                )));
            }
        } else {
            canonical.insert(key, entry);
        }
    }
    glossary.schema = localisation_glossary_schema();
    glossary.entries = canonical.into_values().collect();
    Ok(())
}

pub fn localisation_glossary_entries_for_pair(
    glossary: &LocalisationGlossary,
    from: &str,
    to: &str,
) -> Vec<LocalisationGlossaryEntry> {
    glossary
        .entries
        .iter()
        .filter(|entry| entry.from == from && entry.to == to)
        .cloned()
        .collect()
}

pub fn applicable_localisation_glossary_entries(
    glossary: &LocalisationGlossary,
    from: &str,
    to: &str,
    source_entries: &[LocalisationTranslationEntry],
) -> Vec<LocalisationGlossaryEntry> {
    let pair_terms = localisation_glossary_entries_for_pair(glossary, from, to);
    pair_terms
        .iter()
        .filter(|term| {
            source_entries
                .iter()
                .any(|entry| localisation_glossary_term_applies(&entry.value, term, &pair_terms))
        })
        .cloned()
        .collect()
}

pub fn check_localisation_glossary_value(
    entry: &LocalisationTranslationEntry,
    translated_value: &str,
    terms: &[LocalisationGlossaryEntry],
) -> Vec<LocalisationGlossaryViolation> {
    terms
        .iter()
        .filter(|term| {
            localisation_glossary_term_applies(&entry.value, term, terms)
                && !translated_value.contains(&term.target)
        })
        .map(|term| LocalisationGlossaryViolation {
            key: entry.key.clone(),
            source_file: entry.source_file.clone(),
            source_term: term.source.clone(),
            required_target: term.target.clone(),
            actual_target: translated_value.to_string(),
        })
        .collect()
}

fn localisation_glossary_term_applies(
    source_value: &str,
    term: &LocalisationGlossaryEntry,
    terms: &[LocalisationGlossaryEntry],
) -> bool {
    source_value.match_indices(&term.source).any(|(start, _)| {
        let end = start + term.source.len();
        !terms.iter().any(|more_specific| {
            more_specific.source.len() > term.source.len()
                && source_value
                    .match_indices(&more_specific.source)
                    .any(|(specific_start, _)| {
                        let specific_end = specific_start + more_specific.source.len();
                        specific_start <= start && specific_end >= end
                    })
        })
    })
}

pub fn localisation_glossary_violation_json(violation: &LocalisationGlossaryViolation) -> String {
    format!(
        "{{\"key\": {}, \"source_file\": {}, \"source_term\": {}, \"required_target\": {}, \"actual_target\": {}}}",
        json_str(&violation.key),
        json_str(&violation.source_file),
        json_str(&violation.source_term),
        json_str(&violation.required_target),
        json_str(&violation.actual_target)
    )
}

pub fn localisation_glossary_entry_json(entry: &LocalisationGlossaryEntry) -> String {
    format!(
        "{{\"from\": {}, \"to\": {}, \"source\": {}, \"target\": {}, \"note\": {}}}",
        json_str(&entry.from),
        json_str(&entry.to),
        json_str(&entry.source),
        json_str(&entry.target),
        json_str(&entry.note)
    )
}

pub fn collect_localisation_values(root: &Path) -> EngineResult<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for file in collect_localisation_files(root)? {
        let text = try_read_utf8_lossy(&file)?;
        for line in text.lines() {
            if let Some((key, value)) = parse_localisation_line(line) {
                values.insert(key, value);
            }
        }
    }
    Ok(values)
}
