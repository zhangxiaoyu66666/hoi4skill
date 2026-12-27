#[allow(unused_imports)]
use crate::*;

mod command_errors;
#[path = "../../../crates/hoi4skill-core/tests/support/dds.rs"]
mod dds;
mod modern_optimizations;
mod modifier_definitions;
mod part_01;
mod part_02;
mod part_03;
mod part_04;
mod part_05;
mod part_06;
mod report_contracts;
mod report_inputs;

fn fixture_report(value: serde_json::Value) -> String {
    json::report_json(&value) + "\n"
}

#[allow(unused_imports)]
pub(super) use part_01::*;
#[allow(unused_imports)]
pub(super) use part_02::*;
#[allow(unused_imports)]
pub(super) use part_03::*;
#[allow(unused_imports)]
pub(super) use part_04::*;
#[allow(unused_imports)]
pub(super) use part_05::*;
#[allow(unused_imports)]
pub(super) use part_06::*;
