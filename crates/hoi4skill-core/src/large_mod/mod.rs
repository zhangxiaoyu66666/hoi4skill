//! Large-mod production planning and validation commands.
//!
//! Split by domain into cohesive submodules while preserving `crate::large_mod::*` symbols.

use crate::*;
use std::time::Instant;

pub use smoke_audits::command_path_arg;
mod author_reports;
pub use author_reports::*;
pub mod blueprint_packages;
pub mod gates_json_status;
pub mod gui_runtime_probes;
pub mod gui_style_intent;
pub mod gui_workflows;
mod repair_queries;
mod report_inventory;
pub use repair_queries::*;
pub use report_inventory::*;
pub mod smoke_audits;
pub mod work_package_ops;

pub use blueprint_packages::*;
pub use gates_json_status::*;
pub use gui_runtime_probes::*;
pub use gui_style_intent::*;
pub use gui_workflows::*;
pub use smoke_audits::*;
pub use work_package_ops::*;
