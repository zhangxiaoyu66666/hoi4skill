use crate::*;

pub(crate) fn cmd_loc_audit(args: &[String]) -> EngineResult<()> {
    cmd_loc_audit_options(parse_args(args))
}

pub(crate) fn cmd_loc_audit_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let changed_files = loc_audit_changed_files(&resolved.root, &map)?;
    let report = loc_audit_overlay(
        &FsSourceOverlay::new(&resolved.root),
        map.flags.contains("changed-only"),
        &changed_files,
        &NeverCancel,
    )?;
    let json = loc_audit_json(&resolved, &report, &changed_files, max_items);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_loc_sync_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let from = normalise_localisation_language(value(&map, "from").unwrap_or("english"))?;
    let to = normalise_localisation_language(value(&map, "to").unwrap_or("simp_chinese"))?;
    if from == to {
        return Err(EngineError::Analysis(
            "--from and --to must be different languages".to_string(),
        ));
    }
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let report = build_loc_sync_report(&resolved.root, &from, &to)?;
    let json = loc_sync_report_json(&resolved, &report, max_items);
    write_or_print(&json, value(&map, "output"))
}

fn loc_audit_changed_files(root: &Path, map: &ArgMap) -> EngineResult<Vec<String>> {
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
