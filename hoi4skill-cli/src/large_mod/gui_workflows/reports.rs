//! Ordered v1 gui workflows reports.
use super::GuiAcceptanceItem;
use super::GuiPixelRegionProbe;

#[derive(serde::Serialize)]
pub(super) struct GuiRuntimeRunner<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub ok: bool,
    pub runner_ready: bool,
    pub require_session_plan: bool,
    pub session_plan_ready: bool,
    pub executed: bool,
    pub process_started: bool,
    pub process_id: Option<u32>,
    pub launch_error: Option<&'a str>,
    pub mod_root: &'a str,
    pub game_root: &'a str,
    pub runtime_session_plan: Option<&'a str>,
    pub apply_report: Option<&'a str>,
    pub runtime_launch_plan: Option<&'a str>,
    pub launch_plan_ready: bool,
    pub hoi4_exe: &'a str,
    pub descriptor: &'a str,
    pub window_name: Option<&'a str>,
    pub launch_command: &'a str,
    pub launch_args: &'a [String],
    pub error_log: &'a str,
    pub baseline_output: &'a str,
    pub baseline_status: &'a str,
    pub screenshot_output: Option<&'a str>,
    pub objective_acceptance: &'a [GuiAcceptanceItem<'a>],
    pub next_commands: &'a [String],
    pub stop_conditions: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct GuiRuntimeClickPlan<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub ok: bool,
    pub click_plan_ready: bool,
    pub require_session_plan: bool,
    pub session_plan_ready: bool,
    pub executed: bool,
    pub execute_error: Option<&'a str>,
    pub post_click_evidence_planned: bool,
    pub after_log: Option<&'a str>,
    pub after_screenshot: Option<&'a str>,
    pub capture_after_screenshot: bool,
    pub after_screenshot_capture_error: Option<&'a str>,
    pub mod_root: &'a str,
    pub runtime_session_plan: Option<&'a str>,
    pub layout_probe: &'a str,
    pub target_widget: Option<&'a str>,
    pub target_found: bool,
    pub coordinate_ready: bool,
    pub click_x: Option<i64>,
    pub click_y: Option<i64>,
    pub blockers: &'a [String],
    pub objective_acceptance: &'a [GuiAcceptanceItem<'a>],
    pub stop_conditions: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct GuiRuntimePixelProbe<'a> {
    pub schema: &'static str,
    pub status: &'a str,
    pub ok: bool,
    pub pixel_probe_ready: bool,
    pub mod_root: &'a str,
    pub screenshot: &'a str,
    pub layout_probe: &'a str,
    pub layout_probe_ready: bool,
    pub screenshot_exists: bool,
    pub decode_ready: bool,
    pub image: Option<ImageDimensions>,
    pub target_widgets: &'a [String],
    pub min_opaque_ratio: f64,
    pub min_color_range: u8,
    pub regions: &'a [GuiPixelRegionProbe],
    pub blockers: &'a [String],
    pub objective_acceptance: &'a [GuiAcceptanceItem<'a>],
    pub stop_conditions: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct ImageDimensions {
    pub format: &'static str,
    pub width: u32,
    pub height: u32,
}
