use crate::*;

pub(crate) fn cmd_core_capability_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let phase_filter = value(&map, "phase")
        .or_else(|| value(&map, "p"))
        .map(|value| value.to_ascii_uppercase());
    let selected_phases = selected_phase_rows(phase_filter.as_deref())?;
    let selected_capabilities = selected_capability_rows(phase_filter.as_deref());
    let all_selected_ready = selected_phases.iter().all(|phase| phase.ready);
    let json = render_core_capability_audit_json(
        phase_filter.as_deref(),
        &selected_phases,
        &selected_capabilities,
        all_selected_ready,
    );
    write_or_print(&json, value(&map, "output"))?;

    if let Some(output) = value(&map, "markdown-output") {
        let markdown = render_core_capability_audit_markdown(
            phase_filter.as_deref(),
            &selected_phases,
            &selected_capabilities,
            all_selected_ready,
        );
        write_or_print(&markdown, Some(output))?;
    }

    if map.flags.contains("require-passed") && !all_selected_ready {
        return Err(EngineError::Analysis("selected phase set is not ready; rerun with a narrower completed phase such as --phase P0 or finish blockers first".to_string()));
    }

    Ok(())
}
