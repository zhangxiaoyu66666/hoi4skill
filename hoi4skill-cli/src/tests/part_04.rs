#[allow(unused_imports)]
use super::*;

#[test]
fn gui_runtime_smoke_executor_can_require_screenshot_delta() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-screenshot-delta");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let error_log = root.join("error.log");
    let screenshot = root.join("gui.png");
    let before_screenshot = root.join("before.png");
    let after_screenshot = root.join("after.png");
    let output_dir = root.join("executor");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"refresh_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    let before_pixels = vec![80u8; 12 * 12 * 4];
    let after_pixels = vec![160u8; 12 * 12 * 4];
    write_test_png_rgba(&screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&before_screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&after_screenshot, 12, 12, &before_pixels);
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-click-chain".to_string(),
        "--require-screenshot".to_string(),
        "--require-screenshot-delta".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(blocked.contains("\"status\": \"blocked_screenshot_delta\""));
    assert!(blocked.contains("\"require_screenshot_delta\": true"));
    assert!(blocked.contains("\"screenshot_delta_ready\": false"));
    assert!(blocked.contains("runtime_before_after_screenshot_delta_required"));

    write_test_png_rgba(&after_screenshot, 12, 12, &after_pixels);
    cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-click-chain".to_string(),
        "--require-screenshot".to_string(),
        "--require-screenshot-delta".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"executor_ready\": true"));
    assert!(passed.contains("\"screenshot_delta_ready\": true"));
    assert!(passed.contains("\"screenshot_changed\": true"));
}

#[test]
fn gui_runtime_smoke_executor_blocks_inconsistent_session_target() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-inconsistent-target");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let session_plan = root.join("gui_runtime_session_plan.json");
    let error_log = root.join("error.log");
    let screenshot = root.join("gui.png");
    let before_screenshot = root.join("before.png");
    let after_screenshot = root.join("after.png");
    let window_list = root.join("windows.json");
    let output_dir = root.join("executor");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"refresh_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        &error_log,
        "opened test_gui_window\nrefresh_button changed_state_token\n",
    )
    .unwrap();
    fs::write(
        &window_list,
        "[{\"process_id\": 42, \"process_name\": \"hoi4\", \"window_title\": \"Hearts of Iron IV - test_gui_window\", \"hwnd\": 123456}]",
    )
    .unwrap();
    let mut before_pixels = vec![0u8; 12 * 12 * 4];
    let mut after_pixels = vec![0u8; 12 * 12 * 4];
    for idx in (0..before_pixels.len()).step_by(4) {
        before_pixels[idx] = 220;
        before_pixels[idx + 1] = 80;
        before_pixels[idx + 2] = 40;
        before_pixels[idx + 3] = 255;
        after_pixels[idx] = 40;
        after_pixels[idx + 1] = 180;
        after_pixels[idx + 2] = 220;
        after_pixels[idx + 3] = 255;
    }
    write_test_png_rgba(&screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&before_screenshot, 12, 12, &before_pixels);
    write_test_png_rgba(&after_screenshot, 12, 12, &after_pixels);
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &session_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_session_plan.v1\",\n  \"session_plan_ready\": true,\n  \"window_name\": \"test_gui_window\",\n  \"click_target\": \"wrong_button\",\n  \"expected_runtime_tokens\": [\"changed_state_token\"]\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-session-plan".to_string(),
        session_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--before-screenshot".to_string(),
        before_screenshot.to_string_lossy().to_string(),
        "--after-screenshot".to_string(),
        after_screenshot.to_string_lossy().to_string(),
        "--window-list".to_string(),
        window_list.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "refresh_button".to_string(),
        "--click-evidence".to_string(),
        "refresh_button clicked by test".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-session-plan".to_string(),
        "--require-click-chain".to_string(),
        "--require-window".to_string(),
        "--require-log-window".to_string(),
        "--require-screenshot".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"status\": \"blocked_evidence_consistency\""));
    assert!(report.contains("\"executor_ready\": false"));
    assert!(report.contains("\"window_consistency_ready\": true"));
    assert!(report.contains("\"target_consistency_ready\": false"));
    assert!(report.contains("\"evidence_consistency_ready\": false"));
    assert!(report.contains("runtime_target_widget_consistency_required"));
}

#[test]
fn gui_runtime_smoke_executor_requires_target_for_click_chain() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-click-blocked");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let error_log = root.join("error.log");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(&error_log, "opened test_gui_window\n").unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--require-click-chain".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"status\": \"blocked_click_chain\""));
    assert!(report.contains("\"click_chain_requested\": true"));
    assert!(report.contains("\"click_chain_ready\": false"));
    assert!(report.contains("gui_runtime_click_plan.click_plan_ready=true"));
    assert!(report.contains("gui_runtime_evidence_bundle.bundle_ready=true"));
}

#[test]
fn gui_runtime_smoke_executor_waits_for_required_window_and_blocks() {
    let root = unique_temp_dir("gui-runtime-smoke-executor-wait-window");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let error_log = root.join("error.log");
    let window_list = root.join("windows.json");
    let output = root.join("gui_runtime_smoke_executor.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(mod_root.join("descriptor.mod"), "name=\"Test Mod\"\n").unwrap();
    fs::write(&error_log, "opened other_window\n").unwrap();
    fs::write(
        &window_list,
        "[{\"process_id\": 42, \"process_name\": \"hoi4\", \"window_title\": \"Hearts of Iron IV - other_window\", \"hwnd\": 123456}]",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_smoke_executor(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--window-list".to_string(),
        window_list.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--wait-window".to_string(),
        "--wait-timeout-ms".to_string(),
        "1".to_string(),
        "--require-window".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-smoke-executor did not pass");
    assert!(report.contains("\"status\": \"blocked_window_probe\""));
    assert!(report.contains("\"wait_window\": true"));
    assert!(report.contains("\"window_probe_ready\": false"));
    assert!(report.contains("gui_runtime_window_probe.window_probe_ready=true"));
}

#[test]
fn gui_runtime_window_probe_uses_window_list_and_blocks_missing_window() {
    let root = unique_temp_dir("gui-runtime-window-probe");
    let mod_root = root.join("mod");
    let window_list = root.join("windows.json");
    let blocked_output = root.join("blocked_window_probe.json");
    let passed_output = root.join("passed_window_probe.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &window_list,
        "[{\"process_id\": 42, \"process_name\": \"hoi4\", \"window_title\": \"Hearts of Iron IV - test_gui_window\", \"hwnd\": 123456}]",
    )
    .unwrap();

    let err = cmd_gui_runtime_window_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--window-list".to_string(),
        window_list.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "missing_gui_window".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-window-probe did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_window_probe.v1\""));
    assert!(blocked.contains("\"window_probe_ready\": false"));
    assert!(blocked.contains("window_title_not_found:missing_gui_window"));

    cmd_gui_runtime_window_probe(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--window-list".to_string(),
        window_list.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"window_probe_ready\": true"));
    assert!(passed.contains("\"matched_window_title\": \"Hearts of Iron IV - test_gui_window\""));
    assert!(passed.contains("\"matched_hwnd\": 123456"));
}

#[test]
fn gui_runtime_window_capture_plan_requires_window_runner_and_screenshot_target() {
    let root = unique_temp_dir("gui-runtime-window-capture-plan");
    let mod_root = root.join("mod");
    let runner = root.join("gui_runtime_runner.json");
    let window_probe = root.join("gui_runtime_window_probe.json");
    let log_probe = root.join("gui_runtime_log_probe.json");
    let screenshot = root.join("gui.png");
    let blocked_output = root.join("blocked_capture_plan.json");
    let passed_output = root.join("passed_capture_plan.json");
    fs::create_dir_all(&mod_root).unwrap();

    let err = cmd_gui_runtime_window_capture_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-runner".to_string(),
        "--require-window-log".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-window-capture-plan did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_runtime_window_capture_plan.v1\""));
    assert!(blocked.contains("\"capture_plan_ready\": false"));
    assert!(blocked.contains("gui_runtime_runner.runner_ready=true"));

    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true,\n  \"screenshot_output\": \"gui.png\"\n}\n",
    )
    .unwrap();
    fs::write(
        &window_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_window_probe.v1\",\n  \"window_probe_ready\": true,\n  \"matched_window_title\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    fs::write(
        &log_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_log_probe.v1\",\n  \"log_probe_ready\": true,\n  \"window_evidence\": true,\n  \"window_name\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_window_capture_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--runtime-window-probe".to_string(),
        window_probe.to_string_lossy().to_string(),
        "--runtime-log-probe".to_string(),
        log_probe.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--require-runner".to_string(),
        "--require-window-probe".to_string(),
        "--require-window-log".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"capture_plan_ready\": true"));
    assert!(passed.contains("\"window_name\": \"test_gui_window\""));
    assert!(passed.contains("\"window_probe_ready\": true"));
    assert!(passed.contains("\"screenshot_output\": "));
    assert!(passed.contains("gui_runtime_window_probe.json"));
    assert!(passed.contains("gui-runtime-screenshot"));
}

#[test]
fn gui_runtime_screenshot_requires_window_probe_when_requested() {
    let root = unique_temp_dir("gui-runtime-screenshot-window-probe");
    let mod_root = root.join("mod");
    let screenshot = root.join("gui.png");
    let window_probe = root.join("gui_runtime_window_probe.json");
    let blocked_output = root.join("blocked_screenshot.json");
    let passed_output = root.join("passed_screenshot.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &screenshot,
        "fake screenshot bytes with enough length for screenshot-ready gate",
    )
    .unwrap();

    let err = cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--window-probe".to_string(),
        window_probe.to_string_lossy().to_string(),
        "--require-window-probe".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-runtime-screenshot did not pass");
    assert!(blocked.contains("\"window_probe_ready\": false"));
    assert!(blocked.contains("gui_runtime_window_probe.window_probe_ready=true"));

    fs::write(
        &window_probe,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_window_probe.v1\",\n  \"window_probe_ready\": true,\n  \"matched_window_title\": \"test_gui_window\"\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_screenshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--window-probe".to_string(),
        window_probe.to_string_lossy().to_string(),
        "--require-window-probe".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"screenshot_ready\": true"));
    assert!(passed.contains("\"window_probe_ready\": true"));
    assert!(passed.contains("\"window_name\": \"test_gui_window\""));
}

#[test]
fn gui_runtime_evidence_collect_writes_runtime_reports_and_gate() {
    let root = unique_temp_dir("gui-runtime-evidence-collect");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output_dir = root.join("collected");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let runner = root.join("gui_runtime_runner.json");
    let error_log = root.join("error.log");
    let baseline = root.join("baseline.log");
    let screenshot = root.join("gui.png");
    let output = root.join("collect.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Runtime Test Mod\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    buttonType = { name = \"button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_log, "opened test_gui_window\nchanged_state_token\n").unwrap();
    fs::write(&baseline, "").unwrap();
    let mut pixels = vec![0u8; 300 * 200 * 4];
    for y in 80..120 {
        for x in 100..220 {
            let idx = ((y * 300 + x) * 4) as usize;
            pixels[idx] = if (x + y) % 2 == 0 { 210 } else { 40 };
            pixels[idx + 1] = 90;
            pixels[idx + 2] = 30;
            pixels[idx + 3] = 255;
        }
    }
    write_test_png_rgba(&screenshot, 300, 200, &pixels);

    cmd_gui_runtime_evidence_collect(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--game-launched".to_string(),
        "--mod-enabled".to_string(),
        "--window-opened".to_string(),
        "--text-fit-ok".to_string(),
        "--resolution".to_string(),
        "300x200".to_string(),
        "--ui-scale".to_string(),
        "1.0".to_string(),
        "--click-evidence".to_string(),
        "button clicked in HOI4".to_string(),
        "--expect-log-token".to_string(),
        "changed_state_token".to_string(),
        "--require-runtime-smoke-executor".to_string(),
        "--require-visual-matrix".to_string(),
        "--require-strict-screenshot".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let contract = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_contract.json")).unwrap();
    let bundle = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_bundle.json")).unwrap();
    let gate = read_utf8_lossy(&output_dir.join("gui_playability_gate.json")).unwrap();
    let timeline = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_timeline.json")).unwrap();
    let visual_matrix =
        read_utf8_lossy(&output_dir.join("gui_runtime_visual_matrix.json")).unwrap();
    let smoke_executor =
        read_utf8_lossy(&output_dir.join("gui_runtime_smoke_executor.json")).unwrap();
    let session_plan = read_utf8_lossy(&output_dir.join("gui_runtime_session_plan.json")).unwrap();
    let capture_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_window_capture_plan.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\""));
    assert!(report.contains("\"runtime_evidence_ready\": true"));
    assert!(report.contains("\"runtime_evidence_bundle_ready\": true"));
    assert!(report.contains("\"require_runtime_smoke_executor\": true"));
    assert!(report.contains("\"runtime_smoke_executor_ready\": true"));
    assert!(report.contains("\"require_visual_matrix\": true"));
    assert!(report.contains("\"visual_matrix_ready\": true"));
    assert!(report.contains("\"playable_ready\": true"));
    assert!(report.contains("\"timeline_ready\": true"));
    assert!(report.contains("\"id\": \"gui_error_regression\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_log_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_session_plan\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_window_capture_plan\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_screenshot\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_layout_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_click_plan\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_visual_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_visual_matrix\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_pixel_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_click_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_state_probe\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_evidence_bundle\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_smoke_executor\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_visual_smoke\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_game_smoke\", \"ok\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_evidence_timeline\", \"ok\": true"));
    assert!(report.contains("gui_runtime_window_capture_plan.json"));
    assert!(report.contains("gui_runtime_session_plan.json"));
    assert!(report.contains("gui_runtime_state_probe.json"));
    assert!(report.contains("gui_runtime_evidence_bundle.json"));
    assert!(report.contains("gui_runtime_smoke_executor.json"));
    assert!(visual_matrix.contains("\"schema\": \"hoi4skill.gui_runtime_visual_matrix.v1\""));
    assert!(visual_matrix.contains("\"visual_matrix_ready\": true"));
    assert!(visual_matrix.contains("\"available_resolutions\": [\"300x200\"]"));
    assert!(visual_matrix.contains("\"available_ui_scales\": [\"1.0\"]"));
    assert!(smoke_executor.contains("\"schema\": \"hoi4skill.gui_runtime_smoke_executor.v1\""));
    assert!(smoke_executor.contains("\"executor_ready\": true"));
    assert!(smoke_executor.contains("\"click_chain_ready\": true"));
    assert!(session_plan.contains("\"schema\": \"hoi4skill.gui_runtime_session_plan.v1\""));
    assert!(session_plan.contains("\"session_plan_ready\": true"));
    assert!(session_plan.contains("\"window_name\": \"test_gui_window\""));
    assert!(session_plan.contains("launch_hoi4_with_target_mod"));
    assert!(contract.contains("\"log_probe_ready\": true"));
    assert!(contract.contains("\"screenshot_ready\": true"));
    assert!(contract.contains("\"require_strict_screenshot\": true"));
    assert!(contract.contains("\"strict_screenshot_ready\": true"));
    assert!(contract.contains("\"layout_probe_ready\": true"));
    assert!(contract.contains("\"click_plan_ready\": true"));
    assert!(contract.contains("\"visual_probe_ready\": true"));
    assert!(contract.contains("\"pixel_probe_ready\": true"));
    assert!(contract.contains("\"click_probe_ready\": true"));
    assert!(contract.contains("\"state_probe_ready\": true"));
    assert!(contract.contains("\"runtime_evidence_ready\": true"));
    assert!(contract.contains("\"visual_matrix_ready\": true"));
    assert!(contract.contains("\"runtime_smoke_executor_ready\": true"));
    assert!(bundle.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_bundle.v1\""));
    assert!(bundle.contains("\"bundle_ready\": true"));
    assert!(bundle.contains("\"target_widget\": \"button\""));
    assert!(gate.contains("\"playable_ready\": true"));
    assert!(gate.contains("\"runtime_evidence_bundle_required\": true"));
    assert!(gate.contains("\"runtime_evidence_bundle_ready\": true"));
    assert!(timeline.contains("\"schema\": \"hoi4skill.gui_runtime_evidence_timeline.v1\""));
    assert!(timeline.contains("\"timeline_ready\": true"));
    assert!(timeline.contains("\"first_blocker\": null"));
    assert!(timeline.contains("\"id\": \"runtime_session\""));
    assert!(timeline.contains("\"id\": \"runtime_visual_matrix\""));
    assert!(timeline.contains("\"id\": \"runtime_smoke_executor\""));
    assert!(timeline.contains("\"id\": \"window_capture_plan\""));
    assert!(capture_plan.contains("\"schema\": \"hoi4skill.gui_runtime_window_capture_plan.v1\""));
    assert!(capture_plan.contains("\"capture_plan_ready\": true"));
}

#[test]
fn gui_runtime_evidence_collect_runs_required_runtime_style_match() {
    let root = unique_temp_dir("gui-runtime-evidence-collect-style-match");
    let mod_root = root.join("mod");
    let game_root = root.join("game");
    let output_dir = root.join("collected");
    let style_package = root.join("style_package");
    let apply_report = root.join("applied_gui_intent.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let runner = root.join("gui_runtime_runner.json");
    let error_log = root.join("error.log");
    let baseline = root.join("baseline.log");
    let screenshot = root.join("gui.png");
    let output = root.join("collect.json");
    fs::create_dir_all(mod_root.join("interface")).unwrap();
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(&style_package).unwrap();
    fs::write(game_root.join("hoi4.exe"), "fake exe").unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"Style Runtime Test\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n  containerWindowType = { name = \"test_gui_window\" position = { x = 0 y = 0 } size = { width = 600 height = 400 }\n    iconType = { name = \"panel_bg\" spriteType = \"GFX_parent_panel_bg\" }\n    buttonType = { name = \"prev_page_button\" position = { x = 100 y = 80 } size = { width = 120 height = 40 } spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"prev\" }\n    buttonType = { name = \"next_page_button\" position = { x = 230 y = 80 } size = { width = 120 height = 40 } spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"next\" }\n  }\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\",\n  \"visual_template_examples\": \"visual_template_examples.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_panel_bg\", \"GFX_parent_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"panel_sprites\": [\"GFX_parent_panel_bg\"],\n  \"structure_signatures\": [\"structure:has_panel_sprite\", \"structure:fonted_button_family\"],\n  \"component_templates\": [\"component:pagination_buttons\"]\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_panel_bg\", \"GFX_parent_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        style_package.join("visual_template_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_visual_template_examples.v1\",\n  \"visual_roles\": [\"panel_background\", \"pagination_buttons\"],\n  \"templates\": [{\"visual_role\": \"pagination_buttons\", \"visual_roles\": [\"pagination_buttons\"], \"evidence\": [\"component_template:component:pagination_buttons:parent.gui\"], \"usable_by_matcher\": true}]\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &runner,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_runner.v1\",\n  \"runner_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_log, "opened test_gui_window\nstyle_state_changed\n").unwrap();
    fs::write(&baseline, "").unwrap();
    let mut pixels = vec![0u8; 360 * 200 * 4];
    for y in 80..120 {
        for x in 100..220 {
            let idx = ((y * 360 + x) * 4) as usize;
            pixels[idx] = if (x + y) % 2 == 0 { 200 } else { 35 };
            pixels[idx + 1] = 95;
            pixels[idx + 2] = 45;
            pixels[idx + 3] = 255;
        }
    }
    write_test_png_rgba(&screenshot, 360, 200, &pixels);

    cmd_gui_runtime_evidence_collect(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--runtime-runner".to_string(),
        runner.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        style_package
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--require-style-match".to_string(),
        "--require-visual-tokens".to_string(),
        "--require-fonts".to_string(),
        "--require-structure".to_string(),
        "--require-visual-template".to_string(),
        "--error-log".to_string(),
        error_log.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--target-widget".to_string(),
        "prev_page_button".to_string(),
        "--expect-log-token".to_string(),
        "style_state_changed".to_string(),
        "--game-launched".to_string(),
        "--mod-enabled".to_string(),
        "--window-opened".to_string(),
        "--text-fit-ok".to_string(),
        "--resolution".to_string(),
        "360x200".to_string(),
        "--click-evidence".to_string(),
        "prev_page_button clicked in HOI4".to_string(),
        "--require-strict-screenshot".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    let style_match = read_utf8_lossy(&output_dir.join("gui_runtime_style_match.json")).unwrap();
    let contract = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_contract.json")).unwrap();
    let bundle = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_bundle.json")).unwrap();
    let timeline = read_utf8_lossy(&output_dir.join("gui_runtime_evidence_timeline.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"require_style_match\": true"));
    assert!(report.contains("\"style_match_ready\": true"));
    assert!(report.contains("\"id\": \"gui_runtime_style_match\", \"ok\": true"));
    assert!(report.contains("gui_runtime_style_match.json"));
    assert!(style_match.contains("\"style_match_ready\": true"));
    assert!(style_match.contains("\"visual_token_match_ready\": true"));
    assert!(style_match.contains("\"font_match_ready\": true"));
    assert!(style_match.contains("\"structure_match_ready\": true"));
    assert!(style_match.contains("\"visual_template_ready\": true"));
    assert!(style_match.contains("\"require_visual_template\": true"));
    assert!(contract.contains("\"require_style_match\": true"));
    assert!(contract.contains("\"style_match_ready\": true"));
    assert!(bundle.contains("\"require_style_match\": true"));
    assert!(bundle.contains("\"style_match_ready\": true"));
    assert!(timeline.contains("\"require_style_match\": true"));
    assert!(timeline.contains("\"style_match_ready\": true"));
    assert!(timeline.contains("\"id\": \"runtime_style_match\""));
}

#[test]
fn gui_runtime_one_shot_gate_blocks_without_runtime_reports() {
    let root = unique_temp_dir("gui-runtime-one-shot-blocked");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    let workflow_dir = root.join("workflow");
    let output = output_dir.join("gui_runtime_one_shot_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"applied\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": \"final_gui_written_after_checks\",\n  \"ok\": true,\n  \"final_clausewitz_write_allowed\": true,\n  \"allowed_edit_surface\": [\"gui_intent.md fields only\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_related_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": \"no_blocking_related_code_queries\",\n  \"query_count\": 0\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let repair_context =
        read_utf8_lossy(&workflow_dir.join("gui_runtime_repair_context.json")).unwrap();
    let repair_markdown =
        read_utf8_lossy(&workflow_dir.join("gui_runtime_repair_context.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-runtime-one-shot-gate did not pass");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\""));
    assert!(report.contains("\"status\": \"missing_runtime_evidence_contract\""));
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"require_playable\": true"));
    assert!(report.contains("\"runtime_evidence_ready\": false"));
    assert!(report.contains("\"playable_ready\": false"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": true"));
    assert!(report.contains("\"repair_status\": \"repair_context_ready\""));
    assert!(report.contains("gui_runtime_repair_context.json"));
    assert!(report.contains("gui_runtime_repair_context.md"));
    assert!(report.contains("\"final_runtime_acceptance\""));
    assert!(report.contains("\"acceptable\": false"));
    assert!(report.contains("\"runtime_evidence_summary\""));
    assert!(report.contains("\"missing_evidence\""));
    assert!(report.contains("gui_runtime_evidence_contract.json"));
    assert!(report.contains("gui_playability_gate.json"));
    assert!(report.contains("\"anti_hallucination_boundary\""));
    assert!(report.contains("\"must_not_claim_playable_without_runtime_evidence\": true"));
    assert!(report.contains("runtime_evidence_not_ready"));
    assert!(report.contains("playable_ready_required"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(repair_context.contains("\"repair_context_ready\": true"));
    assert!(repair_context.contains("\"repair_needed\": true"));
    assert!(repair_context.contains("\"source\": \"runtime_one_shot_gate\""));
    assert!(repair_context.contains("\"category\": \"runtime_check_failed\""));
    assert!(repair_context.contains("runtime_evidence_ready=false"));
    assert!(repair_context.contains("playable_ready=false"));
    assert!(repair_context.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(repair_markdown.contains("AI output forbidden"));
}

#[test]
fn gui_runtime_one_shot_gate_accepts_ready_runtime_and_playability_reports() {
    let root = unique_temp_dir("gui-runtime-one-shot-ready");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    let workflow_dir = root.join("workflow");
    let collect = output_dir.join("gui_runtime_evidence_collect.json");
    let contract = output_dir.join("gui_runtime_evidence_contract.json");
    let gate = output_dir.join("gui_playability_gate.json");
    let timeline = output_dir.join("gui_runtime_evidence_timeline.json");
    let manifest = output_dir.join("gui_runtime_evidence_manifest.json");
    let output = output_dir.join("gui_runtime_one_shot_gate.json");
    let blocked_timeline_output = output_dir.join("blocked_timeline_one_shot.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"applied\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": \"final_gui_written_after_checks\",\n  \"ok\": true,\n  \"final_clausewitz_write_allowed\": true,\n  \"allowed_edit_surface\": [\"gui_intent.md fields only\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_related_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": \"no_blocking_related_code_queries\",\n  \"query_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        &collect,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\",\n  \"status\": \"runtime_evidence_ready\",\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"status\": \"runtime_evidence_ready\",\n  \"runtime_evidence_ready\": true,\n  \"checks\": {\"code_passed\": true, \"launch_plan_ready\": true, \"runner_ready\": true, \"log_probe_ready\": true, \"screenshot_ready\": true, \"layout_probe_ready\": true, \"click_plan_ready\": true, \"visual_probe_ready\": true, \"pixel_probe_ready\": true, \"click_probe_ready\": true, \"state_probe_ready\": true, \"error_regression_passed\": true, \"visual_passed\": true, \"game_smoke_passed\": true, \"game_smoke_launch_plan_passed\": true},\n  \"missing_evidence\": [],\n  \"next_commands\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &gate,
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"status\": \"playable_ready\",\n  \"playable_ready\": true,\n  \"checks\": {\"code_passed\": true, \"visual_passed\": true, \"error_regression_passed\": true, \"game_smoke_passed\": true},\n  \"next_commands\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &manifest,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\",\n  \"status\": \"runtime_manifest_ready\",\n  \"runtime_manifest_ready\": true,\n  \"machine_runtime_evidence_ready\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let err = cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-timeline".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_timeline_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_timeline = read_utf8_lossy(&blocked_timeline_output).unwrap();
    assert_eq!(err, "gui-runtime-one-shot-gate did not pass");
    assert!(blocked_timeline.contains("\"require_timeline\": true"));
    assert!(blocked_timeline.contains("\"timeline_ready\": false"));
    assert!(blocked_timeline.contains("gui_runtime_evidence_timeline.json"));

    fs::write(
        &timeline,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_timeline.v1\",\n  \"status\": \"timeline_ready\",\n  \"timeline_ready\": true,\n  \"open_plan_ready\": true,\n  \"open_plan_mount_index_ready\": true,\n  \"first_blocker\": null,\n  \"screenshot_hash_consistent\": true\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-timeline".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let repair_context =
        read_utf8_lossy(&workflow_dir.join("gui_runtime_repair_context.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\""));
    assert!(report.contains("\"status\": \"playable_ready\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report.contains("\"runtime_evidence_ready\": true"));
    assert!(report.contains("\"playable_ready\": true"));
    assert!(report.contains("\"require_timeline\": true"));
    assert!(report.contains("\"timeline_ready\": true"));
    assert!(report.contains("\"timeline_checks\""));
    assert!(report.contains("\"manifest_summary\""));
    assert!(report.contains("\"runtime_manifest_ready\": true"));
    assert!(report.contains("\"machine_runtime_evidence_ready\": true"));
    assert!(report.contains("\"open_plan_mount_index_ready\": true"));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"repair_needed\": false"));
    assert!(report.contains("\"repair_status\": \"no_repair_needed\""));
    assert!(report.contains("\"runtime_checks\""));
    assert!(report.contains("\"playability_checks\""));
    assert!(report.contains("\"final_runtime_acceptance\""));
    assert!(report.contains("\"acceptable\": true"));
    assert!(report.contains("\"runner_ready\": true"));
    assert!(report.contains("\"state_probe_ready\": true"));
    assert!(report.contains("\"runtime_evidence_summary\""));
    assert!(report.contains("\"missing_evidence\": []"));
    assert!(report.contains("\"anti_hallucination_boundary\""));
    assert!(report.contains("\"must_not_claim_playable_without_runtime_evidence\": false"));
    assert!(repair_context.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(repair_context.contains("\"status\": \"no_repair_needed\""));
    assert!(repair_context.contains("\"final_clausewitz_write_allowed\": false"));
}

#[test]
fn gui_runtime_one_shot_gate_requires_text_fit_matrix_when_requested() {
    let root = unique_temp_dir("gui-runtime-one-shot-text-fit");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    let collect = output_dir.join("gui_runtime_evidence_collect.json");
    let contract = output_dir.join("gui_runtime_evidence_contract.json");
    let gate = output_dir.join("gui_playability_gate.json");
    let manifest = output_dir.join("gui_runtime_evidence_manifest.json");
    let output = output_dir.join("gui_runtime_one_shot_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        &collect,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\",\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true,\n  \"checks\": {\"code_passed\": true},\n  \"missing_evidence\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &gate,
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &manifest,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\",\n  \"status\": \"runtime_manifest_ready\",\n  \"runtime_manifest_ready\": true,\n  \"machine_runtime_evidence_ready\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-runtime-one-shot-gate did not pass");
    assert!(blocked.contains("\"status\": \"missing_runtime_text_fit_matrix\""));
    assert!(blocked.contains("\"require_text_fit_matrix\": true"));
    assert!(blocked.contains("\"text_fit_matrix_ready\": false"));
    assert!(blocked.contains("\"acceptable\": false"));
    assert!(blocked.contains("gui_runtime_text_fit_matrix.text_fit_matrix_ready=true"));
    assert!(blocked.contains("runtime_text_fit_matrix_required"));

    fs::write(
        &collect,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\",\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"text_fit_matrix_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"playable_ready\""));
    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"text_fit_matrix_ready\": true"));
    assert!(passed.contains("\"acceptable\": true"));
    assert!(passed.contains("\"must_not_claim_playable_without_runtime_evidence\": false"));
}

#[test]
fn gui_runtime_one_shot_gate_requires_open_plan_when_requested() {
    let root = unique_temp_dir("gui-runtime-one-shot-open-plan");
    let mod_root = root.join("mod");
    let output_dir = root.join("runtime");
    let collect = output_dir.join("gui_runtime_evidence_collect.json");
    let contract = output_dir.join("gui_runtime_evidence_contract.json");
    let gate = output_dir.join("gui_playability_gate.json");
    let manifest = output_dir.join("gui_runtime_evidence_manifest.json");
    let output = output_dir.join("gui_runtime_one_shot_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(
        &collect,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_collect.v1\",\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true,\n  \"require_open_plan\": false,\n  \"checks\": {\"open_plan_ready\": false},\n  \"missing_evidence\": []\n}\n",
    )
    .unwrap();
    fs::write(
        &gate,
        "{\n  \"schema\": \"hoi4skill.gui_playability_gate.v1\",\n  \"playable_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        &manifest,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_manifest.v1\",\n  \"status\": \"runtime_manifest_ready\",\n  \"runtime_manifest_ready\": true,\n  \"machine_runtime_evidence_ready\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    let err = cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-runtime-one-shot-gate did not pass");
    assert!(blocked.contains("\"require_open_plan\": true"));
    assert!(blocked.contains("\"contract_requires_open_plan\": false"));
    assert!(blocked.contains("\"open_plan_gate_ready\": false"));
    assert!(blocked.contains("runtime_open_plan_required"));
    assert!(blocked.contains("gui_runtime_evidence_contract.require_open_plan=true"));

    fs::write(
        &contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true,\n  \"require_open_plan\": true,\n  \"checks\": {\"open_plan_ready\": true},\n  \"missing_evidence\": []\n}\n",
    )
    .unwrap();
    let err = cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked_mount = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-runtime-one-shot-gate did not pass");
    assert!(blocked_mount.contains("\"open_plan_ready\": true"));
    assert!(blocked_mount.contains("\"open_plan_mount_index_ready\": false"));
    assert!(blocked_mount.contains("runtime_open_plan_mount_index_required"));

    fs::write(
        &contract,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\",\n  \"runtime_evidence_ready\": true,\n  \"require_open_plan\": true,\n  \"checks\": {\"open_plan_ready\": true, \"open_plan_mount_index_ready\": true},\n  \"missing_evidence\": []\n}\n",
    )
    .unwrap();
    cmd_gui_runtime_one_shot_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"open_plan_gate_ready\": true"));
    assert!(passed.contains("\"acceptable\": true"));
}

