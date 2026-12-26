use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn gui_runtime_runner_report_json(
    mod_root: &Path,
    game_root: &Path,
    runtime_session_plan: Option<&Path>,
    apply_report: Option<&Path>,
    runtime_launch_plan: Option<&Path>,
    error_log: &Path,
    baseline_output: &Path,
    screenshot_output: Option<&Path>,
    window_name: Option<&str>,
    extra_args: &[String],
    require_session_plan: bool,
    execute: bool,
) -> Result<String, String> {
    let session_text = read_optional_existing_report(runtime_session_plan)?;
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let launch_plan_text = if let Some(path) = runtime_launch_plan.filter(|path| path.is_file()) {
        read_utf8_lossy(path)?
    } else {
        gui_runtime_launch_plan_json(mod_root, game_root, apply_report, window_name)
    };
    let launch_plan_ready = status_json_string_field(&launch_plan_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_launch_plan.v1")
        && status_json_top_level_bool_field_has_value(&launch_plan_text, "launch_plan_ready", true);
    let hoi4_exe = status_json_string_field(&launch_plan_text, "hoi4_exe")
        .map(PathBuf::from)
        .unwrap_or_else(|| game_root.join("hoi4.exe"));
    let descriptor = status_json_string_field(&launch_plan_text, "descriptor")
        .map(PathBuf::from)
        .unwrap_or_else(|| mod_root.join("descriptor.mod"));
    let resolved_window_name = window_name
        .map(str::to_string)
        .or_else(|| {
            status_json_string_field(&launch_plan_text, "window_name")
                .filter(|value| !value.trim().is_empty())
        })
        .or_else(|| {
            status_json_string_field(&session_text, "window_name")
                .filter(|value| !value.trim().is_empty())
        });
    let mut command_args = vec![format!("-mod={}", descriptor.display())];
    command_args.extend(extra_args.iter().cloned());
    let launch_command = format!(
        "\"{}\" {}",
        hoi4_exe.display(),
        command_args
            .iter()
            .map(|arg| {
                if arg.contains(' ') {
                    format!("\"{arg}\"")
                } else {
                    arg.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    );
    let mut baseline_status = "not_copied_dry_run".to_string();
    let mut baseline_copied = false;
    if execute {
        if error_log.is_file() {
            if let Some(parent) = baseline_output.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::copy(error_log, baseline_output).map_err(|e| {
                format!(
                    "copy {} to {}: {e}",
                    error_log.display(),
                    baseline_output.display()
                )
            })?;
            baseline_status = "copied".to_string();
            baseline_copied = true;
        } else {
            baseline_status = "source_missing".to_string();
        }
    }
    let mut process_started = false;
    let mut process_id = None;
    let mut launch_error = None;
    if execute && launch_plan_ready {
        match Command::new(&hoi4_exe).args(&command_args).spawn() {
            Ok(child) => {
                process_id = Some(child.id());
                process_started = true;
            }
            Err(error) => {
                launch_error = Some(error.to_string());
            }
        }
    }
    let runner_ready = session_plan_ready && launch_plan_ready && (!execute || process_started);
    let status = if runner_ready && execute {
        "launched"
    } else if runner_ready {
        "ready_dry_run"
    } else if !session_plan_ready {
        "blocked_until_session_plan_ready"
    } else if !launch_plan_ready {
        "blocked_until_launch_plan_ready"
    } else {
        "launch_failed"
    };
    let next_commands = vec![
        format!(
            "hoi4skill gui-error-regression --mod-root {} --input {} --baseline {} --require-passed --output .hoi4skill/gui_error_regression.json",
            mod_root.display(),
            error_log.display(),
            baseline_output.display(),
        ),
        format!(
            "hoi4skill gui-visual-smoke --mod-root {} --game-root {} --apply-report {} --window-name {} --window-opened --screenshot {} --resolution 1920x1080 --ui-scale 1.0 --text-fit-ok --click-evidence <button/log evidence> --require-passed --output .hoi4skill/gui_visual_smoke.json",
            mod_root.display(),
            game_root.display(),
            apply_report
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
            resolved_window_name
                .as_deref()
                .unwrap_or("<generated window>"),
            screenshot_output
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<screenshot.png>".to_string()),
        ),
        format!(
            "hoi4skill gui-game-smoke-report --mod-root {} --apply-report {} --runtime-launch-plan {} --gui-error-regression .hoi4skill/gui_error_regression.json --gui-visual-smoke .hoi4skill/gui_visual_smoke.json --game-launched --mod-enabled --window-opened --screenshot {} --text-fit-ok --click-evidence <button/log evidence> --require-launch-plan --require-passed --output .hoi4skill/gui_game_smoke.json",
            mod_root.display(),
            apply_report
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<apply_gui_intent.json>".to_string()),
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| ".hoi4skill/gui_runtime_launch_plan.json".to_string()),
            screenshot_output
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "<screenshot.png>".to_string()),
        ),
    ];
    let objective = [
        gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, runner consumes a ready runtime session plan before launch.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "runtime_launch_plan",
            "Runtime launch plan is ready before the runner starts HOI4.",
            launch_plan_ready,
            "gui_runtime_launch_plan.launch_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "baseline_error_log",
            "When executing, the pre-run error.log baseline is captured if it exists.",
            !execute || baseline_copied || !error_log.is_file(),
            "baseline_output",
        ),
        gui_request_acceptance_item_json(
            "process_start",
            "When executing, HOI4 process start is reported with pid or launch_error.",
            !execute || process_started,
            "process_started + process_id",
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"runner_ready\": {},\n  \"require_session_plan\": {},\n  \"session_plan_ready\": {},\n  \"executed\": {},\n  \"process_started\": {},\n  \"process_id\": {},\n  \"launch_error\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"runtime_session_plan\": {},\n  \"apply_report\": {},\n  \"runtime_launch_plan\": {},\n  \"launch_plan_ready\": {},\n  \"hoi4_exe\": {},\n  \"descriptor\": {},\n  \"window_name\": {},\n  \"launch_command\": {},\n  \"launch_args\": {},\n  \"error_log\": {},\n  \"baseline_output\": {},\n  \"baseline_status\": {},\n  \"screenshot_output\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(runner_ready),
        json_bool(runner_ready),
        json_bool(require_session_plan),
        json_bool(session_plan_ready),
        json_bool(execute),
        json_bool(process_started),
        process_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_optional_str(launch_error.as_deref()),
        json_str(&mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_optional_str(apply_report.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(
            runtime_launch_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_bool(launch_plan_ready),
        json_str(&hoi4_exe.display().to_string()),
        json_str(&descriptor.display().to_string()),
        json_optional_str(resolved_window_name.as_deref()),
        json_str(&launch_command),
        json_array(&command_args),
        json_str(&error_log.display().to_string()),
        json_str(&baseline_output.display().to_string()),
        json_str(&baseline_status),
        json_optional_str(screenshot_output.map(|path| path.display().to_string()).as_deref()),
        objective.join(",\n"),
        json_array(&next_commands),
        json_array(&[
            "The runner report is launch evidence only; it is not visual or game-smoke acceptance.".to_string(),
            "Do not claim playable GUI until gui-game-smoke-report and gui-playability-gate pass.".to_string(),
            "Use --execute only when the user intentionally wants HOI4 to start.".to_string(),
        ]),
    ))
}

pub(super) fn probe_windows_process_list_json(
    process_name: &str,
    window_name: Option<&str>,
) -> Result<String, String> {
    let process_s = process_name.replace('\'', "''");
    let window_s = window_name.unwrap_or("").replace('\'', "''");
    let script = format!(
        "$processName='{process_s}'; $windowName='{window_s}'; \
$items=Get-Process | Where-Object {{ $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle }} | \
Where-Object {{ ($processName -eq '' -or $_.ProcessName -like \"*$processName*\") -or ($windowName -ne '' -and $_.MainWindowTitle -like \"*$windowName*\") }} | \
Select-Object @{{Name='process_id';Expression={{$_.Id}}}},@{{Name='process_name';Expression={{$_.ProcessName}}}},@{{Name='window_title';Expression={{$_.MainWindowTitle}}}},@{{Name='hwnd';Expression={{[int64]$_.MainWindowHandle}}}}; \
if ($items) {{ $items | ConvertTo-Json -Compress }} else {{ '[]' }}"
    );
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .output()
        .map_err(|e| format!("start powershell window probe: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(format!(
            "powershell window probe exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub(super) fn gui_runtime_click_plan_report_json(
    mod_root: &Path,
    layout_probe: &Path,
    runtime_session_plan: Option<&Path>,
    target_widget: Option<&str>,
    after_log: Option<&Path>,
    after_screenshot: Option<&Path>,
    capture_after_screenshot: bool,
    require_session_plan: bool,
    execute: bool,
) -> Result<String, String> {
    let session_text = read_optional_existing_report(runtime_session_plan)?;
    let session_plan_ready = !require_session_plan
        || (!session_text.is_empty()
            && status_json_string_field(&session_text, "schema").as_deref()
                == Some("hoi4skill.gui_runtime_session_plan.v1")
            && status_json_top_level_bool_field_has_value(
                &session_text,
                "session_plan_ready",
                true,
            ));
    let layout_text = read_utf8_lossy(layout_probe)?;
    let layout_ready = status_json_string_field(&layout_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_layout_probe.v1")
        && status_json_top_level_bool_field_has_value(&layout_text, "layout_probe_ready", true);
    let resolved_target_widget = target_widget
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| status_json_string_field(&session_text, "click_target"));
    let target = json_objects_in_array_field(&layout_text, "click_targets")
        .into_iter()
        .find(|object| {
            status_json_string_field(object, "name").as_deref() == resolved_target_widget.as_deref()
        });
    let click_x = target
        .as_deref()
        .and_then(|object| status_json_i64_field(object, "click_x"));
    let click_y = target
        .as_deref()
        .and_then(|object| status_json_i64_field(object, "click_y"));
    let target_found = target.is_some();
    let coordinate_ready = click_x.is_some() && click_y.is_some();
    let mut execute_error = None;
    let mut after_screenshot_error = None;
    let mut executed = false;
    let post_click_evidence_planned = after_log.is_some() || after_screenshot.is_some();
    if execute && layout_ready && coordinate_ready {
        if let (Some(x), Some(y)) = (click_x, click_y) {
            match execute_windows_mouse_click(x, y) {
                Ok(()) => {
                    executed = true;
                    if capture_after_screenshot {
                        if let Some(path) = after_screenshot {
                            after_screenshot_error = capture_primary_screen_to_png(path).err();
                        }
                    }
                }
                Err(error) => execute_error = Some(error),
            }
        }
    }
    if execute && after_screenshot_error.is_some() {
        executed = false;
    }
    let target_named = resolved_target_widget
        .as_deref()
        .is_some_and(|value| !gui_intent_identifier_unsafe(value));
    let click_plan_ready = session_plan_ready
        && layout_ready
        && target_named
        && target_found
        && coordinate_ready
        && (!execute || executed && post_click_evidence_planned);
    let status = if click_plan_ready && execute {
        "click_executed"
    } else if click_plan_ready {
        "click_plan_ready"
    } else if !session_plan_ready {
        "blocked_session_plan_not_ready"
    } else if !layout_ready {
        "blocked_layout_probe_not_ready"
    } else if !target_named || !target_found {
        "blocked_target_widget_missing"
    } else {
        "blocked_target_coordinate_missing"
    };
    let mut blockers = Vec::new();
    if !layout_ready {
        blockers.push("layout_probe_ready=false".to_string());
    }
    if !session_plan_ready {
        blockers.push("gui_runtime_session_plan.session_plan_ready=true".to_string());
    }
    if !target_named {
        blockers.push("target_widget_required_for_click_plan".to_string());
    }
    if !target_found {
        blockers.push(format!(
            "target_widget_missing:{}",
            resolved_target_widget.as_deref().unwrap_or("<missing>")
        ));
    }
    if !coordinate_ready {
        blockers.push(format!(
            "target_widget_missing_click_coordinate:{}",
            resolved_target_widget.as_deref().unwrap_or("<missing>")
        ));
    }
    if let Some(error) = &execute_error {
        blockers.push(format!("click_execute_failed:{error}"));
    }
    if execute && !post_click_evidence_planned {
        blockers.push("post_click_evidence_destination_missing".to_string());
    }
    if let Some(error) = &after_screenshot_error {
        blockers.push(format!("post_click_screenshot_capture_failed:{error}"));
    }
    let objective = [gui_request_acceptance_item_json(
            "runtime_session_plan",
            "When requested, click planning is tied to a ready runtime session plan.",
            session_plan_ready,
            "gui_runtime_session_plan.session_plan_ready",
        ),
        gui_request_acceptance_item_json(
            "layout_probe",
            "Layout probe is ready before click planning.",
            layout_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "target_widget",
            "Target widget is present in click_targets.",
            target_named && target_found,
            "click_targets.name",
        ),
        gui_request_acceptance_item_json(
            "click_coordinate",
            "Target widget has computed center click coordinates.",
            coordinate_ready,
            "click_x + click_y",
        ),
        gui_request_acceptance_item_json(
            "execute_status",
            "If execution was requested, Windows click command completed.",
            !execute || executed,
            "execute + executed",
        ),
        gui_request_acceptance_item_json(
            "post_click_evidence_contract",
            "Executed clicks declare where post-click log or screenshot evidence will be collected.",
            !execute || post_click_evidence_planned,
            "after_log or after_screenshot",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_click_plan.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"click_plan_ready\": {},\n  \"require_session_plan\": {},\n  \"session_plan_ready\": {},\n  \"executed\": {},\n  \"execute_error\": {},\n  \"post_click_evidence_planned\": {},\n  \"after_log\": {},\n  \"after_screenshot\": {},\n  \"capture_after_screenshot\": {},\n  \"after_screenshot_capture_error\": {},\n  \"mod_root\": {},\n  \"runtime_session_plan\": {},\n  \"layout_probe\": {},\n  \"target_widget\": {},\n  \"target_found\": {},\n  \"coordinate_ready\": {},\n  \"click_x\": {},\n  \"click_y\": {},\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(click_plan_ready),
        json_bool(click_plan_ready),
        json_bool(require_session_plan),
        json_bool(session_plan_ready),
        json_bool(executed),
        json_optional_str(execute_error.as_deref()),
        json_bool(post_click_evidence_planned),
        json_optional_str(after_log.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(after_screenshot.map(|path| path.display().to_string()).as_deref()),
        json_bool(capture_after_screenshot),
        json_optional_str(after_screenshot_error.as_deref()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(
            runtime_session_plan
                .map(|path| path.display().to_string())
                .as_deref()
        ),
        json_str(&layout_probe.display().to_string()),
        json_optional_str(resolved_target_widget.as_deref()),
        json_bool(target_found),
        json_bool(coordinate_ready),
        click_x
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        click_y
            .map(|value| value.to_string())
            .unwrap_or_else(|| "null".to_string()),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not execute clicks unless layout_probe_ready=true and the target widget has a computed center point.".to_string(),
            "Use dry-run click plans by default; --execute is reserved for intentional local playtest automation.".to_string(),
            "After executing, rerun gui-runtime-click-probe with post-click logs before accepting runtime evidence.".to_string(),
        ]),
    ))
}

pub(super) fn gui_runtime_pixel_probe_report_json(
    mod_root: &Path,
    screenshot: &Path,
    layout_probe: &Path,
    target_widgets: &[String],
    min_opaque_ratio: f64,
    min_color_range: u8,
) -> Result<String, String> {
    let layout_text = read_utf8_lossy(layout_probe)?;
    let layout_ready = status_json_string_field(&layout_text, "schema").as_deref()
        == Some("hoi4skill.gui_runtime_layout_probe.v1")
        && status_json_top_level_bool_field_has_value(&layout_text, "layout_probe_ready", true);
    let mut targets = gui_pixel_targets_from_layout_probe(&layout_text, target_widgets);
    targets.sort_by(|left, right| left.name.cmp(&right.name));
    targets.dedup_by(|left, right| left.name == right.name);
    let screenshot_exists = screenshot.is_file();
    let decoded = if screenshot_exists {
        decode_gui_runtime_png(screenshot).ok()
    } else {
        None
    };
    let decode_ready = decoded.is_some();
    let region_probes = decoded
        .as_ref()
        .map(|image| {
            targets
                .iter()
                .map(|target| {
                    gui_pixel_probe_region(image, target.clone(), min_opaque_ratio, min_color_range)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let target_ready = !targets.is_empty();
    let regions_ready = target_ready && region_probes.iter().all(|probe| probe.ready);
    let pixel_probe_ready = layout_ready && screenshot_exists && decode_ready && regions_ready;
    let mut blockers = Vec::new();
    if !layout_ready {
        blockers.push("layout_probe_ready=false".to_string());
    }
    if !screenshot_exists {
        blockers.push("screenshot_missing".to_string());
    }
    if screenshot_exists && !decode_ready {
        blockers.push("screenshot_png_decode_failed".to_string());
    }
    if !target_ready {
        blockers.push("pixel_probe_target_missing".to_string());
    }
    for probe in &region_probes {
        blockers.extend(probe.blockers.iter().cloned());
    }
    blockers.sort();
    blockers.dedup();
    let status = if pixel_probe_ready {
        "pixel_probe_ready"
    } else if !layout_ready {
        "blocked_layout_probe_not_ready"
    } else if !screenshot_exists {
        "blocked_missing_screenshot"
    } else if !decode_ready {
        "blocked_screenshot_decode_failed"
    } else if !target_ready {
        "blocked_missing_pixel_targets"
    } else {
        "blocked_target_pixels_not_visible"
    };
    let objective = [gui_request_acceptance_item_json(
            "layout_probe",
            "Layout probe is ready before pixel probing.",
            layout_ready,
            "gui_runtime_layout_probe.layout_probe_ready",
        ),
        gui_request_acceptance_item_json(
            "screenshot_decode",
            "Runtime screenshot is a readable PNG image.",
            screenshot_exists && decode_ready,
            "screenshot png decode",
        ),
        gui_request_acceptance_item_json(
            "target_regions",
            "At least one target widget rectangle is available for pixel probing.",
            target_ready,
            "layout_probe.click_targets",
        ),
        gui_request_acceptance_item_json(
            "visible_pixels",
            "Every target region is inside the screenshot and has non-empty/non-flat pixel evidence.",
            regions_ready,
            "region opaque ratio + color range",
        )];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.gui_runtime_pixel_probe.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"pixel_probe_ready\": {},\n  \"mod_root\": {},\n  \"screenshot\": {},\n  \"layout_probe\": {},\n  \"layout_probe_ready\": {},\n  \"screenshot_exists\": {},\n  \"decode_ready\": {},\n  \"image\": {},\n  \"target_widgets\": {},\n  \"min_opaque_ratio\": {},\n  \"min_color_range\": {},\n  \"regions\": [\n{}\n  ],\n  \"blockers\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(pixel_probe_ready),
        json_bool(pixel_probe_ready),
        json_str(&mod_root.display().to_string()),
        json_str(&screenshot.display().to_string()),
        json_str(&layout_probe.display().to_string()),
        json_bool(layout_ready),
        json_bool(screenshot_exists),
        json_bool(decode_ready),
        decoded
            .as_ref()
            .map(|image| format!(
                "{{\"format\": \"png\", \"width\": {}, \"height\": {}}}",
                image.width, image.height
            ))
            .unwrap_or_else(|| "null".to_string()),
        json_array(target_widgets),
        min_opaque_ratio,
        min_color_range,
        gui_pixel_region_probes_json(&region_probes),
        json_array(&blockers),
        objective.join(",\n"),
        json_array(&[
            "Do not claim pixel-level GUI visibility while pixel_probe_ready=false.".to_string(),
            "A target region outside the screenshot means the GUI is not correctly framed for runtime acceptance.".to_string(),
            "Flat or blank target regions need a new screenshot, corrected layout, or a visible widget style before passing.".to_string(),
        ]),
    ))
}

pub(super) fn decode_gui_runtime_png(path: &Path) -> Result<GuiDecodedPng, String> {
    let file = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let reader = std::io::BufReader::new(file);
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("decode png {}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("PNG output too large")?];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("read png frame {}: {e}", path.display()))?;
    let data = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in data.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for value in data {
                out.extend_from_slice(&[*value, *value, *value, 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in data.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Indexed => {
            return Err("indexed png was not expanded by decoder".to_string());
        }
    };
    Ok(GuiDecodedPng {
        width: info.width,
        height: info.height,
        rgba,
    })
}

pub(super) fn execute_windows_mouse_click(x: i64, y: i64) -> Result<(), String> {
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; \
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class M {{ [DllImport(\"user32.dll\")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, UIntPtr dwExtraInfo); }}'; \
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point({x},{y}); \
[M]::mouse_event(0x0002,0,0,0,[UIntPtr]::Zero); \
Start-Sleep -Milliseconds 60; \
[M]::mouse_event(0x0004,0,0,0,[UIntPtr]::Zero);"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell click: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("powershell click exited with {status}"))
    }
}

pub(super) fn parse_gui_f64_option(map: &ArgMap, key: &str, default: f64) -> Result<f64, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<f64>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn parse_gui_u8_option(map: &ArgMap, key: &str, default: u8) -> Result<u8, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<u8>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn parse_gui_u64_option(map: &ArgMap, key: &str, default: u64) -> Result<u64, String> {
    value(map, key)
        .map(|raw| {
            raw.parse::<u64>()
                .map_err(|_| format!("invalid --{key} `{raw}`"))
        })
        .unwrap_or(Ok(default))
}

pub(super) fn gui_runtime_min_screenshot_dimensions(
    map: &ArgMap,
    resolution: Option<&str>,
) -> Result<(u32, u32), String> {
    let default = resolution.and_then(parse_gui_resolution).unwrap_or((1, 1));
    let width = value(map, "min-screenshot-width")
        .or_else(|| value(map, "min-width"))
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --min-screenshot-width `{raw}`"))
        })
        .unwrap_or(Ok(default.0))?;
    let height = value(map, "min-screenshot-height")
        .or_else(|| value(map, "min-height"))
        .map(|raw| {
            raw.parse::<u32>()
                .map_err(|_| format!("invalid --min-screenshot-height `{raw}`"))
        })
        .unwrap_or(Ok(default.1))?;
    Ok((width, height))
}

pub(super) fn capture_primary_screen_to_png(output: &Path) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let output_s = output.display().to_string().replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
$bounds=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \
$bmp=New-Object System.Drawing.Bitmap $bounds.Width,$bounds.Height; \
$graphics=[System.Drawing.Graphics]::FromImage($bmp); \
$graphics.CopyFromScreen($bounds.Location,[System.Drawing.Point]::Empty,$bounds.Size); \
$bmp.Save('{output_s}',[System.Drawing.Imaging.ImageFormat]::Png); \
$graphics.Dispose(); $bmp.Dispose();"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell screenshot capture: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "powershell screenshot capture exited with {status}"
        ))
    }
}

pub(super) fn capture_window_to_png(
    output: &Path,
    window_name: Option<&str>,
    process_name: &str,
) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let output_s = output.display().to_string().replace('\'', "''");
    let window_s = window_name.unwrap_or("").replace('\'', "''");
    let process_s = process_name.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Drawing; \
Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public struct RECT {{ public int Left; public int Top; public int Right; public int Bottom; }} public class User32 {{ [DllImport(\"user32.dll\")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect); }}'; \
$windowName='{window_s}'; $processName='{process_s}'; \
$proc=Get-Process | Where-Object {{ $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -and (($windowName -ne '' -and $_.MainWindowTitle -like \"*$windowName*\") -or ($processName -ne '' -and $_.ProcessName -like \"*$processName*\")) }} | Select-Object -First 1; \
if (-not $proc) {{ throw 'No matching window for capture' }}; \
$rect=New-Object RECT; [void][User32]::GetWindowRect([IntPtr]$proc.MainWindowHandle,[ref]$rect); \
$w=$rect.Right-$rect.Left; $h=$rect.Bottom-$rect.Top; if ($w -le 0 -or $h -le 0) {{ throw 'Invalid window bounds' }}; \
$bmp=New-Object System.Drawing.Bitmap $w,$h; \
$graphics=[System.Drawing.Graphics]::FromImage($bmp); \
$graphics.CopyFromScreen($rect.Left,$rect.Top,0,0,$bmp.Size); \
$bmp.Save('{output_s}',[System.Drawing.Imaging.ImageFormat]::Png); \
$graphics.Dispose(); $bmp.Dispose();"
    );
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .status()
        .map_err(|e| format!("start powershell window screenshot capture: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "powershell window screenshot capture exited with {status}"
        ))
    }
}

pub(super) fn gui_runtime_one_shot_report_path(
    map: &ArgMap,
    output_dir: &Path,
    keys: &[&str],
    default_relative: &str,
) -> Result<PathBuf, String> {
    for key in keys {
        if let Some(value) = value(map, key) {
            return normalize_path(value).map_err(String::from);
        }
    }
    Ok(output_dir.join(default_relative))
}

pub(super) fn gui_runtime_one_shot_workflow_paths(
    map: &ArgMap,
) -> Result<Option<(PathBuf, PathBuf)>, String> {
    if let Some(path) = value(map, "workflow-report")
        .or_else(|| value(map, "gui-workflow-report"))
        .or_else(|| value(map, "request-workflow-report"))
    {
        let workflow_report = normalize_path(path)?;
        let workflow_dir = value(map, "workflow-dir")
            .or_else(|| value(map, "gui-workflow-dir"))
            .map(normalize_path)
            .transpose()?
            .unwrap_or_else(|| {
                workflow_report
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("."))
            });
        return Ok(Some((workflow_report, workflow_dir)));
    }
    if let Some(dir) = value(map, "workflow-dir").or_else(|| value(map, "gui-workflow-dir")) {
        let workflow_dir = normalize_path(dir)?;
        return Ok(Some((
            workflow_dir.join("gui_request_workflow.json"),
            workflow_dir,
        )));
    }
    Ok(None)
}
