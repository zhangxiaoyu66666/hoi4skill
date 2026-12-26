use crate::*;

pub(crate) fn cmd_build_clausewitz_library(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let code_mod_roots = code_mod_roots(&map)?;
    if !code_mod_roots.is_empty() {
        enforce_mod_code_request(&require_value(&map, "request")?, &code_mod_roots)?;
    }
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or(default_clausewitz_library_path()?);
    let count = build_empty_clausewitz_library(std::slice::from_ref(&game_root), &output)?;
    println!(
        "Official game code snippet output is disabled; metadata-only library: {}",
        output.display()
    );
    println!("Official examples exported: {count}");
    if !code_mod_roots.is_empty() {
        let overlay = mod_overlay_library_path(&output, &code_mod_roots);
        let count = build_clausewitz_library_with_options(
            &code_mod_roots,
            &overlay,
            layered_scan_options_from_args(&map)?,
        )?;
        println!("User-authorized mod code library: {}", overlay.display());
        println!("Mod examples: {count}");
    }
    Ok(())
}

pub(crate) fn cmd_query_clausewitz_library(args: &[String]) -> Result<(), String> {
    cmd_query_clausewitz_library_options(parse_args(args))
}

pub(crate) fn cmd_query_clausewitz_library_options(map: crate::args::ArgMap) -> Result<(), String> {
    let query = require_value(&map, "query")?;
    let library = value(&map, "library")
        .map(normalize_path)
        .transpose()?
        .unwrap_or(default_clausewitz_library_path()?);
    let max_results = parse_usize_option(&map, "max-results", 6)?;
    let mut libraries = repeated_values(&map, "mod-library")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    libraries.push(library);
    let examples =
        query_clausewitz_libraries(&libraries, &query, value(&map, "system"), max_results)?;
    write_or_print(
        &render_clausewitz_examples_markdown(&query, &examples),
        value(&map, "output"),
    )
}

pub(crate) fn code_mod_roots(map: &ArgMap) -> Result<Vec<PathBuf>, String> {
    let mut roots = Vec::new();
    for raw in repeated_values(map, "code-mod-path") {
        for path in split_path_option(raw) {
            roots.push(resolve_mod_root(&normalize_path(path)?)?.root);
        }
    }
    Ok(dedupe_paths(roots))
}
