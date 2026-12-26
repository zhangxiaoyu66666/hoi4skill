use super::*;

pub(super) fn report_localisation_vfs_shadowing(
    root: &Path,
    game_index: Option<&GameIndex>,
) -> Reporter {
    let mut reporter = Reporter::default();
    let Some(index) = game_index else {
        return reporter;
    };
    let loc_root = root.join("localisation");
    if !loc_root.is_dir() {
        return reporter;
    }
    let root_norm = slash_path(root).to_ascii_lowercase();
    let lower_roots: Vec<&PathBuf> = index
        .indexed_roots
        .iter()
        .filter(|candidate| slash_path(candidate).to_ascii_lowercase() != root_norm)
        .collect();
    if lower_roots.is_empty() {
        return reporter;
    }
    let Ok(files) = collect_files(&loc_root) else {
        return reporter;
    };
    for file in files {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "yml" | "yaml") {
            continue;
        }
        let rel = file.strip_prefix(root).unwrap_or(&file);
        let rel_norm = slash_path(rel);
        if rel_norm.to_ascii_lowercase().contains("/replace/") {
            continue;
        }
        for lower in &lower_roots {
            let candidate = lower.join(rel);
            if candidate.is_file() {
                reporter.emit("warning", "localisation", Site::symbol(&file, &rel_norm), format!(
                    "{}: localisation file shares relative path `{rel_norm}` with lower layer `{}` and will overwrite the entire lower-layer file in Clausewitz VFS; rename to `<prefix>_<name>` for additive keys or move overrides under `replace/`",
                    file.display(),
                    lower.display()
                ));
                break;
            }
        }
    }
    reporter
}

