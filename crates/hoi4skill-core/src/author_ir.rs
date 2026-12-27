//! Strongly typed JSON Authoring IR (`hoi4skill.authoring_ir.v1`),
//! strict `GameIndex` semantic validator, and deterministic Clausewitz emitter.
//!
//! Models author structured JSON IR (or inspect `hoi4skill schema`), while Rust
//! validates every symbol, scope, and sprite against `GameIndex` and emits
//! formatted Clausewitz `.txt` and UTF-8 BOM `.yml` localisation files.

use crate::patch::Draft;
use crate::*;
use serde::{Deserialize, Serialize};

pub const AUTHORING_IR_SCHEMA: &str = "hoi4skill.authoring_ir.v1";

fn default_op_eq() -> String {
    "=".to_string()
}

fn default_focus_cost() -> f64 {
    10.0
}

fn default_true() -> bool {
    true
}

fn default_event_kind() -> String {
    "country_event".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthoringIr {
    #[serde(default = "default_schema_string")]
    pub schema: String,
    pub tag: String,
    pub prefix: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub preserve_idea_ids: bool,
    #[serde(default)]
    pub asset_renames: BTreeMap<String, String>,
    #[serde(default)]
    pub focus_tree: Option<FocusTreeIr>,
    #[serde(default)]
    pub ideas: Vec<IdeaIr>,
    #[serde(default)]
    pub decisions: Vec<DecisionCategoryIr>,
    #[serde(default)]
    pub events: Vec<EventIr>,
    #[serde(default)]
    pub scripted_effects: Vec<ScriptedBlockIr>,
    #[serde(default)]
    pub scripted_triggers: Vec<ScriptedBlockIr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifier_definitions: Vec<ModifierDefinitionIr>,
    #[serde(default)]
    pub dynamic_modifiers: Vec<DynamicModifierIr>,
    #[serde(default)]
    pub on_actions: Vec<OnActionIr>,
    #[serde(default)]
    pub scripted_localisation: Vec<ScriptedLocalisationIr>,
    #[serde(default)]
    pub opinion_modifiers: Vec<OpinionModifierIr>,
}

fn default_schema_string() -> String {
    AUTHORING_IR_SCHEMA.to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ClausewitzStmt {
    Assign {
        key: String,
        #[serde(default = "default_op_eq")]
        cmp: String,
        value: serde_json::Value,
    },
    Block {
        key: String,
        #[serde(default)]
        body: Vec<ClausewitzStmt>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FocusTreeIr {
    #[serde(default)]
    pub tree_id: Option<String>,
    pub focuses: Vec<FocusIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FocusIr {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub relative_position_id: Option<String>,
    #[serde(default = "default_focus_cost")]
    pub cost: f64,
    /// Outer list = AND; each inner list = OR (`prerequisite = { focus = A focus = B }`).
    #[serde(default)]
    pub prerequisites: Vec<Vec<String>>,
    #[serde(default)]
    pub mutually_exclusive: Vec<String>,
    #[serde(default)]
    pub allow_branch: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub available: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub bypass: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub select_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub completion_reward: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub ai_factor: Option<f64>,
    #[serde(default = "default_true")]
    pub cancel_if_invalid: bool,
    #[serde(default)]
    pub continue_if_invalid: bool,
    #[serde(default)]
    pub available_if_capitulated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IdeaIr {
    pub id: String,
    pub name: String,
    pub description: String,
    pub picture: String,
    #[serde(default)]
    pub removal_cost: Option<i32>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub allowed_civil_war: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub cancel: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub modifier: BTreeMap<String, f64>,
    #[serde(default)]
    pub targeted_modifier: Vec<TargetedModifierIr>,
    #[serde(default)]
    pub on_add: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub on_remove: Vec<ClausewitzStmt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TargetedModifierIr {
    pub tag: String,
    #[serde(default)]
    pub modifiers: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionCategoryIr {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub priority: Option<i32>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub visible: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub decisions: Vec<DecisionIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionIr {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub cost: Option<i32>,
    #[serde(default)]
    pub days_remove: Option<i32>,
    #[serde(default)]
    pub days_re_enable: Option<i32>,
    #[serde(default)]
    pub fire_only_once: Option<bool>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub visible: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub available: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub complete_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub remove_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub modifier: BTreeMap<String, f64>,
    #[serde(default)]
    pub ai_factor: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EventIr {
    pub namespace: String,
    pub id: String,
    #[serde(default = "default_event_kind")]
    pub kind: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default = "default_true")]
    pub is_triggered_only: bool,
    #[serde(default)]
    pub fire_only_once: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub major: bool,
    #[serde(default)]
    pub trigger: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub immediate: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub options: Vec<EventOptionIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EventOptionIr {
    pub name: String,
    #[serde(default)]
    pub trigger: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub effects: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub ai_chance_factor: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScriptedBlockIr {
    pub id: String,
    #[serde(default)]
    pub body: Vec<ClausewitzStmt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthoringIrApplyReport {
    pub schema: String,
    pub ok: bool,
    pub dry_run: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_diff: Option<String>,
    pub mod_root: String,
    pub tag: String,
    pub prefix: String,
    pub localisation_file: String,
    pub changed_files: Vec<String>,
    pub generated_focus_ids: Vec<String>,
    pub generated_idea_ids: Vec<String>,
    pub generated_decision_ids: Vec<String>,
    pub generated_event_ids: Vec<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

mod common;
mod planning;
mod render;
mod schema;
mod statements;
mod systems;
#[cfg(test)]
mod tests;
mod validation;
pub use common::*;
pub use planning::{apply_authoring_ir_to_mod, plan_authoring_ir};
pub use render::render_clausewitz_stmts;
use render::*;
pub use schema::authoring_ir_schema_json;
use statements::*;
use systems::{ScriptContext, SystemPlan};
pub use validation::validate_authoring_ir_in_memory;
use validation::{validate_authoring_ir_in, validate_ir_schema};
