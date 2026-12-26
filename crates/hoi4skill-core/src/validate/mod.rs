//! Static and semantic checks. Both disk and virtual inputs use the same inventory pass.
use crate::*;

mod driver;
pub use driver::*;
mod inventory;
use inventory::*;
mod references;
#[cfg(feature = "cli-workflows")]
pub use references::report_picture_refs;
use references::*;
mod index_checks;
pub use index_checks::*;
mod diagnostics;
pub use diagnostics::*;
mod report;
pub use report::*;
#[cfg(feature = "cli-workflows")]
mod repair_context;
#[cfg(feature = "cli-workflows")]
pub use repair_context::*;
#[cfg(feature = "cli-workflows")]
mod repair_rules;
#[cfg(feature = "cli-workflows")]
use repair_rules::*;
mod localisation;
pub use localisation::*;
mod script;
pub use script::*;
mod gfx;
pub use gfx::*;
mod game_data;
pub use game_data::*;
mod symbols;
pub use symbols::*;
mod semantics;
pub use semantics::*;
mod fields;
pub use fields::*;
mod effects;
pub use effects::*;
mod triggers;
pub use triggers::*;

mod ast_checks;
