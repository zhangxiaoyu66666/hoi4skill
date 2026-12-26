use crate::*;
mod reports;

pub(crate) fn cmd_hoi4_runtime_session_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let launcher_dir = value(&map, "launcher-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(default_hoi4_launcher_dir);
    let logs_dir = value(&map, "logs-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(default_hoi4_logs_dir);
    let mut blockers = Vec::new();
    if !mod_root.exists() {
        blockers.push(format!("mod root `{}` does not exist", mod_root.display()));
    }
    if !game_root.exists() {
        blockers.push(format!(
            "game root `{}` does not exist",
            game_root.display()
        ));
    }
    if !game_root.join("hoi4.exe").exists() {
        blockers.push(format!(
            "hoi4.exe was not found under `{}`",
            game_root.display()
        ));
    }
    if !launcher_dir.exists() {
        blockers.push(format!(
            "launcher mod directory `{}` does not exist",
            launcher_dir.display()
        ));
    }
    let descriptor = mod_root.join("descriptor.mod");
    if !descriptor.exists() {
        blockers.push(format!(
            "target mod descriptor `{}` does not exist",
            descriptor.display()
        ));
    }
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::Hoi4RuntimeSessionPlan {
        schema: "hoi4skill.hoi4_runtime_session_plan.v1",
        ok,
        status: if ok {
            "runtime_session_plan_ready"
        } else {
            "blocked"
        },
        mod_root: &mod_root.to_string_lossy(),
        game_root: &game_root.to_string_lossy(),
        launcher_dir: &launcher_dir.to_string_lossy(),
        logs_dir: &logs_dir.to_string_lossy(),
        hoi4_exe: &game_root.join("hoi4.exe").to_string_lossy(),
        expected_logs: &[
            logs_dir.join("error.log").display().to_string(),
            logs_dir.join("map.log").display().to_string(),
            logs_dir.join("setup.log").display().to_string(),
        ],
        blocking_count: blockers.len(),
        blockers: &blockers,
        manual_steps: &[
            "enable the target mod and required parent mods in the launcher",
            "launch HOI4 to the main menu and wait until logs stop changing",
            "run hoi4-runtime-session-runner with --manual-confirmed and the plan \
            report",
        ],
        next_commands: &["hoi4skill hoi4-runtime-session-runner --input \
            runtime_session_plan.json --manual-confirmed --require-passed"],
        rules: &[
            "runtime evidence must prove the game, mod, and logs were checked \
            after this plan was created",
            "runner is evidence collection first; direct process automation \
            belongs to the desktop/runtime runner layer",
        ],
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_hoi4_runtime_session_runner(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let plan = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    let evidence = report_status(&plan);
    if evidence.schema.as_deref() != Some("hoi4skill.hoi4_runtime_session_plan.v1") {
        blockers.push("input is not a hoi4-runtime-session-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("runtime session plan is not ok".to_string());
    }
    if !map.flags.contains("manual-confirmed") {
        blockers.push("hoi4-runtime-session-runner requires --manual-confirmed after launching HOI4 with the mod enabled".to_string());
    }
    let logs_dir = json_string_field(&plan, "logs_dir")
        .map(PathBuf::from)
        .or_else(|| value(&map, "logs-dir").map(PathBuf::from))
        .unwrap_or_else(default_hoi4_logs_dir);
    let mut log_rows = Vec::new();
    for name in ["error.log", "map.log", "setup.log"] {
        let path = logs_dir.join(name);
        let exists = path.exists();
        let bytes = if exists {
            fs::metadata(&path)
                .map(|metadata| metadata.len())
                .unwrap_or(0)
        } else {
            0
        };
        if !exists {
            blockers.push(format!(
                "expected runtime log `{}` does not exist",
                path.display()
            ));
        }
        log_rows.push(reports::LogEvidence {
            path: path.display().to_string(),
            exists,
            bytes,
        });
    }
    let ok = blockers.is_empty();
    let report = json::report_json(&reports::Hoi4RuntimeSessionRunner {
        schema: "hoi4skill.hoi4_runtime_session_runner.v1",
        ok,
        status: if ok {
            "runtime_session_evidence_ready"
        } else {
            "blocked"
        },
        input: &input.to_string_lossy(),
        manual_confirmed: map.flags.contains("manual-confirmed"),
        logs_dir: &logs_dir.to_string_lossy(),
        logs: &log_rows,
        blocking_count: blockers.len(),
        blockers: &blockers,
        next_commands: &[
            "hoi4skill map-runtime-gate --error-log <error.log> --map-log \
            <map.log> --setup-log <setup.log> --require-passed",
        ],
        rules: &[
            "logs must exist after the user or desktop runner launched HOI4 with \
            the target mod enabled",
            "map-runtime-gate remains the blocker for new runtime errors",
        ],
    }) + "\n";
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