pub(super) fn write_gui_delivery_ready_goal_gate(workflow_dir: &Path) {
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"syntax_safety_ready\": true, \"apply_output_audit_ok\": true, \"apply_output_plan_audit_ready\": true, \"apply_final_check_ok\": true, \"apply_written_after_final_check\": true, \"mount_audit_ok\": true, \"mount_catalog_ready\": true, \"no_guessed_code_saved_when_blocked\": true}\n}\n",
    )
    .unwrap();
}

#[test]
fn gui_delivery_report_accepts_code_ready_but_blocks_playable_claim() {
    let root = unique_temp_dir("gui-delivery-code-ready");
    let workflow_dir = root.join("workflow");
    let runtime_dir = root.join("runtime");
    let output = workflow_dir.join("gui_delivery_report.json");
    let markdown = workflow_dir.join("gui_delivery_report.md");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::create_dir_all(&runtime_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"safe_blocked\": false,\n  \"repair_context_ready\": true,\n  \"repair_needed\": false\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"repair_needed\": false,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();
    write_gui_delivery_ready_goal_gate(&workflow_dir);
    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"status\": \"missing_runtime_evidence_contract\",\n  \"ok\": false,\n  \"runtime_evidence_ready\": false,\n  \"playable_ready\": false,\n  \"repair_context_ready\": true,\n  \"repair_needed\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"repair_needed\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_delivery_report.v1\""));
    assert!(report.contains("\"status\": \"code_delivery_ready\""));
    assert!(report.contains("\"delivery_ready\": true"));
    assert!(report.contains("\"code_delivery_ready\": true"));
    assert!(report.contains("\"goal_gate_schema_ok\": true"));
    assert!(report.contains("\"static_hard_gates_ready\": true"));
    assert!(report.contains("\"style_reuse_ready\": true"));
    assert!(report.contains("\"resource_resolution_ready\": true"));
    assert!(report.contains("\"text_alignment_ready\": true"));
    assert!(report.contains("\"strict_code_index_ready\": true"));
    assert!(report.contains("\"playable_delivery_ready\": false"));
    assert!(report.contains("\"must_not_claim_playable\": true"));
    assert!(report.contains("\"runtime_repair_needed\": true"));
    assert!(report.contains("\"blockers\": []"));
    assert!(report.contains("GUI code is generated and static gates passed"));
    assert!(md.contains("code_delivery_ready: `true`"));
    assert!(md.contains("static_hard_gates_ready: `true`"));
    assert!(md.contains("playable_delivery_ready: `false`"));
}

#[test]
fn gui_delivery_report_requires_playable_runtime_evidence_when_requested() {
    let root = unique_temp_dir("gui-delivery-require-playable");
    let workflow_dir = root.join("workflow");
    let runtime_dir = root.join("runtime");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::create_dir_all(&runtime_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();
    write_gui_delivery_ready_goal_gate(&workflow_dir);
    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"ok\": false,\n  \"runtime_evidence_ready\": false,\n  \"playable_ready\": false,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-delivery-report did not pass");
    assert!(report.contains("\"status\": \"code_ready_runtime_missing\""));
    assert!(report.contains("\"delivery_ready\": false"));
    assert!(report.contains("\"code_delivery_ready\": true"));
    assert!(report.contains("\"playable_delivery_ready\": false"));
    assert!(report.contains("runtime_evidence_ready_required"));
    assert!(report.contains("playable_ready_required"));
}

#[test]
fn gui_delivery_report_blocks_generated_code_when_static_goal_gate_fails() {
    let root = unique_temp_dir("gui-delivery-static-gate-blocked");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"status\": \"blocked_static_gate\",\n  \"ok\": false,\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": false, \"resource_resolution_ready\": true, \"text_alignment_ready\": false, \"syntax_safety_ready\": true, \"apply_output_audit_ok\": false, \"apply_output_plan_audit_ready\": false, \"apply_final_check_ok\": true, \"apply_written_after_final_check\": true, \"mount_audit_ok\": true, \"mount_catalog_ready\": true, \"no_guessed_code_saved_when_blocked\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-delivery-report did not pass");
    assert!(report.contains("\"code_delivery_ready\": false"));
    assert!(report.contains("\"static_hard_gates_ready\": false"));
    assert!(report.contains("\"style_reuse_ready\": false"));
    assert!(report.contains("\"text_alignment_ready\": false"));
    assert!(report.contains("\"output_audit_ready\": false"));
    assert!(report.contains("\"output_plan_audit_ready\": false"));
    assert!(report.contains("static_hard_gates_ready_required"));
    assert!(report.contains("gui_goal_gate.style_reuse_ready=true"));
    assert!(report.contains("gui_goal_gate.text_alignment_ready=true"));
    assert!(report.contains("gui_goal_gate.apply_output_audit_ok=true"));
    assert!(report.contains("gui_goal_gate.apply_output_plan_audit_ready=true"));
}

#[test]
fn gui_delivery_report_blocks_generated_code_without_output_plan_audit() {
    let root = unique_temp_dir("gui-delivery-plan-audit-blocked");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"checks\": {\"style_reuse_ready\": true, \"resource_resolution_ready\": true, \"text_alignment_ready\": true, \"syntax_safety_ready\": true, \"apply_output_audit_ok\": true, \"apply_final_check_ok\": true, \"apply_written_after_final_check\": true, \"mount_audit_ok\": true, \"mount_catalog_ready\": true, \"no_guessed_code_saved_when_blocked\": true}\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-delivery-report did not pass");
    assert!(report.contains("\"code_delivery_ready\": false"));
    assert!(report.contains("\"output_audit_ready\": true"));
    assert!(report.contains("\"output_plan_audit_ready\": false"));
    assert!(report.contains("gui_goal_gate.apply_output_plan_audit_ready=true"));
}

#[test]
fn gui_delivery_report_requires_runtime_open_plan_for_playable_delivery_when_requested() {
    let root = unique_temp_dir("gui-delivery-require-open-plan");
    let workflow_dir = root.join("workflow");
    let runtime_dir = root.join("runtime");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::create_dir_all(&runtime_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();
    write_gui_delivery_ready_goal_gate(&workflow_dir);
    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"open_plan_gate_ready\": false,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-delivery-report did not pass");
    assert!(blocked.contains("\"require_open_plan\": true"));
    assert!(blocked.contains("\"runtime_open_plan_gate_ready\": false"));
    assert!(blocked.contains("\"playable_delivery_ready\": false"));
    assert!(blocked.contains("runtime_open_plan_required"));

    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"open_plan_gate_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-open-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"playable_delivery_ready\""));
    assert!(passed.contains("\"playable_delivery_ready\": true"));
    assert!(passed.contains("\"runtime_open_plan_gate_ready\": true"));
}

#[test]
fn gui_delivery_report_requires_text_fit_matrix_for_playable_delivery_when_requested() {
    let root = unique_temp_dir("gui-delivery-require-text-fit");
    let workflow_dir = root.join("workflow");
    let runtime_dir = root.join("runtime");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::create_dir_all(&runtime_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"generated_ready\",\n  \"ok\": true,\n  \"generated_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();
    write_gui_delivery_ready_goal_gate(&workflow_dir);
    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"open_plan_gate_ready\": true,\n  \"text_fit_matrix_ready\": false,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_runtime_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    let err = cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-delivery-report did not pass");
    assert!(blocked.contains("\"require_text_fit_matrix\": true"));
    assert!(blocked.contains("\"runtime_text_fit_matrix_ready\": false"));
    assert!(blocked.contains("\"playable_delivery_ready\": false"));
    assert!(blocked.contains("runtime_text_fit_matrix_required"));
    assert!(blocked.contains("gui-runtime-text-fit-matrix"));

    fs::write(
        runtime_dir.join("gui_runtime_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_runtime_one_shot_gate.v1\",\n  \"ok\": true,\n  \"runtime_evidence_ready\": true,\n  \"playable_ready\": true,\n  \"open_plan_gate_ready\": true,\n  \"text_fit_matrix_ready\": true,\n  \"repair_context_ready\": true\n}\n",
    )
    .unwrap();
    cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--runtime-dir".to_string(),
        runtime_dir.to_string_lossy().to_string(),
        "--require-playable".to_string(),
        "--require-text-fit-matrix".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"playable_delivery_ready\""));
    assert!(passed.contains("\"playable_delivery_ready\": true"));
    assert!(passed.contains("\"runtime_text_fit_matrix_ready\": true"));
}

#[test]
fn gui_delivery_report_accepts_safe_blocked_with_repair_context() {
    let root = unique_temp_dir("gui-delivery-safe-blocked");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_delivery_report.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_one_shot_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_one_shot_gate.v1\",\n  \"status\": \"safe_blocked\",\n  \"ok\": true,\n  \"generated_ready\": false,\n  \"safe_blocked\": true,\n  \"repair_context_ready\": true,\n  \"repair_needed\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_repair_loop.v1\",\n  \"repair_context_ready\": true,\n  \"repair_needed\": true,\n  \"final_clausewitz_write_allowed\": false\n}\n",
    )
    .unwrap();

    cmd_gui_delivery_report(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"safe_blocked_repair_ready\""));
    assert!(report.contains("\"delivery_ready\": true"));
    assert!(report.contains("\"code_delivery_ready\": false"));
    assert!(report.contains("\"safe_blocked_ready\": true"));
    assert!(report.contains("\"repair_needed\": true"));
    assert!(report.contains("\"safe_blocked_claim_allowed\": true"));
    assert!(report.contains("\"must_not_claim_playable\": true"));
}

