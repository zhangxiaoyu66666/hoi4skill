#![doc = include_str!("../README.md")]
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

pub mod ai_behavior;
pub mod ambiguity;
pub mod author_compiler;
pub mod author_ir;
pub mod cards;
pub mod character;
pub mod clausewitz;
pub mod clausewitz_ast;
pub mod clausewitz_library;
pub mod clausewitz_script;
pub mod clausewitz_syntax;
pub mod common_coverage;
pub mod common_writers;
pub mod copy_prompt;
pub mod core_ir;
pub mod country_setup;
pub mod detect_path;
pub mod diplomacy;
pub mod documentation;
pub mod edit_context;
pub mod error_log;
pub mod event_cards;
pub mod feature_cards;
#[cfg(feature = "excel")]
pub mod focus_excel;
pub mod focus_layout;
pub mod game_index;
pub mod game_index_cache;
pub mod gfx_audit;
pub mod gfx_manifest;
pub mod gui_layout_audit;
mod heap;
pub mod history_plan;
pub mod history_scenario;
pub mod history_systems;
pub mod hoi4yaml;
pub mod icons;
pub mod ideation;
pub mod ideology;
pub mod import_ir;
pub mod io_util;
pub mod json;
pub mod knowledge;
pub mod large_mod;
pub mod layered_sources;
pub mod loc_audit;
pub mod localisation_glossary;
pub mod localisation_tokens;
pub mod localisation_translate;
pub mod logic_audit;
pub mod map_data;
pub mod mod_index;
pub mod mod_scan;
pub mod overall_core;
pub mod parallel_work;
pub mod parent_mod;
pub mod phase;
mod prelude;
pub mod reference_table;
pub mod route;
pub mod runtime_gate;
pub mod runtime_session;
pub mod safety;
pub mod scaffold;
pub mod scan;
pub mod scope_contract;
pub mod scope_systems;
pub mod snapshot;
pub mod source;
pub mod stale_plan;
pub mod system_packs;
pub mod text_alignment;
pub mod transaction;
pub mod ui_cosmetic;
pub mod unit_taxonomy;
pub mod util;
pub mod validate;
pub mod workflow;
pub mod writer_readiness;

pub use ai_behavior::*;
pub use ambiguity::*;
pub use author_compiler::*;
pub use author_ir::*;
pub use cards::*;
pub use character::*;
pub use clausewitz::*;
pub use clausewitz_ast::*;
pub use clausewitz_library::*;
pub use clausewitz_script::*;
pub use clausewitz_syntax::*;
pub use common_coverage::*;
pub use common_writers::*;
pub use copy_prompt::*;
pub use core_ir::*;
pub use country_setup::*;
pub use detect_path::*;
pub use diplomacy::*;
pub use documentation::*;
pub use edit_context::json_string_array_field;
pub use edit_context::*;
pub use error_log::*;
pub use event_cards::*;
pub use feature_cards::*;
#[cfg(feature = "excel")]
pub use focus_excel::*;
pub use focus_layout::*;
pub use game_index::*;
pub use game_index_cache::*;
pub use gfx_audit::*;
pub use gfx_manifest::*;
pub use gui_layout_audit::*;
pub use history_plan::*;
pub use history_scenario::*;
pub use history_systems::*;
pub use hoi4yaml::*;
pub use icons::*;
pub use ideation::*;
pub use ideology::*;
pub use import_ir::*;
pub use io_util::*;
pub use json::*;
pub use knowledge::*;
pub use large_mod::{
    author_work_package_table_records, diff_work_package_allowed_files,
    event_cards_from_user_request, gui_one_shot_delivery_decision_json,
    gui_one_shot_invalid_required_sidecars, gui_one_shot_required_sidecar_audit_json,
    gui_one_shot_runtime_mount_entry_audit_json, gui_one_shot_unknown_symbol_safety_summary_json,
    normalise_single_work_package_request_text, parse_git_porcelain_z_changed_paths,
    parse_large_mod_blueprint, plan_large_mod_blueprint,
    production_changed_paths_from_author_report, read_changed_paths_file, report_json_needs_review,
    snapshot_work_package_allowed_files, split_author_work_package_table_row,
    status_json_shape_error, work_package_ingest_lane_warnings,
    work_package_localisation_placeholder_preflight_json, write_work_package_run_changed_file,
    BlueprintItem, LargeModBlueprint, WorkPackage, WorkPackageRunFileSnapshot, WorkPackageRunStep,
};
pub use layered_sources::*;
pub use loc_audit::*;
pub use localisation_glossary::*;
pub use localisation_tokens::*;
pub use localisation_translate::*;
pub use logic_audit::*;
pub use map_data::*;
pub use mod_index::*;
pub use mod_scan::*;
pub use overall_core::*;
pub use parallel_work::*;
pub use parent_mod::*;
pub use phase::*;
pub(crate) use prelude::*;
pub use reference_table::*;
pub use route::*;
pub use runtime_gate::*;
pub use runtime_session::*;
pub use safety::*;
pub use scaffold::*;
pub use scan::*;
pub use scope_contract::*;
pub use scope_systems::*;
pub use snapshot::*;
pub use source::*;
pub use stale_plan::*;
pub use system_packs::*;
pub use text_alignment::*;
pub use transaction::*;
pub use ui_cosmetic::*;
pub use unit_taxonomy::*;
pub use util::*;
pub use validate::*;
pub use workflow::*;
pub use writer_readiness::*;

#[cfg(test)]
mod overlay_tests;

#[cfg(test)]
mod embedding_tests;
