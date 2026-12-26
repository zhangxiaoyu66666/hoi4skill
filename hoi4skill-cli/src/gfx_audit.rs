use crate::*;

pub(crate) fn cmd_gfx_audit(args: &[String]) -> Result<(), String> {
    cmd_gfx_audit_options(parse_args(args))
}

pub(crate) fn cmd_gfx_audit_options(map: crate::args::ArgMap) -> Result<(), String> {
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let resolved = resolve_mod_root(&normalize_path(&input)?)?;
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let changed_files = gfx_audit_changed_files(&resolved.root, &map)?;
    let report = if map.flags.contains("changed-only") {
        audit_gfx_changed(&resolved.root, &changed_files)?
    } else {
        gfx_audit_overlay(
            &FsSourceOverlay::new(&resolved.root),
            false,
            &changed_files,
            &NeverCancel,
        )
        .map_err(|e| e.to_string())?
    };
    let json = gfx_audit_json(&resolved, &report, &changed_files, max_items);
    write_or_print(&json, value(&map, "output"))
}

fn gfx_audit_changed_files(root: &Path, map: &ArgMap) -> Result<Vec<String>, String> {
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