#[test]
fn gui_repair_loop_writes_intent_only_context_from_failed_workflow() {
    let root = unique_temp_dir("gui-repair-loop-ready");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_repair_context.json");
    let markdown = workflow_dir.join("gui_repair_context.md");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"intent_blocked\",\n  \"ok\": false,\n  \"apply_report\": \"apply_gui_intent.json\",\n  \"gui_mount_audit\": \"gui_mount_audit.json\",\n  \"blockers\": [\"unknown_parent_window_token_mount:bad_parent\"],\n  \"questions\": [\"Choose an indexed parent_window_token\"],\n  \"requested_control_support\": [{\"intent_type\": \"progressbar\", \"status\": \"blocking_missing_style_control_evidence\", \"blocker\": \"missing_style_control_evidence:progressbar\"}],\n  \"resource_resolution\": [{\"status\": \"blocking\", \"question\": \"Choose an indexed parent window token\", \"evidence\": [\"candidate_parent_window_token:top_bar\"]}],\n  \"recommended_game_code\": [{\"role\": \"parent_window_token_candidate\", \"status\": \"evidence_required\", \"written_to_mod\": false}]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"status\": \"intent_blocked_needs_evidence\",\n  \"ok\": false,\n  \"final_clausewitz_write_allowed\": false,\n  \"allowed_edit_surface\": [\"gui_intent.md fields only\"],\n  \"blocked_until_verified\": [\"unknown_parent_window_token_mount:bad_parent\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_related_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"status\": \"related_code_candidates_ready\",\n  \"query_count\": 1,\n  \"related_code\": [{\"kind\": \"parent_window_token_mount\", \"candidates\": [\"top_bar\"]}]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_goal_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_goal_gate.v1\",\n  \"status\": \"safe_blocked\",\n  \"ok\": true,\n  \"safe_blocked\": true,\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_blocked_context_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_blocked_context_gate.v1\",\n  \"status\": \"blocked_context_ready\",\n  \"ok\": true,\n  \"blocked_context_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_resource_resolution_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_resolution_gate.v1\",\n  \"status\": \"resources_blocked_with_context\",\n  \"ok\": true,\n  \"blocking_count\": 1,\n  \"question_count\": 1,\n  \"candidate_count\": 1\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_unknown_blockers_gate.json"),
        "{\n  \"schema\": \"hoi4skill.gui_unknown_blockers_gate.v1\",\n  \"status\": \"unknown_blockers_have_safe_context\",\n  \"ok\": true,\n  \"unknown_blockers_ready\": true,\n  \"unknown_count\": 1,\n  \"question_count\": 1,\n  \"asset_question_count\": 0,\n  \"recommended_game_code_count\": 1,\n  \"no_guessed_code_saved\": true,\n  \"questions\": [\"Choose an indexed parent_window_token\"],\n  \"asset_questions\": []\n}\n",
    )
    .unwrap();

    cmd_gui_repair_loop(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let prompt = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(report.contains("\"status\": \"repair_context_ready\""));
    assert!(report.contains("\"repair_context_ready\": true"));
    assert!(report.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(report.contains("\"ai_output_constrained\": true"));
    assert!(report.contains("\"no_final_code_candidates\": true"));
    assert!(report.contains("\"semantic_retrieval\""));
    assert!(report.contains("\"status\": \"queries_ready\""));
    assert!(report.contains("\"evidence_request_summary\""));
    assert!(report.contains("\"requested_control_support\""));
    assert!(report.contains("\"requested_controls\": [\"progressbar\"]"));
    assert!(report.contains("\"resource_resolution\""));
    assert!(report.contains("\"candidate_count\": 1"));
    assert!(report.contains("\"unknown_blockers\""));
    assert!(report.contains("\"recommended_game_code_count\": 1"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("\"not_written_count\": 1"));
    assert!(report.contains("\"source\": \"workflow_report\""));
    assert!(report.contains("\"source\": \"unknown_blockers_gate\""));
    assert!(report.contains("\"category\": \"blocker\""));
    assert!(report.contains("unknown_parent_window_token_mount:bad_parent"));
    assert!(report.contains("corrected hoi4skill.gui_intent.v1 markdown only"));
    assert!(report.contains("raw scripted_gui/scripted_effect/interface .gui code"));
    assert!(prompt.contains("## Repair Items"));
    assert!(prompt.contains("unknown_parent_window_token_mount:bad_parent"));
    assert!(prompt.contains("requested_control_blocking_count"));
    assert!(prompt.contains("AI output forbidden"));
    assert!(prompt.contains("Do not paste final Clausewitz GUI code"));
}

#[test]
fn gui_repair_loop_blocks_when_ai_context_contract_is_missing() {
    let root = unique_temp_dir("gui-repair-loop-missing-contract");
    let workflow_dir = root.join("workflow");
    let output = workflow_dir.join("gui_repair_context.json");
    fs::create_dir_all(&workflow_dir).unwrap();
    fs::write(
        workflow_dir.join("gui_request_workflow.json"),
        "{\n  \"schema\": \"hoi4skill.gui_request_workflow.v1\",\n  \"status\": \"intent_blocked\",\n  \"ok\": false,\n  \"blockers\": [\"unknown_gui_kind\"]\n}\n",
    )
    .unwrap();
    fs::write(
        workflow_dir.join("gui_related_code_context.json"),
        "{\n  \"schema\": \"hoi4skill.gui_related_code_context.v1\",\n  \"query_count\": 0\n}\n",
    )
    .unwrap();

    let err = cmd_gui_repair_loop(&[
        "--workflow-dir".to_string(),
        workflow_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-repair-loop did not produce a safe repair context");
    assert!(report.contains("\"schema\": \"hoi4skill.gui_repair_loop.v1\""));
    assert!(report.contains("\"status\": \"missing_ai_context_contract\""));
    assert!(report.contains("\"repair_context_ready\": false"));
    assert!(report.contains("ai_context_contract_missing_or_allows_final_code"));
    assert!(report.contains("\"final_clausewitz_write_allowed\": false"));
}

#[test]
fn gui_game_smoke_report_requires_runtime_evidence_and_feeds_playability_gate() {
    let root = unique_temp_dir("gui-game-smoke-report");
    let mod_root = root.join("mod");
    let apply_report = root.join("applied_gui_intent.json");
    let error_report = root.join("gui_error_regression.json");
    let visual_report = root.join("gui_visual_smoke.json");
    let launch_plan = root.join("gui_runtime_launch_plan.json");
    let screenshot = root.join("gui.png");
    let game_smoke = root.join("gui_game_smoke.json");
    let blocked_game_smoke = root.join("blocked_gui_game_smoke.json");
    let weak_game_smoke = root.join("weak_game_smoke.json");
    let gate_output = root.join("gui_playability_gate.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"final_check_ok\": true,\n  \"strict_validation_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(&error_report, "{\n  \"ok\": true\n}\n").unwrap();
    fs::write(&visual_report, "{\n  \"visual_passed\": true\n}\n").unwrap();
    fs::write(
        &launch_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\",\n  \"launch_plan_ready\": true\n}\n",
    )
    .unwrap();
    fs::write(&screenshot, "fake screenshot").unwrap();
    fs::write(&weak_game_smoke, "{\n  \"ok\": true\n}\n").unwrap();

    let err = cmd_gui_playability_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-smoke".to_string(),
        weak_game_smoke.to_string_lossy().to_string(),
        "--require-game-smoke".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert_eq!(err, "gui-playability-gate did not pass");

    let err = cmd_gui_game_smoke_report(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-launched".to_string(),
        "--mod-enabled".to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "button clicked in game".to_string(),
        "--require-launch-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_game_smoke.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_game_smoke).unwrap();
    assert_eq!(err, "gui-game-smoke-report did not pass");
    assert!(blocked.contains("\"launch_plan_passed\": false"));
    assert!(blocked.contains("\"status\": \"blocked_launch_plan\""));

    cmd_gui_game_smoke_report(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-launch-plan".to_string(),
        launch_plan.to_string_lossy().to_string(),
        "--gui-error-regression".to_string(),
        error_report.to_string_lossy().to_string(),
        "--gui-visual-smoke".to_string(),
        visual_report.to_string_lossy().to_string(),
        "--game-launched".to_string(),
        "--mod-enabled".to_string(),
        "--window-name".to_string(),
        "test_gui_window".to_string(),
        "--window-opened".to_string(),
        "--screenshot".to_string(),
        screenshot.to_string_lossy().to_string(),
        "--text-fit-ok".to_string(),
        "--click-evidence".to_string(),
        "button clicked in game".to_string(),
        "--require-launch-plan".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        game_smoke.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&game_smoke).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_game_smoke.v1\""));
    assert!(report.contains("\"game_smoke_passed\": true"));
    assert!(report.contains("\"game_launched\": true"));
    assert!(report.contains("\"mod_enabled\": true"));
    assert!(report.contains("\"window_opened\": true"));
    assert!(report.contains("\"launch_plan_passed\": true"));
}

#[test]
fn gui_request_workflow_resolves_indexed_sprite_and_tag_before_apply() {
    let root = unique_temp_dir("gui-request-workflow-resolve-resource");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("test_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("test_gui.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_test_gui_icon\" texturefile = \"gfx/interface/test.dds\" } }\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：显示【GFX_test_gui_icon图标】，目标：TST，刷新工业数据\n按钮图标：GFX_test_gui_icon".to_string(),
        "--prefix".to_string(),
        "indexed_resource_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"intent_generated\": true"));
    assert!(report.contains("\"query\": \"GFX_test_gui_icon图标\", \"status\": \"resolved\""));
    assert!(report.contains("\"query\": \"GFX_test_gui_icon\", \"status\": \"resolved\""));
    assert!(report.contains("\"query\": \"TST\", \"status\": \"resolved\""));
    assert!(report.contains("indexed_sprite:GFX_test_gui_icon"));
    assert!(report.contains("indexed_country_tag:TST"));
    assert!(!report.contains("unresolved_gui_placeholder:GFX_test_gui_icon图标"));
    assert!(!report.contains("unresolved_country_or_cosmetic_tag_reference:TST"));
    assert!(intent.contains("title: 工业统计界面：显示£GFX_test_gui_icon"));
    assert!(intent.contains("    sprite: GFX_test_gui_icon"));
    assert!(apply_report.contains("spriteType = \\\"GFX_test_gui_icon\\\""));
    assert!(!intent.contains("title: 工业统计界面：显示【GFX_test_gui_icon图标】"));
}

#[test]
fn gui_request_workflow_reuses_style_template_package_for_apply() {
    let root = unique_temp_dir("gui-request-workflow-style-package-reuse");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let style_output = root.join("style_package_source");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        target
            .join("common")
            .join("country_tags")
            .join("target_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_success_button\" texturefile = \"gfx/interface/success_button.dds\" }\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("success_button.dds"),
        "",
    )
    .unwrap();
    fs::write(target.join("gfx").join("interface").join("close.dds"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    cmd_gui_style_template(&[
        "--parent-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        style_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let package_manifest = style_output.join("gui_style_template_package.json");

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_manifest.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据\n目标：TST\n按钮图标：GFX_success_button".to_string(),
        "--prefix".to_string(),
        "package_reuse_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let mount_audit = read_utf8_lossy(&output_dir.join("gui_mount_audit.json")).unwrap();
    let copied_package = read_utf8_lossy(
        &output_dir
            .join("gui_style_template_package")
            .join("gui_style_template_package.json"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"applied\""));
    assert!(report.contains("\"status\": \"provided_package_reused\""));
    assert!(report.contains("gui_mount_audit.json"));
    assert!(report.contains("\"id\": \"gui_mount_audit\""));
    assert!(report.contains("\"style_template_package_source\""));
    assert!(apply_report.contains("\"style_source\": \"style_template_file\""));
    assert!(apply_report.contains("style_template_file:"));
    assert!(mount_audit.contains("\"schema\": \"hoi4skill.gui_mount_audit.v1\""));
    assert!(mount_audit.contains("\"status\": \"passed\""));
    assert!(copied_package.contains("\"schema\": \"hoi4skill.gui_style_template_package.v1\""));
}

#[test]
fn gui_request_workflow_resolves_resources_defined_in_target_mod_with_style_mod() {
    let root = unique_temp_dir("gui-request-workflow-target-resource");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::write(
        style
            .join("common")
            .join("scripted_guis")
            .join("decision_style_gui.txt"),
        "scripted_gui = {\n\tstyle_decision_gui = {\n\t\tcontext_type = decision_category\n\t\twindow_name = \"style_decision_window\"\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        style.join("interface").join("decision_style.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"style_decision_window\"\n\t\tbuttonType = {\n\t\t\tname = \"style_decision_button\"\n\t\t\tspriteType = \"GFX_button_123x34\"\n\t\t\tbuttonFont = \"Main_14_black\"\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::create_dir_all(target.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(target.join("common").join("decisions").join("categories")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("interface")).unwrap();
    fs::write(
        target
            .join("common")
            .join("country_tags")
            .join("target_tags.txt"),
        "LOC = \"countries/LOC.txt\"\n",
    )
    .unwrap();
    fs::write(
        target
            .join("common")
            .join("decisions")
            .join("categories")
            .join("target_categories.txt"),
        "local_industry_category = { icon = GFX_decision_generic_industry }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_local_gui_button\" texturefile = \"gfx/interface/local.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root.join("interface").join("vanilla_decision_icons.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_decision_generic_political_discourse\" texturefile = \"gfx/interface/decisions/generic_political_discourse.dds\" } }\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议附属本地工业面板，决议分类：local_industry_category，显示【GFX_local_gui_button图标】，国家：LOC，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--prefix".to_string(),
        "target_resource_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let apply_report = read_utf8_lossy(&output_dir.join("apply_gui_intent.json")).unwrap();
    let ai_contract = read_utf8_lossy(&output_dir.join("gui_ai_context_contract.json")).unwrap();
    let related_context =
        read_utf8_lossy(&output_dir.join("gui_related_code_context.json")).unwrap();
    let visual_plan = read_utf8_lossy(&output_dir.join("gui_visual_smoke_plan.json")).unwrap();
    let game_smoke_plan = read_utf8_lossy(&output_dir.join("gui_game_smoke_plan.json")).unwrap();
    let runtime_launch_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_launch_plan.json")).unwrap();
    let runtime_open_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_open_plan.json")).unwrap();
    let runtime_runner = read_utf8_lossy(&output_dir.join("gui_runtime_runner.json")).unwrap();
    let runtime_collect_plan =
        read_utf8_lossy(&output_dir.join("gui_runtime_evidence_collect_plan.json")).unwrap();
    let runtime_evidence_contract =
        read_utf8_lossy(&output_dir.join("gui_runtime_evidence_contract.json")).unwrap();
    let style_package_dir = output_dir.join("gui_style_template_package");
    let style_package =
        read_utf8_lossy(&style_package_dir.join("gui_style_template_package.json")).unwrap();
    let style_tokens = read_utf8_lossy(&style_package_dir.join("style_tokens.json")).unwrap();
    let control_examples =
        read_utf8_lossy(&style_package_dir.join("control_examples.json")).unwrap();
    let mount_examples = read_utf8_lossy(&style_package_dir.join("mount_examples.json")).unwrap();
    let resource_index = read_utf8_lossy(&style_package_dir.join("resource_index.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("indexed_decision_category:local_industry_category"));
    assert!(report.contains("\"smoke_summary\""));
    assert!(report.contains("\"objective_acceptance\""));
    assert!(report.contains("\"id\": \"structured_intent\", \"requirement\": \"Natural-language GUI request produced hoi4skill.gui_intent.v1 fields.\", \"ok\": true"));
    assert!(report.contains("\"id\": \"style_reuse\""));
    assert!(report.contains("\"id\": \"resource_resolution\""));
    assert!(report.contains("\"id\": \"text_alignment\""));
    assert!(report.contains("\"id\": \"strict_code_index\""));
    assert!(report.contains("\"id\": \"gui_output_audit\""));
    assert!(report.contains("\"id\": \"final_write\""));
    assert!(report.contains("\"id\": \"ai_context_contract\""));
    assert!(report.contains("\"id\": \"no_guessed_code_saved\""));
    assert!(report.contains("\"id\": \"blocking_report\""));
    assert!(report.contains("gui_ai_context_contract.json"));
    assert!(report.contains("gui_related_code_context.json"));
    assert!(report.contains("gui_visual_smoke_plan.json"));
    assert!(report.contains("gui_game_smoke_plan.json"));
    assert!(report.contains("gui_runtime_launch_plan.json"));
    assert!(report.contains("gui_runtime_open_plan.json"));
    assert!(report.contains("gui_runtime_runner.json"));
    assert!(report.contains("gui_runtime_evidence_collect_plan.json"));
    assert!(report.contains("gui_runtime_evidence_contract.json"));
    assert!(report.contains("\"id\": \"game_smoke_plan\""));
    assert!(report.contains("\"id\": \"runtime_launch_plan\""));
    assert!(report.contains("\"id\": \"runtime_open_plan\""));
    assert!(report.contains("\"id\": \"runtime_runner\""));
    assert!(report.contains("\"id\": \"runtime_collect_plan\""));
    assert!(report.contains("\"id\": \"runtime_evidence_contract\""));
    assert!(report.contains("gui_style_template_package.json"));
    assert!(report.contains("\"id\": \"style_template_package\""));
    assert!(visual_plan.contains("\"schema\": \"hoi4skill.gui_visual_smoke_plan.v1\""));
    assert!(visual_plan.contains("\"visual_passed\": false"));
    assert!(visual_plan.contains("gui-visual-smoke"));
    assert!(visual_plan.contains("gui-playability-gate"));
    assert!(visual_plan.contains("\"playability_gate_command\""));
    assert!(visual_plan.contains("\"release_gate_chain\""));
    assert!(game_smoke_plan.contains("\"schema\": \"hoi4skill.gui_game_smoke_plan.v1\""));
    assert!(game_smoke_plan.contains("\"runtime_evidence_passed\": false"));
    assert!(game_smoke_plan.contains("gui-game-smoke-report"));
    assert!(game_smoke_plan.contains("gui-playability-gate"));
    assert!(runtime_launch_plan.contains("\"schema\": \"hoi4skill.gui_runtime_launch_plan.v1\""));
    assert!(runtime_launch_plan.contains("\"launch_plan_ready\": false"));
    assert!(runtime_launch_plan.contains("\"descriptor_exists\": false"));
    assert!(runtime_launch_plan.contains("gui-game-smoke-report"));
    assert!(runtime_open_plan.contains("\"schema\": \"hoi4skill.gui_runtime_open_plan.v1\""));
    assert!(runtime_open_plan.contains("\"open_plan_ready\": false"));
    assert!(runtime_open_plan.contains("\"inference_evidence\""));
    assert!(runtime_open_plan.contains("\"click_target\""));
    assert!(runtime_open_plan.contains("gui-runtime-evidence-contract"));
    assert!(runtime_runner.contains("\"schema\": \"hoi4skill.gui_runtime_runner.v1\""));
    assert!(runtime_runner.contains("\"runner_ready\": false"));
    assert!(runtime_runner.contains("\"executed\": false"));
    assert!(runtime_collect_plan
        .contains("\"schema\": \"hoi4skill.gui_runtime_evidence_collect_plan.v1\""));
    assert!(runtime_collect_plan.contains("gui-runtime-evidence-collect"));
    assert!(runtime_collect_plan.contains("\"require_style_match\": true"));
    assert!(runtime_collect_plan.contains("--style-template-package"));
    assert!(runtime_collect_plan.contains("--require-style-match"));
    assert!(runtime_collect_plan.contains("--require-visual-tokens"));
    assert!(runtime_collect_plan.contains("--require-fonts"));
    assert!(runtime_collect_plan.contains("--require-structure"));
    assert!(runtime_collect_plan.contains("--require-visual-template"));
    assert!(runtime_collect_plan.contains("gui_runtime_style_match.json"));
    assert!(runtime_collect_plan.contains("\"runtime_evidence_collected\": false"));
    assert!(runtime_evidence_contract
        .contains("\"schema\": \"hoi4skill.gui_runtime_evidence_contract.v1\""));
    assert!(runtime_evidence_contract.contains("\"runtime_evidence_ready\": false"));
    assert!(runtime_evidence_contract.contains("gui_runtime_runner.runner_ready=true"));
    assert!(runtime_evidence_contract.contains("gui_game_smoke.launch_plan_passed=true"));
    assert!(runtime_evidence_contract.contains("raw Clausewitz GUI code"));
    assert!(style_package.contains("\"schema\": \"hoi4skill.gui_style_template_package.v1\""));
    assert!(style_package.contains("style_tokens.json"));
    assert!(style_tokens.contains("\"schema\": \"hoi4skill.gui_style_tokens.v1\""));
    assert!(control_examples.contains("\"schema\": \"hoi4skill.gui_control_examples.v1\""));
    assert!(mount_examples.contains("\"schema\": \"hoi4skill.gui_mount_examples.v1\""));
    assert!(resource_index.contains("\"schema\": \"hoi4skill.gui_resource_index.v1\""));
    assert!(report.contains("\"final_code_safety_status\": \"applied_after_final_check\""));
    assert!(report.contains("\"apply_status\": \"applied\""));
    assert!(report.contains("\"apply_final_code_safety_status\": \"written_after_final_check\""));
    assert!(report.contains("\"output_audit_ok\": true"));
    assert!(report.contains("\"final_check_ok\": true"));
    assert!(report.contains("\"decision_mount_written\": true"));
    assert!(report.contains("common/decisions/categories/target_resource_panel_gui_mount.txt"));
    assert!(report.contains("common/scripted_guis/target_resource_panel_gui.txt"));
    assert!(report.contains("interface/target_resource_panel_window.gui"));
    assert!(
        report.contains("localisation/simp_chinese/target_resource_panel_gui_l_simp_chinese.yml")
    );
    assert!(report.contains("indexed_sprite:GFX_local_gui_button"));
    assert!(report.contains("indexed_country_tag:LOC"));
    assert!(!report.contains("unknown_decision_category_mount:local_industry_category"));
    assert!(!report.contains("unresolved_gui_placeholder:GFX_local_gui_button图标"));
    assert!(!report.contains("unresolved_country_or_cosmetic_tag_reference:LOC"));
    assert!(intent.contains("decision_category: local_industry_category"));
    assert!(intent.contains("£GFX_local_gui_button"));
    assert!(!intent.contains("    sprite: GFX_local_gui_button"));
    assert!(!apply_report.contains("spriteType = \\\"GFX_local_gui_button\\\""));
    assert!(ai_contract.contains("\"schema\": \"hoi4skill.gui_ai_context_contract.v1\""));
    assert!(ai_contract.contains("\"final_clausewitz_write_allowed\": true"));
    assert!(ai_contract.contains("common/decisions/categories/target_resource_panel_gui_mount.txt"));
    assert!(ai_contract.contains("never direct Clausewitz"));
    assert!(related_context.contains("\"schema\": \"hoi4skill.gui_related_code_context.v1\""));
    assert!(related_context.contains("\"status\": \"related_code_candidates_ready\""));
    assert!(related_context.contains("\"query\": \"GFX_local_gui_button\""));
    assert!(related_context.contains("sprite:GFX_local_gui_button"));
    assert!(related_context.contains("\"retrieval_status\": \"source_snippets_ready\""));
    assert!(related_context.contains("\"candidate_evidence\""));
    assert!(related_context.contains("\"relative_path\": \"interface/target_gui.gfx\""));
    assert!(related_context.contains("\"snippet\": \"spriteTypes = { spriteType = { name = \\\"GFX_local_gui_button\\\" texturefile = \\\"gfx/interface/local.dds\\\" } }\""));
}

#[test]
fn gui_request_workflow_resolves_parent_mount_and_country_placeholder() {
    let root = unique_temp_dir("gui-request-workflow-resolve-mount-country");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::create_dir_all(game_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("test_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("localisation")
            .join("simp_chinese")
            .join("test_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST:0 \"测试国\"\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "顶部工业界面：显示测试国旗帜并刷新".to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--title".to_string(),
        "显示【测试国国旗】".to_string(),
        "--prefix".to_string(),
        "mount_country_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let mount_catalog = read_utf8_lossy(&output_dir.join("gui_mount_catalog.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"kind\": \"parent_window_token_mount\""));
    assert!(report.contains("gui_mount_catalog.json"));
    assert!(report.contains("style_parent_window_token:top_bar"));
    assert!(report.contains("compiled_placeholder:[TST.GetFlag]"));
    assert!(mount_catalog.contains("\"schema\": \"hoi4skill.gui_mount_catalog.v1\""));
    assert!(mount_catalog.contains("\"topbar_mount\": {\"ready\": true"));
    assert!(mount_catalog.contains("\"token\": \"top_bar\""));
    assert!(mount_catalog.contains("parent_window_token:top_bar"));
    assert!(intent.contains("parent_window_token: top_bar"));
    assert!(intent.contains("title: 显示[TST.GetFlag]"));
    assert!(!intent.contains("title: 显示【测试国国旗】"));
}

#[test]
fn gui_request_workflow_extracts_decision_category_from_request_text() {
    let root = unique_temp_dir("gui-request-workflow-decision-category-text");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(
        game_root
            .join("common")
            .join("decisions")
            .join("categories"),
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("decisions")
            .join("categories")
            .join("test_categories.txt"),
        "test_industry_category = { icon = GFX_decision_generic_industry }\n",
    )
    .unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议附属工业面板，决议分类：test_industry_category，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--prefix".to_string(),
        "decision_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    let mount_catalog = read_utf8_lossy(&output_dir.join("gui_mount_catalog.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"kind\": \"decision_category_mount\""));
    assert!(report.contains("gui_mount_catalog.json"));
    assert!(report.contains("indexed_decision_category:test_industry_category"));
    assert!(!report.contains("unknown_decision_category_mount:test_industry_category"));
    assert!(mount_catalog.contains("\"decision_attached\": {\"ready\": true"));
    assert!(mount_catalog.contains("\"decision_category\": \"test_industry_category\""));
    assert!(mount_catalog.contains("indexed_decision_category:test_industry_category"));
    assert!(intent.contains("decision_category: test_industry_category"));
}

#[test]
fn gui_request_workflow_blocks_unknown_decision_category_with_candidate() {
    let root = unique_temp_dir("gui-request-workflow-decision-category-block");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(
        game_root
            .join("common")
            .join("decisions")
            .join("categories"),
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("decisions")
            .join("categories")
            .join("game_categories.txt"),
        "real_industry_category = { icon = GFX_decision_generic_industry }\n",
    )
    .unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议附属工业面板，决议分类：invented_industry_category，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--prefix".to_string(),
        "bad_decision_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    let ai_contract = read_utf8_lossy(&output_dir.join("gui_ai_context_contract.json")).unwrap();
    let mount_catalog = read_utf8_lossy(&output_dir.join("gui_mount_catalog.json")).unwrap();
    let related_context =
        read_utf8_lossy(&output_dir.join("gui_related_code_context.json")).unwrap();
    assert!(!output_dir.join("gui_intent.md").exists());
    assert!(!target.join("common").join("scripted_guis").exists());
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("gui_mount_catalog.json"));
    assert!(report.contains("unknown_decision_category_mount:invented_industry_category"));
    assert!(report.contains("candidate_decision_category:real_industry_category"));
    assert!(report.contains("\"role\": \"decision_category_mount_candidate\""));
    assert!(report.contains("decision_attached_gui_requires_indexed_decision_category"));
    assert!(report.contains("\"written_to_mod\": false"));
    assert!(!report.contains("buttonType ="));
    assert!(ai_contract.contains("\"intent_authoring_allowed\": false"));
    assert!(ai_contract.contains("\"final_clausewitz_write_allowed\": false"));
    assert!(ai_contract.contains("gui_mount_catalog.json"));
    assert!(ai_contract.contains("Use gui_mount_catalog.json"));
    assert!(ai_contract.contains("unknown_decision_category_mount:invented_industry_category"));
    assert!(ai_contract.contains("gui_related_code_context.json"));
    assert!(mount_catalog.contains("\"schema\": \"hoi4skill.gui_mount_catalog.v1\""));
    assert!(mount_catalog.contains("\"decision_category\": \"real_industry_category\""));
    assert!(mount_catalog.contains("indexed_decision_category:real_industry_category"));
    assert!(related_context.contains("\"schema\": \"hoi4skill.gui_related_code_context.v1\""));
    assert!(related_context.contains("\"kind\": \"decision_category\""));
    assert!(related_context.contains("decision_category:real_industry_category"));
    assert!(related_context.contains("\"retrieval_status\": \"source_snippets_ready\""));
    assert!(related_context
        .contains("\"relative_path\": \"common/decisions/categories/game_categories.txt\""));
    assert!(related_context.contains("\"line\": 1"));
    assert!(related_context.contains(
        "\"snippet\": \"real_industry_category = { icon = GFX_decision_generic_industry }\""
    ));
    assert!(related_context.contains("do not invent final GUI code"));
}

#[test]
fn gui_request_workflow_extracts_parent_token_from_request_text() {
    let root = unique_temp_dir("gui-request-workflow-parent-token-text");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "顶部工业面板，挂载点: top_bar，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--prefix".to_string(),
        "parent_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"kind\": \"parent_window_token_mount\""));
    assert!(report.contains("style_parent_window_token:top_bar"));
    assert!(intent.contains("parent_window_token: top_bar"));
}

#[test]
fn gui_request_workflow_blocks_unknown_parent_token_from_request_text() {
    let root = unique_temp_dir("gui-request-workflow-parent-token-block");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "顶部工业面板，挂载点: invented_tab，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--prefix".to_string(),
        "bad_parent_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("unknown_parent_window_token_mount:invented_tab"));
    assert!(report.contains("candidate_parent_window_token:top_bar"));
    assert!(report.contains("\"intent_generated\": false"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(report.contains("\"role\": \"parent_window_token_candidate\""));
    assert!(report.contains("topbar_or_parent_mount_requires_indexed_parent_window_token"));
    assert!(!report.contains("candidate_unverified_not_written"));
    assert!(!report.contains("buttonType ="));
    assert!(report.contains("\"written_to_mod\": false"));
}

#[test]
fn gui_request_workflow_extracts_map_window_from_request_text() {
    let root = unique_temp_dir("gui-request-workflow-map-window-text");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "地图工业面板，地图窗口：style_standalone_window，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "map_window".to_string(),
        "--prefix".to_string(),
        "map_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    let intent = read_utf8_lossy(&output_dir.join("gui_intent.md")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"kind\": \"map_window_mount\""));
    assert!(report.contains("style_window:style_standalone_window"));
    assert!(!report.contains("unknown_map_window_mount:style_standalone_window"));
    assert!(intent.contains("map_window: style_standalone_window"));
}

#[test]
fn gui_request_workflow_blocks_unknown_map_window_from_request_text() {
    let root = unique_temp_dir("gui-request-workflow-map-window-block");
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("workflow.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(&target).unwrap();
    fs::create_dir_all(&game_root).unwrap();

    let err = cmd_gui_request_workflow(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "地图工业面板，地图窗口：invented_map_window，刷新工业数据".to_string(),
        "--gui-kind".to_string(),
        "map_window".to_string(),
        "--prefix".to_string(),
        "bad_map_text_panel".to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-request-workflow did not pass");
    assert!(report.contains("\"status\": \"intent_blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("unknown_map_window_mount:invented_map_window"));
    assert!(report.contains("candidate_style_window:style_standalone_window"));
    assert!(report.contains("\"intent_generated\": false"));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
    assert!(report.contains("gui_evidence_required"));
    assert!(report.contains("\"role\": \"map_window_candidate\""));
    assert!(report.contains("map_window_gui_requires_indexed_map_window_evidence"));
    assert!(!report.contains("candidate_unverified_not_written"));
    assert!(!report.contains("buttonType ="));
    assert!(report.contains("\"written_to_mod\": false"));
}

#[test]
fn gui_output_audit_accepts_generated_gui_files() {
    let root = unique_temp_dir("gui-output-audit-generated");
    let target = root.join("target_mod");
    let audit_output = root.join("gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"test_gui_window\"\n\t\tvisible = { has_country_flag = open_test_gui }\n\t\teffects = {\n\t\t\tclose_test_gui_click = { close_test_gui = yes }\n\t\t\trefresh_button_click = { refresh_test_gui = yes }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" }\n\t\tbuttonType = { name = \"close_test_gui\" quadTextureSprite = \"GFX_closebutton\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_button_123x34\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_gui_title:0 \"测试界面\"\n test_gui_refresh_button_text:0 \"刷新\"\n",
    )
    .unwrap();
    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        audit_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&audit_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.gui_output_audit.v1\""));
    assert!(report.contains("\"ok\": true"));
    assert!(report
        .contains("\"final_code_safety_status\": \"candidate_only_requires_strict_code_index\""));
    assert!(report.contains("\"strict_code_index\": false"));
    assert!(report.contains("\"interface_control_type_counts\""));
    assert!(report.contains("\"control_type\": \"buttonType\""));
    assert!(report.contains("\"control_type\": \"instantTextBoxType\""));
    assert!(report.contains("\"recommended_game_code_count\": 0"));
    assert!(report.contains("\"recommended_game_code_status\": \"none\""));
    assert!(report.contains("\"blocking_count\": 0"));
}

#[test]
fn gui_output_audit_blocks_apply_and_open_plan_mismatch() {
    let root = unique_temp_dir("gui-output-audit-plan-mismatch");
    let target = root.join("target_mod");
    let apply_report = root.join("applied_gui_intent.json");
    let open_plan = root.join("gui_runtime_open_plan.json");
    let blocked_output = root.join("blocked_gui_output_audit.json");
    let passed_output = root.join("passed_gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\twindow_name = \"wrong_window\"\n\t\teffects = {\n\t\t\tother_button_click = { refresh_test_gui = yes }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("wrong_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"wrong_window\"\n\t\tbuttonType = { name = \"other_button\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        &apply_report,
        "{\n  \"schema\": \"hoi4skill.apply_gui_intent.v1\",\n  \"ok\": true,\n  \"scripted_gui_id\": \"test_gui_main\",\n  \"window_name\": \"expected_window\",\n  \"changed_files\": [\"common/scripted_guis/test_gui_main.txt\", \"interface/wrong_window.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        &open_plan,
        "{\n  \"schema\": \"hoi4skill.gui_runtime_open_plan.v1\",\n  \"open_plan_ready\": true,\n  \"window_name\": \"expected_window\",\n  \"click_target\": \"refresh_button\",\n  \"open_effect\": \"open_test_gui_effect\",\n  \"open_flag\": \"open_test_gui_flag\",\n  \"checks\": {\"mount_index_ready\": true}\n}\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-output-audit did not pass");
    assert!(blocked.contains("\"plan_audit_requested\": true"));
    assert!(blocked.contains("\"plan_audit_ready\": false"));
    assert!(
        blocked.contains("output_plan_scripted_gui_window_mismatch:test_gui_main:expected_window")
    );
    assert!(blocked.contains("output_plan_missing_window:expected_window"));
    assert!(blocked.contains("output_plan_missing_click_target:refresh_button"));
    assert!(blocked.contains("output_plan_missing_open_effect:open_test_gui_effect"));
    assert!(blocked.contains("output_plan_missing_open_flag:open_test_gui_flag"));
    assert!(blocked.contains(
        "scripted_gui_action_helper_missing_scripted_effect:test_gui_main:refresh_test_gui"
    ));
    assert!(blocked.contains("Define the missing open/close helper in common/scripted_effects"));
    assert!(blocked.contains("\"role\": \"gui_evidence_required\""));
    assert!(blocked.contains("blocked_no_clausewitz_candidate"));

    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\twindow_name = \"expected_window\"\n\t\tvisible = { has_country_flag = open_test_gui_flag }\n\t\teffects = {\n\t\t\trefresh_button_click = { refresh_test_gui = yes }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("expected_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"expected_window\"\n\t\tbuttonType = { name = \"refresh_button\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::create_dir_all(target.join("common").join("scripted_effects")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_effects")
            .join("test_gui_main.txt"),
        "open_test_gui_effect = {\n\tset_country_flag = open_test_gui_flag\n}\nrefresh_test_gui = {\n}\n",
    )
    .unwrap();

    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--apply-report".to_string(),
        apply_report.to_string_lossy().to_string(),
        "--runtime-open-plan".to_string(),
        open_plan.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"plan_audit_requested\": true"));
    assert!(passed.contains("\"plan_audit_ready\": true"));
    assert!(
        passed.contains("scripted_gui_window:test_gui_main-&gt;expected_window")
            || passed.contains("scripted_gui_window:test_gui_main->expected_window")
    );
    assert!(passed.contains("click_target:refresh_button"));
    assert!(passed.contains("open_effect:open_test_gui_effect"));
    assert!(passed.contains("open_flag:open_test_gui_flag"));
}

#[test]
fn gui_output_audit_requires_parent_style_token_reuse_when_style_package_is_provided() {
    let root = unique_temp_dir("gui-output-audit-style-reuse");
    let target = root.join("target_mod");
    let package_dir = root.join("style_package");
    let blocked_output = root.join("blocked_gui_output_audit.json");
    let passed_output = root.join("passed_gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": [\"M:/parent\"],\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"close_sprites\": [\"GFX_parent_close_button\"],\n  \"parent_window_tokens\": [\"top_bar\"],\n  \"structure_signatures\": [\"structure:has_button\", \"structure:has_text_area\", \"structure:text_and_button_family\"],\n  \"style_token_evidence\": [\"font:hoi_18mbs:parent.gui\", \"button_sprite:GFX_parent_button:parent.gui\", \"close_sprite:GFX_parent_close_button:parent.gui\", \"structure:structure:has_button:parent.gui\", \"structure:structure:has_text_area:parent.gui\"],\n  \"control_type_evidence\": [\"control_type:buttonType:parent.gui:line1\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_button\", \"GFX_parent_close_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"test_gui_window\"\n\t\teffects = { refresh_button_click = { refresh_test_gui = yes } }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_16mbs\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_generic_button\" buttonFont = \"hoi_16mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_gui_title:0 \"测试界面\"\n test_gui_refresh_button_text:0 \"刷新\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-output-audit did not pass");
    assert!(blocked.contains("\"style_audit_requested\": true"));
    assert!(blocked.contains("\"style_token_reuse_ready\": false"));
    assert!(blocked.contains("\"style_structure_reuse_ready\": true"));
    assert!(blocked.contains("\"style_token_missing\": [\"font\", \"sprite\"]"));
    assert!(blocked.contains("style_token_reuse_not_observed_in_output"));
    assert!(blocked.contains("\"role\": \"gui_style_reuse_evidence_required\""));
    assert!(blocked.contains("blocked_no_clausewitz_candidate"));

    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();

    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"style_token_reuse_ready\": true"));
    assert!(passed.contains("\"style_structure_reuse_ready\": true"));
    assert!(passed.contains("\"style_token_matches\""));
    assert!(passed.contains("font:hoi_18mbs"));
    assert!(passed.contains("sprite:GFX_parent_button"));
    assert!(passed.contains("control_type:buttonType"));
}

#[test]
fn gui_output_audit_blocks_parent_style_structure_mismatch_even_when_tokens_match() {
    let root = unique_temp_dir("gui-output-audit-style-structure");
    let target = root.join("target_mod");
    let package_dir = root.join("style_package");
    let blocked_output = root.join("blocked_gui_output_audit.json");
    let passed_output = root.join("passed_gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": [\"M:/parent\"],\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_button\", \"GFX_parent_panel_bg\", \"GFX_parent_close_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"close_sprites\": [\"GFX_parent_close_button\"],\n  \"panel_sprites\": [\"GFX_parent_panel_bg\"],\n  \"parent_window_tokens\": [\"top_bar\"],\n  \"structure_signatures\": [\"structure:has_close_button\", \"structure:has_panel_sprite\"],\n  \"style_token_evidence\": [\"font:hoi_18mbs:parent.gui\", \"button_sprite:GFX_parent_button:parent.gui\", \"panel_sprite:GFX_parent_panel_bg:parent.gui\", \"close_sprite:GFX_parent_close_button:parent.gui\", \"structure:structure:has_close_button:parent.gui\", \"structure:structure:has_panel_sprite:parent.gui\"],\n  \"control_type_evidence\": [\"control_type:button:parent.gui:line1\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_button\", \"GFX_parent_panel_bg\", \"GFX_parent_close_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"test_gui_window\"\n\t\teffects = { refresh_button_click = { refresh_test_gui = yes } }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_gui_title:0 \"测试界面\"\n test_gui_refresh_button_text:0 \"刷新\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-output-audit did not pass");
    assert!(blocked.contains("\"style_token_reuse_ready\": true"));
    assert!(blocked.contains("\"style_structure_reuse_ready\": false"));
    assert!(blocked.contains("style_structure_reuse_not_observed_in_output"));
    assert!(blocked.contains("\"role\": \"gui_style_structure_evidence_required\""));

    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tquadTextureSprite = \"GFX_parent_panel_bg\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"close_test_gui\" quadTextureSprite = \"GFX_parent_close_button\" buttonFont = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"style_structure_reuse_ready\": true"));
    assert!(passed.contains("structure:has_close_button"));
    assert!(passed.contains("structure:has_panel_sprite"));
}

#[test]
fn gui_output_audit_blocks_parent_style_component_mismatch_even_when_tokens_match() {
    let root = unique_temp_dir("gui-output-audit-style-component");
    let target = root.join("target_mod");
    let package_dir = root.join("style_package");
    let blocked_output = root.join("blocked_gui_output_audit.json");
    let passed_output = root.join("passed_gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::create_dir_all(&package_dir).unwrap();
    fs::write(
        package_dir.join("gui_style_template_package.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_template_package.v1\",\n  \"status\": \"written\",\n  \"parent_mods\": [\"M:/parent\"],\n  \"style_tokens\": \"style_tokens.json\",\n  \"control_examples\": \"control_examples.json\",\n  \"mount_examples\": \"mount_examples.json\",\n  \"resource_index\": \"resource_index.json\"\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("style_tokens.json"),
        "{\n  \"schema\": \"hoi4skill.gui_style_tokens.v1\",\n  \"fonts\": [\"hoi_18mbs\"],\n  \"sprites\": [\"GFX_parent_button\"],\n  \"button_sprites\": [\"GFX_parent_button\"],\n  \"parent_window_tokens\": [\"top_bar\"],\n  \"structure_signatures\": [\"structure:has_button\", \"structure:has_text_area\"],\n  \"component_templates\": [\"component:pagination_buttons\"],\n  \"style_token_evidence\": [\"font:hoi_18mbs:parent.gui\", \"button_sprite:GFX_parent_button:parent.gui\", \"structure:structure:has_button:parent.gui\", \"component_template:component:pagination_buttons:parent.gui\"],\n  \"control_type_evidence\": [\"control_type:button:parent.gui:line1\"]\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("control_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_control_examples.v1\",\n  \"controls\": []\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("mount_examples.json"),
        "{\n  \"schema\": \"hoi4skill.gui_mount_examples.v1\",\n  \"examples\": {},\n  \"mount_contracts\": {}\n}\n",
    )
    .unwrap();
    fs::write(
        package_dir.join("resource_index.json"),
        "{\n  \"schema\": \"hoi4skill.gui_resource_index.v1\",\n  \"sprites\": [\"GFX_parent_button\"],\n  \"fonts\": [\"hoi_18mbs\"],\n  \"evidence\": [\"parent.gui\"]\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui_main.txt"),
        "scripted_gui = {\n\ttest_gui_main = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"test_gui_window\"\n\t\teffects = { refresh_button_click = { refresh_test_gui = yes } }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_gui_title:0 \"测试界面\"\n test_gui_refresh_button_text:0 \"刷新\"\n test_gui_prev_page_text:0 \"上一页\"\n test_gui_next_page_text:0 \"下一页\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert_eq!(err, "gui-output-audit did not pass");
    assert!(blocked.contains("\"style_token_reuse_ready\": true"));
    assert!(blocked.contains("\"style_structure_reuse_ready\": true"));
    assert!(blocked.contains("\"style_component_reuse_ready\": false"));
    assert!(blocked.contains("style_component_reuse_not_observed_in_output"));
    assert!(blocked.contains("style_component_missing:component:pagination_buttons"));
    assert!(blocked.contains("\"role\": \"gui_style_component_evidence_required\""));

    fs::write(
        target.join("interface").join("test_gui_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_gui_window\"\n\t\tinstantTextBoxType = { name = \"test_gui_title\" text = \"test_gui_title\" font = \"hoi_18mbs\" }\n\t\tbuttonType = { name = \"prev_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_prev_page_text\" }\n\t\tbuttonType = { name = \"next_page_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_next_page_text\" }\n\t\tbuttonType = { name = \"refresh_button\" spriteType = \"GFX_parent_button\" buttonFont = \"hoi_18mbs\" text = \"test_gui_refresh_button_text\" }\n\t}\n}\n",
    )
    .unwrap();
    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-template-package".to_string(),
        package_dir
            .join("gui_style_template_package.json")
            .to_string_lossy()
            .to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui_main.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"ok\": true"));
    assert!(passed.contains("\"style_component_reuse_ready\": true"));
    assert!(passed.contains("\"style_component_matches\": [\"component:pagination_buttons\"]"));
}

#[test]
fn gui_output_audit_blocks_missing_button_and_localisation() {
    let root = unique_temp_dir("gui-output-audit-blocked");
    let target = root.join("target_mod");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("bad_gui.txt"),
        "scripted_gui = {\n\tbad_gui = {\n\t\tcontext_type = player_context\n\t\twindow_name = \"bad_window\"\n\t\teffects = {\n\t\t\tmissing_button_click = { bad_effect = yes }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("bad_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"bad_window\"\n\t\tbuttonType = {\n\t\t\tname = \"other_button\"\n\t\t\tspriteType = \"<verified_GFX_button_sprite>\"\n\t\t\ttext = \"missing_bad_gui_text\"\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("bad_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n bad_other_key:0 \"坏\"\n",
    )
    .unwrap();
    let output = root.join("gui_output_audit.json");

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/scripted_guis/bad_gui.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-output-audit did not pass");
    assert!(report.contains("\"ok\": false"));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains(
        "scripted_gui_click_handler_missing_interface_button:bad_gui:missing_button_click"
    ));
    assert!(report.contains("interface_text_missing_localisation:missing_bad_gui_text"));
    assert!(report.contains("interface_sprite_unresolved_template:<verified_GFX_button_sprite>"));
    assert!(report.contains("\"interface_sprite_ref_count\": 1"));
    assert!(report.contains("\"recommended_game_code\""));
    assert!(report.contains("\"recommended_game_code_count\": 2"));
    assert!(report.contains("\"recommended_game_code_status\": \"mixed_evidence_and_candidates\""));
    assert!(report.contains("\"recommended_syntax_count\":"));
    assert!(report.contains("For every scripted_gui click handler"));
    assert!(report.contains("Add missing GUI localisation"));
    assert!(report.contains("Register GUI sprite refs in interface"));
    assert!(report.contains("\"role\": \"localisation_candidate\""));
    assert!(report.contains("missing_bad_gui_text:0 \\\"<user-approved visible GUI text>\\\""));
    assert!(report.contains("\"role\": \"gui_evidence_required\""));
    assert!(report.contains("blocked_no_clausewitz_candidate"));
}

#[test]
fn gui_output_audit_blocks_interface_window_without_scripted_gui_registration() {
    let root = unique_temp_dir("gui-output-audit-unregistered-window");
    let target = root.join("target_mod");
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target.join("interface").join("lonely_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"lonely_window\"\n\t\tbuttonType = {\n\t\t\tname = \"close_button\"\n\t\t\ttext = \"lonely_close_text\"\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("lonely_window_l_simp_chinese.yml"),
        "l_simp_chinese:\n lonely_close_text:0 \"关闭\"\n",
    )
    .unwrap();
    let output = root.join("gui_output_audit.json");

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--changed".to_string(),
        "interface/lonely_window.gui".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-output-audit did not pass");
    assert!(report.contains("interface_window_unregistered_in_scripted_guis:lonely_window"));
    assert!(report.contains("Interface window `lonely_window` exists but no changed common/scripted_guis entry references it"));
    assert!(report.contains("Pair common/scripted_guis/<id>.txt with interface/<window>.gui"));
    assert!(report.contains("\"recommended_syntax_count\": 1"));
}

#[test]
fn gui_output_audit_strict_code_index_blocks_unknown_sprite_ref() {
    let root = unique_temp_dir("gui-output-audit-strict-sprite");
    let game_root = root.join("game");
    let target = root.join("target_mod");
    let output = root.join("gui_output_audit.json");
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = { test_gui = { context_type = player_context window_name = \"test_window\" effects = { refresh_button_click = { refresh_test_gui = yes } } } }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gui"),
        "guiTypes = { containerWindowType = { name = \"test_window\" buttonType = { name = \"refresh_button\" spriteType = \"GFX_ai_fake_button\" text = \"test_refresh_text\" } } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_refresh_text:0 \"刷新\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-output-audit did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"final_code_safety_status\": \"blocked_no_clausewitz_candidate\""));
    assert!(report.contains("\"strict_code_index\": true"));
    assert!(report.contains("interface_sprite_unknown_in_strict_code_index:GFX_ai_fake_button"));
    assert!(report.contains("GUI sprite `GFX_ai_fake_button` is not indexed"));
    assert!(report.contains("\"recommended_game_code_count\": 1"));
    assert!(report.contains("\"recommended_game_code_status\": \"candidate_only_not_written\""));
    assert!(report.contains("\"role\": \"gui_asset_registration_candidate\""));
    assert!(report.contains("name = \\\"GFX_ai_fake_button\\\""));
    assert!(report.contains("texturefile = \\\"gfx/interface/gui/ai_fake_button.dds\\\""));
}

#[test]
fn gui_output_audit_blocks_unsupported_interface_control_type() {
    let root = unique_temp_dir("gui-output-audit-unsupported-control");
    let target = root.join("target_mod");
    let output = root.join("gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = { test_gui = { context_type = player_context window_name = \"test_window\" } }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gui"),
        "guiTypes = { containerWindowType = { name = \"test_window\" pieChartType = { name = \"bad_chart\" } } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_text:0 \"测试\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-output-audit did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("interface_control_type_unsupported:pieChartType"));
    assert!(report.contains("\"control_type\": \"pieChartType\""));
    assert!(report.contains("\"writer_supported\": false"));
}

#[test]
fn gui_output_audit_blocks_static_layout_issues() {
    let root = unique_temp_dir("gui-output-audit-layout-issues");
    let target = root.join("target_mod");
    let output = root.join("gui_output_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = { test_gui = { context_type = player_context window_name = \"test_window\" } }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gui"),
        "guiTypes = {\n\tcontainerWindowType = {\n\t\tname = \"test_window\"\n\t\tposition = { x = 0 y = 0 }\n\t\tbuttonType = {\n\t\t\tname = \"duplicate_button\"\n\t\t\tposition = { x = 10 y = 10 }\n\t\t\tsize = { width = 100 height = 30 }\n\t\t}\n\t\tbuttonType = {\n\t\t\tname = \"duplicate_button\"\n\t\t\tposition = { x = 20 y = 20 }\n\t\t\tsize = { width = 100 height = 30 }\n\t\t}\n\t\tbuttonType = {\n\t\t\tname = \"bad_size_button\"\n\t\t\tposition = { x = -1 y = 90 }\n\t\t\tsize = { width = 0 height = 30 }\n\t\t}\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_text:0 \"测试\"\n",
    )
    .unwrap();

    let err = cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(err, "gui-output-audit did not pass");
    assert!(report.contains("\"status\": \"blocked\""));
    assert!(report.contains("\"interface_layout_issue_count\":"));
    assert!(report.contains("interface_layout_duplicate_name:duplicate_button"));
    assert!(report.contains("interface_layout_negative_position:bad_size_button"));
    assert!(report.contains("interface_layout_invalid_size:bad_size_button"));
    assert!(report.contains("interface_layout_rect_overlap"));
    assert!(report.contains("\"role\": \"gui_layout_repair_candidate\""));
}

