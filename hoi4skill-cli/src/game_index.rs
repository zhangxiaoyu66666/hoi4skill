use crate::*;

pub(crate) fn cmd_build_game_index(args: &[String]) -> EngineResult<()> {
    cmd_build_game_index_options(parse_args(args))
}

pub(crate) fn cmd_build_game_index_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_paths = dependency_mod_roots(&map)?;
    let index = build_game_index_with_profile_options(
        &game_root,
        &mod_paths,
        GameIndexProfile::Full,
        layered_scan_options_from_args(&map)?,
    )?;
    let json = game_index_json(&index);
    write_or_print(&json, value(&map, "output"))
}

fn catalog_index(map: &ArgMap) -> EngineResult<GameIndex> {
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    let options = layered_scan_options_from_args(map)?;
    let profile = GameIndexProfile::CodeCatalog;
    if let Some(input) = mod_root {
        let target = resolve_mod_root(&input)?;
        build_game_index_with_profile_for_target(
            &game_root,
            &mod_paths,
            &target.root,
            profile,
            options,
        )
    } else {
        build_game_index_with_profile_options(&game_root, &mod_paths, profile, options)
    }
}

pub(crate) fn cmd_code_catalog(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let max_items = parse_usize_option(&map, "max-items", 200)?;
    let index = catalog_index(&map)?;
    let json = code_catalog_json(&index, max_items);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_check_code_symbol(args: &[String]) -> EngineResult<()> {
    cmd_check_code_symbol_options(parse_args(args))
}

pub(crate) fn cmd_check_code_symbol_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let symbol = require_value(&map, "symbol")?;
    let requested_kind = value(&map, "kind");
    let mut index = catalog_index(&map)?;
    load_modifier_display_name(&mut index, &symbol, requested_kind)?;
    let (json, ok) = check_code_symbol_json(&index, &symbol, requested_kind);
    write_or_print(&json, value(&map, "output"))?;
    if ok {
        Ok(())
    } else {
        Err(EngineError::Analysis(format!(
            "`{symbol}` was not found in the indexed HOI4 code catalog{}",
            requested_kind
                .map(|kind| format!(" for kind `{kind}`"))
                .unwrap_or_default()
        )))
    }
}

pub(crate) fn cmd_resolve_mod_dependencies(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let input = normalize_path(&input)?;
    let resolved = resolve_mod_root(&input)?;
    let launcher_dir = value(&map, "launcher-dir")
        .map(normalize_path)
        .transpose()?;
    let report = resolve_mod_dependency_report(&resolved, launcher_dir.as_deref())?;
    write_or_print(&mod_dependency_report_json(&report), value(&map, "output"))?;
    if report
        .dependencies
        .iter()
        .any(|dependency| dependency.status != "resolved")
    {
        Err(EngineError::Analysis("one or more descriptor dependencies were missing or ambiguous; pass exact roots with --mod-path or fix the launcher descriptors".to_string()))
    } else {
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn build_game_index(game_root: &Path) -> EngineResult<GameIndex> {
    build_game_index_with_mod_paths(game_root, &[])
}

pub(crate) fn dependency_mod_roots(map: &ArgMap) -> EngineResult<Vec<PathBuf>> {
    dependency_mod_roots_for_map(map, None, false)
}

pub(crate) fn dependency_mod_roots_for_edited_mod(
    map: &ArgMap,
    mod_input: &Path,
    auto_default: bool,
) -> EngineResult<Vec<PathBuf>> {
    dependency_mod_roots_for_map(map, Some(mod_input), auto_default)
}

pub(crate) fn dependency_mod_roots_for_optional_edited_mod(
    map: &ArgMap,
    mod_input: Option<&Path>,
    auto_default: bool,
) -> EngineResult<Vec<PathBuf>> {
    dependency_mod_roots_for_map(map, mod_input, auto_default)
}

fn dependency_mod_roots_for_map(
    map: &ArgMap,
    mod_input: Option<&Path>,
    auto_default: bool,
) -> EngineResult<Vec<PathBuf>> {
    let mut roots = Vec::new();
    for key in ["mod-path", "dependency-mod", "dependency-mod-path"] {
        for raw in repeated_values(map, key) {
            for path in split_path_option(raw) {
                let path = normalize_path(path)?;
                let resolved = resolve_mod_root(&path)?;
                roots.push(resolved.root);
            }
        }
    }
    let auto_requested = map.flags.contains("auto-mod-paths")
        || map.flags.contains("resolve-dependencies")
        || (auto_default && mod_input.is_some() && !map.flags.contains("no-auto-mod-paths"));
    if auto_requested {
        let input = if let Some(mod_input) = mod_input {
            mod_input.to_path_buf()
        } else {
            let input = map
                .positionals
                .first()
                .cloned()
                .or_else(|| value(map, "mod-root").map(str::to_string))
                .ok_or_else(|| {
                    "--auto-mod-paths requires the edited mod root as a positional argument or --mod-root"
                        .to_string()
                })?;
            normalize_path(&input)?
        };
        let resolved = resolve_mod_root(&input)?;
        let launcher_dir = value(map, "launcher-dir").map(normalize_path).transpose()?;
        let report = resolve_mod_dependency_report(&resolved, launcher_dir.as_deref())?;
        let blocked = report
            .dependencies
            .iter()
            .filter(|dependency| dependency.status != "resolved")
            .map(|dependency| format!("{} ({})", dependency.name, dependency.status))
            .collect::<Vec<_>>();
        if !blocked.is_empty() {
            return Err(EngineError::Analysis(format!(
                "--auto-mod-paths could not resolve every descriptor dependency: {}; run `hoi4skill resolve-mod-dependencies {}` and pass ambiguous/missing roots with --mod-path",
                blocked.join(", "),
                resolved.root.display()
            )));
        }
        roots.extend(report.recommended_roots);
    }
    Ok(dedupe_paths(roots))
}
