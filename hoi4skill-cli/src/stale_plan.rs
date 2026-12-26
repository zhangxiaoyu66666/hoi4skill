use crate::*;

pub(crate) fn cmd_stale_plan_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let knowledge = normalize_path(&require_value(&map, "knowledge")?)?;
    let plan_text = try_read_utf8_lossy(&input)?;
    let knowledge_text = try_read_utf8_lossy(&knowledge)?;
    let changed_files = stale_plan_json_string_array(&plan_text, "changed_files");
    let changed_cache_keys = stale_knowledge_changed_cache_keys(&knowledge_text);
    let stale_markers = [
        "\"change\": \"changed\"",
        "\"stale\": true",
        "parent_hash_changed",
        "source_hash_mismatch",
    ];
    let stale_detected = stale_markers
        .iter()
        .any(|marker| knowledge_text.contains(marker));
    let mut blockers = Vec::new();
    if changed_files.is_empty() {
        blockers.push("plan has no changed_files evidence".to_string());
    }
    if stale_detected {
        blockers.push("knowledge report contains changed/stale source evidence; regenerate the plan after incremental refresh".to_string());
    }
    if map.flags.contains("require-freshness-record")
        && !plan_text.contains("\"knowledge\"")
        && !plan_text.contains("\"knowledge_version\"")
        && !plan_text.contains("\"source_hash\"")
    {
        blockers.push("plan has no knowledge/source hash record".to_string());
    }

    let ok = blockers.is_empty();
    let report = stale_plan_gate_json(
        ok,
        &input,
        &knowledge,
        &changed_files,
        &changed_cache_keys,
        &blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