#[test]
fn gui_output_audit_strict_code_index_accepts_indexed_sprite_ref() {
    let root = unique_temp_dir("gui-output-audit-strict-sprite-ok");
    let game_root = root.join("game");
    let target = root.join("target_mod");
    let output = root.join("gui_output_audit.json");
    fs::create_dir_all(&game_root).unwrap();
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = { test_gui = { context_type = player_context window_name = \"test_window\" effects = { refresh_button_click = { refresh_test_gui = yes } } } }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gui"),
        "guiTypes = { containerWindowType = { name = \"test_window\" buttonType = { name = \"refresh_button\" spriteType = \"GFX_indexed_button\" text = \"test_refresh_text\" } } }\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gfx"),
        "spriteTypes = { spriteType = { name = \"GFX_indexed_button\" texturefile = \"gfx/interface/indexed_button.dds\" } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_refresh_text:0 \"刷新\"\n",
    )
    .unwrap();

    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"status\": \"passed\""));
    assert!(report.contains("\"final_code_safety_status\": \"passed_strict_code_index\""));
    assert!(report.contains("\"strict_code_index\": true"));
    assert!(!report.contains("interface_sprite_unknown_in_strict_code_index"));
}

#[test]
fn gui_output_audit_can_learn_style_reuse_directly_from_parent_mod() {
    let root = unique_temp_dir("gui-output-audit-parent-style");
    let parent = root.join("parent_mod");
    let target = root.join("target_mod");
    let output = root.join("gui_output_audit.json");
    write_gui_intent_test_style_mod(&parent);
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("test_gui.txt"),
        "scripted_gui = {\n\ttest_gui = {\n\t\tcontext_type = player_context\n\t\tparent_window_token = top_bar\n\t\twindow_name = \"test_window\"\n\t\teffects = { style_refresh_button_click = { refresh_test_gui = yes } }\n\t}\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("test_window.gui"),
        "guiTypes = { containerWindowType = { name = \"test_window\" instantTextBoxType = { name = \"test_title\" font = \"hoi_30header\" text = \"test_title\" } buttonType = { name = \"close_style_gui\" quadTextureSprite = \"GFX_closebutton\" buttonFont = \"Main_14_black\" } buttonType = { name = \"style_refresh_button\" spriteType = \"GFX_button_123x34\" buttonFont = \"Main_14_black\" text = \"test_refresh_text\" } } }\n",
    )
    .unwrap();
    fs::write(
        target
            .join("localisation")
            .join("simp_chinese")
            .join("test_gui_l_simp_chinese.yml"),
        "l_simp_chinese:\n test_title:0 \"测试界面\"\n test_refresh_text:0 \"刷新\"\n",
    )
    .unwrap();

    cmd_gui_output_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--parent-mod".to_string(),
        parent.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/scripted_guis/test_gui.txt".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"style_audit_requested\": true"));
    assert!(report.contains("\"style_token_reuse_ready\": true"));
    assert!(report.contains("font:"));
    assert!(report.contains("sprite:GFX_button_123x34"));
    assert!(report.contains("parent_window_token:top_bar"));
}

pub(super) fn write_gui_intent_test_style_mod(style: &Path) {
    let scripted_gui_dir = style.join("common").join("scripted_guis");
    let effects_dir = style.join("common").join("scripted_effects");
    let interface_dir = style.join("interface");
    fs::create_dir_all(&scripted_gui_dir).unwrap();
    fs::create_dir_all(&effects_dir).unwrap();
    fs::create_dir_all(&interface_dir).unwrap();
    fs::write(
        scripted_gui_dir.join("style_gui.txt"),
        "scripted_gui = {\n  style_standalone_gui = { context_type = player_context parent_window_token = top_bar window_name = \"style_standalone_window\" visible = { has_country_flag = open_style_gui } effects = { close_style_gui_click = { clr_country_flag = open_style_gui } } }\n}\n",
    )
    .unwrap();
    fs::write(
        effects_dir.join("style_gui_effects.txt"),
        "open_style_gui = { set_country_flag = open_style_gui set_temp_variable = { temp_style_gui = 1 } custom_effect_tooltip = style_gui_tt }\nclose_style_gui = { clr_country_flag = open_style_gui }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gui"),
        "guiTypes = { containerWindowType = { name = \"style_standalone_window\" instantTextBoxType = { name = \"style_title\" font = \"hoi_30header\" text = \"style_title\" } buttonType = { name = \"close_style_gui\" quadTextureSprite = \"GFX_closebutton\" buttonFont = \"Main_14_black\" } buttonType = { name = \"style_refresh_button\" spriteType = \"GFX_button_123x34\" buttonFont = \"Main_14_black\" } } }\n",
    )
    .unwrap();
    fs::write(
        interface_dir.join("style_gui.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n spriteType = { name = \"GFX_button_123x34\" texturefile = \"gfx/interface/button.dds\" }\n}\n",
    )
    .unwrap();
}

pub(super) fn write_gui_apply_test_game_root(game_root: &Path) {
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\nset_temp_variable = {}\ncustom_effect_tooltip = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
}

pub(super) fn valid_gui_ai_context_contract_text() -> String {
    "{\n  \"schema\": \"hoi4skill.gui_ai_context_contract.v1\",\n  \"ok\": true,\n  \"allowed_ai_output\": [\"hoi4skill.gui_intent.v1\", \"never direct Clausewitz\"],\n  \"forbidden_ai_output\": [\"raw scripted_gui\", \"raw interface .gui\"],\n  \"allowed_edit_surface\": [\"structured GUI intent only\"],\n  \"related_code_context\": \"workflow/gui_related_code_context.json\",\n  \"required_gates\": [\"apply-gui-intent --execute --final-check\", \"strict-code-index\"],\n  \"stop_conditions\": [\"Do not accept final GUI code directly from the AI\"],\n  \"final_clausewitz_write_allowed\": true,\n  \"blocking_count\": 0\n}\n".to_string()
}

pub(super) struct GuiOneShotSuccessFixture {
    pub(super) root: PathBuf,
    pub(super) target: PathBuf,
    pub(super) style: PathBuf,
    pub(super) game_root: PathBuf,
    pub(super) output_dir: PathBuf,
    pub(super) output: PathBuf,
}

pub(super) fn write_gui_one_shot_success_fixture(name: &str) -> GuiOneShotSuccessFixture {
    let root = unique_temp_dir(name);
    let target = root.join("target_mod");
    let style = root.join("style_mod");
    let game_root = root.join("game_root");
    let output_dir = root.join("workflow");
    let output = root.join("one_shot.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::create_dir_all(target.join("gfx").join("interface")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_effects")).unwrap();
    fs::create_dir_all(game_root.join("common").join("scripted_triggers")).unwrap();
    fs::create_dir_all(game_root.join("common").join("country_tags")).unwrap();
    fs::write(
        target.join("descriptor.mod"),
        "name=\"Target Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui_sprites.gfx"),
        "spriteTypes = {\n spriteType = { name = \"GFX_success_button\" texturefile = \"gfx/interface/success_button.dds\" }\n spriteType = { name = \"GFX_closebutton\" texturefile = \"gfx/interface/close.dds\" }\n}\n",
    )
    .unwrap();
    fs::write(
        target
            .join("gfx")
            .join("interface")
            .join("success_button.dds"),
        "",
    )
    .unwrap();
    fs::write(target.join("gfx").join("interface").join("close.dds"), "").unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_effects")
            .join("vanilla_effects.txt"),
        "set_country_flag = {}\nclr_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("scripted_triggers")
            .join("vanilla_triggers.txt"),
        "has_country_flag = {}\n",
    )
    .unwrap();
    fs::write(
        game_root
            .join("common")
            .join("country_tags")
            .join("test_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(game_root.join("hoi4.exe"), "").unwrap();
    GuiOneShotSuccessFixture {
        root,
        target,
        style,
        game_root,
        output_dir,
        output,
    }
}

pub(super) fn gui_one_shot_success_args(fixture: &GuiOneShotSuccessFixture) -> Vec<String> {
    vec![
        "--mod-root".to_string(),
        fixture.target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        fixture.style.to_string_lossy().to_string(),
        "--game-root".to_string(),
        fixture.game_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "工业统计界面：刷新工业数据\n目标：TST\n按钮图标：GFX_success_button".to_string(),
        "--prefix".to_string(),
        "one_shot_panel".to_string(),
        "--country-tag".to_string(),
        "TST".to_string(),
        "--open-flag".to_string(),
        "open_one_shot_panel".to_string(),
        "--expect-log-token".to_string(),
        "one_shot_panel_window".to_string(),
        "--output-dir".to_string(),
        fixture.output_dir.to_string_lossy().to_string(),
        "--require-generated".to_string(),
        "--output".to_string(),
        fixture.output.to_string_lossy().to_string(),
    ]
}

#[test]
fn gui_mount_audit_blocks_unknown_parent_token_and_accepts_style_evidence() {
    let root = unique_temp_dir("gui-mount-audit-parent-token");
    let target = root.join("target");
    let style = root.join("style");
    let output = root.join("gui_mount_audit.json");
    write_gui_intent_test_style_mod(&style);
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("target_gui.txt"),
        "scripted_gui = {\n target_gui = {\n  context_type = player_context\n  parent_window_token = bad_parent\n  window_name = \"target_window\"\n }\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("target_gui.gui"),
        "guiTypes = {\n containerWindowType = {\n  name = \"target_window\"\n  size = { width = 300 height = 200 }\n }\n}\n",
    )
    .unwrap();

    let err = cmd_gui_mount_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-mount-audit did not pass");
    assert!(blocked.contains("\"schema\": \"hoi4skill.gui_mount_audit.v1\""));
    assert!(blocked.contains("unknown_parent_window_token_mount:bad_parent"));
    assert!(blocked.contains("top_bar"));

    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("target_gui.txt"),
        "scripted_gui = {\n target_gui = {\n  context_type = player_context\n  parent_window_token = top_bar\n  window_name = \"target_window\"\n }\n}\n",
    )
    .unwrap();
    cmd_gui_mount_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--style-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "topbar_mount".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"passed\""));
    assert!(passed.contains("\"parent_window_tokens\": [\"top_bar\"]"));
}

#[test]
fn gui_mount_audit_requires_decision_attached_gui_to_be_mounted() {
    let root = unique_temp_dir("gui-mount-audit-decision");
    let target = root.join("target");
    let output = root.join("gui_mount_audit.json");
    fs::create_dir_all(target.join("common").join("scripted_guis")).unwrap();
    fs::create_dir_all(target.join("common").join("decisions")).unwrap();
    fs::create_dir_all(target.join("interface")).unwrap();
    fs::write(
        target
            .join("common")
            .join("scripted_guis")
            .join("decision_gui.txt"),
        "scripted_gui = {\n decision_gui = {\n  context_type = decision_category\n  window_name = \"decision_window\"\n }\n}\n",
    )
    .unwrap();
    fs::write(
        target.join("interface").join("decision_gui.gui"),
        "guiTypes = {\n containerWindowType = {\n  name = \"decision_window\"\n  size = { width = 300 height = 200 }\n }\n}\n",
    )
    .unwrap();

    let err = cmd_gui_mount_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let blocked = read_utf8_lossy(&output).unwrap();
    assert_eq!(err, "gui-mount-audit did not pass");
    assert!(blocked.contains("decision_attached_scripted_gui_unmounted:decision_gui"));

    fs::write(
        target
            .join("common")
            .join("decisions")
            .join("decision_category.txt"),
        "target_decision_category = {\n scripted_gui = decision_gui\n}\n",
    )
    .unwrap();
    cmd_gui_mount_audit(&[
        "--mod-root".to_string(),
        target.to_string_lossy().to_string(),
        "--gui-kind".to_string(),
        "decision_attached".to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"status\": \"passed\""));
    assert!(passed.contains("\"scripted_gui\": \"decision_gui\""));
}

#[test]
fn gui_style_template_package_writes_mount_contracts() {
    let root = unique_temp_dir("gui-style-template-mount-contracts");
    let style = root.join("style");
    let output_dir = root.join("gui_style");
    let output = root.join("gui_style_template.json");
    write_gui_intent_test_style_mod(&style);

    cmd_gui_style_template(&[
        "--parent-mod".to_string(),
        style.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let mount_examples = read_utf8_lossy(&output_dir.join("mount_examples.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(mount_examples.contains("\"mount_contracts\""));
    assert!(mount_examples.contains("\"topbar_mount\""));
    assert!(mount_examples.contains("parent_window_token must come from parent-mod style evidence"));
    assert!(mount_examples.contains("decision category id must resolve through strict-code-index"));
}

pub(super) fn complete_standalone_gui_intent_text() -> &'static str {
    "# hoi4skill.gui_intent.v1\n\n```yaml\nschema: hoi4skill.gui_intent.v1\ngui_kind: standalone\nid_prefix: test_gui\nscripted_gui_id: test_gui_main\nwindow_name: test_gui_window\ntitle: 测试界面\ndescription: 测试描述\nmount:\n  parent_window_token: top_bar\nstate_protocol:\n  open_flag: open_test_gui\n  close_button: close_test_gui_click\nscripted_effects:\n  open_effect: open_test_gui\n  close_effect: close_test_gui\nwidgets:\n  - id: close_button\n    type: button\n    localisation: 关闭\n    click_effect: close_test_gui\n  - id: refresh_button\n    type: button\n    localisation: 刷新\n    click_effect: refresh_test_gui\nlocalisation_placeholders: []\nquestions_for_user: []\n```\n"
}

#[test]
fn author_work_packages_text_keeps_effect_continuation_with_previous_lane() {
    let root = unique_temp_dir("author-work-packages-text-continuation");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &blueprint_path,
        r#"schema: "hoi4skill.large_mod_blueprint.v1"
name: "Continuation Test"
acronym: "CNT"
default_language: "simp_chinese"
summary: |-
  Test continuation routing.
countries:
regions:
systems:
  - id: decision_content
    name: Decision Content
    priority: major
  - id: dynamic_modifier_content
    name: Dynamic Modifier Content
    priority: major
milestones:
asset_needs:
localisation_languages:
  - simp_chinese
"#,
    )
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "决议：镇压资本家\n效果：稳定度 +5%\n动态修正：中国制造\n生产效率上限 +0.05".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        root.join("author_queue.json").to_string_lossy().to_string(),
    ])
    .unwrap();

    let generated = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("package_requests_from_text.md"),
    )
    .unwrap();
    fs::remove_dir_all(&root).unwrap();

    let decision_section = generated
        .split("## system_decision_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    let dynamic_section = generated
        .split("## system_dynamic_modifier_content")
        .nth(1)
        .unwrap()
        .split("## ")
        .next()
        .unwrap();
    assert!(decision_section.contains("决议：镇压资本家"));
    assert!(decision_section.contains("效果：稳定度 +5%"));
    assert!(!decision_section.contains("生产效率上限 +0.05"));
    assert!(dynamic_section.contains("动态修正：中国制造"));
    assert!(dynamic_section.contains("生产效率上限 +0.05"));
    assert!(!dynamic_section.contains("效果：稳定度 +5%"));
}

#[test]
fn large_mod_semi_auto_gate_accepts_six_lane_text_dispatch_with_ai_insurance() {
    let root = unique_temp_dir("large-mod-semiauto-gate-ready");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("semiauto_gate.json");
    let markdown = root.join("semiauto_gate.md");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &blueprint_path,
        r#"schema: "hoi4skill.large_mod_blueprint.v1"
name: "Semi Auto Gate Test"
acronym: "SAG"
default_language: "simp_chinese"
summary: |-
  Test semi-auto workflow readiness.
countries:
regions:
systems:
  - id: focus_content
    name: Focus Content
    priority: major
  - id: event_content
    name: Event Content
    priority: major
  - id: decision_content
    name: Decision Content
    priority: major
  - id: national_spirit_content
    name: National Spirit Content
    priority: major
  - id: dynamic_modifier_content
    name: Dynamic Modifier Content
    priority: major
  - id: localisation_content
    name: Localisation Content
    priority: major
milestones:
asset_needs:
localisation_languages:
  - simp_chinese
"#,
    )
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家 效果：增加民族精神 资本家的反抗；事件文案：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国成立；决议：镇压资本家 花费25政治点数 效果稳定度+5%；民族精神：资本家的反抗 稳定度 -10%；动态修正：中国制造 建造速度+10%；生产效率上限 +0.05；本地化：【国民党图标】【中华民国国旗】中华民国国民政府训政。".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        root.join("author_queue.json").to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_system_dynamic_modifier_content.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ai_output_insurance.v1\",\n  \"retrieval_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_system_dynamic_modifier_content.md"),
        "# AI Output Insurance\n\n- dynamic modifier protocol verified\n",
    )
    .unwrap();

    cmd_large_mod_semi_auto_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-ready".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
        "--markdown-output".to_string(),
        markdown.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let md = read_utf8_lossy(&markdown).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_semi_auto_gate.v1\""));
    assert!(json.contains("\"status\": \"semiauto_ready\""));
    assert!(json.contains("\"semiauto_ready\": true"));
    assert!(json.contains("\"six_lane_dispatch_ready\": true"));
    assert!(json.contains("\"author_queue_ready\": true"));
    assert!(json.contains("\"execution_queue_ready\": true"));
    assert!(json.contains("\"safety_evidence_ready\": true"));
    assert!(json.contains("\"dynamic_modifier_insurance_ready\": true"));
    assert!(json.contains("\"id\": \"national_focus\", \"request_present\": true"));
    assert!(json.contains("\"id\": \"event_chain\", \"request_present\": true"));
    assert!(json.contains("\"id\": \"decisions\", \"request_present\": true"));
    assert!(json.contains("\"id\": \"national_spirits\", \"request_present\": true"));
    assert!(json.contains("\"id\": \"dynamic_modifiers\", \"request_present\": true"));
    assert!(json.contains("\"id\": \"localisation\", \"request_present\": true"));
    assert!(md.contains("semiauto_ready: `true`"));
}

#[test]
fn large_mod_semi_auto_gate_blocks_missing_lane_and_ai_insurance() {
    let root = unique_temp_dir("large-mod-semiauto-gate-blocked");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("semiauto_gate_blocked.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &blueprint_path,
        r#"schema: "hoi4skill.large_mod_blueprint.v1"
name: "Semi Auto Gate Blocked Test"
acronym: "SGB"
default_language: "simp_chinese"
summary: |-
  Test blocked semi-auto workflow readiness.
countries:
regions:
systems:
  - id: focus_content
    name: Focus Content
    priority: major
  - id: event_content
    name: Event Content
    priority: major
  - id: decision_content
    name: Decision Content
    priority: major
  - id: national_spirit_content
    name: National Spirit Content
    priority: major
  - id: dynamic_modifier_content
    name: Dynamic Modifier Content
    priority: major
  - id: localisation_content
    name: Localisation Content
    priority: major
milestones:
asset_needs:
localisation_languages:
  - simp_chinese
"#,
    )
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：领导人宣布胜利；决议：镇压资本家；民族精神：资本家的反抗 稳定度 -10%；本地化：【国民党图标】训政。".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        root.join("author_queue.json").to_string_lossy().to_string(),
    ])
    .unwrap();

    let err = cmd_large_mod_semi_auto_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--require-ready".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    let json = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(err.contains("semiauto_ready=false"));
    assert!(json.contains("\"semiauto_ready\": false"));
    assert!(json.contains("\"six_lane_dispatch_ready\": false"));
    assert!(json.contains("\"safety_evidence_ready\": false"));
    assert!(json.contains("six_lane_dispatch:missing_dynamic_modifiers"));
    assert!(json.contains("ai_output_insurance:missing_json_or_markdown_evidence"));
}

#[test]
fn large_mod_production_evidence_refresh_writes_gate_inputs_and_records_failures() {
    let root = unique_temp_dir("large-mod-production-evidence-refresh");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("production_evidence_refresh.json");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        &blueprint_path,
        r#"schema: "hoi4skill.large_mod_blueprint.v1"
name: "Evidence Refresh Test"
acronym: "ERT"
default_language: "simp_chinese"
summary: |-
  Test production evidence refresh.
countries:
regions:
systems:
  - id: focus_content
    name: Focus Content
    priority: major
  - id: event_content
    name: Event Content
    priority: major
  - id: decision_content
    name: Decision Content
    priority: major
  - id: national_spirit_content
    name: National Spirit Content
    priority: major
  - id: dynamic_modifier_content
    name: Dynamic Modifier Content
    priority: major
  - id: localisation_content
    name: Localisation Content
    priority: major
milestones:
asset_needs:
localisation_languages:
  - simp_chinese
"#,
    )
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_author_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--text".to_string(),
        "国策：没收资本家；事件文案：【红色：领导人】宣布胜利；决议：镇压资本家；民族精神：资本家的反抗 稳定度 -10%；动态修正：中国制造 建造速度+10%；本地化：【国民党图标】训政。".to_string(),
        "--plan-only".to_string(),
        "--output".to_string(),
        root.join("author_queue.json").to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_system_dynamic_modifier_content.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ai_output_insurance.v1\",\n  \"retrieval_ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("ai_output_insurance_system_dynamic_modifier_content.md"),
        "# AI Output Insurance\n\n- dynamic modifier protocol verified\n",
    )
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let production_gate =
        read_utf8_lossy(&mod_root.join(".hoi4skill/production_gate.json")).unwrap();
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    assert!(hoi4skill_dir.join("semiauto_gate.json").is_file());
    assert!(hoi4skill_dir.join("semiauto_gate.md").is_file());
    assert!(hoi4skill_dir.join("capability_audit.json").is_file());
    assert!(hoi4skill_dir.join("content_audit.json").is_file());
    assert!(hoi4skill_dir.join("ownership_map.json").is_file());
    assert!(hoi4skill_dir.join("dependency_graph.json").is_file());
    assert!(hoi4skill_dir.join("readiness.json").is_file());
    assert!(hoi4skill_dir.join("package_context_refresh.json").is_file());
    assert!(hoi4skill_dir.join("loc_audit.json").is_file());
    assert!(hoi4skill_dir.join("gfx_audit.json").is_file());
    assert!(hoi4skill_dir.join("logic_audit.json").is_file());
    assert!(hoi4skill_dir.join("text_alignment.json").is_file());
    assert!(hoi4skill_dir
        .join("work_package_runs")
        .join("system_focus_content")
        .join("authoring")
        .join("context.md")
        .is_file());
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\""));
    assert!(json.contains("\"id\": \"semiauto_gate\", \"ok\": true"));
    assert!(json.contains("\"id\": \"ownership_map\", \"ok\": true"));
    assert!(json.contains("\"id\": \"dependency_graph\", \"ok\": true"));
    assert!(json.contains("\"id\": \"package_context_refresh\", \"ok\": true"));
    assert!(json.contains("\"id\": \"ai_context_contract\", \"ok\": true"));
    assert!(json.contains("\"id\": \"text_alignment\", \"ok\": false"));
    assert!(json.contains("\"id\": \"production_gate\""));
    assert!(production_gate.contains("\"schema\": \"hoi4skill.large_mod_production_gate.v1\""));
    assert!(production_gate.contains("\"package_context_ok\": true"));
    assert!(production_gate.contains("\"id\": \"ai_context_contract\""));
    assert!(!production_gate.contains("ai_context_contract:missing_report"));
    assert!(!production_gate.contains("package_context:system_focus_content:missing_context"));
    assert!(!production_gate.contains("ownership_map:missing_report"));
    assert!(!production_gate.contains("dependency_graph:missing_report"));
    assert!(!production_gate.contains("localisation_audit:missing_report"));
    assert!(!production_gate.contains("gfx_audit:missing_report"));
    assert!(!production_gate.contains("logic_audit:missing_report"));
}

#[test]
fn large_mod_production_evidence_refresh_forwards_dependency_mods_to_validation() {
    let root = unique_temp_dir("large-mod-production-evidence-refresh-deps");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let dependency_root = root.join("dependency_mod");
    let output = root.join("production_evidence_refresh_deps.json");
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    fs::create_dir_all(dependency_root.join("common").join("scripted_effects")).unwrap();
    fs::write(
        dependency_root.join("descriptor.mod"),
        "name=\"Dependency Mod\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        dependency_root
            .join("common")
            .join("scripted_effects")
            .join("dep_effects.txt"),
        "dep_known_effect = {\n add_political_power = 1\n}\n",
    )
    .unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Dependency Evidence Test\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Dependency Evidence Test".to_string(),
        "--acronym".to_string(),
        "DET".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--mod-path".to_string(),
        dependency_root.to_string_lossy().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"dependency_mode\": {\"explicit_dependency_count\": 1"));
    assert!(json.contains("\"auto_mod_paths\": false"));
    assert!(json.contains("\"id\": \"strict_validation\""));
    assert!(validation.contains("\"schema\": \"hoi4skill.validation_report.v1\""));
    assert!(validation.contains("\"strict_code_index\": true"));
    assert!(validation.contains("dependency_mod"));
}

#[test]
fn large_mod_production_evidence_refresh_changed_validation_filters_baseline_errors() {
    let root = unique_temp_dir("large-mod-production-evidence-refresh-changed-baseline");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let changed_list = mod_root.join(".hoi4skill").join("changed_country_rus.txt");
    let output = root.join("production_evidence_refresh_changed.json");
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Changed Baseline Test\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Changed Baseline Test".to_string(),
        "--acronym".to_string(),
        "CBT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(mod_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("old_bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n CBT_old:0 \"旧错\"\n",
    )
    .unwrap();

    cmd_validation_baseline(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("new_good_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n CBT_new:0 \"新文本\"\n",
    )
    .unwrap();
    fs::write(
        &changed_list,
        "localisation/simp_chinese/new_good_l_simp_chinese.yml\n",
    )
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--changed-file".to_string(),
        changed_list.to_string_lossy().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation.json")).unwrap();
    let full = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation_full.json")).unwrap();
    let text_alignment =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("text_alignment.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"id\": \"text_alignment\", \"ok\": true"));
    assert!(json.contains("\"id\": \"validation_baseline\", \"ok\": true"));
    assert!(json.contains("\"id\": \"strict_validation\", \"ok\": true"));
    assert!(text_alignment.contains("\"expected_count\": 0"));
    assert!(text_alignment.contains("\"missing_count\": 0"));
    assert!(validation.contains(
        "\"changed_files\": [\"localisation/simp_chinese/new_good_l_simp_chinese.yml\"]"
    ));
    assert!(validation.contains("\"effective_errors\": 0"));
    assert!(full.contains("\"effective_errors\": 1"));
    assert!(full.contains("old_bad_l_simp_chinese.yml"));
}

