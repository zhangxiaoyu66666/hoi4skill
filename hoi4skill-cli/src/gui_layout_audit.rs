use crate::*;

pub(crate) fn cmd_gui_layout_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "gui-layout-audit requires a mod root or --mod-root <path>".to_string())?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let runtime_log = value(&map, "runtime-log")
        .or_else(|| value(&map, "error-log"))
        .map(normalize_path)
        .transpose()?;
    let findings = audit_gui_layout(&resolved.root, runtime_log.as_deref())?;
    let confirmed_count = findings
        .iter()
        .filter(|finding| finding.classification == "confirmed_missing")
        .count();
    let runtime_required_count = findings
        .iter()
        .filter(|finding| finding.classification == "runtime_layout_required")
        .count();
    let ok = confirmed_count == 0 && runtime_required_count == 0;
    let report = gui_layout_audit_json(
        &resolved,
        runtime_log.as_deref(),
        &findings,
        confirmed_count,
        runtime_required_count,
        ok,
        max_items,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        Err(EngineError::Analysis(
            "gui-layout-audit found confirmed runtime errors or unresolved layout hazards"
                .to_string(),
        ))
    } else {
        Ok(())
    }
}
