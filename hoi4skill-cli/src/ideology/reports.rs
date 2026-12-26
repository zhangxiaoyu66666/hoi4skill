//! Ordered v1 wire models for ideology reports.
use super::*;

#[derive(serde::Serialize)]
pub(super) struct IdeologyIntentPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub parent_ideology: &'a str,
    pub sub_ideology_id: &'a str,
    pub display_name: &'a str,
    pub indexed_roots: IndexedRoots<'a>,
    pub planned_files: &'static [&'static str],
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct IdeologyExample<'a> {
    pub tag: &'a str,
    pub target_name_key: String,
    pub source_name_key: String,
    pub target_def_key: String,
    pub source_def_key: String,
    pub target_flag: String,
    pub source_flag: String,
}

#[derive(serde::Serialize)]
pub(super) struct IdeologyBatchCopyPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub new_ideology: &'a str,
    pub tag_count: usize,
    pub source_def_ideology: &'a str,
    pub source_name_ideology: &'a str,
    pub source_flag_ideology: &'a str,
    pub example_count: usize,
    pub examples: &'a [IdeologyExample<'a>],
    pub planned_files: &'static [&'static str],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct PoliticsIntentPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub tag: Option<&'a str>,
    pub ruling_party: &'a str,
    pub elections_allowed: Option<bool>,
    pub indexed_roots: IndexedRoots<'a>,
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct PartyPopularityPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub ruling_party: &'a str,
    pub popularity_total: i64,
    pub popularities: Vec<PopularityRow<'a>>,
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct CosmeticExample<'a> {
    pub tag: &'a str,
    pub cosmetic_tag: String,
    pub name_key: String,
    pub def_key: String,
    pub adj_key: String,
    pub source_name_key: String,
    pub source_def_key: String,
    pub source_flag: String,
}

#[derive(serde::Serialize)]
pub(super) struct CosmeticTagBatchPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub new_ideology: &'a str,
    pub tag_count: usize,
    pub source_name: &'a str,
    pub source_def: &'a str,
    pub source_flag: &'a str,
    pub examples: &'a [CosmeticExample<'a>],
    pub planned_files: &'static [&'static str],
    pub blockers: &'a [String],
    pub questions: &'static [&'static str],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct CosmeticTransitionPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub tag: &'a str,
    pub cosmetic_tag: &'a str,
    pub cosmetic_exists: bool,
    pub ruling_party: Option<&'a str>,
    pub leader_character: Option<&'a str>,
    pub localisation_state: Vec<KeyStateRow<'a>>,
    pub flag_state: Vec<PathStateRow<'a>>,
    pub planned_files: &'static [&'static str],
    pub formation_transaction: &'a [String],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct FlagCopyPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub from_ideology: &'a str,
    pub source_flag_id: &'a str,
    pub target_flag_id: &'a str,
    pub source_state: Vec<PathStateRow<'a>>,
    pub target_state: Vec<PathStateRow<'a>>,
    pub operations: &'a [String],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct CountryNameBatchPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub tag: &'a str,
    pub cosmetic_tag: &'a str,
    pub entries: BTreeMap<String, &'a str>,
    pub existing_keys: Vec<KeyStateRow<'a>>,
    pub planned_files: &'static [&'static str],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct FormationChainPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub tag: &'a str,
    pub cosmetic_tag: Option<&'a str>,
    pub ruling_party: Option<&'a str>,
    pub leader_character: Option<&'a str>,
    pub formation_transaction: &'a [String],
    pub trigger_links: &'static [&'static str],
    pub blockers: &'a [String],
    pub questions: &'a [String],
    pub rule: &'static str,
}