#[test]
fn production_author_report_changed_paths_reads_batch_entries() {
    let root = unique_temp_dir("production-author-report-changed-paths");
    let mod_root = root.join("mod");
    let report_dir = root.join("reports");
    let parts_dir = report_dir.join("parts");
    fs::create_dir_all(&parts_dir).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join("localisation").join("simp_chinese")).unwrap();
    let absolute_changed = mod_root.join("events").join("chi_events.txt");
    let batch = report_dir.join("author_batch.json");
    let part = parts_dir.join("focus.json");
    fs::write(
        &part,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.focus_intent_apply.v1",
            "changed_files": [
                absolute_changed.to_string_lossy(),
                "localisation/simp_chinese/CHI_l_simp_chinese.yml"
            ]
        })),
    )
    .unwrap();
    fs::write(
        &batch,
        "{\n  \"schema\": \"hoi4skill.author_intent_workflow_author_batch.v1\",\n  \"entries\": [\n    {\"report\": \"parts/focus.json\"}\n  ]\n}\n",
    )
    .unwrap();

    let changed = production_changed_paths_from_author_report(&mod_root, &batch).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(
        changed,
        vec![
            "events/chi_events.txt".to_string(),
            "localisation/simp_chinese/CHI_l_simp_chinese.yml".to_string(),
        ]
    );
}

#[test]
fn production_author_report_changed_paths_ignores_recursive_report_links() {
    let root = unique_temp_dir("production-author-report-recursive");
    let mod_root = root.join("mod");
    let report = root.join("author.json");
    fs::create_dir_all(&mod_root).unwrap();
    fs::write(
        &report,
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.author_intent_workflow_author_batch.v1",
            "changed_files": ["events/chi_events.txt"],
            "entries": [
                {
                    "report": report.to_string_lossy()
                }
            ]
        })),
    )
    .unwrap();

    let changed = production_changed_paths_from_author_report(&mod_root, &report).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert_eq!(changed, vec!["events/chi_events.txt".to_string()]);
}

#[test]
fn production_evidence_refresh_reads_default_author_report_changed_files() {
    let root = unique_temp_dir("production-evidence-refresh-default-author-report");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let output = root.join("production_evidence_refresh_author_report.json");
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Author Report Changed Test\ncountries: CHI".to_string(),
        "--name".to_string(),
        "Author Report Changed Test".to_string(),
        "--acronym".to_string(),
        "ARC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(mod_root.join("localisation").join("simp_chinese")).unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("old_bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n ARC_old:0 \"旧错\"\n",
    )
    .unwrap();
    cmd_validation_baseline(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("new_good_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n ARC_new:0 \"新文本\"\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/author_intent_workflow_author.json"),
        "{\n  \"schema\": \"hoi4skill.focus_intent_apply.v1\",\n  \"changed_files\": [\"localisation/simp_chinese/new_good_l_simp_chinese.yml\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"changed_source_count\": 1"));
    assert!(json.contains(
        "\"changed_files\": [\"localisation/simp_chinese/new_good_l_simp_chinese.yml\"]"
    ));
    assert!(json.contains("\"id\": \"strict_validation\", \"ok\": true"));
    assert!(validation.contains(
        "\"changed_files\": [\"localisation/simp_chinese/new_good_l_simp_chinese.yml\"]"
    ));
    assert!(validation.contains("\"effective_errors\": 0"));
}

#[test]
fn large_mod_production_evidence_refresh_changed_validation_rejects_new_errors() {
    let root = unique_temp_dir("large-mod-production-evidence-refresh-changed-new-error");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let changed_list = mod_root.join(".hoi4skill").join("changed_country_rus.txt");
    let output = root.join("production_evidence_refresh_changed_error.json");
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Changed Error Test\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Changed Error Test".to_string(),
        "--acronym".to_string(),
        "CET".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(mod_root.join("localisation").join("simp_chinese")).unwrap();
    cmd_validation_baseline(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root
            .join("localisation")
            .join("simp_chinese")
            .join("new_bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n CET_new:0 \"新错\"\n",
    )
    .unwrap();
    fs::write(
        &changed_list,
        "localisation/simp_chinese/new_bad_l_simp_chinese.yml\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("package_requests_from_text.md"),
        "国策：旧请求里不存在的文本\n",
    )
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--changed-file".to_string(),
        changed_list.to_string_lossy().to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation.json")).unwrap();
    let text_alignment =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("text_alignment.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"id\": \"text_alignment\", \"ok\": true"));
    assert!(json.contains("\"id\": \"strict_validation\", \"ok\": false"));
    assert!(text_alignment.contains("\"expected_count\": 0"));
    assert!(!text_alignment.contains("旧请求里不存在的文本"));
    assert!(validation.contains("\"effective_errors\": 1"));
    assert!(validation.contains("new_bad_l_simp_chinese.yml"));
}

#[test]
fn large_mod_production_evidence_refresh_changed_text_alignment_rejects_explicit_missing_text() {
    let root = unique_temp_dir("large-mod-production-evidence-refresh-changed-text-missing");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let output = root.join("production_evidence_refresh_changed_text.json");
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Changed Text Test\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Changed Text Test".to_string(),
        "--acronym".to_string(),
        "CTT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_validation_baseline(&[
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--strict-code-index".to_string(),
    ])
    .unwrap();

    cmd_large_mod_production_evidence_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--changed".to_string(),
        "descriptor.mod".to_string(),
        "--expect-text".to_string(),
        "用户明确要求必须出现的事件文案".to_string(),
        "--skip-audits".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let text_alignment =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("text_alignment.json")).unwrap();
    let validation = read_utf8_lossy(&mod_root.join(".hoi4skill").join("validation.json")).unwrap();
    let production_gate =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("production_gate.json")).unwrap();
    let changed_scope =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("changed_scope.json")).unwrap();
    let loc_audit = read_utf8_lossy(&mod_root.join(".hoi4skill").join("loc_audit.json")).unwrap();
    let gfx_audit = read_utf8_lossy(&mod_root.join(".hoi4skill").join("gfx_audit.json")).unwrap();
    let logic_audit =
        read_utf8_lossy(&mod_root.join(".hoi4skill").join("logic_audit.json")).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"id\": \"localisation_audit\", \"ok\": true"));
    assert!(json.contains("\"id\": \"gfx_audit\", \"ok\": true"));
    assert!(json.contains("\"id\": \"logic_audit\", \"ok\": true"));
    assert!(json.contains("\"id\": \"text_alignment\", \"ok\": false"));
    assert!(json.contains("\"id\": \"strict_validation\", \"ok\": true"));
    assert!(json.contains("\"id\": \"changed_scope\", \"ok\": true"));
    assert!(changed_scope.contains("\"expected_package_count\": 0"));
    assert!(changed_scope.contains("\"expected_country_package_count\": 0"));
    assert!(production_gate.contains("\"changed_scope\": {\"active\": true"));
    assert!(production_gate.contains("\"expected_package_count\": 0"));
    assert!(production_gate.contains("\"id\": \"batch_acceptance\", \"ok\": true"));
    assert!(production_gate.contains("\"detail\": \"not_required_for_changed_scope\""));
    assert!(!production_gate.contains("batch_acceptance:missing_report"));
    assert!(!production_gate.contains("readiness:readiness_ready_not_satisfied"));
    assert!(!production_gate.contains("batch_acceptance_scope:mod_root_scope_mismatch_or_missing"));
    assert!(loc_audit.contains("\"changed_files\": [\"descriptor.mod\"]"));
    assert!(gfx_audit.contains("\"changed_files\": [\"descriptor.mod\"]"));
    assert!(logic_audit.contains("\"changed_files\": [\"descriptor.mod\"]"));
    assert!(text_alignment.contains("\"missing_count\": 1"));
    assert!(text_alignment.contains("用户明确要求必须出现的事件文案"));
    assert!(validation.contains("\"effective_errors\": 0"));
}

#[test]
fn large_mod_package_context_refresh_writes_authoring_contexts_for_production_gate() {
    let root = unique_temp_dir("large-mod-package-context-refresh");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("package_context_refresh.json");
    fs::create_dir_all(&root).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Context Refresh Test\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Context Refresh Test".to_string(),
        "--acronym".to_string(),
        "CRT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_package_context_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    let context_path = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus")
        .join("authoring")
        .join("context.md");
    let context = read_utf8_lossy(&context_path).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_package_context_refresh.v1\""));
    assert!(json.contains("\"status\": \"context_ready\""));
    assert!(json.contains("\"selected_package_count\": 1"));
    assert!(json.contains("\"generated_count\": 1"));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(context.contains("hoi4skill.work_package_authoring_context.v1"));
    assert!(context.contains("## Allowed Edit Surface"));
    assert!(context.contains("- package: `country_rus`"));
    assert!(context.contains("large_mod_blueprint.yml"));
}

#[test]
fn large_mod_ai_context_contract_requires_package_context_then_allows_narrow_write() {
    let root = unique_temp_dir("large-mod-ai-context-contract");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let blocked_output = root.join("ai_context_contract_blocked.json");
    let ready_output = root.join("ai_context_contract_ready.json");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(game_root.join("common")).unwrap();
    fs::create_dir_all(game_root.join("localisation")).unwrap();
    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: AI Context Contract Test\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "AI Context Contract Test".to_string(),
        "--acronym".to_string(),
        "ACT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_ai_context_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert!(blocked.contains("\"write_gate_status\": \"BLOCKED\""));
    assert!(blocked.contains("\"final_code_allowed_by_context\": false"));
    assert!(blocked.contains("package_context"));

    cmd_large_mod_package_context_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        root.join("package_context_refresh.json")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();
    cmd_large_mod_ai_context_contract(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "RUS".to_string(),
        "--prefix".to_string(),
        "rus_demo".to_string(),
        "--output".to_string(),
        ready_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let ready = read_utf8_lossy(&ready_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(ready.contains("\"schema\": \"hoi4skill.ai_context_contract.v1\""));
    assert!(ready.contains("\"tag\": \"RUS\""));
    assert!(ready.contains("\"prefix\": \"rus_demo\""));
    assert!(ready.contains("\"write_gate_status\": \"READY_FOR_NARROW_WRITE\""));
    assert!(ready.contains("\"strict_code_index\": true"));
    assert!(ready.contains("\"final_code_allowed_by_context\": true"));
    assert!(ready.contains("\"allowed_edit_surface\""));
    assert!(ready.contains("\"verification_steps\""));
    assert!(ready.contains("\"unknown_facts\": []"));
    assert!(ready.contains("\"blocked_until_verified\": []"));
}

#[test]
fn apply_work_package_repair_only_updates_inputs_and_can_rerun() {
    let root = unique_temp_dir("apply-work-package-repair");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let game_root = root.join("Hearts of Iron IV");
    let output_dir = root.join("author_run");
    let repair_input = root.join("repair_inputs.md");
    let repair_report = root.join("repair_apply.json");
    let bad_repair_input = root.join("bad_repair_inputs.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(game_root.join("documentation")).unwrap();
    fs::write(
        game_root
            .join("documentation")
            .join("effects_documentation.md"),
        "## Effects\n\n## add_political_power\n\n## add_stability\n",
    )
    .unwrap();
    cmd_author_work_package(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--text".to_string(),
        "中国国策：没收资本家\n事件文案：测试事件\n效果：稳定度 -10%".to_string(),
        "--game-root".to_string(),
        game_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--allow-failure".to_string(),
    ])
    .unwrap();
    let repair_bundle = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_rus")
        .join("repair_bundle.json");
    fs::write(
        &repair_input,
        "# AI repair inputs\n\n```hoi4skill-input:focus_layout\n修复国策 | id = rus_repaired_focus | x = 0 | y = 0 | 奖励 = 稳定度 +5%\n```\n\n```hoi4skill-input:event_cards\n事件：修复事件\n类型：country_event\n标题：修复事件\n描述：这次修复只允许进入输入模板。\n选项：确认\n效果：add_stability = 0.01\n```\n",
    )
    .unwrap();

    cmd_apply_work_package_repair(&[
        "--repair-bundle".to_string(),
        repair_bundle.to_string_lossy().to_string(),
        "--input".to_string(),
        repair_input.to_string_lossy().to_string(),
        "--hoi4-path".to_string(),
        game_root.to_string_lossy().to_string(),
        "--execute".to_string(),
        "--allow-failure".to_string(),
        "--output".to_string(),
        repair_report.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&repair_report).unwrap();
    assert!(report.contains("\"schema\": \"hoi4skill.work_package_repair_apply.v1\""));
    assert!(report.contains("\"final_files_written\": false"));
    assert!(report.contains("\"executed\": true"));
    assert!(report.contains("focus_layout.txt"));
    assert!(report.contains("event_cards.txt"));
    let focus_input = read_utf8_lossy(&output_dir.join("inputs").join("focus_layout.txt")).unwrap();
    assert!(focus_input.contains("修复国策"));
    assert!(!focus_input.contains("没收资本家"));
    assert!(output_dir.join("execution_report.json").is_file());
    assert!(!mod_root.join("common/national_focus/RUS.txt").is_file());

    fs::write(
        &bad_repair_input,
        "```hoi4skill-input:common/national_focus/RUS.txt\nfocus_tree = {}\n```\n",
    )
    .unwrap();
    let bad = cmd_apply_work_package_repair(&[
        "--repair-bundle".to_string(),
        repair_bundle.to_string_lossy().to_string(),
        "--input".to_string(),
        bad_repair_input.to_string_lossy().to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(bad.contains("unsupported repair input kind"));
}

#[test]
fn large_mod_repair_workflow_runs_repair_loop_and_production_report() {
    let root = unique_temp_dir("large-mod-repair-workflow");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("repair_workflow.json");
    let repair_queue = root.join("input_repair_queue.json");
    let apply = root.join("repair_queue_apply.json");
    let repair_cycle = root.join("repair_cycle.json");
    let production = root.join("production_workflow.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Repair Workflow Test\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Repair Workflow Test".to_string(),
        "--acronym".to_string(),
        "RWT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_repair_workflow(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--skip-evidence-refresh".to_string(),
        "--repair-queue-output".to_string(),
        repair_queue.to_string_lossy().to_string(),
        "--apply-output".to_string(),
        apply.to_string_lossy().to_string(),
        "--repair-cycle-output".to_string(),
        repair_cycle.to_string_lossy().to_string(),
        "--production-output".to_string(),
        production.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let report = read_utf8_lossy(&output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_repair_workflow.v1\""));
    assert!(report.contains("\"repair_queue_status\""));
    assert!(report.contains("\"repair_apply_status\""));
    assert!(report.contains("\"repair_cycle_status\""));
    assert!(report.contains("\"production_status\""));
    assert!(report.contains("\"input_repair_queue\""));
    assert!(report.contains("\"repair_queue_apply\""));
    assert!(report.contains("\"production_workflow\""));
    assert!(report.contains("Do not accept direct Clausewitz patches"));
}

#[test]
fn large_mod_apply_repair_queue_batches_ai_input_repairs_safely() {
    let root = unique_temp_dir("large-mod-apply-repair-queue");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let repair_inputs = root.join("ai_repair_inputs");
    let output = root.join("repair_queue_apply.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER, FRA\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let rus_repair_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_rus");
    let ger_repair_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_ger");
    let fra_repair_dir = mod_root
        .join(".hoi4skill")
        .join("repair_bundle_country_fra");
    fs::create_dir_all(&rus_repair_dir).unwrap();
    fs::create_dir_all(&ger_repair_dir).unwrap();
    fs::create_dir_all(&fra_repair_dir).unwrap();
    fs::create_dir_all(&repair_inputs).unwrap();
    fs::write(
        rus_repair_dir.join("repair_bundle.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_repair_bundle.v1",
            "status": "repair_prompt_ready",
            "mod_root": mod_root.to_string_lossy(),
            "package": "country_rus",
            "retrieval_status": "ok"
        })),
    )
    .unwrap();
    fs::write(
        ger_repair_dir.join("repair_bundle.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_repair_bundle.v1",
            "status": "repair_prompt_ready",
            "mod_root": mod_root.to_string_lossy(),
            "package": "country_ger",
            "retrieval_status": "no_matches"
        })),
    )
    .unwrap();
    fs::write(
        fra_repair_dir.join("repair_bundle.json"),
        fixture_report(serde_json::json!({
            "schema": "hoi4skill.ai_repair_bundle.v1",
            "status": "repair_prompt_ready",
            "mod_root": mod_root.to_string_lossy(),
            "package": "country_fra",
            "retrieval_status": "ok"
        })),
    )
    .unwrap();
    fs::write(
        repair_inputs.join("ai_repair_inputs_country_rus.md"),
        "# AI repair inputs\n\n```hoi4skill-input:focus_layout\n修复国策 | id = rus_repaired_focus | x = 0 | y = 0 | 奖励 = 稳定度 +5%\n```\n\n```hoi4skill-input:event_cards\n事件：修复事件\n类型：country_event\n标题：修复事件\n描述：批量修复只写输入模板。\n选项：确认\n效果：add_stability = 0.01\n```\n",
    )
    .unwrap();
    fs::write(
        repair_inputs.join("ai_repair_inputs_country_ger.md"),
        "```hoi4skill-input:focus_layout\n德国修复国策 | id = ger_repaired_focus | x = 0 | y = 0\n```\n",
    )
    .unwrap();
    fs::create_dir_all(repair_inputs.join("country_fra")).unwrap();
    fs::write(
        repair_inputs.join("country_fra").join("from_insurance.md"),
        "```hoi4skill-input:focus_layout\n法国保险修复国策 | id = fra_repaired_focus | x = 0 | y = 0\n```\n",
    )
    .unwrap();

    cmd_large_mod_apply_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input-dir".to_string(),
        repair_inputs.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let report = read_utf8_lossy(&output).unwrap();
    assert!(report.contains("\"schema\": \"hoi4skill.large_mod_repair_queue_apply.v1\""));
    assert!(report.contains("\"status\": \"needs_context_evidence\""));
    assert!(report.contains("\"applied_count\": 2"));
    assert!(report.contains("\"context_blocked_count\": 1"));
    assert!(report.contains("\"status\": \"blocked_unverified_context\""));
    assert!(report.contains("\"status\": \"skipped_no_repair_item\""));
    assert!(report.contains("\"repair_input_source\": \"top_level_ai_repair_inputs\""));
    assert!(report.contains("\"repair_input_source\": \"package_dir_insurance_repair_plan\""));
    assert!(report.contains("repair_cycle.json"));
    assert!(report.contains("large-mod-production-gate"));
    let rus_focus = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join("country_rus")
            .join("inputs")
            .join("focus_layout.txt"),
    )
    .unwrap();
    assert!(rus_focus.contains("修复国策"));
    assert!(!mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_ger")
        .join("inputs")
        .join("focus_layout.txt")
        .exists());
    let fra_focus = read_utf8_lossy(
        &mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join("country_fra")
            .join("inputs")
            .join("focus_layout.txt"),
    )
    .unwrap();
    assert!(fra_focus.contains("法国保险修复国策"));
    assert!(mod_root
        .join(".hoi4skill")
        .join("repair_apply_country_rus.json")
        .is_file());
    assert!(mod_root
        .join(".hoi4skill")
        .join("repair_apply_country_fra.json")
        .is_file());
    assert!(mod_root
        .join(".hoi4skill")
        .join("run_summary.json")
        .is_file());
    assert!(mod_root
        .join(".hoi4skill")
        .join("input_repair_queue.json")
        .is_file());
    assert!(mod_root
        .join(".hoi4skill")
        .join("repair_cycle.json")
        .is_file());

    let err = cmd_large_mod_apply_repair_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--input-dir".to_string(),
        repair_inputs.to_string_lossy().to_string(),
        "--require-all-applied".to_string(),
        "--output".to_string(),
        root.join("repair_queue_apply_required.json")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap_err()
    .to_string();
    assert!(err.contains("status=needs_context_evidence"));
}

#[test]
fn large_mod_author_queue_refresh_clears_repaired_package_failure() {
    let root = unique_temp_dir("large-mod-author-queue-refresh");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let author_dir = mod_root.join(".hoi4skill").join("author_queue");
    let refreshed = root.join("author_queue_refreshed.json");
    let gate = root.join("authoring_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(&author_dir).unwrap();
    fs::create_dir_all(
        mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join("country_rus"),
    )
    .unwrap();
    fs::write(
        author_dir.join("country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_author_request.v1\",\n  \"status\": \"failed_repair_ready\",\n  \"package\": \"country_rus\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("author_queue.json"),
        "{\n  \"schema\": \"hoi4skill.author_work_packages.v1\",\n  \"status\": \"needs_repair\",\n  \"failed_repair_ready_count\": 1\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("repair_apply_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_repair_apply.v1\",\n  \"status\": \"ok\",\n  \"execution_status\": \"ok\",\n  \"package\": \"country_rus\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join("country_rus")
            .join("execution_report.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_run_execution.v1\",\n  \"status\": \"ok\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("package_requests.md"),
        "## country_rus\n国策：测试\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("input_repair_queue.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_input_repair_queue.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("run_summary.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_run_summary.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();

    cmd_large_mod_author_queue_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        refreshed.to_string_lossy().to_string(),
    ])
    .unwrap();
    let refreshed_text = read_utf8_lossy(&refreshed).unwrap();
    assert!(refreshed_text.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(refreshed_text.contains("\"status\": \"planned\""));
    assert!(refreshed_text.contains("\"ok_count\": 1"));
    assert!(refreshed_text.contains("\"failed_repair_ready_count\": 0"));
    assert!(refreshed_text.contains("\"repair_apply\":"));
    assert!(refreshed_text.contains("\"repair_apply\": \"ok\""));

    fs::write(
        mod_root.join(".hoi4skill").join("author_queue.json"),
        refreshed_text,
    )
    .unwrap();
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_text = read_utf8_lossy(&gate).unwrap();
    assert!(gate_text.contains("\"authoring_ready\": true"));
    assert!(gate_text.contains("\"author_queue_status\": \"planned\""));
    assert!(gate_text.contains("\"failed_repair_ready_count\": 0"));
}

#[test]
fn large_mod_author_queue_refresh_creates_planned_queue_for_fresh_blueprint() {
    let root = unique_temp_dir("large-mod-author-queue-refresh-planned");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let refreshed = root.join("author_queue_refreshed.json");
    let gate = root.join("authoring_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("package_requests.md"),
        "## country_rus\nTODO\n\n## country_ger\nTODO\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("input_repair_queue.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_input_repair_queue.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("run_summary.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_run_summary.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();

    cmd_large_mod_author_queue_refresh(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        refreshed.to_string_lossy().to_string(),
    ])
    .unwrap();
    let refreshed_text = read_utf8_lossy(&refreshed).unwrap();
    fs::write(
        mod_root.join(".hoi4skill").join("author_queue.json"),
        &refreshed_text,
    )
    .unwrap();
    cmd_large_mod_authoring_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate.to_string_lossy().to_string(),
    ])
    .unwrap();
    let gate_text = read_utf8_lossy(&gate).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(refreshed_text.contains("\"schema\": \"hoi4skill.author_work_packages.v1\""));
    assert!(refreshed_text.contains("\"status\": \"planned\""));
    assert!(refreshed_text.contains("\"planned_count\":"));
    assert!(refreshed_text.contains("\"package\": \"country_rus\""));
    assert!(refreshed_text.contains("\"package\": \"country_ger\""));
    assert!(gate_text.contains("\"author_queue_status\": \"planned\""));
    assert!(gate_text.contains("\"authoring_ready\": true"));
}

#[test]
fn work_package_run_changed_file_tracks_allowed_content_changes() {
    let root = unique_temp_dir("run-work-package-changed-file");
    let mod_root = root.join("mod");
    fs::create_dir_all(mod_root.join("common/national_focus")).unwrap();
    fs::create_dir_all(mod_root.join("events")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill")).unwrap();
    fs::write(
        mod_root.join("common/national_focus/RUS.txt"),
        "focus_tree = {}\n",
    )
    .unwrap();
    fs::write(mod_root.join(".hoi4skill/ignored.json"), "{}\n").unwrap();

    let package = WorkPackage {
        id: "country_rus".to_string(),
        kind: "country".to_string(),
        title: "RUS Country Content".to_string(),
        allowed_paths: vec!["common/national_focus".to_string(), "events".to_string()],
        deliverables: Vec::new(),
        validation_steps: Vec::new(),
    };
    let before = snapshot_work_package_allowed_files(&mod_root, &package).unwrap();
    fs::write(
        mod_root.join("common/national_focus/RUS.txt"),
        "focus_tree = { focus = { id = rus_opening } }\n",
    )
    .unwrap();
    fs::write(
        mod_root.join("events/rus_events.txt"),
        "add_namespace = rus\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ignored.json"),
        "{\"changed\":true}\n",
    )
    .unwrap();

    let changed = diff_work_package_allowed_files(&mod_root, &package, &before).unwrap();
    assert_eq!(
        changed,
        vec![
            "common/national_focus/RUS.txt".to_string(),
            "events/rus_events.txt".to_string()
        ]
    );
    let changed_file = write_work_package_run_changed_file(&mod_root, &package, &changed).unwrap();
    let changed_text = read_utf8_lossy(&changed_file).unwrap();
    assert!(changed_text.contains("common/national_focus/RUS.txt"));
    assert!(changed_text.contains("events/rus_events.txt"));
    assert!(!changed_text.contains(".hoi4skill"));
}

#[test]
fn work_package_success_evidence_blocks_missing_sample_acceptance_content() {
    let root = unique_temp_dir("run-work-package-success-evidence");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("run");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::create_dir_all(&output_dir).unwrap();
    fs::write(output_dir.join("run.json"), "{}\n").unwrap();
    let changed_file = mod_root.join(".hoi4skill").join("changed_country_rus.txt");
    fs::write(&changed_file, "events/rus_events.txt\n").unwrap();

    let package = WorkPackage {
        id: "country_rus".to_string(),
        kind: "country".to_string(),
        title: "RUS Country Content".to_string(),
        allowed_paths: vec!["events".to_string()],
        deliverables: Vec::new(),
        validation_steps: Vec::new(),
    };
    let mut steps = Vec::new();
    let args = vec![
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
    ];
    let map = parse_args(&args);
    let err = run_work_package_success_evidence(
        &package,
        &mod_root,
        &output_dir,
        &changed_file,
        &mut steps,
        &map,
    )
    .unwrap_err()
    .to_string();

    assert!(err.contains("large-mod-sample-acceptance did not accept"));
    let sample_acceptance =
        read_utf8_lossy(&mod_root.join(".hoi4skill/sample_acceptance_country_rus.json")).unwrap();
    assert!(sample_acceptance.contains("\"accepted\": false"));
    assert!(sample_acceptance.contains("\"six_content_families_ok\": false"));
    assert!(sample_acceptance.contains("\"id\": \"event_chain\", \"ok\": false"));
    assert!(steps
        .iter()
        .any(|step| step.name == "package_sample_acceptance" && step.status == "failed"));
    let playtest = read_utf8_lossy(&mod_root.join(".hoi4skill/playtest_country_rus.json")).unwrap();
    assert!(playtest.contains("\"schema\": \"hoi4skill.playtest_report.v1\""));
    assert!(playtest.contains("\"status\": \"needs_review\""));
    assert!(playtest.contains("manual in-game playtest not completed"));
    let playtest_gate = read_utf8_lossy(&mod_root.join(".hoi4skill/playtest_gate.json")).unwrap();
    assert!(playtest_gate.contains("\"playtest_complete\": false"));
    assert!(playtest_gate.contains("playtest_needs_review"));
    assert!(!mod_root.join(".hoi4skill/release_gate.json").exists());
    assert!(!mod_root.join(".hoi4skill/evidence_pack.json").exists());
    assert!(!output_dir.join("evidence/evidence_steps.json").exists());
    assert!(steps
        .iter()
        .any(|step| step.name == "playtest_report_skeleton"));
    assert!(!steps
        .iter()
        .any(|step| step.name == "release_gate_snapshot"));
}

#[test]
fn asset_pack_plan_outputs_work_package_asset_requirements() {
    let root = unique_temp_dir("asset-pack-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("assets.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_asset_pack_plan(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Asset Pack Plan: RUS Country Content"));
    assert!(markdown.contains("`hoi4skill.asset_pack_plan.v1`"));
    assert!(markdown.contains("- tag_hint: `RUS`"));
    assert!(markdown.contains("- prefix_hint: `tgc_rus`"));
    assert!(markdown.contains("`focus_icons`: 40 asset(s)"));
    assert!(markdown.contains("`event_pictures`: 12 asset(s)"));
    assert!(markdown.contains("GFX_goal_tgc_rus_<english_slug>"));
    assert!(markdown.contains("gfx/event_pictures/tgc_rus_<english_slug>.dds"));
    assert!(markdown.contains("register-gfx-icons"));
    assert!(markdown.contains("gfx-audit"));
    assert!(markdown.contains("Do not create portraits, characters, GUI, technologies"));
}

#[test]
fn work_package_status_aggregates_packages_and_audit_reports() {
    let root = unique_temp_dir("work-package-status");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("status.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_split_work_packages(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root
            .join(".hoi4skill/work_packages")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/loc_audit.json"),
        "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 2\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/logic_audit.json"),
        "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 1\n}\n",
    )
    .unwrap();

    cmd_work_package_status(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_status.v1\""));
    assert!(json.contains("\"status\": \"needs_review\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"schema=hoi4skill.loc_audit.v1\""));
    assert!(json.contains("\"missing_count=2\""));
    assert!(json.contains("\"schema=hoi4skill.logic_audit.v1\""));
    assert!(json.contains("\"issue_count=1\""));
    assert!(json.contains("generate-work-package --mod-root"));
    assert!(json.contains("asset-pack-plan --mod-root"));
    assert!(json.contains("work-package-handoff --mod-root"));
    assert!(json.contains("logic-audit"));

    let filtered = root.join("status_filtered.json");
    cmd_work_package_status(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        filtered.to_string_lossy().to_string(),
    ])
    .unwrap();
    let filtered_json = read_utf8_lossy(&filtered).unwrap();
    assert!(filtered_json.contains("\"package_count\": 1"));
    assert!(filtered_json.contains("\"id\": \"country_rus\""));
    assert!(!filtered_json.contains("\"id\": \"country_ger\""));
}

#[test]
fn check_work_package_boundary_reports_out_of_scope_changed_files() {
    let root = unique_temp_dir("work-package-boundary");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("boundary.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let changed_file = root.join("changed.txt");
    fs::write(
        &changed_file,
        "events/rus_events.txt\n# ignored comment\nhistory/states/64-Test.txt\n",
    )
    .unwrap();

    cmd_check_work_package_boundary(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--changed".to_string(),
        "common/national_focus/RUS.txt".to_string(),
        "--changed".to_string(),
        "events/ger_events.txt".to_string(),
        "--changed".to_string(),
        mod_root
            .join(".hoi4skill/plan_country_rus.json")
            .to_string_lossy()
            .to_string(),
        "--changed-file".to_string(),
        changed_file.to_string_lossy().to_string(),
        "--strict-names".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_boundary.v1\""));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"strict_names\": true"));
    assert!(json.contains("\"changed_count\": 5"));
    assert!(json.contains("\"allowed_count\": 3"));
    assert!(json.contains("\"violation_count\": 2"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"identity_terms\": [\"RUS\", \"country_rus\", \"rus\", \"tgc_rus\"]"));
    assert!(json.contains("\"path\": \"common/national_focus/RUS.txt\""));
    assert!(json.contains("\"allowed_by\": \"common/national_focus\""));
    assert!(json.contains("\"normalized\": \".hoi4skill/plan_country_rus.json\""));
    assert!(json.contains("\"allowed_by\": \".hoi4skill/plan_country_rus.json\""));
    assert!(json.contains("\"path\": \"events/ger_events.txt\""));
    assert!(json.contains("\"allowed_by\": \"events\""));
    assert!(json.contains("\"reason\": \"strict_name_mismatch\""));
    assert!(json.contains("\"path\": \"history/states/64-Test.txt\""));
    assert!(json.contains("\"allowed_by\": null"));
    assert!(json.contains("\"reason\": \"prefix_not_allowed\""));
    assert!(json.contains("Do not continue package generation"));

    let gate_output = root.join("boundary_gate.json");
    let gate = cmd_check_work_package_boundary(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--changed".to_string(),
        "common/national_focus/RUS.txt".to_string(),
        "--changed".to_string(),
        "history/states/64-Test.txt".to_string(),
        "--strict-names".to_string(),
        "--fail-on-violation".to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ]);
    assert!(gate.is_err());
    assert!(gate
        .unwrap_err()
        .to_string()
        .contains("work-package boundary gate failed"));
    let gate_json = read_utf8_lossy(&gate_output).unwrap();
    assert!(gate_json.contains("\"ok\": false"));
    assert!(gate_json.contains("\"violation_count\": 1"));
}

