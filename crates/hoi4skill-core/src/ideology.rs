//! Ideology authoring plans.
//!
//! These commands turn one-sentence ideology requests into evidence-bound plans.
//! They do not copy vanilla files or write final ideology code directly.

use crate::*;

pub fn infer_parent_ideology(text: &str) -> &'static str {
    if text.contains("中立") {
        "neutrality"
    } else if text.contains("民主") {
        "democratic"
    } else if text.contains("共产") || text.contains("社会主义") {
        "communism"
    } else if text.contains("法西斯") {
        "fascism"
    } else {
        "neutrality"
    }
}

pub fn infer_ruling_party(text: &str) -> &'static str {
    if text.contains("中立") {
        "neutrality"
    } else if text.contains("民主") {
        "democratic"
    } else if text.contains("共产") || text.contains("社会主义") {
        "communism"
    } else if text.contains("法西斯") {
        "fascism"
    } else {
        "neutrality"
    }
}

pub fn infer_ideology_title(text: &str) -> String {
    for marker in ["子意识形态", "意识形态"] {
        if let Some(after) = text.split(marker).nth(1) {
            let title = after
                .trim_matches(['，', ',', '：', ':', ' ', '\n'])
                .split(['，', ',', '。', '\n'])
                .next()
                .unwrap_or("")
                .trim();
            if !title.is_empty() {
                return title.to_string();
            }
        }
    }
    "新意识形态".to_string()
}

pub fn infer_new_ideology(text: &str) -> String {
    if text.contains("社会主义") {
        "socialism".to_string()
    } else if text.contains("中国特色") {
        "socialism_with_chinese_characteristics".to_string()
    } else {
        slugify(&infer_ideology_title(text), "new_ideology")
    }
}

pub fn infer_source_ideology_after(text: &str, marker: &str) -> Option<String> {
    let after = text.split(marker).nth(1)?;
    if after.contains("共产主义") {
        Some("communism".to_string())
    } else if after.contains("民主主义") || after.contains("民主") {
        Some("democratic".to_string())
    } else if after.contains("中立") {
        Some("neutrality".to_string())
    } else if after.contains("法西斯") {
        Some("fascism".to_string())
    } else {
        None
    }
}

pub fn parse_popularity_pair(raw: &str) -> EngineResult<(String, i64)> {
    let Some((ideology, value)) = raw.split_once('=') else {
        return Err(EngineError::Analysis(format!(
            "--popularity expects ideology=value, got `{raw}`"
        )));
    };
    let value = value
        .trim()
        .trim_end_matches('%')
        .parse::<i64>()
        .map_err(|_| format!("--popularity value must be an integer percentage, got `{raw}`"))?;
    Ok((ideology.trim().to_string(), value))
}

#[derive(serde::Serialize)]
pub struct PopularityRow<'a> {
    ideology: &'a str,
    value: i64,
}

pub fn popularity_rows(values: &[(String, i64)]) -> Vec<PopularityRow<'_>> {
    values
        .iter()
        .map(|(ideology, value)| PopularityRow {
            ideology,
            value: *value,
        })
        .collect()
}

pub fn render_popularity_rows(values: &[(String, i64)]) -> String {
    json::report_entries(&popularity_rows(values), false)
}

pub fn cosmetic_localisation_state(index: &GameIndex, cosmetic: &str) -> Vec<(String, bool)> {
    [
        cosmetic.to_string(),
        format!("{cosmetic}_DEF"),
        format!("{cosmetic}_ADJ"),
    ]
    .into_iter()
    .map(|key| {
        let exists = index.localisation_entries.contains_key(&key);
        (key, exists)
    })
    .collect()
}

pub fn flag_triplet_state(game_root: &Path, flag_id: &str) -> Vec<(PathBuf, bool)> {
    [
        game_root
            .join("gfx")
            .join("flags")
            .join(format!("{flag_id}.tga")),
        game_root
            .join("gfx")
            .join("flags")
            .join("medium")
            .join(format!("{flag_id}.tga")),
        game_root
            .join("gfx")
            .join("flags")
            .join("small")
            .join(format!("{flag_id}.tga")),
    ]
    .into_iter()
    .map(|path| {
        let exists = path.exists();
        (path, exists)
    })
    .collect()
}

#[derive(serde::Serialize)]
pub struct KeyStateRow<'a> {
    key: &'a str,
    exists: bool,
}

pub fn key_state_rows(values: &[(String, bool)]) -> Vec<KeyStateRow<'_>> {
    values
        .iter()
        .map(|(key, exists)| KeyStateRow {
            key,
            exists: *exists,
        })
        .collect()
}

pub fn render_key_state_rows(values: &[(String, bool)]) -> String {
    json::report_entries(&key_state_rows(values), false)
}

#[derive(serde::Serialize)]
pub struct PathStateRow<'a> {
    #[serde(serialize_with = "json::display_path")]
    path: &'a Path,
    exists: bool,
}

pub fn path_state_rows(values: &[(PathBuf, bool)]) -> Vec<PathStateRow<'_>> {
    values
        .iter()
        .map(|(path, exists)| PathStateRow {
            path,
            exists: *exists,
        })
        .collect()
}

pub fn render_path_state_rows(values: &[(PathBuf, bool)]) -> String {
    json::report_entries(&path_state_rows(values), false)
}

pub fn effect_available_or_unknown(index: &GameIndex, effect: &str) -> bool {
    index.effects.is_empty() || index.effects.contains(effect)
}

pub fn formation_operations(
    cosmetic: &str,
    ruling_party: Option<&str>,
    leader: Option<&str>,
) -> Vec<String> {
    let mut operations = vec![format!("set_cosmetic_tag = {cosmetic}")];
    if let Some(party) = ruling_party {
        operations.push(format!("set_politics.ruling_party = {party}"));
    }
    if let Some(leader) = leader {
        operations.push(format!("recruit_character = {leader}"));
    }
    operations
}

pub fn infer_unique_country_or_cosmetic_from_text(index: &GameIndex, text: &str) -> Option<String> {
    let mut matches = BTreeSet::new();
    for (name, tags) in &index.country_name_tags {
        if text.contains(name) {
            for tag in tags {
                matches.insert(tag.clone());
            }
        }
    }
    (matches.len() == 1).then(|| matches.into_iter().next().unwrap())
}

pub struct IndexedRoots<'a>(pub Option<&'a GameIndex>);

impl serde::Serialize for IndexedRoots<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let paths = self
            .0
            .map_or(&[][..], |index| index.indexed_roots.as_slice());
        serializer.collect_seq(paths.iter().map(|path| path.to_string_lossy()))
    }
}

pub fn render_indexed_roots(index: Option<&GameIndex>) -> String {
    json::report_json(&IndexedRoots(index))
}
