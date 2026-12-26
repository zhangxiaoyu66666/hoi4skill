//! Large-mod production planning and validation commands.
//!
//! Split by domain into cohesive submodules while preserving `crate::large_mod::*` symbols.

#[allow(unused_imports)]
use crate::*;
use std::borrow::Cow;
#[allow(unused_imports)]
use std::process::Command;
#[allow(unused_imports)]
use std::thread;
#[allow(unused_imports)]
use std::time::{Duration, Instant};

pub(crate) use hoi4skill_core::large_mod::*;

mod blueprint_packages;
mod gates_json_status;
mod gui_runtime_probes;
mod gui_style_intent;
mod gui_workflows;
mod smoke_audits;
mod work_package_ops;

pub(crate) use blueprint_packages::*;
pub(crate) use gates_json_status::*;
pub(crate) use gui_runtime_probes::*;
pub(crate) use gui_style_intent::*;
use gui_workflows::*;
use smoke_audits::*;
pub(crate) use work_package_ops::*;

// Many workflow reports accept borrowed v1 messages. Reuse analysis text and
// keep the structured error available to the caller until the report is built.
fn report_message(error: &EngineError) -> Cow<'_, str> {
    match error {
        EngineError::Analysis(message) => Cow::Borrowed(message),
        other => Cow::Owned(other.to_string()),
    }
}

fn stage_error<T>(result: &EngineResult<T>) -> Option<Cow<'_, str>> {
    result.as_ref().err().map(report_message)
}