#[test]
fn git_porcelain_changed_paths_parse_current_changed_files() {
    let paths = parse_git_porcelain_z_changed_paths(
        b" M common/national_focus/RUS.txt\0?? events/rus_events.txt\0R  events/rus_new.txt\0events/rus_old.txt\0 D history/states/64-Test.txt\0",
    );

    assert!(paths.contains(&"common/national_focus/RUS.txt".to_string()));
    assert!(paths.contains(&"events/rus_events.txt".to_string()));
    assert!(paths.contains(&"events/rus_new.txt".to_string()));
    assert!(paths.contains(&"history/states/64-Test.txt".to_string()));
    assert!(!paths.contains(&"events/rus_old.txt".to_string()));
    assert_eq!(paths.len(), 4);
}

#[test]
fn large_mod_ci_plan_outputs_global_package_and_final_gates() {
    let root = unique_temp_dir("large-mod-ci-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("ci_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_large_mod_ci_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--game-root".to_string(),
        "C:/Games/Hearts of Iron IV".to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--strict-names".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_ci_plan.v1\""));
    assert!(json.contains("\"strict_names\": true"));
    assert!(json.contains("\"package_count\": 1"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(!json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("build-mod-index"));
    assert!(json.contains("large-mod-ownership-map"));
    assert!(json.contains("large-mod-dependency-graph"));
    assert!(json.contains(".hoi4skill/dependency_graph.json"));
    assert!(json.contains("large-mod-milestone-plan"));
    assert!(json.contains(".hoi4skill/milestone_plan.json"));
    assert!(json.contains("large-mod-execution-queue"));
    assert!(json.contains(".hoi4skill/execution_queue.json"));
    assert!(json.contains("loc-audit"));
    assert!(json.contains("gfx-audit"));
    assert!(json.contains("logic-audit"));
    assert!(json.contains("analyze-error-log"));
    assert!(json.contains("check-work-package-boundary"));
    assert!(json.contains("work-package-start-brief"));
    assert!(json.contains(".hoi4skill/start_country_rus.md"));
    assert!(json.contains("--strict-names"));
    assert!(json.contains(".hoi4skill/changed_country_rus.txt"));
    assert!(json.contains("generate-work-package"));
    assert!(json.contains("asset-pack-plan"));
    assert!(json.contains("validate"));
    assert!(json.contains("work-package-readiness"));
    assert!(json.contains(".hoi4skill/readiness.json"));
    assert!(json.contains("work-package-handoff"));
    assert!(json.contains(".hoi4skill/handoff_country_rus.md"));
    assert!(json.contains("large-mod-dashboard"));
    assert!(json.contains(".hoi4skill/dashboard.md"));
    assert!(json.contains("large-mod-next-actions"));
    assert!(json.contains(".hoi4skill/next_actions.json"));
    assert!(json.contains(".hoi4skill/ownership_map.json"));
    assert!(json.contains("large-mod-evidence-pack"));
    assert!(json.contains(".hoi4skill/evidence_pack.json"));
    assert!(json.contains("large-mod-review-brief"));
    assert!(json.contains(".hoi4skill/review_brief.md"));
    assert!(json.contains("--game-root C:/Games/Hearts of Iron IV"));
    assert!(json.contains("strict-code-index"));
    assert!(json.contains("Do not merge a package with boundary violations"));
}

#[test]
fn large_mod_release_gate_blocks_missing_or_failing_reports() {
    let root = unique_temp_dir("large-mod-release-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/mod_index.json"),
        "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_context_contract.json"),
        clean_ai_context_contract_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ownership_map.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/dependency_graph.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/loc_audit.json"),
        "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0,\n  \"token_issue_count\": 1\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/text_alignment.json"),
        "{\n  \"schema\": \"hoi4skill.text_alignment.v1\",\n  \"ok\": false,\n  \"expected_count\": 1,\n  \"matched_count\": 0,\n  \"missing_count\": 1,\n  \"expected\": [{\"text\": \"测试用户文案\", \"source\": \"request.txt\", \"matched\": false, \"matches\": []}],\n  \"missing\": [\"测试用户文案\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/loc_sync.json"),
        "{\n  \"schema\": \"hoi4skill.loc_sync_report.v1\",\n  \"missing_in_to_count\": 0,\n  \"token_mismatch_count\": 1\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/localisation_token_check.json"),
        "{\n  \"schema\": \"hoi4skill.localisation_token_check.v1\",\n  \"mismatch_count\": 1,\n  \"missing_translation_count\": 0,\n  \"extra_translation_count\": 1\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/translation_apply.json"),
        "{\n  \"schema\": \"hoi4skill.localisation_translate.apply.v1\",\n  \"missing_after_apply\": [\"evt.1.b\"],\n  \"token_mismatches\": []\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/translation_apply_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.localisation_translate.apply.v1\",\n  \"missing_after_apply\": [],\n  \"token_mismatches\": [\"bad_colour_token\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/intent.json"),
        "{\n  \"schema\": \"hoi4skill.intent_compile.v1\",\n  \"ok\": true,\n  \"safety\": {\"status\": \"blocked\", \"final_code_allowed\": false},\n  \"patch_plan\": {\"can_apply\": false}\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/compile_intent.json"),
        "{\n  \"schema\": \"hoi4skill.intent_compile.v1\",\n  \"ok\": true,\n  \"safety\": {\"status\": \"verified_shape\", \"final_code_allowed\": true, \"blockers\": []},\n  \"patch_plan\": {\"can_apply\": true, \"blockers\": [\"unresolved parent context\"]},\n  \"errors\": [\"manual review required\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/compile_intent_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.intent_compile.v1\",\n  \"ok\": true,\n  \"safety\": {\"status\": \"blocked\", \"final_code_allowed\": false},\n  \"patch_plan\": {\"can_apply\": false}\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/author_intent_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.author_intent_plan.v1\",\n  \"ok\": false,\n  \"ready_to_execute\": false,\n  \"blockers\": [\"parent input missing\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_output_insurance_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.ai_output_insurance.v1\",\n  \"status\": \"ok\",\n  \"retrieval_ok\": true,\n  \"analysis\": {\"direct_clausewitz_code\": true, \"dynamic_modifier_as_national_spirit\": true, \"suspicious_code_tokens\": [\"add_politicalpower\"], \"blocking_count\": 3}\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"ok\": true,\n  \"status\": \"skipped\",\n  \"blocking_count\": 0,\n  \"questions\": [\"Which scripted modifier should be changed?\"],\n  \"checks\": [{\"kind\": \"scripted_effect_slot\", \"ok\": false, \"blocking_count\": 1}]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"can_apply\": false,\n  \"blockers\": [\"missing change_* helper\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/placeholder_plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.author_placeholder_plan.v1\",\n  \"ok\": false,\n  \"status\": \"questions_required\",\n  \"question_count\": 1,\n  \"questions\": [\"请提供 GFX sprite 名\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/event_cards_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.event_cards.v1\",\n  \"event_chain_blocking_review_count\": 1,\n  \"event_chain_unresolved_edge_count\": 1,\n  \"event_chain_ambiguous_edge_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/feature_cards_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.feature_cards.v1\",\n  \"feature_blocking_safety_count\": 1,\n  \"safety\": {\"status\": \"blocked\", \"final_code_allowed\": false, \"blockers\": [\"raw_effect `外星工厂+5` must be mapped\"]}\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/focus_layout_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.focus_layout.v1\",\n  \"focus_blocking_safety_count\": 1,\n  \"safety\": {\"status\": \"blocked\", \"final_code_allowed\": false, \"blockers\": [\"focus reward contains unresolved placeholder\"]}\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/apply_focus_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.focus_layout_apply.v1\",\n  \"ok\": true,\n  \"focus_count\": 3,\n  \"changed_file_count\": 2,\n  \"changed_files\": [\"common/national_focus/rus.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/apply_events_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.event_cards_apply.v1\",\n  \"ok\": true,\n  \"event_count\": 2,\n  \"changed_file_count\": 2,\n  \"changed_files\": [\"events/rus.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/apply_features_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.feature_cards_apply.v1\",\n  \"ok\": true,\n  \"feature_count\": 2,\n  \"changed_file_count\": 2,\n  \"changed_files\": [\"common/decisions/rus.txt\"]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/gfx_audit.json"),
        "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/logic_audit.json"),
        "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation.json"),
        clean_strict_validation_report_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/error_log_report.json"),
        clean_error_log_report_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/work_package_status.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/readiness.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/regression_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/playtest_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/merge_gate.json"),
        clean_large_mod_merge_gate_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        clean_capability_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        clean_content_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/boundary_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": false,\n  \"violation_count\": 1\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_release_gate.v1\""));
    assert!(json.contains("\"releasable\": false"));
    assert!(json.contains("\"package_count\": 3"));
    assert!(json.contains("\"missing_required_reports\": []"));
    assert!(json.contains("\"blocking_count\": 18"));
    assert!(json.contains("boundary_country_rus.json"));
    assert!(json.contains("text_alignment.json"));
    assert!(json.contains("\"missing_count=1\""));
    assert!(json.contains("loc_audit.json"));
    assert!(json.contains("\"token_issue_count=1\""));
    assert!(json.contains("loc_sync.json"));
    assert!(json.contains("\"token_mismatch_count=1\""));
    assert!(json.contains("localisation_token_check.json"));
    assert!(json.contains("\"mismatch_count=1\""));
    assert!(json.contains("\"extra_translation_count=1\""));
    assert!(json.contains("translation_apply.json"));
    assert!(json.contains("\"missing_after_apply=nonempty\""));
    assert!(json.contains("translation_apply_country_rus.json"));
    assert!(json.contains("\"token_mismatches=nonempty\""));
    assert!(json.contains("intent.json"));
    assert!(json.contains("\"status=blocked\""));
    assert!(json.contains("\"final_code_allowed=false\""));
    assert!(json.contains("\"can_apply=false\""));
    assert!(json.contains("compile_intent.json"));
    assert!(json.contains("\"blockers=nonempty\""));
    assert!(json.contains("\"errors=nonempty\""));
    assert!(json.contains("compile_intent_country_rus.json"));
    assert!(json.contains("author_intent_country_rus.json"));
    assert!(json.contains("\"ready_to_execute=false\""));
    assert!(json.contains("ai_output_insurance_country_rus.json"));
    assert!(json.contains("\"blocking_count=3\""));
    assert!(json.contains("dynamic_modifier_change_plan.json"));
    assert!(json.contains("\"status=skipped\""));
    assert!(json.contains("\"ok=false\""));
    assert!(json.contains("\"blocking_count=1\""));
    assert!(json.contains("\"questions=nonempty\""));
    assert!(json.contains("dynamic_modifier_change_plan_country_rus.json"));
    assert!(json.contains("placeholder_plan_country_rus.json"));
    assert!(json.contains("\"question_count=1\""));
    assert!(json.contains("event_cards_country_rus.json"));
    assert!(json.contains("\"event_chain_blocking_review_count=1\""));
    assert!(json.contains("\"event_chain_unresolved_edge_count=1\""));
    assert!(json.contains("feature_cards_country_rus.json"));
    assert!(json.contains("\"feature_blocking_safety_count=1\""));
    assert!(json.contains("focus_layout_country_rus.json"));
    assert!(json.contains("\"focus_blocking_safety_count=1\""));
    assert!(json.contains("apply_focus_country_rus.json"));
    assert!(json.contains("apply_events_country_rus.json"));
    assert!(json.contains("apply_features_country_rus.json"));
    assert!(json.contains("playtest_gate.json"));
    assert!(json.contains("work-package-readiness"));
    assert!(json.contains("large-mod-dashboard"));
    assert!(json.contains("large-mod-next-actions"));
    assert!(json.contains("ownership_map.json"));
    assert!(json.contains("large-mod-evidence-pack"));
    assert!(json.contains("large-mod-review-brief"));
    assert!(json.contains("\"ok=false\""));
    assert!(json.contains("\"violation_count=1\""));
    assert!(json.contains("Do not release while any report has needs_review or blocked status"));
    assert!(json.contains("final_code_allowed=false or can_apply=false"));
    assert!(json.contains("playtest_gate reports every package playtest as complete"));
}

