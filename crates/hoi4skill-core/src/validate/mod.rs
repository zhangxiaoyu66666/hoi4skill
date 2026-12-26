//! Static and semantic checks. Both disk and virtual inputs use the same inventory pass.
use crate::*;

mod view;
use view::*;
mod driver;
pub use driver::*;
mod reference_sites;
use reference_sites::*;
mod inventory;
pub(crate) use inventory::FileId;
use inventory::*;
mod references;
#[cfg(feature = "cli-workflows")]
pub use references::report_picture_refs;
use references::*;
mod index_checks;
#[cfg(feature = "cli-workflows")]
pub use index_checks::clone_game_index_for_validation;
use index_checks::*;
mod site;
use site::*;
mod messages;
pub use messages::Messages;
mod classification;
use classification::*;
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
mod textures;
use textures::*;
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
mod fused;
