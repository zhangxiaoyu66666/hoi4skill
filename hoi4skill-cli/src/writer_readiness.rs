use crate::*;

pub(crate) fn cmd_writer_readiness_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = try_read_utf8_lossy(&input)?;
    let systems = writer_systems_from_plan(&text);
    let changed_files = writer_json_string_array(&text, "changed_files");
    let rows = writer_readiness_rows();
    let mut blockers = Vec::new();
    if systems.is_empty() {
        blockers.push("input has no operation system/lane evidence".to_string());
    }
    if changed_files.is_empty() {
        blockers.push("input has no changed_files manifest".to_string());
    }
    for system in &systems {
        let Some(row) = rows.iter().find(|row| row.system == system) else {
            blockers.push(format!("system `{system}` has no registered writer policy"));
            continue;
        };
        match row.status {
            "direct_writer" => {}
            "review_pack_writer" if map.flags.contains("allow-review-pack") => {}
            "manual_gate" if map.flags.contains("allow-manual-gate") => {}
            status => blockers.push(format!(
                "system `{system}` writer status `{status}` is not allowed for apply"
            )),
        }
    }
    if !map.flags.contains("execute") {
        blockers.push("writer readiness for apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("writer readiness for apply requires --final-check".to_string());
    }
    if !map.flags.contains("atomic") {
        blockers.push("writer readiness for apply requires --atomic".to_string());
    }
    let ok = blockers.is_empty();
    let report = writer_readiness_gate_json(ok, &input, &systems, &changed_files, &rows, &blockers);
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