#[test]
fn large_mod_release_gate_blocks_prewrite_runtime_evidence() {
    let root = unique_temp_dir("large-mod-release-gate-prewrite-runtime");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let blocked_output = root.join("release_gate_blocked.json");
    let passed_output = root.join("release_gate_passed.json");
    let prewrite = root.join("runtime_prewrite.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("mod_index.json", "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n"),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }
    fs::write(
        &prewrite,
        "{\n  \"schema\": \"hoi4skill.runtime_evidence_gate.v1\",\n  \"ok\": true,\n  \"status\": \"prewrite_evidence_ready\",\n  \"checks\": {\"route_prewrite_only\": true},\n  \"blockers\": []\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--report".to_string(),
        prewrite.to_string_lossy().to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert!(blocked.contains("\"releasable\": false"));
    assert!(blocked.contains("runtime_prewrite.json"));
    assert!(blocked.contains("runtime_evidence_status=prewrite_evidence_ready"));
    assert!(blocked.contains("route_prewrite_only=true"));

    fs::write(
        &prewrite,
        "{\n  \"schema\": \"hoi4skill.runtime_evidence_gate.v1\",\n  \"ok\": true,\n  \"status\": \"runtime_evidence_ready\",\n  \"checks\": {\"route_prewrite_only\": false},\n  \"blockers\": []\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--report".to_string(),
        prewrite.to_string_lossy().to_string(),
        "--require-passed".to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(passed.contains("\"releasable\": true"));
}

#[test]
fn large_mod_release_gate_blocks_failed_work_package_execution_report() {
    let root = unique_temp_dir("large-mod-release-gate-run-execution");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let run_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus");
    fs::create_dir_all(&run_dir).unwrap();
    fs::write(
        run_dir.join("execution_report.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_run_execution.v1\",\n  \"status\": \"failed\",\n  \"ok\": false,\n  \"package\": \"country_rus\",\n  \"error\": \"AI writer emitted invalid Clausewitz\"\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"releasable\": false"));
    assert!(json.contains("work_package_runs"));
    assert!(json.contains("execution_report.json"));
    assert!(json.contains("hoi4skill.work_package_run_execution.v1"));
    assert!(json.contains("\"status=failed\""));
    assert!(json.contains("\"ok=false\""));
}

#[test]
fn large_mod_release_gate_blocks_bad_ingest_lane_isolation_report() {
    let root = unique_temp_dir("large-mod-release-gate-ingest-isolation");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill").join("ingest_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_request_ingest.v1\",\n  \"package\": \"country_rus\",\n  \"lane_isolation\": {\"ok\": false, \"warning_count\": 1, \"entries\": [{\"lane\": \"dynamic_modifiers\", \"ok\": false, \"warning_count\": 1, \"warnings\": [\"dynamic_modifier_contains_feature_text\"]}]}\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"releasable\": false"));
    assert!(json.contains("ingest_country_rus.json"));
    assert!(json.contains("hoi4skill.work_package_request_ingest.v1"));
    assert!(json.contains("\"ok=false\""));
    assert!(json.contains("\"warning_count=1\""));
    assert!(json.contains("\"warnings=nonempty\""));
}

#[test]
fn large_mod_release_gate_collects_work_package_run_writer_reports() {
    let root = unique_temp_dir("large-mod-release-gate-run-writer-reports");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("release_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let execution_dir = mod_root
        .join(".hoi4skill")
        .join("work_package_runs")
        .join("country_rus")
        .join("execution");
    fs::create_dir_all(&execution_dir).unwrap();
    fs::write(
        execution_dir.join("apply_focus_layout.json"),
        "{\n  \"schema\": \"hoi4skill.focus_layout_apply.v1\",\n  \"ok\": true,\n  \"focus_count\": 3,\n  \"changed_file_count\": 2\n}\n",
    )
    .unwrap();
    fs::write(
        execution_dir.join("apply_event_cards.json"),
        "{\n  \"schema\": \"hoi4skill.event_cards_apply.v1\",\n  \"ok\": true,\n  \"event_count\": 2,\n  \"changed_file_count\": 2\n}\n",
    )
    .unwrap();
    fs::write(
        execution_dir.join("apply_feature_cards.json"),
        "{\n  \"schema\": \"hoi4skill.feature_cards_apply.v1\",\n  \"ok\": true,\n  \"feature_count\": 2,\n  \"changed_file_count\": 2\n}\n",
    )
    .unwrap();
    fs::write(
        execution_dir.join("author_intent.json"),
        "{\n  \"schema\": \"hoi4skill.author_intent_plan.v1\",\n  \"ok\": false,\n  \"ready_to_execute\": false\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("apply_focus_layout.json"));
    assert!(json.contains("hoi4skill.focus_layout_apply.v1"));
    assert!(json.contains("apply_event_cards.json"));
    assert!(json.contains("hoi4skill.event_cards_apply.v1"));
    assert!(json.contains("apply_feature_cards.json"));
    assert!(json.contains("hoi4skill.feature_cards_apply.v1"));
    assert!(!json.contains("author_intent.json"));
}

#[test]
fn large_mod_release_gate_blocks_bad_capability_and_content_audits() {
    let root = unique_temp_dir("large-mod-release-gate-content-audits");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let capability_output = root.join("release_gate_bad_capability.json");
    let content_output = root.join("release_gate_bad_content.json");
    let capability_lanes_output = root.join("release_gate_missing_capability_lane.json");
    let content_families_output = root.join("release_gate_missing_content_family.json");
    let capability_count_output = root.join("release_gate_bad_capability_count.json");
    let content_count_output = root.join("release_gate_bad_content_count.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();
    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        ("mod_index.json", "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n"),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0,\n  \"token_issue_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_capability_audit.v1\",\n  \"status\": \"needs_review\",\n  \"toolchain_ready\": true,\n  \"production_ready\": false,\n  \"blocking_count\": 1\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        capability_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let capability = read_utf8_lossy(&capability_output).unwrap();
    assert!(capability.contains("\"releasable\": false"));
    assert!(capability.contains("capability_audit.json"));
    assert!(capability.contains("\"status\": \"needs_review\""));
    assert!(capability.contains("\"production_ready=missing_or_false\""));
    assert!(capability.contains("\"blocking_count=1\""));

    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        clean_capability_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_content_audit.v1\",\n  \"status\": \"needs_review\",\n  \"content_ready\": false,\n  \"blocking_count\": 1,\n  \"required_content_families\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        content_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let content = read_utf8_lossy(&content_output).unwrap();
    assert!(content.contains("\"releasable\": false"));
    assert!(content.contains("content_audit.json"));
    assert!(content.contains("\"status\": \"needs_review\""));
    assert!(content.contains("\"content_ready=missing_or_false\""));
    assert!(content.contains("\"blocking_count=1\""));

    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        clean_content_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_capability_audit.v1\",\n  \"status\": \"production_ready\",\n  \"toolchain_ready\": true,\n  \"production_ready\": true,\n  \"blocking_count\": 0,\n  \"required_content_lanes\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"localisation\"]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        capability_lanes_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let capability_lanes = read_utf8_lossy(&capability_lanes_output).unwrap();
    assert!(capability_lanes.contains("\"releasable\": false"));
    assert!(capability_lanes.contains("capability_audit.json"));
    assert!(capability_lanes.contains("\"required_content_lanes_missing=dynamic_modifiers\""));

    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        clean_capability_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_content_audit.v1\",\n  \"status\": \"content_ready\",\n  \"content_ready\": true,\n  \"blocking_count\": 0,\n  \"required_content_families\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\"]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        content_families_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let content_families = read_utf8_lossy(&content_families_output).unwrap();
    assert!(content_families.contains("\"releasable\": false"));
    assert!(content_families.contains("content_audit.json"));
    assert!(content_families.contains("\"required_content_families_missing=localisation\""));

    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        clean_content_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_capability_audit.v1\",\n  \"status\": \"production_ready\",\n  \"toolchain_ready\": true,\n  \"production_ready\": true,\n  \"blocking_count\": 0,\n  \"selected_package_count\": 2,\n  \"toolchain_ready_count\": 2,\n  \"production_ready_count\": 1,\n  \"required_content_lanes\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        capability_count_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let capability_count = read_utf8_lossy(&capability_count_output).unwrap();
    assert!(capability_count.contains("\"releasable\": false"));
    assert!(capability_count.contains("\"selected_package_count!=production_ready_count:2!=1\""));

    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        clean_capability_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_content_audit.v1\",\n  \"status\": \"content_ready\",\n  \"content_ready\": true,\n  \"blocking_count\": 0,\n  \"selected_package_count\": 2,\n  \"content_ready_count\": 1,\n  \"required_content_families\": [\"national_focus\", \"event_chain\", \"decisions\", \"national_spirits\", \"dynamic_modifiers\", \"localisation\"]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        content_count_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let content_count = read_utf8_lossy(&content_count_output).unwrap();
    assert!(content_count.contains("\"releasable\": false"));
    assert!(content_count.contains("\"selected_package_count!=content_ready_count:2!=1\""));
}

#[test]
fn large_mod_release_gate_blocks_malformed_json_reports() {
    let root = unique_temp_dir("large-mod-release-malformed-report");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let unclosed_output = root.join("release_gate_unclosed.json");
    let trailing_output = root.join("release_gate_trailing.json");
    let syntax_output = root.join("release_gate_invalid_syntax.json");
    let escape_output = root.join("release_gate_bad_escape.json");
    let missing_schema_output = root.join("release_gate_missing_schema.json");
    let invalid_schema_output = root.join("release_gate_invalid_schema.json");
    let mismatched_schema_output = root.join("release_gate_mismatched_schema.json");
    let whitespace_status_output = root.join("release_gate_whitespace_status.json");
    let warning_status_output = root.join("release_gate_warning_status.json");
    let diagnostic_array_output = root.join("release_gate_diagnostic_array.json");
    let context_contract_output = root.join("release_gate_context_contract.json");
    let repair_bundle_output = root.join("release_gate_repair_bundle.json");
    let custom_repair_bundle_output = root.join("release_gate_custom_repair_bundle.json");
    let placeholder_plan_output = root.join("release_gate_placeholder_plan.json");
    let gfx_registration_output = root.join("release_gate_gfx_registration.json");
    let repair_context_output = root.join("release_gate_repair_context.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"ok\": true,\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        unclosed_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let unclosed_json = read_utf8_lossy(&unclosed_output).unwrap();
    assert!(unclosed_json.contains("\"releasable\": false"));
    assert!(unclosed_json.contains("\"blocking_count\": 1"));
    assert!(unclosed_json.contains("dynamic_modifier_change_plan.json"));
    assert!(unclosed_json.contains("\"schema=hoi4skill.dynamic_modifier_change_plan.v1\""));
    assert!(unclosed_json.contains("\"malformed_json_report=unclosed_delimiter\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"ok\": true\n}\n{\"schema\":\"second_object\"}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        trailing_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let trailing_json = read_utf8_lossy(&trailing_output).unwrap();
    assert!(trailing_json.contains("\"releasable\": false"));
    assert!(trailing_json.contains("\"blocking_count\": 1"));
    assert!(trailing_json.contains("dynamic_modifier_change_plan.json"));
    assert!(trailing_json.contains("\"malformed_json_report=trailing_content\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\"\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        syntax_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let syntax_json = read_utf8_lossy(&syntax_output).unwrap();
    assert!(syntax_json.contains("\"releasable\": false"));
    assert!(syntax_json.contains("\"blocking_count\": 1"));
    assert!(syntax_json.contains("dynamic_modifier_change_plan.json"));
    assert!(syntax_json.contains("\"malformed_json_report=invalid_syntax\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"note\": \"bad \\x escape\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        escape_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let escape_json = read_utf8_lossy(&escape_output).unwrap();
    assert!(escape_json.contains("\"releasable\": false"));
    assert!(escape_json.contains("\"blocking_count\": 1"));
    assert!(escape_json.contains("dynamic_modifier_change_plan.json"));
    assert!(escape_json.contains("\"malformed_json_report=invalid_syntax\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        missing_schema_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let missing_schema_json = read_utf8_lossy(&missing_schema_output).unwrap();
    assert!(missing_schema_json.contains("\"releasable\": false"));
    assert!(missing_schema_json.contains("\"blocking_count\": 1"));
    assert!(missing_schema_json.contains("dynamic_modifier_change_plan.json"));
    assert!(missing_schema_json.contains("\"schema=missing\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"external.fake_report.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        invalid_schema_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let invalid_schema_json = read_utf8_lossy(&invalid_schema_output).unwrap();
    assert!(invalid_schema_json.contains("\"releasable\": false"));
    assert!(invalid_schema_json.contains("\"blocking_count\": 1"));
    assert!(invalid_schema_json.contains("dynamic_modifier_change_plan.json"));
    assert!(invalid_schema_json.contains("\"schema=external.fake_report.v1\""));
    assert!(invalid_schema_json.contains("\"schema=invalid\""));

    fs::write(
        mod_root.join(".hoi4skill/dynamic_modifier_change_plan.json"),
        "{\n  \"schema\": \"hoi4skill.dynamic_modifier_change_plan.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/loc_audit.json"),
        "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_count\": 0\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        mismatched_schema_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let mismatched_schema_json = read_utf8_lossy(&mismatched_schema_output).unwrap();
    assert!(mismatched_schema_json.contains("\"releasable\": false"));
    assert!(mismatched_schema_json.contains("\"blocking_count\": 1"));
    assert!(mismatched_schema_json.contains("loc_audit.json"));
    assert!(mismatched_schema_json.contains("\"schema=hoi4skill.gfx_audit.v1\""));
    assert!(mismatched_schema_json.contains("\"schema_mismatch=expected:hoi4skill.loc_audit.v1\""));

    fs::write(
        mod_root.join(".hoi4skill/loc_audit.json"),
        "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/intent_compile.json"),
        "{\n  \"schema\": \"hoi4skill.intent_compile.v1\",\n  \"ok\": true,\n  \"checks\": [{\"kind\": \"nested_status\", \"status\"\n    :\n      \"blocked\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        whitespace_status_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let whitespace_status_json = read_utf8_lossy(&whitespace_status_output).unwrap();
    assert!(whitespace_status_json.contains("\"releasable\": false"));
    assert!(whitespace_status_json.contains("\"blocking_count\": 1"));
    assert!(whitespace_status_json.contains("intent_compile.json"));
    assert!(whitespace_status_json.contains("\"schema=hoi4skill.intent_compile.v1\""));
    assert!(whitespace_status_json.contains("\"status=blocked\""));

    fs::write(
        mod_root.join(".hoi4skill/intent_compile.json"),
        "{\n  \"schema\": \"hoi4skill.intent_compile.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation.json"),
        "{\n  \"schema\": \"hoi4skill.validation_report.v1\",\n  \"ok\": true,\n  \"status\": \"warnings\",\n  \"mod_root\": \"M:/hoi4skill/generated/test-mod\",\n  \"game_root\": \"C:/Games/Hearts of Iron IV\",\n  \"dependency_mods\": [],\n  \"strict_code_index\": true,\n  \"effective_errors\": 0,\n  \"effective_warnings\": 1,\n  \"errors\": [],\n  \"warnings\": [\"localisation warning still needs review\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        warning_status_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let warning_status_json = read_utf8_lossy(&warning_status_output).unwrap();
    assert!(warning_status_json.contains("\"releasable\": false"));
    assert!(warning_status_json.contains("\"blocking_count\": 1"));
    assert!(warning_status_json.contains("validation.json"));
    assert!(warning_status_json.contains("\"schema=hoi4skill.validation_report.v1\""));
    assert!(warning_status_json.contains("\"status=warnings\""));
    assert!(warning_status_json.contains("\"effective_warnings=1\""));
    assert!(warning_status_json.contains("\"warnings=nonempty\""));

    fs::write(
        mod_root.join(".hoi4skill/validation.json"),
        clean_strict_validation_report_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/error_log_report.json"),
        "{\n  \"schema\": \"hoi4skill.error_log_report.v1\",\n  \"new_error_count\": 0,\n  \"diagnostics\": [{\"severity\": \"error\", \"category\": \"script_command\", \"message\": \"Unknown effect-type: add_bad\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        diagnostic_array_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let diagnostic_array_json = read_utf8_lossy(&diagnostic_array_output).unwrap();
    assert!(diagnostic_array_json.contains("\"releasable\": false"));
    assert!(diagnostic_array_json.contains("error_log_report.json"));
    assert!(diagnostic_array_json.contains("\"diagnostics=nonempty\""));

    fs::write(
        mod_root.join(".hoi4skill/error_log_report.json"),
        clean_error_log_report_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_context_contract.json"),
        "{\n  \"schema\": \"hoi4skill.ai_context_contract.v1\",\n  \"write_gate_status\": \"BLOCKED\",\n  \"final_code_allowed_by_context\": false,\n  \"blocked_until_verified\": [\"missing dependency roots\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        context_contract_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let context_contract_json = read_utf8_lossy(&context_contract_output).unwrap();
    assert!(context_contract_json.contains("\"releasable\": false"));
    assert!(context_contract_json.contains("\"blocking_count\": 1"));
    assert!(context_contract_json.contains("ai_context_contract.json"));
    assert!(context_contract_json.contains("\"schema=hoi4skill.ai_context_contract.v1\""));
    assert!(context_contract_json.contains("\"final_code_allowed_by_context=false\""));
    assert!(context_contract_json.contains("\"blocked_until_verified=nonempty\""));

    fs::remove_file(mod_root.join(".hoi4skill/ai_context_contract.json")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill/repair_bundle")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/repair_bundle/repair_bundle.json"),
        "{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": \"repair_prompt_ready\",\n  \"validation_ok\": false,\n  \"artifacts\": []\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_bundle_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_bundle_json = read_utf8_lossy(&repair_bundle_output).unwrap();
    assert!(repair_bundle_json.contains("\"releasable\": false"));
    assert!(repair_bundle_json.contains("\"blocking_count\": 1"));
    assert!(repair_bundle_json.contains("repair_bundle.json"));
    assert!(repair_bundle_json.contains("\"schema=hoi4skill.ai_repair_bundle.v1\""));
    assert!(repair_bundle_json.contains("\"status=repair_prompt_ready\""));
    assert!(repair_bundle_json.contains("\"validation_ok=false\""));

    fs::remove_dir_all(mod_root.join(".hoi4skill/repair_bundle")).unwrap();
    fs::create_dir_all(mod_root.join(".hoi4skill/repair_bundle_custom")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/repair_bundle_custom/repair_bundle.json"),
        "{\n  \"schema\": \"hoi4skill.ai_repair_bundle.v1\",\n  \"status\": \"repair_prompt_ready\",\n  \"validation_ok\": false,\n  \"artifacts\": []\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        custom_repair_bundle_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let custom_repair_bundle_json = read_utf8_lossy(&custom_repair_bundle_output).unwrap();
    assert!(custom_repair_bundle_json.contains("\"releasable\": false"));
    assert!(custom_repair_bundle_json.contains("\"blocking_count\": 1"));
    assert!(custom_repair_bundle_json.contains("repair_bundle_custom"));
    assert!(custom_repair_bundle_json.contains("repair_bundle.json"));
    assert!(custom_repair_bundle_json.contains("\"status=repair_prompt_ready\""));
    assert!(custom_repair_bundle_json.contains("\"validation_ok=false\""));

    fs::remove_dir_all(mod_root.join(".hoi4skill/repair_bundle_custom")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/placeholder_plan.json"),
        "{\n  \"schema\": \"hoi4skill.author_placeholder_plan.v1\",\n  \"ok\": false,\n  \"status\": \"questions_required\",\n  \"question_count\": 1,\n  \"questions\": [\"请提供 GFX sprite 名\"]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        placeholder_plan_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let placeholder_plan_json = read_utf8_lossy(&placeholder_plan_output).unwrap();
    assert!(placeholder_plan_json.contains("\"releasable\": false"));
    assert!(placeholder_plan_json.contains("\"blocking_count\": 1"));
    assert!(placeholder_plan_json.contains("placeholder_plan.json"));
    assert!(placeholder_plan_json.contains("\"schema=hoi4skill.author_placeholder_plan.v1\""));
    assert!(placeholder_plan_json.contains("\"status=questions_required\""));
    assert!(placeholder_plan_json.contains("\"question_count=1\""));
    assert!(placeholder_plan_json.contains("\"questions=nonempty\""));

    fs::remove_file(mod_root.join(".hoi4skill/placeholder_plan.json")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/gfx_register_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.gfx_registration.v1\",\n  \"assets_skipped\": 1,\n  \"skipped_assets\": [{\"texturefile\": \"gfx/interface/goals/未命名图标.dds\", \"reason\": \"cannot translate image filename\", \"required_action\": \"ask user for semantic English filename or verified sprite\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gfx_registration_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let gfx_registration_json = read_utf8_lossy(&gfx_registration_output).unwrap();
    assert!(gfx_registration_json.contains("\"releasable\": false"));
    assert!(gfx_registration_json.contains("\"blocking_count\": 1"));
    assert!(gfx_registration_json.contains("gfx_register_country_rus.json"));
    assert!(gfx_registration_json.contains("\"schema=hoi4skill.gfx_registration.v1\""));
    assert!(gfx_registration_json.contains("\"assets_skipped=1\""));
    assert!(gfx_registration_json.contains("\"skipped_assets=nonempty\""));

    fs::remove_file(mod_root.join(".hoi4skill/gfx_register_country_rus.json")).unwrap();
    fs::write(
        mod_root.join(".hoi4skill/ai_repair_context.json"),
        "{\n  \"schema\": \"hoi4skill.validation_repair_context.v1\",\n  \"ok\": false,\n  \"status\": \"needs_repair\",\n  \"effective_errors\": 1,\n  \"repair_items\": [{\"category\": \"dynamic_modifier_misuse\", \"symbol\": \"CHI_made_in_china\"}]\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        repair_context_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let repair_context_json = read_utf8_lossy(&repair_context_output).unwrap();
    assert!(repair_context_json.contains("\"releasable\": false"));
    assert!(repair_context_json.contains("\"blocking_count\": 1"));
    assert!(repair_context_json.contains("ai_repair_context.json"));
    assert!(repair_context_json.contains("\"schema=hoi4skill.validation_repair_context.v1\""));
    assert!(repair_context_json.contains("\"status=needs_repair\""));
    assert!(repair_context_json.contains("\"ok=false\""));
    assert!(repair_context_json.contains("\"effective_errors=1\""));
    assert!(repair_context_json.contains("\"repair_items=nonempty\""));
}

#[test]
fn large_mod_release_gate_requires_clean_regression_gate() {
    let root = unique_temp_dir("large-mod-release-regression-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let missing_output = root.join("release_gate_missing_regression.json");
    let failing_output = root.join("release_gate_failing_regression.json");
    let missing_merge_evidence_output = root.join("release_gate_missing_merge_evidence.json");
    let bad_merge_output = root.join("release_gate_bad_merge.json");
    let passed_output = root.join("release_gate_passed_regression.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        missing_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing = read_utf8_lossy(&missing_output).unwrap();
    assert!(missing.contains("\"releasable\": false"));
    assert!(missing.contains("\"error_log_report.json\""));
    assert!(missing.contains("\"merge_gate.json\""));
    assert!(missing.contains("\"regression_gate.json\""));
    assert!(missing.contains("\"playtest_gate.json\""));

    fs::write(
        mod_root.join(".hoi4skill/regression_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": false,\n  \"blocking_count\": 1\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        failing_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let failing = read_utf8_lossy(&failing_output).unwrap();
    assert!(failing.contains("\"releasable\": false"));
    assert!(failing.contains("regression_gate.json"));
    assert!(failing.contains("error_log_report.json"));
    assert!(failing.contains("merge_gate.json"));
    assert!(failing.contains("\"blocking_count=1\""));

    fs::write(
        mod_root.join(".hoi4skill/error_log_report.json"),
        clean_error_log_report_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/regression_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/playtest_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/merge_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_merge_gate.v1\"\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        missing_merge_evidence_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing_merge_evidence = read_utf8_lossy(&missing_merge_evidence_output).unwrap();
    assert!(missing_merge_evidence.contains("\"releasable\": false"));
    assert!(missing_merge_evidence.contains("merge_gate.json"));
    assert!(missing_merge_evidence.contains("\"mergeable=missing_or_false\""));
    assert!(missing_merge_evidence.contains("\"blocking_count=missing_or_nonzero\""));

    fs::write(
        mod_root.join(".hoi4skill/merge_gate.json"),
        "{\n  \"schema\": \"hoi4skill.large_mod_merge_gate.v1\",\n  \"mergeable\": false,\n  \"blocking_count\": 1\n}\n",
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        bad_merge_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let bad_merge = read_utf8_lossy(&bad_merge_output).unwrap();
    assert!(bad_merge.contains("\"releasable\": false"));
    assert!(bad_merge.contains("merge_gate.json"));
    assert!(bad_merge.contains("\"blocking_count=1\""));

    fs::write(
        mod_root.join(".hoi4skill/merge_gate.json"),
        clean_large_mod_merge_gate_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/capability_audit.json"),
        clean_capability_audit_json(),
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/content_audit.json"),
        clean_content_audit_json(),
    )
    .unwrap();

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let passed = read_utf8_lossy(&passed_output).unwrap();
    assert!(passed.contains("\"releasable\": true"));
    assert!(passed.contains("\"missing_required_reports\": []"));
    assert!(passed.contains("\"blocking_count\": 0"));
}

#[test]
fn large_mod_release_gate_blocks_draft_work_package_plans() {
    let root = unique_temp_dir("large-mod-release-draft-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let plan_output = mod_root.join(".hoi4skill/plan_country_rus.json");
    let gate_output = root.join("release_gate_draft_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_generate_work_package(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--dry-run".to_string(),
        "--output".to_string(),
        plan_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        gate_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&gate_output).unwrap();
    assert!(json.contains("\"releasable\": false"));
    assert!(json.contains("plan_country_rus.json"));
    assert!(json.contains("\"schema=hoi4skill.generate_work_package_plan.v1\""));
    assert!(json.contains("\"final_code_allowed=false\""));
}

#[test]
fn large_mod_release_gate_requires_resolved_submod_dependencies() {
    let root = unique_temp_dir("large-mod-release-submod-dependencies");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let missing_output = root.join("release_gate_missing_dependencies.json");
    let unresolved_output = root.join("release_gate_unresolved_dependencies.json");
    let resolved_output = root.join("release_gate_resolved_dependencies.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: KXC Test Submod\ncountries: RUS".to_string(),
        "--name".to_string(),
        "KXC Test Submod".to_string(),
        "--acronym".to_string(),
        "KXCT".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();
    fs::write(
        mod_root.join("descriptor.mod"),
        "name=\"KXC Test Submod\"\ndependencies={ \"Kaiserredux\" }\nsupported_version=\"*\"\n",
    )
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        missing_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let missing = read_utf8_lossy(&missing_output).unwrap();
    assert!(missing.contains("\"releasable\": false"));
    assert!(missing.contains("\"mod_dependencies.json\""));
    assert!(missing.contains("\"mod_knowledge.json\""));
    assert!(missing.contains("resolve-mod-dependencies"));
    assert!(missing.contains("mod-knowledge"));

    fs::write(
        mod_root.join(".hoi4skill/mod_dependencies.json"),
        "{\n  \"schema\": \"hoi4skill.mod_dependencies.v1\",\n  \"dependency_names\": [\"Kaiserredux\"],\n  \"dependencies\": [{\"name\": \"Kaiserredux\", \"status\": \"missing\", \"candidates\": []}]\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        unresolved_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let unresolved = read_utf8_lossy(&unresolved_output).unwrap();
    assert!(unresolved.contains("\"releasable\": false"));
    assert!(unresolved.contains("mod_dependencies.json"));
    assert!(unresolved.contains("\"schema=hoi4skill.mod_dependencies.v1\""));
    assert!(unresolved.contains("\"status=missing\""));

    fs::write(
        mod_root.join(".hoi4skill/mod_dependencies.json"),
        "{\n  \"schema\": \"hoi4skill.mod_dependencies.v1\",\n  \"dependency_names\": [\"Kaiserredux\"],\n  \"recommended_mod_path_args\": [\"M:\\\\mods\\\\Kaiserredux\"],\n  \"dependencies\": [{\"name\": \"Kaiserredux\", \"status\": \"resolved\", \"candidates\": []}]\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/mod_knowledge.json"),
        "{\n  \"schema\": \"hoi4skill.mod_knowledge.v1\",\n  \"mod_kind\": \"submod\",\n  \"dependency_names\": [\"Kaiserredux\"],\n  \"dependency_mod_roots\": [\"M:\\\\mods\\\\Kaiserredux\"],\n  \"knowledge_base\": {},\n  \"markdown_summary\": \"dependency indexed\"\n}\n",
    )
    .unwrap();
    cmd_large_mod_release_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        resolved_output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let resolved = read_utf8_lossy(&resolved_output).unwrap();
    fs::remove_dir_all(&root).unwrap();

    assert!(resolved.contains("\"releasable\": true"));
    assert!(resolved.contains("\"missing_required_reports\": []"));
    assert!(resolved.contains("\"blocking_count\": 0"));
}

#[test]
fn identify_work_packages_maps_changed_files_to_strict_package_matches() {
    let root = unique_temp_dir("identify-work-packages");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("changed_work_packages.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    let changed_file = root.join("changed.txt");
    fs::write(
        &changed_file,
        "events/rus_events.txt\ncommon/scripted_effects/black_monday_effects.txt\nhistory/states/64-Test.txt\n",
    )
    .unwrap();

    cmd_identify_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--changed".to_string(),
        "events/ger_events.txt".to_string(),
        "--changed-file".to_string(),
        changed_file.to_string_lossy().to_string(),
        "--strict-names".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.changed_work_packages.v1\""));
    assert!(json.contains("\"strict_names\": true"));
    assert!(json.contains("\"changed_count\": 4"));
    assert!(json.contains("\"assigned_count\": 3"));
    assert!(json.contains("\"unassigned_count\": 1"));
    assert!(json.contains("\"ambiguous_count\": 0"));
    assert!(json.contains(
        "\"affected_packages\": [\"country_ger\", \"country_rus\", \"system_black_monday\"]"
    ));
    assert!(json.contains("\"path\": \"events/rus_events.txt\""));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"path\": \"events/ger_events.txt\""));
    assert!(json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("\"path\": \"common/scripted_effects/black_monday_effects.txt\""));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"path\": \"history/states/64-Test.txt\""));
    assert!(json.contains("\"status\": \"unassigned\""));
    assert!(json.contains("check-work-package-boundary"));
}

#[test]
fn split_changed_work_packages_writes_per_package_changed_files() {
    let root = unique_temp_dir("split-changed-work-packages");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("split_changed.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/changed_region_europe.txt"),
        "events/stale.txt\n",
    )
    .unwrap();

    let changed_file = root.join("changed.txt");
    fs::write(
        &changed_file,
        "events/rus_events.txt\ncommon/scripted_effects/black_monday_effects.txt\nhistory/states/64-Test.txt\n",
    )
    .unwrap();

    cmd_split_changed_work_packages(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--changed".to_string(),
        "events/ger_events.txt".to_string(),
        "--changed-file".to_string(),
        changed_file.to_string_lossy().to_string(),
        "--strict-names".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.split_changed_work_packages.v1\""));
    assert!(json.contains("\"affected_package_count\": 3"));
    assert!(json.contains("\"unassigned_count\": 1"));
    assert!(json.contains("\"ambiguous_count\": 0"));
    assert!(json.contains("changed_country_rus.txt"));
    assert!(json.contains("changed_country_ger.txt"));
    assert!(json.contains("changed_system_black_monday.txt"));
    assert!(json.contains("check-work-package-boundary"));

    let rus_changed =
        read_utf8_lossy(&mod_root.join(".hoi4skill/changed_country_rus.txt")).unwrap();
    let ger_changed =
        read_utf8_lossy(&mod_root.join(".hoi4skill/changed_country_ger.txt")).unwrap();
    let system_changed =
        read_utf8_lossy(&mod_root.join(".hoi4skill/changed_system_black_monday.txt")).unwrap();
    let region_changed =
        read_utf8_lossy(&mod_root.join(".hoi4skill/changed_region_europe.txt")).unwrap();
    let unassigned = read_utf8_lossy(&mod_root.join(".hoi4skill/changed_unassigned.txt")).unwrap();
    let ambiguous = read_utf8_lossy(&mod_root.join(".hoi4skill/changed_ambiguous.txt")).unwrap();

    assert_eq!(rus_changed, "events/rus_events.txt\n");
    assert_eq!(ger_changed, "events/ger_events.txt\n");
    assert_eq!(
        system_changed,
        "common/scripted_effects/black_monday_effects.txt\n"
    );
    assert_eq!(region_changed, "");
    assert_eq!(unassigned, "history/states/64-Test.txt\n");
    assert_eq!(ambiguous, "");
}

#[test]
fn work_package_readiness_reports_ready_and_missing_packages() {
    let root = unique_temp_dir("work-package-readiness");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("readiness.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/changed_country_rus.txt"),
        "events/rus_events.txt\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/assets_country_rus.md"),
        "# Asset Pack Plan\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/boundary_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/status_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_work_package_readiness(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.work_package_readiness.v1\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"ready_count\": 1"));
    assert!(json.contains("\"blocked_count\": 3"));
    assert!(json.contains("\"missing_package_count\": 3"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"ready\": true"));
    assert!(json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("\"missing_artifacts\": [\"changed\", \"plan\", \"assets\", \"boundary\", \"status\", \"validation\"]"));
    assert!(json.contains("large-mod-release-gate"));
}

#[test]
fn work_package_handoff_writes_author_ready_markdown() {
    let root = unique_temp_dir("work-package-handoff");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("handoff.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/changed_country_rus.txt"),
        "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/assets_country_rus.md"),
        "# Asset Pack Plan\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/boundary_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/status_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_work_package_handoff(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Work Package Handoff: RUS Country Content"));
    assert!(markdown.contains("`hoi4skill.work_package_handoff.v1`"));
    assert!(markdown.contains("- package_id: `country_rus`"));
    assert!(markdown.contains("- namespace: `tgc_rus`"));
    assert!(markdown.contains("- tag_hint: `RUS`"));
    assert!(markdown.contains("- `country_rus`"));
    assert!(markdown.contains("- `common/national_focus`"));
    assert!(markdown.contains("- `events/rus_events.txt`"));
    assert!(markdown.contains("| `boundary` | `ok` |"));
    assert!(markdown.contains("hoi4skill check-work-package-boundary --mod-root"));
    assert!(markdown.contains("hoi4skill work-package-readiness --mod-root"));
    assert!(markdown.contains("Do not edit files outside the allowed edit surface"));
}

#[test]
fn work_package_review_checklist_tracks_handoff_acceptance() {
    let root = unique_temp_dir("work-package-review-checklist");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let pre_output = root.join("review_checklist_pre.md");
    let post_output = root.join("review_checklist_post.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_system_black_monday.md", "# Work Package Handoff\n"),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "changed_country_rus.txt",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
        ),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_review_checklist(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        pre_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let pre = read_utf8_lossy(&pre_output).unwrap();
    assert!(pre.contains("# Work Package Review Checklist: RUS Country Content"));
    assert!(pre.contains("`hoi4skill.work_package_review_checklist.v1`"));
    assert!(pre.contains("- decision: `ready_for_handoff`"));
    assert!(pre.contains("- claim: `claimed` by `codex-a`"));
    assert!(pre.contains("| `boundary` | `ok` |"));
    assert!(pre.contains("| `handoff` | `missing` |"));
    assert!(pre.contains("- Missing `handoff` artifact."));
    assert!(pre.contains("- `events/rus_events.txt`"));
    assert!(pre.contains("work-package-review-checklist --mod-root"));
    assert!(pre.contains("Do not approve while decision is `blocked` or `ready_for_handoff`"));

    cmd_work_package_handoff(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        mod_root
            .join(".hoi4skill")
            .join("handoff_country_rus.md")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();

    cmd_work_package_review_checklist(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        post_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let post = read_utf8_lossy(&post_output).unwrap();
    assert!(post.contains("- decision: `approved`"));
    assert!(post.contains("| `handoff` | `present` |"));
    assert!(post.contains("- No required fixes found by the checklist."));
    assert!(post.contains("large-mod-release-gate --mod-root"));
}

#[test]
fn work_package_merge_gate_blocks_stale_claim_then_allows_release() {
    let root = unique_temp_dir("work-package-merge-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let blocked_output = root.join("merge_gate_blocked.json");
    let released_output = root.join("claim_release.json");
    let mergeable_output = root.join("merge_gate_mergeable.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (package, changed) in [
        (
            "system_black_monday",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "country_rus",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
        ),
    ] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            changed,
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
    ])
    .unwrap();

    cmd_work_package_merge_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert!(blocked.contains("\"schema\": \"hoi4skill.work_package_merge_gate.v1\""));
    assert!(blocked.contains("\"mergeable\": false"));
    assert!(blocked.contains("\"decision\": \"blocked\""));
    assert!(blocked.contains("\"blocking_count\": 1"));
    assert!(blocked.contains("\"name\": \"claim\""));
    assert!(blocked.contains("\"status\": \"stale_claim_after_handoff\""));
    assert!(blocked.contains("work-package-release-claim --mod-root"));
    assert!(blocked.contains("Do not merge while an active claim remains after handoff"));

    cmd_work_package_release_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--released-by".to_string(),
        "codex-a".to_string(),
        "--reason".to_string(),
        "handoff accepted".to_string(),
        "--output".to_string(),
        released_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_work_package_merge_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--output".to_string(),
        mergeable_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let mergeable = read_utf8_lossy(&mergeable_output).unwrap();
    assert!(mergeable.contains("\"mergeable\": true"));
    assert!(mergeable.contains("\"decision\": \"mergeable\""));
    assert!(mergeable.contains("\"blocking_count\": 0"));
    assert!(mergeable.contains("\"name\": \"handoff\""));
    assert!(mergeable.contains("\"status\": \"present\""));
    assert!(mergeable.contains("large-mod-release-gate --mod-root"));
}

#[test]
fn work_package_merge_gates_writes_all_package_gate_artifacts() {
    let root = unique_temp_dir("work-package-merge-gates");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output_dir = root.join("merge_gates");
    let manifest_output = root.join("merge_gates_manifest.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nsystems: black monday".to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (package, changed) in [
        (
            "system_black_monday",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "country_rus",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
        ),
    ] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            changed,
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
    }

    cmd_work_package_merge_gates(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output-dir".to_string(),
        output_dir.to_string_lossy().to_string(),
        "--output".to_string(),
        manifest_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let manifest = read_utf8_lossy(&manifest_output).unwrap();
    assert!(manifest.contains("\"schema\": \"hoi4skill.work_package_merge_gates.v1\""));
    assert!(manifest.contains("\"package_count\": 3"));
    assert!(manifest.contains("\"mergeable_count\": 2"));
    assert!(manifest.contains("\"blocked_count\": 1"));
    assert!(manifest.contains("\"id\": \"country_rus\""));
    assert!(manifest.contains("\"id\": \"system_black_monday\""));
    assert!(manifest.contains("\"id\": \"region_core_region\""));
    assert!(manifest.contains("large-mod-merge-gate --mod-root"));
    assert!(manifest.contains("Regenerate merge gates after changing package artifacts"));
    assert!(output_dir.join("manifest.json").exists());
    assert!(output_dir.join("merge_gate_country_rus.json").exists());
    assert!(output_dir
        .join("merge_gate_system_black_monday.json")
        .exists());
    assert!(output_dir
        .join("merge_gate_region_core_region.json")
        .exists());

    let rus_gate = read_utf8_lossy(&output_dir.join("merge_gate_country_rus.json")).unwrap();
    assert!(rus_gate.contains("\"schema\": \"hoi4skill.work_package_merge_gate.v1\""));
    assert!(rus_gate.contains("\"mergeable\": true"));
    let region_gate =
        read_utf8_lossy(&output_dir.join("merge_gate_region_core_region.json")).unwrap();
    assert!(region_gate.contains("\"mergeable\": false"));
    assert!(region_gate.contains("\"name\": \"handoff\""));
    assert!(region_gate.contains("\"status\": \"missing\""));
}

#[test]
fn large_mod_merge_gate_summarizes_package_mergeability() {
    let root = unique_temp_dir("large-mod-merge-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("large_merge_gate.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (package, changed) in [
        (
            "system_black_monday",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "country_rus",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
        ),
    ] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            changed,
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("handoff_{package}.md")),
            "# Work Package Handoff\n",
        )
        .unwrap();
    }

    cmd_large_mod_merge_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_merge_gate.v1\""));
    assert!(json.contains("\"mergeable\": false"));
    assert!(json.contains("\"decision\": \"blocked\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"mergeable_count\": 2"));
    assert!(json.contains("\"blocked_count\": 2"));
    assert!(json.contains("\"id\": \"system_black_monday\""));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("\"blockers\": [\"missing_assets\", \"missing_boundary\", \"missing_changed\", \"missing_handoff\", \"missing_plan\", \"missing_status\", \"missing_validation\"]"));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("work-package-merge-gate --mod-root"));
    assert!(json.contains("large-mod-release-gate --mod-root"));
    assert!(json.contains("Do not merge the large-mod integration branch"));
}

#[test]
fn large_mod_review_queue_prioritizes_merge_and_handoff_ready_packages() {
    let root = unique_temp_dir("large-mod-review-queue");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("review_queue.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (package, changed, handoff) in [
        (
            "system_black_monday",
            "common/scripted_effects/tgc_black_monday.txt\n",
            true,
        ),
        (
            "country_rus",
            "events/rus_events.txt\ncommon/national_focus/RUS.txt\n",
            true,
        ),
        (
            "country_ger",
            "events/ger_events.txt\ncommon/national_focus/GER.txt\n",
            false,
        ),
    ] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            changed,
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        )
        .unwrap();
        if handoff {
            fs::write(
                mod_root
                    .join(".hoi4skill")
                    .join(format!("handoff_{package}.md")),
                "# Work Package Handoff\n",
            )
            .unwrap();
        }
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "region_europe".to_string(),
        "--assignee".to_string(),
        "codex-region".to_string(),
        "--allow-blocked".to_string(),
    ])
    .unwrap();

    cmd_large_mod_review_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_review_queue.v1\""));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"merge_ready_count\": 2"));
    assert!(json.contains("\"handoff_ready_count\": 1"));
    assert!(json.contains("\"blocked_count\": 1"));
    assert!(json.contains("\"id\": \"country_rus\""));
    assert!(json.contains("\"review_state\": \"merge_ready\""));
    assert!(json.contains("\"id\": \"country_ger\""));
    assert!(json.contains("\"review_state\": \"handoff_ready\""));
    assert!(json.contains("\"id\": \"region_europe\""));
    assert!(json.contains("\"review_state\": \"claim_blocked\""));
    assert!(json.contains("work-package-review-checklist --mod-root"));
    assert!(json.contains("work-package-handoff --mod-root"));
    assert!(json.contains("work-package-release-claim --mod-root"));
    assert!(json.contains("large-mod-merge-gate --mod-root"));
    assert!(json.contains("Do not spend reviewer time"));
}

#[test]
fn large_mod_dashboard_summarizes_reports_and_package_readiness() {
    let root = unique_temp_dir("large-mod-dashboard");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("dashboard.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/changed_country_rus.txt"),
        "events/rus_events.txt\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/assets_country_rus.md"),
        "# Asset Pack Plan\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/boundary_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/status_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_dashboard(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("# Large Mod Dashboard: Test Grand Campaign"));
    assert!(markdown.contains("`hoi4skill.large_mod_dashboard.v1`"));
    assert!(markdown.contains("- release_ready: `no`"));
    assert!(markdown.contains("- packages: `1` ready, `2` blocked, `3` total"));
    assert!(markdown.contains("- reports: `0` missing required, `0` blocking"));
    assert!(markdown.contains("| `ownership_map.json` | `ok` |"));
    assert!(markdown.contains("| `country_rus` | RUS Country Content | `country` | `ready` |"));
    assert!(markdown
        .contains("| `region_europe` | europe Regional Integration | `region` | `blocked` |"));
    assert!(markdown.contains("changed_region_europe.txt"));
    assert!(markdown.contains("| `readiness.json` | `ok` |"));
    assert!(markdown.contains("large-mod-release-gate --mod-root"));
    assert!(markdown.contains("large-mod-evidence-pack --mod-root"));
    assert!(markdown.contains("large-mod-review-brief --mod-root"));
    assert!(markdown.contains("Use package handoff files"));
}

#[test]
fn large_mod_next_actions_lists_blocking_and_handoff_work() {
    let root = unique_temp_dir("large-mod-next-actions");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("next_actions.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/changed_country_rus.txt"),
        "events/rus_events.txt\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/plan_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/assets_country_rus.md"),
        "# Asset Pack Plan\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/boundary_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/status_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
    )
    .unwrap();

    cmd_large_mod_next_actions(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_next_actions.v1\""));
    assert!(json.contains("\"blocking_count\": 12"));
    assert!(json.contains("\"kind\": \"handoff_missing\""));
    assert!(json.contains("\"blocking\": false"));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"package\": \"region_europe\""));
    assert!(json.contains("\"kind\": \"missing_package_artifact\""));
    assert!(json.contains("changed_region_europe.txt"));
    assert!(json.contains("hoi4skill split-changed-work-packages --mod-root"));
    assert!(json.contains("hoi4skill asset-pack-plan --mod-root"));
    assert!(json.contains("Do not skip boundary or validation artifacts"));
}

