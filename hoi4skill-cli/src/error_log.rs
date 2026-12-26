use crate::*;

pub(crate) fn cmd_analyze_error_log(args: &[String]) -> EngineResult<()> {
    cmd_analyze_error_log_options(parse_args(args))
}

pub(crate) fn cmd_analyze_error_log_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let baseline = value(&map, "baseline")
        .map(normalize_path)
        .transpose()?
        .map(|path| read_error_log_baseline(&path))
        .transpose()?;
    let changed_files = error_log_changed_files(mod_root.as_deref(), &map)?;
    if map.flags.contains("changed-only") && changed_files.is_empty() {
        return Err(EngineError::Analysis(
            "--changed-only requires at least one --changed <path>".to_string(),
        ));
    }
    let text = try_read_utf8_lossy(&input)?;
    let diagnostics = analyze_error_log(&text, mod_root.as_deref());
    let report = build_error_log_report(
        diagnostics,
        baseline,
        changed_files,
        map.flags.contains("changed-only"),
    );
    let json = error_log_report_json(&input, mod_root.as_deref(), &report);
    write_or_print(&json, value(&map, "output"))
}

fn error_log_changed_files(mod_root: Option<&Path>, map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut files = Vec::new();
    for raw in repeated_values(map, "changed") {
        let path = PathBuf::from(raw);
        let rel = if let Some(root) = mod_root {
            if path.is_absolute() {
                relative_slash_path(root, &path)
            } else {
                slash_path(&path)
            }
        } else {
            slash_path(&path)
        };
        files.push(rel);
    }
    Ok(files)
}
