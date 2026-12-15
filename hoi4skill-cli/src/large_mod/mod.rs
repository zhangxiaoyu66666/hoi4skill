//! Large-mod production planning and validation commands.
//!
//! Split by domain into cohesive submodules while preserving `crate::large_mod::*` symbols.

#[allow(unused_imports)]
use crate::*;
#[allow(unused_imports)]
use std::process::Command;
#[allow(unused_imports)]
use std::thread;
#[allow(unused_imports)]
use std::time::{Duration, Instant};

mod blueprint_packages;
mod gates_json_status;
mod gui_runtime_probes;
mod gui_style_intent;
mod gui_workflows;
mod smoke_audits;
mod work_package_ops;

#[allow(unused_imports)]
pub(crate) use blueprint_packages::*;
#[allow(unused_imports)]
pub(crate) use gates_json_status::*;
#[allow(unused_imports)]
pub(crate) use gui_runtime_probes::*;
#[allow(unused_imports)]
pub(crate) use gui_style_intent::*;
#[allow(unused_imports)]
pub(crate) use gui_workflows::*;
#[allow(unused_imports)]
pub(crate) use smoke_audits::*;
#[allow(unused_imports)]
pub(crate) use work_package_ops::*;
