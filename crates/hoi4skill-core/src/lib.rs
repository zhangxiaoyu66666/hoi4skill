#![doc = include_str!("../README.md")]
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod heap;
pub mod patch;
pub use patch::{FileEdit, PatchSet};
mod prelude;
pub(crate) use prelude::*;
pub mod author_compiler;
pub mod author_ir;
pub mod cards;
pub mod clausewitz;
pub mod clausewitz_ast;
pub mod clausewitz_library;
pub mod clausewitz_script;
pub mod clausewitz_syntax;
pub mod copy_prompt;
pub mod detect_path;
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
pub mod hoi4yaml;
pub mod icons;
pub mod import_ir;
pub mod io_util;
pub mod json;
pub mod knowledge;
pub mod layered_sources;
pub mod loc_audit;
pub mod localisation_glossary;
pub mod localisation_tokens;
pub mod localisation_translate;
pub mod logic_audit;
pub mod mod_index;
pub mod mod_scan;
pub mod parallel_work;
pub mod reference_table;
pub mod route;
mod runtime_gate;
pub mod scan;
mod snapshot;
mod source;
pub mod text_alignment;
pub mod util;
pub mod validate;
pub mod workflow;

// Only the named facades below are flattened into the embedding API.
#[cfg(not(feature = "cli-workflows"))]
pub(crate) use {
    cards::*, clausewitz::*, clausewitz_library::*, clausewitz_script::*, clausewitz_syntax::*,
    copy_prompt::*, detect_path::*, error_log::*, event_cards::*, feature_cards::*,
    focus_layout::*, game_index::*, game_index_cache::*, gfx_manifest::*, hoi4yaml::*, icons::*,
    import_ir::*, io_util::*, json::*, layered_sources::*, localisation_glossary::*,
    localisation_tokens::*, localisation_translate::*, mod_scan::*, parallel_work::*, scan::*,
    source::*, text_alignment::*, util::*, validate::*, workflow::*,
};

pub mod overlay {
    pub use crate::source::{
        CancelProbe, EngineError, EngineResult, FsSourceOverlay, MemorySourceOverlay, NeverCancel,
        SourceFile, SourceLayer, SourceOverlay,
    };
}
#[cfg(not(feature = "cli-workflows"))]
pub use overlay::*;

pub mod engine {
    pub use crate::author_compiler::{
        author_compiler_json, author_compiler_source_kind, author_compiler_source_locator,
        plan_author_input, AuthorCompilerInput, AuthorCompilerSourceItem,
    };
    pub use crate::event_cards::plan_event_cards;
    pub use crate::feature_cards::parse_feature_cards_overlay;
    pub use crate::feature_cards::plan_feature_cards;
    #[cfg(feature = "excel")]
    pub use crate::focus_excel::{
        focus_excel_layout_json, parse_focus_excel, read_spreadsheet_text, try_parse_focus_excel,
        try_read_spreadsheet_text,
    };
    pub use crate::focus_layout::plan_focus_layout;
    pub use crate::focus_layout::{parse_focus_layout_with_rewards, FocusLayout};
    pub use crate::game_index::{GameIndex, GameIndexProfile};
    pub use crate::import_ir::import_mod_ir_overlay;
    pub use crate::io_util::{extract_docx_document_text, read_utf8_lossy, try_read_utf8_lossy};
    pub use crate::knowledge::{
        knowledge_base_refresh_overlay, parse_previous_knowledge_signatures,
        render_knowledge_base_refresh_json, KnowledgeRoot,
    };
    pub use crate::mod_index::{build_mod_index_overlay, impact_overlay, ModIndex};
    pub use crate::route::event_chain_graph_overlay;
    pub use crate::snapshot::IndexSnapshot;
    pub use crate::workflow::focus_layout_json;
}
#[cfg(not(feature = "cli-workflows"))]
pub use engine::*;

pub mod validation {
    pub use crate::error_log::error_log_diagnostic_json;
    pub use crate::mod_scan::ModRootResolution;
    pub use crate::runtime_gate::{runtime_error_baseline, runtime_error_regression};
    pub use crate::validate::{
        validate_mod, validate_overlay, validation_message_mentions_changed,
        validation_report_json, Reporter, ValidationOptions, ValidationPurpose, ValidationReport,
    };
    pub use crate::validate::{Diagnostic, SourceSpan};
}
#[cfg(not(feature = "cli-workflows"))]
pub use validation::*;

pub mod audit {
    pub use crate::gfx_audit::{gfx_audit_json, gfx_audit_overlay, GfxAuditReport};
    pub use crate::loc_audit::{loc_audit_json, loc_audit_overlay, LocAuditReport};
    pub use crate::logic_audit::{audit_logic_overlay, logic_audit_json, LogicAuditReport};
}
#[cfg(not(feature = "cli-workflows"))]
pub use audit::*;

