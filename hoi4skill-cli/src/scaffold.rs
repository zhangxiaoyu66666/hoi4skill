use crate::*;

pub(crate) fn cmd_scaffold(args: &[String]) -> Result<(), String> {
    cmd_scaffold_options(parse_args(args))
}

pub(crate) fn cmd_scaffold_options(map: crate::args::ArgMap) -> Result<(), String> {
    let name = require_value(&map, "name")?;
    let output = require_value(&map, "output")?;
    let version = value(&map, "version").unwrap_or("0.1.0");
    let supported_version = value(&map, "supported-version").unwrap_or("*");
    let tags = value(&map, "tags").unwrap_or("Alternative History");
    let mod_root = normalize_path(&output)?;
    let created = scaffold_mod(
        &mod_root,
        &name,
        version,
        supported_version,
        tags,
        map.flags.contains("launcher-file"),
    )?;

    println!("Mod root: {}", mod_root.display());
    if created.is_empty() {
        println!("No new files or directories were needed.");
    } else {
        println!("Created:");
        for path in created {
            println!("  {}", path.display());
        }
    }
    Ok(())
}