pub(super) fn report_duplicate_ids_checked<P: PathRef>(
    files: &[PathBuf],
    ids: &BTreeMap<String, BTreeSet<P>>,
    namespaces: &BTreeMap<String, BTreeSet<P>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut reporter = Reporter::default();
    for (id, paths) in ids {
        cancel.check()?;
        if paths.len() > 1 {
            let mut resolved = paths.iter().map(|p| p.path(files)).collect::<Vec<_>>();
            resolved.sort_unstable();
            let paths = &resolved;
            reporter.for_paths(
                "warning",
                "general",
                id,
                paths,
                format!(
                    "duplicate high-risk id {id}: {}",
                    paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
        }
    }
    for (namespace, paths) in namespaces {
        cancel.check()?;
        if paths.len() > 1 {
            let mut resolved = paths.iter().map(|p| p.path(files)).collect::<Vec<_>>();
            resolved.sort_unstable();
            let paths = &resolved;
            reporter.for_paths(
                "warning",
                "event",
                namespace,
                paths,
                format!(
                    "namespace {namespace} appears in multiple files: {}",
                    paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
        }
    }
    Ok(reporter)
}

#[cfg(test)]
pub(super) fn report_localisation_refs(
    localisation_refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    optional_localisation_refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    localisation_keys: &BTreeSet<String>,
    game_index: Option<&GameIndex>,
    base_game_index: Option<&GameIndex>,
    options: ValidationOptions,
) -> Reporter {
    report_localisation_refs_checked(
        &[],
        localisation_refs,
        optional_localisation_refs,
        localisation_keys,
        game_index.map(ValidationIndex::single).as_ref(),
        base_game_index,
        options,
        &NeverCancel,
    )
    .expect("infallible probe")
}

pub(super) fn report_localisation_refs_checked<P: PathRef>(
    files: &[PathBuf],
    localisation_refs: &BTreeMap<String, BTreeSet<P>>,
    optional_localisation_refs: &BTreeMap<String, BTreeSet<P>>,
    localisation_keys: &BTreeSet<String>,
    game_index: Option<&ValidationIndex<'_>>,
    base_game_index: Option<&GameIndex>,
    options: ValidationOptions,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut reporter = Reporter::default();
    for (key, paths) in localisation_refs {
        cancel.check()?;
        if !game_index.is_some_and(|index| index.has_localisation(key))
            && !is_known_localisation_key(key, localisation_keys, base_game_index)
        {
            report_paths(files,
                &mut reporter,
                "localisation", key, game_index.is_some() || options.strict_code_index,
                format!(
                    "[confirmed_missing] localisation key {key} is referenced but not defined in this mod or indexed roots"
                ),
                paths,
            );
        }
    }
    for (key, paths) in optional_localisation_refs {
        cancel.check()?;
        if !game_index.is_some_and(|index| index.has_localisation(key))
            && !is_known_localisation_key(key, localisation_keys, base_game_index)
        {
            for path in paths {
                let path = path.path(files);
                cancel.check()?;
                reporter.emit("warning", "localisation", Site::symbol(path, key), format!(
                    "{}: optional localisation key {key} is not defined; the object remains valid but its description will be missing",
                    path.display()
                ));
            }
        }
    }
    Ok(reporter)
}

#[cfg(feature = "cli-workflows")]
pub fn report_picture_refs(
    gfx_refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    idea_picture_refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    event_picture_refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    sprite_names: &BTreeSet<String>,
    raw_gfx_names: &BTreeSet<String>,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
) -> Reporter {
    report_picture_refs_checked(
        &[],
        gfx_refs,
        idea_picture_refs,
        event_picture_refs,
        sprite_names,
        raw_gfx_names,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
        purpose,
        &NeverCancel,
    )
    .expect("infallible probe")
}

pub(super) fn report_picture_refs_checked<P: PathRef>(
    files: &[PathBuf],
    gfx_refs: &BTreeMap<String, BTreeSet<P>>,
    idea_picture_refs: &BTreeMap<String, BTreeSet<P>>,
    event_picture_refs: &BTreeMap<String, BTreeSet<P>>,
    sprite_names: &BTreeSet<String>,
    raw_gfx_names: &BTreeSet<String>,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut reporter = Reporter::default();
    for (sprite, paths) in gfx_refs {
        cancel.check()?;
        if !is_known_sprite_with_options_in(sprite, sprite_names, game_index, options) {
            let base_sprite = gfx_sprite_base_name(sprite);
            let raw_definition_exists = raw_gfx_names.contains(base_sprite)
                || game_index.is_some_and(|index| index.raw_gfx_names.contains(base_sprite));
            if purpose.is_project_check() && raw_definition_exists {
                continue;
            }
            let classification = if raw_definition_exists {
                "parser_gap"
            } else {
                "confirmed_missing"
            };
            report_paths(files,
                &mut reporter,
                "gfx", sprite, game_index.is_some() || options.strict_code_index,
                format!(
                    "[{classification}] GFX key {sprite} is referenced but not defined in this mod or indexed roots"
                ),
                paths,
            );
        }
    }
    let local_idea_pictures = sprite_names
        .iter()
        .filter_map(|sprite| sprite.strip_prefix("GFX_idea_").map(str::to_string))
        .collect::<BTreeSet<_>>();
    for (picture, paths) in idea_picture_refs {
        cancel.check()?;
        let raw_name = if picture.starts_with("GFX_") {
            picture.clone()
        } else if picture.starts_with("idea_") {
            format!("GFX_{picture}")
        } else {
            format!("GFX_idea_{picture}")
        };
        let normalized_picture = raw_name.strip_prefix("GFX_idea_").unwrap_or(&raw_name);
        let known = sprite_names.contains(&raw_name)
            || raw_gfx_names.contains(&raw_name)
            || local_idea_pictures.contains(normalized_picture)
            || game_index.is_some_and(|index| {
                index.sprites.contains(&raw_name)
                    || index.raw_gfx_names.contains(&raw_name)
                    || index.idea_pictures.contains(normalized_picture)
            })
            || (!options.strict_code_index && picture == "generic_production_bonus");
        if !known {
            report_paths(files,
                &mut reporter,
                "gfx", picture, game_index.is_some() || options.strict_code_index,
                format!(
                    "idea picture {picture} requires a registered {raw_name} sprite in this mod or indexed roots"
                ),
                paths,
            );
        }
    }
    let local_event_pictures = sprite_names
        .iter()
        .filter(|sprite| sprite.starts_with("GFX_report_event_"))
        .cloned()
        .collect::<BTreeSet<_>>();
    for (picture, paths) in event_picture_refs {
        cancel.check()?;
        let known = local_event_pictures.contains(picture)
            || game_index.is_some_and(|index| index.event_pictures.contains(picture))
            || (purpose.is_project_check()
                && (raw_gfx_names.contains(picture)
                    || game_index.is_some_and(|index| index.raw_gfx_names.contains(picture))))
            || (!options.strict_code_index
                && game_index.is_none()
                && picture.starts_with("GFX_report_event_"));
        if !known {
            let related = game_index
                .map(|index| index.related(picture, Some("event_picture")))
                .unwrap_or_default();
            report_paths(files,
                &mut reporter,
                "gfx", picture, game_index.is_some() || options.strict_code_index,
                format!(
                    "event picture {picture} requires a registered event picture sprite in this mod or indexed roots{related}"
                ),
                paths,
            );
        }
    }
    Ok(reporter)
}
