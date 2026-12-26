use crate::*;

pub(crate) fn cmd_logic_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let changed_files = logic_audit_changed_files(&resolved.root, &map)?;
    if map.flags.contains("changed-only") && changed_files.is_empty() {
        return Err(EngineError::Analysis(
            "--changed-only requires at least one --changed <path>".to_string(),
        ));
    }
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let mut report = audit_logic(&resolved.root)?;
    if map.flags.contains("changed-only") {
        report.filter_changed(&changed_files);
    }
    let json = logic_audit_json(&resolved, &report, &changed_files, max_items);
    write_or_print(&json, value(&map, "output"))
}

fn logic_audit_changed_files(root: &Path, map: &ArgMap) -> EngineResult<Vec<String>> {
    let mut files = Vec::new();
    for key in ["changed", "changed-file"] {
        for raw in repeated_values(map, key) {
            let path = PathBuf::from(raw);
            let rel = if path.is_absolute() {
                relative_slash_path(root, &path)
            } else {
                slash_path(&path)
            };
            if !files.iter().any(|item| item == &rel) {
                files.push(rel);
            }
        }
    }
    Ok(files)
}