#[test]
fn large_mod_production_snapshot_and_brief_summarize_handoff_state() {
    let root = unique_temp_dir("large-mod-production-snapshot");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let snapshot_output = root.join("production_snapshot.json");
    let brief_output = root.join("production_brief.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        ("text_alignment.json", clean_text_alignment_json()),
        (
            "gfx_audit.json",
            "{\n  \"schema\": \"hoi4skill.gfx_audit.v1\",\n  \"missing_sprites_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
        (
            "risk_register.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_risk_register.v1\",\n  \"risk_count\": 0,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "next_actions.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_next_actions.v1\",\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "changed_country_rus.txt",
            "events/rus_events.txt\n",
        ),
        (
            "changed_system_black_monday.txt",
            "common/scripted_effects/tgc_black_monday.txt\n",
        ),
        (
            "plan_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        (
            "plan_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        ),
        ("assets_country_rus.md", "# Asset Pack Plan\n"),
        ("assets_system_black_monday.md", "# Asset Pack Plan\n"),
        (
            "boundary_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "boundary_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        ),
        (
            "status_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "status_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "validation_country_rus.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        (
            "validation_system_black_monday.json",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        ("handoff_country_rus.md", "# Work Package Handoff\n"),
        (
            "handoff_system_black_monday.md",
            "# Work Package Handoff\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
        "--output".to_string(),
        mod_root
            .join(".hoi4skill/claims/claim_country_rus.json")
            .to_string_lossy()
            .to_string(),
    ])
    .unwrap();

    cmd_large_mod_production_snapshot(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        snapshot_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let snapshot = read_utf8_lossy(&snapshot_output).unwrap();
    assert!(snapshot.contains("\"schema\": \"hoi4skill.large_mod_production_snapshot.v1\""));
    assert!(snapshot.contains("\"decision\": \"blocked\""));
    assert!(snapshot.contains("\"ready_package_count\": 2"));
    assert!(snapshot.contains("\"handoff_count\": 2"));
    assert!(snapshot.contains("\"claimed_count\": 1"));
    assert!(snapshot.contains("\"blocked_package_count\": 1"));
    assert!(snapshot.contains("\"missing_required_report_count\": 0"));
    assert!(snapshot.contains("\"kind\": \"risk_register\""));
    assert!(snapshot.contains("\"kind\": \"next_actions\""));
    assert!(snapshot.contains("\"stage\": \"handoff_ready\""));
    assert!(snapshot.contains("\"stage\": \"blocked\""));
    assert!(snapshot.contains("large-mod-production-brief --mod-root"));
    assert!(
        snapshot.contains("Do not hand off production while blocking_count is greater than zero")
    );

    cmd_large_mod_production_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        brief_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let brief = read_utf8_lossy(&brief_output).unwrap();
    assert!(brief.contains("# Large Mod Production Brief: Test Grand Campaign"));
    assert!(brief.contains("`hoi4skill.large_mod_production_brief.v1`"));
    assert!(brief.contains("- decision: `blocked`"));
    assert!(brief.contains("| `country_rus` | `country` | `handoff_ready` |"));
    assert!(brief.contains("| `region_europe` | `region` | `blocked` |"));
    assert!(brief.contains("| `risk_register.json` | `risk_register` | `false` | `true` | `ok` |"));
    assert!(brief.contains("large-mod-production-snapshot --mod-root"));
    assert!(brief.contains("Do not use this snapshot as a substitute"));
}

#[test]
fn large_mod_fix_queue_routes_reports_to_packages() {
    let root = unique_temp_dir("large-mod-fix-queue");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("fix_queue.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/error_log_country_rus.json"),
        r#"{
  "schema": "hoi4skill.error_log_report.v1",
  "diagnostics_effective": 1,
  "diagnostics": [
    {"severity": "error", "category": "syntax", "file": "events/rus_events.txt", "line": 12, "message": "Unexpected token", "suggestion": "Check braces near the event."}
  ]
}
"#,
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_system_black_monday.json"),
        r#"{
  "schema": "hoi4skill.validation.v1",
  "ok": false,
  "error_count": 2
}
"#,
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/logic_audit.json"),
        r#"{
  "schema": "hoi4skill.logic_audit.v1",
  "issue_count": 1
}
"#,
    )
    .unwrap();

    cmd_large_mod_fix_queue(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_fix_queue.v1\""));
    assert!(json.contains("\"healthy\": false"));
    assert!(json.contains("\"item_count\": 3"));
    assert!(json.contains("\"blocking_count\": 3"));
    assert!(json.contains("\"high_count\": 2"));
    assert!(json.contains("\"unassigned_count\": 1"));
    assert!(json.contains("\"affected_packages\": [\"country_rus\", \"system_black_monday\"]"));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"kind\": \"error_log_syntax\""));
    assert!(json.contains("events/rus_events.txt:12"));
    assert!(json.contains("\"package\": \"system_black_monday\""));
    assert!(json.contains("\"kind\": \"validation_failure\""));
    assert!(json.contains("\"kind\": \"logic_audit\""));
    assert!(json.contains("work-package-start-brief --mod-root"));
    assert!(json.contains("large-mod-risk-register --mod-root"));
    assert!(json.contains("Unassigned error-log items must be routed"));
}

#[test]
fn large_mod_regression_plan_groups_fix_items_by_package() {
    let root = unique_temp_dir("large-mod-regression-plan");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("regression_plan.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/error_log_country_rus.json"),
        r#"{
  "schema": "hoi4skill.error_log_report.v1",
  "diagnostics_effective": 1,
  "diagnostics": [
    {"severity": "error", "category": "syntax", "file": "events/rus_events.txt", "line": 12, "message": "Unexpected token", "suggestion": "Check braces near the event."}
  ]
}
"#,
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/validation_system_black_monday.json"),
        r#"{
  "schema": "hoi4skill.validation.v1",
  "ok": false,
  "error_count": 2
}
"#,
    )
    .unwrap();
    fs::write(
        mod_root.join(".hoi4skill/logic_audit.json"),
        r#"{
  "schema": "hoi4skill.logic_audit.v1",
  "issue_count": 1
}
"#,
    )
    .unwrap();

    cmd_large_mod_regression_plan(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_regression_plan.v1\""));
    assert!(json.contains("\"healthy\": false"));
    assert!(json.contains("\"fix_item_count\": 3"));
    assert!(json.contains("\"scenario_count\": 3"));
    assert!(json.contains("\"package_scenario_count\": 2"));
    assert!(json.contains("\"unassigned_count\": 1"));
    assert!(json.contains("\"affected_packages\": [\"country_rus\", \"system_black_monday\"]"));
    assert!(json.contains("\"package\": \"country_rus\""));
    assert!(json.contains("\"contexts\": [\"events/rus_events.txt:12\"]"));
    assert!(json.contains("--changed events/rus_events.txt --strict-code-index"));
    assert!(json.contains("error_log_country_rus.json"));
    assert!(json.contains("\"package\": \"system_black_monday\""));
    assert!(json.contains("validation_system_black_monday.json"));
    assert!(json.contains("\"status\": \"routing_required\""));
    assert!(json.contains("identify-work-packages --mod-root"));
    assert!(json.contains("large-mod-playtest-gate --mod-root"));
    assert!(json.contains("Do not close a fix queue item"));
}

#[test]
fn large_mod_regression_gate_requires_clean_rerun_evidence() {
    let root = unique_temp_dir("large-mod-regression-gate");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let blocked_output = root.join("regression_gate_blocked.json");
    let passed_output = root.join("regression_gate_passed.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/regression_plan.json"),
        r#"{
  "schema": "hoi4skill.large_mod_regression_plan.v1",
  "affected_packages": ["country_rus", "system_black_monday"],
  "unassigned_count": 0
}
"#,
    )
    .unwrap();

    for package in ["country_rus", "system_black_monday"] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true,\n  \"error_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("error_log_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.error_log_report.v1\",\n  \"diagnostics_effective\": 0,\n  \"diagnostics\": []\n}\n",
        )
        .unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/playtest_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": true,\n  \"status\": \"passed\",\n  \"finding_count\": 0\n}\n",
    )
    .unwrap();

    cmd_large_mod_regression_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        blocked_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let blocked = read_utf8_lossy(&blocked_output).unwrap();
    assert!(blocked.contains("\"schema\": \"hoi4skill.large_mod_regression_gate.v1\""));
    assert!(blocked.contains("\"regression_passed\": false"));
    assert!(blocked.contains("\"blocking_count\": 1"));
    assert!(blocked.contains("\"package\": \"system_black_monday\""));
    assert!(blocked.contains("\"kind\": \"playtest\""));
    assert!(blocked.contains("playtest_system_black_monday.json"));

    fs::write(
        mod_root.join(".hoi4skill/playtest_system_black_monday.json"),
        "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": true,\n  \"status\": \"passed\",\n  \"finding_count\": 0\n}\n",
    )
    .unwrap();

    cmd_large_mod_regression_gate(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        passed_output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let passed = read_utf8_lossy(&passed_output).unwrap();
    assert!(passed.contains("\"regression_passed\": true"));
    assert!(passed.contains("\"blocking_count\": 0"));
    assert!(passed.contains("\"affected_package_count\": 2"));
    assert!(passed.contains("\"status\": \"passed\""));
    assert!(passed.contains("large-mod-release-gate --mod-root"));
    assert!(passed.contains("regression_passed=true"));
}

#[test]
fn large_mod_regression_brief_summarizes_gate_blockers() {
    let root = unique_temp_dir("large-mod-regression-brief");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("regression_brief.md");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    fs::write(
        mod_root.join(".hoi4skill/regression_plan.json"),
        r#"{
  "schema": "hoi4skill.large_mod_regression_plan.v1",
  "affected_packages": ["country_rus", "system_black_monday"],
  "unassigned_count": 0
}
"#,
    )
    .unwrap();

    for package in ["country_rus", "system_black_monday"] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true,\n  \"error_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("error_log_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.error_log_report.v1\",\n  \"diagnostics_effective\": 0,\n  \"diagnostics\": []\n}\n",
        )
        .unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/playtest_country_rus.json"),
        "{\n  \"schema\": \"hoi4skill.playtest_report.v1\",\n  \"ok\": true,\n  \"status\": \"passed\",\n  \"finding_count\": 0\n}\n",
    )
    .unwrap();

    cmd_large_mod_regression_brief(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let markdown = read_utf8_lossy(&output).unwrap();
    assert!(markdown.contains("`hoi4skill.large_mod_regression_brief.v1`"));
    assert!(markdown.contains("- decision: `blocked`"));
    assert!(markdown.contains("system_black_monday: playtest is missing"));
    assert!(markdown.contains("| `country_rus` | `country` | `passed` |"));
    assert!(markdown.contains("| `system_black_monday` | `system` | `blocked` |"));
    assert!(markdown.contains("playtest:missing"));
    assert!(markdown.contains("large-mod-regression-gate --mod-root"));
    assert!(markdown.contains("large-mod-release-gate --mod-root"));
    assert!(markdown.contains("Do not close regression while decision is `blocked`"));
}

#[test]
fn large_mod_risk_register_prioritizes_release_and_dispatch_risks() {
    let root = unique_temp_dir("large-mod-risk-register");
    let blueprint_path = root.join("blueprint.yml");
    let mod_root = root.join("mod");
    let output = root.join("risk_register.json");

    cmd_plan_large_mod(&[
        "--text".to_string(),
        "name: Test Grand Campaign\ncountries: RUS, GER\nregions: europe\nsystems: black monday"
            .to_string(),
        "--name".to_string(),
        "Test Grand Campaign".to_string(),
        "--acronym".to_string(),
        "TGC".to_string(),
        "--output".to_string(),
        blueprint_path.to_string_lossy().to_string(),
    ])
    .unwrap();

    cmd_init_large_mod(&[
        "--blueprint".to_string(),
        blueprint_path.to_string_lossy().to_string(),
        "--output".to_string(),
        mod_root.to_string_lossy().to_string(),
    ])
    .unwrap();

    for (name, text) in [
        (
            "mod_index.json",
            "{\n  \"schema\": \"hoi4skill.mod_index.v1\"\n}\n",
        ),
        ("ai_context_contract.json", clean_ai_context_contract_json()),
        (
            "ownership_map.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_ownership_map.v1\"\n}\n",
        ),
        (
            "dependency_graph.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_dependency_graph.v1\",\n  \"cycle_count\": 0\n}\n",
        ),
        (
            "loc_audit.json",
            "{\n  \"schema\": \"hoi4skill.loc_audit.v1\",\n  \"missing_count\": 0\n}\n",
        ),
        (
            "logic_audit.json",
            "{\n  \"schema\": \"hoi4skill.logic_audit.v1\",\n  \"issue_count\": 0\n}\n",
        ),
        ("validation.json", clean_strict_validation_report_json()),
        ("error_log_report.json", clean_error_log_report_json()),
        (
            "regression_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_regression_gate.v1\",\n  \"regression_passed\": true,\n  \"blocking_count\": 0\n}\n",
        ),
        (
            "playtest_gate.json",
            "{\n  \"schema\": \"hoi4skill.large_mod_playtest_gate.v1\",\n  \"playtest_complete\": true,\n  \"missing_report_count\": 0,\n  \"needs_review_count\": 0,\n  \"blocked_package_count\": 0\n}\n",
        ),
        ("merge_gate.json", clean_large_mod_merge_gate_json()),
        ("capability_audit.json", clean_capability_audit_json()),
        ("content_audit.json", clean_content_audit_json()),
        (
            "work_package_status.json",
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        ),
        (
            "readiness.json",
            "{\n  \"schema\": \"hoi4skill.work_package_readiness.v1\",\n  \"blocked_count\": 0,\n  \"missing_package_count\": 0\n}\n",
        ),
    ] {
        fs::write(mod_root.join(".hoi4skill").join(name), text).unwrap();
    }

    for (package, changed, validation) in [
        (
            "system_black_monday",
            "common/scripted_effects/tgc_black_monday.txt\n",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        (
            "country_ger",
            "events/ger_events.txt\n",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": true\n}\n",
        ),
        (
            "country_rus",
            "events/rus_events.txt\n",
            "{\n  \"schema\": \"hoi4skill.validation.v1\",\n  \"ok\": false,\n  \"error_count\": 1\n}\n",
        ),
    ] {
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("changed_{package}.txt")),
            changed,
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("plan_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.generate_work_package_plan.v1\",\n  \"dry_run\": true\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("assets_{package}.md")),
            "# Asset Pack Plan\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("boundary_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_boundary.v1\",\n  \"ok\": true,\n  \"violation_count\": 0\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("status_{package}.json")),
            "{\n  \"schema\": \"hoi4skill.work_package_status.v1\",\n  \"status\": \"ok\"\n}\n",
        )
        .unwrap();
        fs::write(
            mod_root
                .join(".hoi4skill")
                .join(format!("validation_{package}.json")),
            validation,
        )
        .unwrap();
    }
    fs::write(
        mod_root.join(".hoi4skill/handoff_system_black_monday.md"),
        "# Work Package Handoff\n",
    )
    .unwrap();

    cmd_work_package_claim(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--package".to_string(),
        "country_rus".to_string(),
        "--assignee".to_string(),
        "codex-a".to_string(),
        "--allow-blocked".to_string(),
    ])
    .unwrap();

    cmd_large_mod_risk_register(&[
        "--mod-root".to_string(),
        mod_root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();

    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.large_mod_risk_register.v1\""));
    assert!(json.contains("\"healthy\": false"));
    assert!(json.contains("\"package_count\": 4"));
    assert!(json.contains("\"risk_count\": 12"));
    assert!(json.contains("\"blocking_count\": 10"));
    assert!(json.contains("\"high_count\": 7"));
    assert!(json.contains("\"medium_count\": 5"));
    assert!(json.contains("\"kind\": \"missing_required_report\""));
    assert!(json.contains("text_alignment.json"));
    assert!(json.contains("gfx_audit.json"));
    assert!(json.contains("\"kind\": \"package_artifact_needs_review\""));
    assert!(json.contains("\"kind\": \"blocked_claim\""));
    assert!(json.contains("\"kind\": \"ready_package_unclaimed\""));
    assert!(json.contains("\"kind\": \"handoff_missing\""));
    assert!(json.contains("\"package\": \"region_europe\""));
    assert!(json.contains("work-package-release-claim --mod-root"));
    assert!(json.contains("work-package-claim --mod-root"));
    assert!(json.contains("large-mod-risk-register --mod-root"));
    assert!(json.contains("Do not release while high severity or blocking risks remain"));
}

pub(super) fn write_mod_index_fixture(name: &str) -> PathBuf {
    let root = unique_temp_dir(name);
    fs::create_dir_all(root.join("common/national_focus")).unwrap();
    fs::create_dir_all(root.join("common/ideas")).unwrap();
    fs::create_dir_all(root.join("common/decisions/categories")).unwrap();
    fs::create_dir_all(root.join("common/scripted_effects")).unwrap();
    fs::create_dir_all(root.join("common/country_tags")).unwrap();
    fs::create_dir_all(root.join("events")).unwrap();
    fs::create_dir_all(root.join("interface")).unwrap();
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();

    fs::write(
        root.join("common/national_focus/tst.txt"),
        r#"
focus_tree = {
  id = tst_focus
  country = { factor = 0 modifier = { add = 10 tag = TST } }
  focus = {
    id = TST_rebuild_state
    icon = GFX_goal_tst_rebuild
    x = 0
    y = 0
    cost = 10
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("events/tst_events.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.1
  title = tst.1.t
  desc = tst.1.d
  picture = GFX_report_event_tst_rebuild
  is_triggered_only = yes
  option = { name = tst.1.a }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/ideas/tst_ideas.txt"),
        r#"
ideas = {
  country = {
    TST_rebuilding_spirit = {
      picture = generic_production_bonus
    }
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/categories/tst_categories.txt"),
        r#"
TST_rebuild_category = {
  icon = GFX_decision_tst_rebuild
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/decisions/tst_decisions.txt"),
        r#"
TST_rebuild_category = {
  TST_start_rebuild = {
    icon = GFX_decision_tst_rebuild
    cost = 25
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/scripted_effects/tst_effects.txt"),
        r#"
TST_rebuild_effect = {
  add_political_power = 25
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("common/country_tags/tst_tags.txt"),
        "TST = \"countries/TST.txt\"\n",
    )
    .unwrap();
    fs::write(
        root.join("interface/tst.gfx"),
        r#"
spriteTypes = {
  spriteType = {
    name = "GFX_goal_tst_rebuild"
    texturefile = "gfx/interface/goals/tst_rebuild.dds"
  }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/tst_l_simp_chinese.yml"),
        "\u{feff}l_simp_chinese:\n TST_rebuild_state:0 \"重建国家\"\n tst.1.t:0 \"重建开始\"\n TST_rebuilding_spirit:0 \"重建精神\"\n",
    )
    .unwrap();
    root
}

#[test]
fn build_mod_index_collects_core_large_mod_symbols() {
    let root = write_mod_index_fixture("mod-index");
    let output = root.join("mod_index.json");
    cmd_build_mod_index(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();

    assert!(json.contains("\"schema\": \"hoi4skill.mod_index.v1\""));
    assert!(json.contains("\"kind\": \"focus\", \"id\": \"TST_rebuild_state\""));
    assert!(json.contains("\"kind\": \"event\", \"id\": \"tst.1\""));
    assert!(json.contains("\"kind\": \"idea\", \"id\": \"TST_rebuilding_spirit\""));
    assert!(json.contains("\"kind\": \"decision_category\", \"id\": \"TST_rebuild_category\""));
    assert!(json.contains("\"kind\": \"decision\", \"id\": \"TST_start_rebuild\""));
    assert!(json.contains("\"kind\": \"scripted_effect\", \"id\": \"TST_rebuild_effect\""));
    assert!(json.contains("\"kind\": \"country_tag\", \"id\": \"TST\""));
    assert!(json.contains("\"kind\": \"sprite\", \"id\": \"GFX_goal_tst_rebuild\""));
    assert!(json.contains("\"kind\": \"localisation\", \"id\": \"TST_rebuild_state\""));
    assert!(json.contains("\"by_kind\""));
}

#[test]
fn query_symbol_finds_exact_and_contains_matches() {
    let root = write_mod_index_fixture("query-symbol");
    let exact = root.join("exact.json");
    cmd_query_symbol(&[
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "TST_rebuild_state".to_string(),
        "--kind".to_string(),
        "focus".to_string(),
        "--output".to_string(),
        exact.to_string_lossy().to_string(),
    ])
    .unwrap();
    let exact_json = read_utf8_lossy(&exact).unwrap();
    assert!(exact_json.contains("\"schema\": \"hoi4skill.query_symbol.v1\""));
    assert!(exact_json.contains("\"matches\": 1"));
    assert!(exact_json.contains("\"kind\": \"focus\", \"id\": \"TST_rebuild_state\""));
    assert!(!exact_json.contains("\"kind\": \"localisation\", \"id\": \"TST_rebuild_state\""));

    let contains = root.join("contains.json");
    cmd_query_symbol(&[
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "rebuild".to_string(),
        "--contains".to_string(),
        "--max-results".to_string(),
        "20".to_string(),
        "--output".to_string(),
        contains.to_string_lossy().to_string(),
    ])
    .unwrap();
    let contains_json = read_utf8_lossy(&contains).unwrap();
    assert!(contains_json.contains("\"contains\": true"));
    assert!(contains_json.contains("\"kind\": \"focus\", \"id\": \"TST_rebuild_state\""));
    assert!(contains_json.contains("\"kind\": \"sprite\", \"id\": \"GFX_goal_tst_rebuild\""));
    assert!(contains_json.contains("\"kind\": \"scripted_effect\", \"id\": \"TST_rebuild_effect\""));
}

#[test]
fn impact_reports_seed_symbols_related_files_and_references() {
    let root = write_mod_index_fixture("impact");
    fs::write(
        root.join("events/tst_followup.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.2
  title = tst.2.t
  desc = tst.2.d
  is_triggered_only = yes
  immediate = { country_event = { id = tst.1 } }
  option = { name = tst.2.a add_ideas = TST_rebuilding_spirit }
}
"#,
    )
    .unwrap();

    let symbol_report = root.join("impact_symbol.json");
    cmd_impact(&[
        root.to_string_lossy().to_string(),
        "--symbol".to_string(),
        "tst.1".to_string(),
        "--output".to_string(),
        symbol_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let symbol_json = read_utf8_lossy(&symbol_report).unwrap();
    assert!(symbol_json.contains("\"schema\": \"hoi4skill.impact.v1\""));
    assert!(symbol_json.contains("\"query_symbol\": \"tst.1\""));
    assert!(symbol_json.contains("\"kind\": \"event\", \"id\": \"tst.1\""));
    assert!(symbol_json.contains("\"file\": \"events/tst_followup.txt\""));
    assert!(symbol_json.contains("\"relation\": \"text_reference\""));
    assert!(symbol_json.contains("analyze-error-log"));

    let changed_report = root.join("impact_changed.json");
    cmd_impact(&[
        root.to_string_lossy().to_string(),
        "--changed".to_string(),
        "common/national_focus/tst.txt".to_string(),
        "--output".to_string(),
        changed_report.to_string_lossy().to_string(),
    ])
    .unwrap();
    let changed_json = read_utf8_lossy(&changed_report).unwrap();
    assert!(changed_json.contains("\"changed_file\": \"common/national_focus/tst.txt\""));
    assert!(changed_json.contains("\"kind\": \"focus\", \"id\": \"TST_rebuild_state\""));
    assert!(changed_json.contains("\"affected_files\""));
}

#[test]
fn reserve_id_suggests_non_colliding_event_and_focus_ids() {
    let root = write_mod_index_fixture("reserve-id");

    let event_ids = root.join("event_ids.json");
    cmd_reserve_id(&[
        root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "event".to_string(),
        "--namespace".to_string(),
        "tst".to_string(),
        "--count".to_string(),
        "2".to_string(),
        "--output".to_string(),
        event_ids.to_string_lossy().to_string(),
    ])
    .unwrap();
    let event_json = read_utf8_lossy(&event_ids).unwrap();
    assert!(event_json.contains("\"schema\": \"hoi4skill.reserve_id.v1\""));
    assert!(event_json.contains("\"kind\": \"event\""));
    assert!(event_json.contains("\"namespace\": \"tst\""));
    assert!(event_json.contains("\"existing_event_max\": 1"));
    assert!(event_json.contains("\"ids\": [\"tst.2\", \"tst.3\"]"));

    let focus_ids = root.join("focus_ids.json");
    cmd_reserve_id(&[
        root.to_string_lossy().to_string(),
        "--kind".to_string(),
        "focus".to_string(),
        "--tag".to_string(),
        "TST".to_string(),
        "--count".to_string(),
        "2".to_string(),
        "--output".to_string(),
        focus_ids.to_string_lossy().to_string(),
    ])
    .unwrap();
    let focus_json = read_utf8_lossy(&focus_ids).unwrap();
    assert!(focus_json.contains("\"kind\": \"focus\""));
    assert!(focus_json.contains("\"prefix\": \"TST\""));
    assert!(focus_json.contains("\"ids\": [\"TST_focus_001\", \"TST_focus_002\"]"));
    assert!(focus_json.contains("Run hoi4skill build-mod-index again"));
}

#[test]
fn check_namespace_reports_event_namespace_collisions_and_next_ids() {
    let root = write_mod_index_fixture("check-namespace");
    fs::write(
        root.join("events/tst_duplicate.txt"),
        r#"
add_namespace = tst
country_event = {
  id = tst.1
  title = tst.1.t
  desc = tst.1.d
  is_triggered_only = yes
  option = { name = tst.1.a }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("events/other_no_namespace.txt"),
        r#"
country_event = {
  id = other.1
  title = other.1.t
  desc = other.1.d
  is_triggered_only = yes
  option = { name = other.1.a }
}
"#,
    )
    .unwrap();

    let output = root.join("namespace.json");
    cmd_check_namespace(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        output.to_string_lossy().to_string(),
    ])
    .unwrap();
    let json = read_utf8_lossy(&output).unwrap();
    assert!(json.contains("\"schema\": \"hoi4skill.namespace_check.v1\""));
    assert!(json.contains("\"ok\": false"));
    assert!(json.contains("\"namespace\": \"tst\""));
    assert!(json.contains("\"max_id\": 1"));
    assert!(json.contains("\"next_id\": 2"));
    assert!(json.contains("\"duplicate_event_id_count\": 1"));
    assert!(json.contains("\"id\": \"tst.1\""));
    assert!(json.contains("namespace tst is declared in multiple files"));
    assert!(json.contains(
        "event id other.1 appears in events/other_no_namespace.txt without add_namespace = other"
    ));

    let filtered = root.join("namespace_tst.json");
    cmd_check_namespace(&[
        root.to_string_lossy().to_string(),
        "--namespace".to_string(),
        "tst".to_string(),
        "--output".to_string(),
        filtered.to_string_lossy().to_string(),
    ])
    .unwrap();
    let filtered_json = read_utf8_lossy(&filtered).unwrap();
    assert!(filtered_json.contains("\"namespace_filter\": \"tst\""));
    assert!(filtered_json.contains("reserve-id <mod-root> --kind event --namespace tst"));
    assert!(!filtered_json.contains("\"namespace\": \"other\""));
}

#[test]
fn feature_context_writes_tag_and_system_markdown() {
    let root = write_mod_index_fixture("feature-context");

    let tag_context = root.join("tag_context.md");
    cmd_feature_context(&[
        root.to_string_lossy().to_string(),
        "--tag".to_string(),
        "TST".to_string(),
        "--output".to_string(),
        tag_context.to_string_lossy().to_string(),
    ])
    .unwrap();
    let tag_md = read_utf8_lossy(&tag_context).unwrap();
    assert!(tag_md.contains("# HOI4 Feature Context"));
    assert!(tag_md.contains("- tag: `TST`"));
    assert!(tag_md.contains("`focus` `TST_rebuild_state`"));
    assert!(tag_md.contains("`country_tag` `TST`"));
    assert!(tag_md.contains("common/national_focus"));
    assert!(tag_md.contains("Do not create country tags"));

    let system_context = root.join("system_context.md");
    cmd_feature_context(&[
        root.to_string_lossy().to_string(),
        "--system".to_string(),
        "rebuild".to_string(),
        "--output".to_string(),
        system_context.to_string_lossy().to_string(),
    ])
    .unwrap();
    let system_md = read_utf8_lossy(&system_context).unwrap();
    assert!(system_md.contains("- system: `rebuild`"));
    assert!(system_md.contains("`TST_rebuild_state`"));
    assert!(system_md.contains("`TST_rebuild_effect`"));
    assert!(system_md.contains("query-symbol"));
    assert!(system_md.contains("## Text References"));
}

#[test]
fn validate_baseline_filters_existing_errors() {
    let root = unique_temp_dir("validate-baseline");
    fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
    fs::write(
        root.join("descriptor.mod"),
        "name=\"Baseline Test\"\nsupported_version=\"*\"\n",
    )
    .unwrap();
    fs::write(
        root.join("localisation/simp_chinese/bad_l_simp_chinese.yml"),
        "l_simp_chinese:\n TST_bad:0 \"坏文本\"\n",
    )
    .unwrap();

    let baseline = root.join("baseline.json");
    let first = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--output".to_string(),
        baseline.to_string_lossy().to_string(),
    ]);
    assert!(first.is_err());
    let baseline_json = read_utf8_lossy(&baseline).unwrap();
    assert!(baseline_json.contains("\"effective_errors\": 1"));
    assert!(baseline_json.contains("localisation file has no UTF-8 BOM"));

    let filtered = root.join("filtered.json");
    let second = cmd_validate(&[
        root.to_string_lossy().to_string(),
        "--baseline".to_string(),
        baseline.to_string_lossy().to_string(),
        "--output".to_string(),
        filtered.to_string_lossy().to_string(),
    ]);
    assert!(second.is_ok());
    let filtered_json = read_utf8_lossy(&filtered).unwrap();
    assert!(filtered_json.contains("\"total_errors\": 1"));
    assert!(filtered_json.contains("\"effective_errors\": 0"));
    assert!(filtered_json.contains("\"baseline_errors_filtered\": 1"));
}