pub mod ir {
    pub use crate::author_ir::plan_authoring_ir;
    pub use crate::author_ir::{
        apply_authoring_ir_to_mod, authoring_ir_schema_json, validate_authoring_ir_in_memory,
        AuthoringIr, AuthoringIrApplyReport, ClausewitzStmt, DynamicEntryIr, DynamicModifierIr,
        LocalisedTextIr, OnActionIr, OpinionModifierIr, ScriptedLocalisationIr,
    };
}
#[cfg(not(feature = "cli-workflows"))]
pub use ir::*;

// CLI compatibility surface, excluded from embedded builds.
#[cfg(feature = "cli-workflows")]
mod ai_behavior;
#[cfg(feature = "cli-workflows")]
mod ambiguity;
#[cfg(feature = "cli-workflows")]
mod character;
#[cfg(feature = "cli-workflows")]
mod common_coverage;
#[cfg(feature = "cli-workflows")]
mod common_writers;
#[cfg(feature = "cli-workflows")]
mod core_ir;
#[cfg(feature = "cli-workflows")]
mod country_resolution;
#[cfg(feature = "cli-workflows")]
mod country_setup;
#[cfg(feature = "cli-workflows")]
mod diplomacy;
#[cfg(feature = "cli-workflows")]
mod documentation;
#[cfg(feature = "cli-workflows")]
mod edit_context;
#[cfg(feature = "cli-workflows")]
mod gui_layout_audit;
#[cfg(feature = "cli-workflows")]
mod history_plan;
#[cfg(feature = "cli-workflows")]
mod history_scenario;
#[cfg(feature = "cli-workflows")]
mod history_systems;
#[cfg(feature = "cli-workflows")]
mod ideation;
#[cfg(feature = "cli-workflows")]
mod ideology;
#[cfg(feature = "cli-workflows")]
pub mod large_mod;
#[cfg(feature = "cli-workflows")]
mod map_data;
#[cfg(feature = "cli-workflows")]
mod overall_core;
#[cfg(feature = "cli-workflows")]
mod parent_mod;
#[cfg(feature = "cli-workflows")]
mod phase;
#[cfg(feature = "cli-workflows")]
mod release_gate;
#[cfg(feature = "cli-workflows")]
mod run_workflow;
#[cfg(feature = "cli-workflows")]
mod runtime_session;
#[cfg(feature = "cli-workflows")]
mod safety;
#[cfg(feature = "cli-workflows")]
mod scaffold;
#[cfg(feature = "cli-workflows")]
mod scope_contract;
#[cfg(feature = "cli-workflows")]
mod scope_systems;
#[cfg(feature = "cli-workflows")]
mod stale_plan;
#[cfg(feature = "cli-workflows")]
mod system_packs;
#[cfg(feature = "cli-workflows")]
mod transaction;
#[cfg(feature = "cli-workflows")]
mod ui_cosmetic;
#[cfg(feature = "cli-workflows")]
mod unit_taxonomy;
#[cfg(feature = "cli-workflows")]
mod writer_readiness;
#[cfg(feature = "cli-workflows")]
#[cfg(feature = "excel")]
pub use focus_excel::*;
#[cfg(feature = "cli-workflows")]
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
#[cfg(feature = "cli-workflows")]
pub use {
    ai_behavior::*, ambiguity::*, author_compiler::*, author_ir::*, cards::*, character::*,
    clausewitz::*, clausewitz_ast::*, clausewitz_library::*, clausewitz_script::*,
    clausewitz_syntax::*, common_coverage::*, common_writers::*, copy_prompt::*, core_ir::*,
    country_resolution::*, country_setup::*, detect_path::*, diplomacy::*, documentation::*,
    edit_context::*, error_log::*, event_cards::*, feature_cards::*, focus_layout::*,
    game_index::*, game_index_cache::*, gfx_audit::*, gfx_manifest::*, gui_layout_audit::*,
    history_plan::*, history_scenario::*, history_systems::*, hoi4yaml::*, icons::*, ideation::*,
    ideology::*, import_ir::*, io_util::*, json::*, knowledge::*, layered_sources::*, loc_audit::*,
    localisation_glossary::*, localisation_tokens::*, localisation_translate::*, logic_audit::*,
    map_data::*, mod_index::*, mod_scan::*, overall_core::*, parallel_work::*, parent_mod::*,
    phase::*, reference_table::*, release_gate::*, route::*, run_workflow::*, runtime_gate::*,
    runtime_session::*, safety::*, scaffold::*, scan::*, scope_contract::*, scope_systems::*,
    snapshot::*, source::*, stale_plan::*, system_packs::*, text_alignment::*, transaction::*,
    ui_cosmetic::*, unit_taxonomy::*, util::*, validate::*, workflow::*, writer_readiness::*,
};
#[cfg(test)]
mod overlay_tests;

#[cfg(test)]
mod embedding_tests;
